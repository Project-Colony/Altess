//! Settings of Aurora, the program that Altess comes from.
//!
//! The first start copies them. Aurora keeps its own folder and goes on
//! working. Its large folders (games, Proton prefixes, clips) are not copied:
//! [`data_part`] finds them where they are.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn old_dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("dev", "SteamInRust", "SteamInRust")
}

/// Used where they are, see [`data_part`].
const LARGE: [&str; 3] = ["Steam", "compatdata", "recordings"];
/// Belongs to the running Aurora or to its version, or is made again when needed.
const LEFT_OUT: [&str; 10] = ["instance.lock", "links.port", "links.token", "aurora.log", "aurora.old.log", "aurora-steam-links", "updater.json", "updates", "proton-steam", "mnt"];
/// The setup program writes this one before the first start.
const LANGUAGE: &str = "language";

/// Copies Aurora's settings when Altess has none. `more` are folders of the
/// window library, as (old, new). True when something was copied.
pub fn adopt_settings(more: Option<(PathBuf, PathBuf)>) -> bool {
    let (Some(old), Some(new)) = (old_dirs(), crate::dirs()) else { return false };
    let mut pairs = vec![(old.config_dir().to_path_buf(), new.config_dir().to_path_buf())];
    for pair in [Some((old.data_dir().to_path_buf(), new.data_dir().to_path_buf())), more].into_iter().flatten() {
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    copy_settings(&pairs).unwrap_or_else(|e| {
        eprintln!("The settings of Aurora could not be copied, Altess starts without them: {e}");
        false
    })
}

fn copy_settings(pairs: &[(PathBuf, PathBuf)]) -> io::Result<bool> {
    let empty = |dir: &Path| fs::read_dir(dir).map_or(true, |list| list.flatten().all(|e| e.file_name() == LANGUAGE));
    if !pairs.iter().all(|(_, new)| empty(new)) {
        return Ok(false);
    }
    // Everything is copied beside its place first: a start that is cut off
    // here leaves no half settings that look like whole ones.
    let staged: Vec<(PathBuf, &Path)> =
        pairs.iter().filter(|(old, _)| old.is_dir()).map(|(_, new)| (new.with_extension(format!("copy-{}", std::process::id())), new.as_path())).collect();
    let put = || -> io::Result<()> {
        for ((stage, new), (old, _)) in staged.iter().zip(pairs.iter().filter(|(old, _)| old.is_dir())) {
            copy_folder(old, stage, true)?;
            if new.is_dir() {
                if new.join(LANGUAGE).is_file() {
                    fs::copy(new.join(LANGUAGE), stage.join(LANGUAGE))?;
                    fs::remove_file(new.join(LANGUAGE))?;
                }
                fs::remove_dir(new)?;
            }
        }
        staged.iter().try_for_each(|(stage, new)| fs::rename(stage, new))
    };
    let done = put();
    for (stage, _) in &staged {
        let _ = fs::remove_dir_all(stage);
    }
    done.map(|()| !staged.is_empty())
}

fn copy_folder(from: &Path, to: &Path, top: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    // First of all: what is copied into it is as private as it was.
    fs::set_permissions(to, fs::metadata(from)?.permissions())?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if top && name.to_str().is_some_and(|n| LARGE.contains(&n) || LEFT_OUT.contains(&n)) {
            continue;
        }
        let (kind, target) = (entry.file_type()?, to.join(&name));
        if kind.is_dir() {
            copy_folder(&entry.path(), &target, false)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)?;
        }
        #[cfg(unix)]
        if kind.is_symlink() {
            std::os::unix::fs::symlink(fs::read_link(entry.path())?, target)?;
        }
    }
    Ok(())
}

/// A large folder of the data: Altess's own, or Aurora's while only that exists.
pub fn data_part(name: &str) -> Option<PathBuf> {
    // The games lie in the local data on Windows, everything else in the roaming one.
    let folder = |d: directories::ProjectDirs| if name == "Steam" { d.data_local_dir().join(name) } else { d.data_dir().join(name) };
    Some(part(folder(crate::dirs()?), old_dirs().map(folder)))
}

fn part(new: PathBuf, old: Option<PathBuf>) -> PathBuf {
    if new.exists() { new } else { old.filter(|o| o.is_dir()).unwrap_or(new) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("altess-adopt-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: PathBuf, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn the_first_start_copies_the_settings_and_leaves_the_old_ones() {
        let root = folder("first");
        let pairs = [(root.join("old/config"), root.join("new/config")), (root.join("old/data"), root.join("new/data"))];
        write(pairs[0].0.join("accounts.json"), "accounts");
        write(pairs[0].0.join("cloud/620.json"), "cloud");
        write(pairs[0].0.join("instance.lock"), "");
        write(pairs[1].0.join("app.ron"), "settings");
        write(pairs[1].0.join("Steam/steamapps/common/game"), "large");
        // The setup program was there before.
        write(pairs[0].1.join(LANGUAGE), "fr");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&pairs[0].0, fs::Permissions::from_mode(0o700)).unwrap();
        }

        assert!(copy_settings(&pairs).unwrap());
        let read = |p: PathBuf| fs::read_to_string(p).ok();
        assert_eq!(read(pairs[0].1.join("accounts.json")).as_deref(), Some("accounts"));
        assert_eq!(read(pairs[0].1.join("cloud/620.json")).as_deref(), Some("cloud"));
        assert_eq!(read(pairs[0].1.join(LANGUAGE)).as_deref(), Some("fr"));
        assert_eq!(read(pairs[1].1.join("app.ron")).as_deref(), Some("settings"));
        assert!(!pairs[0].1.join("instance.lock").exists() && !pairs[1].1.join("Steam").exists());
        assert!(pairs[0].0.join("instance.lock").exists() && pairs[1].0.join("app.ron").exists());
        assert_eq!(fs::read_dir(root.join("new")).unwrap().count(), 2, "nothing is left beside them");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&pairs[0].1).unwrap().permissions().mode() & 0o777, 0o700);
        }

        // A later start changes nothing.
        write(pairs[0].1.join("accounts.json"), "mine");
        assert!(!copy_settings(&pairs).unwrap());
        assert_eq!(read(pairs[0].1.join("accounts.json")).as_deref(), Some("mine"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn without_old_settings_nothing_is_made() {
        let root = folder("none");
        assert!(!copy_settings(&[(root.join("old"), root.join("new"))]).unwrap());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_large_folder_is_used_where_it_is() {
        let root = folder("part");
        let (new, old) = (root.join("new/Steam"), root.join("old/Steam"));
        assert_eq!(part(new.clone(), Some(old.clone())), new);
        fs::create_dir_all(&old).unwrap();
        assert_eq!(part(new.clone(), Some(old.clone())), old);
        fs::create_dir_all(&new).unwrap();
        assert_eq!(part(new.clone(), Some(old)), new);
        fs::remove_dir_all(root).unwrap();
    }
}
