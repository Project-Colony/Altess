//! The Workshop items an account subscribes to in a game, in the order the game
//! loads them, and which of them are turned off on this computer.
//!
//! Steam's client keeps this in `userdata/<account>/ugc/<app>_subscriptions.vdf`:
//! one block for each item, the first to load first. Altess uses the same file,
//! so a choice holds whichever way the game starts, and it stays when the game
//! moves to another library. It is only written after a choice of the player or
//! of the game.

use model::AppId;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;
use vdf::{Obj, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Subscription {
    pub id: u64,
    /// When the account subscribed, in Unix seconds. 0 when it isn't known.
    pub since: u32,
    /// Turned off on this computer: the game isn't told of it.
    pub disabled: bool,
}

fn file(root: &Path, account: u32, app: AppId) -> PathBuf {
    root.join("userdata").join(account.to_string()).join("ugc").join(format!("{app}_subscriptions.vdf"))
}

/// What was read, with the time and the size of the file it came from.
type Known = HashMap<PathBuf, (Option<SystemTime>, u64, Vec<Subscription>)>;
static CACHE: Mutex<Option<Known>> = Mutex::new(None);

/// The list, empty when there is none. Read again only once the file changes.
pub fn load(root: &Path, account: u32, app: AppId) -> Vec<Subscription> {
    crate::manage::cached_read(&CACHE, &file(root, account, app), |text| text.and_then(|t| vdf::parse(&t).ok()).map(|doc| read(&doc)).unwrap_or_default())
}

/// The blocks of the items. The other keys of the file have no `publishedfileid`.
fn blocks(doc: &Obj) -> impl Iterator<Item = (u64, &Obj)> {
    doc.obj("subscribedfiles").into_iter().flat_map(|o| o.iter()).filter_map(|(_, v)| v.as_obj()).filter_map(|o| Some((o.u64("publishedfileid")?, o)))
}

fn read(doc: &Obj) -> Vec<Subscription> {
    let mut seen = HashSet::new();
    let one = |(id, o): (u64, &Obj)| Subscription { id, since: o.u64("time_subscribed").unwrap_or(0) as u32, disabled: o.u64("disabled_locally").is_some_and(|n| n != 0) };
    blocks(doc).filter(|b| seen.insert(b.0)).map(one).collect()
}

/// The document with `list` in it. What Steam writes beside the items, or in
/// their blocks, stays as it is.
fn written(doc: &Obj, app: AppId, list: &[Subscription]) -> Obj {
    let old: HashMap<u64, &Obj> = blocks(doc).collect();
    let mut root = Obj(match doc.obj("subscribedfiles") {
        Some(o) => o.iter().filter(|(_, v)| v.get("publishedfileid").is_none()).map(|(k, v)| (k.to_owned(), v.clone())).collect(),
        None => vec![("appid".into(), Value::Str(app.to_string())), ("time_last_updated".into(), Value::Str("0".into()))],
    });
    for (i, item) in list.iter().enumerate() {
        let mut block = Obj::default().with("publishedfileid", item.id.to_string()).with("time_subscribed", item.since.to_string()).with("disabled_locally", if item.disabled { "1" } else { "0" });
        if let Some(old) = old.get(&item.id) {
            let rest: Vec<_> = old.0.iter().filter(|(k, _)| block.get(k).is_none()).cloned().collect();
            block.0.extend(rest);
        }
        root = root.with_obj(&i.to_string(), block);
    }
    Obj::default().with_obj("subscribedfiles", root)
}

/// Change the list with `edit`, which gets what is in the file. A file that
/// can't be read stays as it is.
pub fn change(root: &Path, account: u32, app: AppId, edit: impl FnOnce(&mut Vec<Subscription>)) -> Result<(), String> {
    // One change at a time: the page and a running game can both make one.
    static TURN: Mutex<()> = Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let path = file(root, account, app);
    let why = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let doc = match std::fs::read_to_string(&path) {
        Ok(text) => vdf::parse(&text).map_err(|e| why(&e))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Obj::default(),
        Err(e) => return Err(why(&e)),
    };
    let before = read(&doc);
    let mut list = before.clone();
    edit(&mut list);
    if list == before {
        return Ok(());
    }
    std::fs::create_dir_all(path.parent().unwrap_or(root)).map_err(|e| why(&e))?;
    crate::steam_settings::write_vdf_atomic(&path, vdf::write(&written(&doc, app, &list)).as_bytes()).map_err(|e| why(&e))?;
    // Two changes within one tick of the clock leave the same time and size.
    if let Some(known) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        known.remove(&path);
    }
    Ok(())
}

/// `list` with the subscriptions that Steam's servers have `now`: (item, time),
/// the newest first. An order that nobody has changed stays Steam's, with a new
/// item at the top. In an order of the player's own, new items come last.
pub fn follow(mut list: Vec<Subscription>, now: &[(u64, u32)]) -> Vec<Subscription> {
    let place: HashMap<u64, usize> = now.iter().enumerate().map(|(i, n)| (n.0, i)).collect();
    list.retain(|s| place.contains_key(&s.id));
    let own = !list.is_sorted_by_key(|s| place[&s.id]);
    let here: HashSet<u64> = list.iter().map(|s| s.id).collect();
    list.extend(now.iter().rev().filter(|n| !here.contains(&n.0)).map(|n| Subscription { id: n.0, ..Default::default() }));
    for s in &mut list {
        let since = now[place[&s.id]].1;
        s.since = if since > 0 { since } else { s.since };
    }
    if !own {
        list.sort_by_key(|s| place[&s.id]);
    }
    list
}

/// Steam's best order: the oldest subscription first, but each item after those
/// that it needs.
pub fn put_in_best_order<'a>(list: &mut Vec<Subscription>, needs: impl Fn(u64) -> &'a [u64]) {
    list.sort_by_key(|s| s.since);
    let all: HashMap<u64, Subscription> = list.iter().map(|s| (s.id, *s)).collect();
    let mut seen = HashSet::new();
    for first in std::mem::take(list) {
        let mut open = vec![(first.id, false)];
        while let Some((id, ready)) = open.pop() {
            let Some(item) = all.get(&id) else { continue };
            if ready {
                list.push(*item);
            } else if seen.insert(id) {
                open.push((id, true));
                open.extend(needs(id).iter().rev().map(|n| (*n, false)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sub(id: u64, since: u32, disabled: bool) -> Subscription {
        Subscription { id, since, disabled }
    }

    fn ids(list: &[Subscription]) -> Vec<u64> {
        list.iter().map(|s| s.id).collect()
    }

    /// A folder of its own for one test.
    struct Root(PathBuf);

    impl Root {
        fn new(name: &str) -> Self {
            let root = std::env::temp_dir().join(format!("altess-subscriptions-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            Self(root)
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_file_keeps_the_form_that_steam_gives_it() {
        let root = Root::new("form");
        let path = file(&root.0, 5, 620);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        // Tabs and keys as the official client writes them, with one key that isn't known here.
        let block = |i: u32, id: u32, time: u32, off: u32, more: &str| format!("\t\"{i}\"\n\t{{\n\t\t\"publishedfileid\"\t\t\"{id}\"\n\t\t\"time_subscribed\"\t\t\"{time}\"\n\t\t\"disabled_locally\"\t\t\"{off}\"\n{more}\t}}\n");
        let head = "\"subscribedfiles\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"time_last_updated\"\t\t\"99\"\n";
        let more = "\t\t\"later\"\t\t\"x\"\n";
        std::fs::write(&path, format!("{head}{}{}}}\n", block(0, 12, 30, 0, more), block(1, 11, 20, 1, ""))).unwrap();
        assert_eq!(load(&root.0, 5, 620), [sub(12, 30, false), sub(11, 20, true)]);
        assert_eq!(load(&root.0, 6, 620), [], "each account has its own");

        change(&root.0, 5, 620, |list| list.reverse()).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("{head}{}{}}}\n", block(0, 11, 20, 1, ""), block(1, 12, 30, 0, more)));
        // Changes that follow each other at once are seen, although the file keeps its size.
        for off in [true, false, true, false] {
            change(&root.0, 5, 620, |list| list[1].disabled = off).unwrap();
            assert_eq!(load(&root.0, 5, 620)[1].disabled, off);
        }
    }

    #[test]
    fn a_first_choice_makes_the_file_and_a_broken_one_stays() {
        let root = Root::new("new");
        change(&root.0, 5, 620, |_| {}).unwrap();
        assert!(!root.0.exists(), "nothing was chosen");
        change(&root.0, 5, 620, |list| list.push(sub(7, 1, true))).unwrap();
        assert_eq!(load(&root.0, 5, 620), [sub(7, 1, true)]);
        let path = file(&root.0, 5, 620);
        std::fs::write(&path, "\"subscribedfiles\" { \"0\"").unwrap();
        assert!(change(&root.0, 5, 620, |list| list.push(sub(8, 1, false))).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "\"subscribedfiles\" { \"0\"");
    }

    #[test]
    fn new_items_come_where_the_order_wants_them() {
        let now = [(4, 40), (3, 30), (2, 20), (1, 10)];
        // Steam's own order: the newest at the top, and the switches stay.
        assert_eq!(follow(vec![sub(3, 30, true), sub(1, 10, false)], &now), [sub(4, 40, false), sub(3, 30, true), sub(2, 20, false), sub(1, 10, false)]);
        assert_eq!(ids(&follow(vec![], &now)), [4, 3, 2, 1]);
        // The player's: they load last, the oldest of them first. Item 9 is gone.
        assert_eq!(ids(&follow(vec![sub(1, 10, false), sub(9, 90, false), sub(3, 30, false)], &now)), [1, 3, 2, 4]);
        // Items of a collection have one time for all of them. A choice among them stays one.
        assert_eq!(ids(&follow(vec![sub(1, 5, false), sub(2, 5, false)], &[(3, 6), (2, 5), (1, 5)])), [1, 2, 3]);
        // Steam did not say when: what is known stays.
        assert_eq!(follow(vec![sub(1, 10, false)], &[(1, 0)]), [sub(1, 10, false)]);
    }

    #[test]
    fn the_best_order_puts_what_is_needed_first() {
        let needs = |id| -> &'static [u64] {
            match id {
                1 => &[3, 2],
                2 => &[4, 99],
                // Two that need each other.
                5 => &[6],
                6 => &[5],
                _ => &[],
            }
        };
        let mut list = vec![sub(6, 60, false), sub(5, 50, true), sub(4, 40, false), sub(3, 30, false), sub(2, 20, false), sub(1, 10, false)];
        put_in_best_order(&mut list, needs);
        assert_eq!(ids(&list), [3, 4, 2, 1, 6, 5]);
        assert!(list[5].disabled);
    }
}
