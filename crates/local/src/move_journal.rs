//! A move that Aurora or the computer didn't live to finish. Before a move
//! touches anything it writes down in the old library what it is going to do.
//! [`cut_off_moves`] finds that at the next start, and the move is finished or
//! undone. A child module of `manage`.

use super::*;

/// What a move has in hand: `steamapps/.aurora-move-<app>-<tag>.json` in the
/// old library. Where everything is follows from this, so nothing can be
/// deleted that isn't named here.
#[derive(Debug, Serialize, Deserialize)]
struct Plan {
    app_id: AppId,
    /// The new library.
    to: PathBuf,
    /// The folder of the game in `common`.
    folder: String,
    tag: String,
    pieces: Vec<Piece>,
    prefix_stayed: bool,
    other_prefix: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct Piece {
    /// The folder in `steamapps`: `common` or one of [`BESIDE`].
    kind: String,
    /// What was in it, see [`print_of`]. `None`: it is renamed, not copied.
    copied: Option<String>,
}

/// The line under the plan once everything is in its new place.
const MOVED: &str = "\nmoved\n";

/// The journal of a move that runs. The open file is locked, so that a second
/// Aurora leaves the move alone.
pub(super) struct Journal {
    path: PathBuf,
    file: fs::File,
    plan: Plan,
    library: PathBuf,
}

/// Names for what a move sets down, that no other move has used.
pub(super) fn new_tag() -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("{now}-{}", next_temp_tag())
}

/// Where the copy of a folder is put together, beside its new place.
pub(super) fn stage_name(app_id: AppId, tag: &str) -> String {
    format!(".aurora-move-{app_id}-{tag}")
}

/// A short text for what is in a folder, or for where a link leads. Times count
/// in steps of two seconds, as drives with FAT keep them.
fn print_of(path: &Path) -> Option<String> {
    match fs::read_link(path) {
        Ok(target) => Some(format!("link {}", hex_encode(&Sha256::digest(target.as_os_str().as_encoded_bytes())))),
        Err(_) => walk(path, false).ok().map(|tree| print_of_tree(&tree)),
    }
}

fn print_of_tree(tree: &WalkedTree) -> String {
    let mut hash = Sha256::new();
    let mut add = |kind: u8, path: &Path, rest: &[u8]| {
        for part in [&[kind], path.as_os_str().as_encoded_bytes(), b"\0", rest, b"\0"] {
            hash.update(part);
        }
    };
    tree.dirs.iter().for_each(|dir| add(b'd', dir, b""));
    tree.links.iter().for_each(|(path, target)| add(b'l', path, target.as_os_str().as_encoded_bytes()));
    for (path, size, _, time) in &tree.files {
        let time = time.and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |t| t.as_secs() / 2);
        add(b'f', path, &[size.to_le_bytes(), time.to_le_bytes()].concat());
    }
    hex_encode(&hash.finalize())
}

impl Plan {
    fn place(&self, library: &Path, kind: &str) -> PathBuf {
        let name = if kind == "common" { self.folder.clone() } else { self.app_id.to_string() };
        library.join("steamapps").join(kind).join(name)
    }

    fn stage(&self, kind: &str) -> PathBuf {
        self.place(&self.to, kind).with_file_name(stage_name(self.app_id, &self.tag))
    }

    /// Whether it says nothing but what a move of this app would.
    fn is_sound(&self) -> bool {
        crate::is_valid_folder_name(&self.folder)
            && !self.tag.is_empty()
            && self.tag.chars().all(|c| c.is_ascii_digit() || c == '-')
            && self.pieces.iter().all(|p| p.kind == "common" || BESIDE.contains(&p.kind.as_str()))
    }

    fn record(&self, library: &Path) -> PathBuf {
        library.join("steamapps").join(format!("appmanifest_{}.acf", self.app_id))
    }

    fn workshop_record(&self, library: &Path) -> PathBuf {
        library.join("steamapps/workshop").join(format!("appworkshop_{}.acf", self.app_id))
    }
}

/// Where an old folder goes before it is deleted: under the first name it is
/// looked at once more, under the second one it is on its way out.
fn old_names(from: &Path, app_id: AppId, tag: &str) -> [PathBuf; 2] {
    ["old", "gone"].map(|what| from.with_file_name(format!(".aurora-{what}-{app_id}-{tag}")))
}

/// Delete the old folder after its copy is in place, but not something that was
/// written there since then.
pub(super) fn remove_old(from: &Path, app_id: AppId, tag: &str, unchanged: impl Fn(&Path) -> bool) -> Result<(), String> {
    // Under this name nothing writes to it any more, and what can't be
    // deleted is not taken for a folder of the game.
    let [old, gone] = old_names(from, app_id, tag);
    fs::rename(from, &old).map_err(|e| format!("{}: {e}", from.display()))?;
    may_stop_here();
    if unchanged(&old) {
        let gone = if fs::rename(&old, &gone).is_ok() { gone } else { old };
        may_stop_here();
        return remove_folder(&gone);
    }
    let kept = if fs::rename(&old, from).is_ok() { from } else { &old };
    Err(format!("{} changed after it was copied and was kept. It may hold a newer save.", kept.display()))
}

/// Have the name of a new file in `dir` on the drive too.
fn sync_folder(dir: &Path) -> std::io::Result<()> {
    if cfg!(unix) { fs::File::open(dir)?.sync_all() } else { Ok(()) }
}

fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

impl Journal {
    /// Write down what is about to happen to these folders of a game.
    pub(super) fn begin(app_id: AppId, [library, to]: [&Path; 2], folder: &str, tag: &str, parts: &[Part], prefixes: [bool; 2]) -> Result<Self, String> {
        let steamapps = library.join("steamapps");
        let pieces = parts.iter().map(|part| {
            let kind = above(&part.from).strip_prefix(&steamapps).ok().and_then(Path::to_str).ok_or_else(|| format!("{} is outside of its library", part.from.display()))?;
            // The tree of a link is empty.
            let print = || if part.link.is_some() { print_of(&part.from).unwrap_or_default() } else { print_of_tree(&part.tree) };
            Ok(Piece { kind: kind.replace('\\', "/"), copied: part.stage.is_some().then(print) })
        });
        let [prefix_stayed, other_prefix] = prefixes;
        let plan = Plan { app_id, to: to.to_path_buf(), folder: folder.into(), tag: tag.into(), pieces: pieces.collect::<Result<_, String>>()?, prefix_stayed, other_prefix };
        let path = steamapps.join(format!("{}.json", stage_name(app_id, tag)));
        let fresh = path.with_extension("json.tmp");
        let written = (|| -> std::io::Result<fs::File> {
            let mut file = fs::File::create_new(&fresh)?;
            // A drive without locks has no second Aurora that could ask.
            let _ = file.try_lock();
            file.write_all(&serde_json::to_vec(&plan)?)?;
            file.sync_all()?;
            fs::rename(&fresh, &path)?;
            sync_folder(&steamapps)?;
            Ok(file)
        })();
        match written {
            Ok(file) => Ok(Self { path, file, plan, library: library.to_path_buf() }),
            Err(e) => {
                let _ = fs::remove_file(&fresh);
                let _ = fs::remove_file(&path);
                Err(not_writable(&steamapps, e))
            }
        }
    }

    /// Everything is in its new place, and on the drive. From here on the move
    /// is finished, not undone.
    pub(super) fn moved(&mut self) -> std::io::Result<()> {
        self.file.write_all(MOVED.as_bytes())?;
        self.file.sync_all()
    }

    /// The move has ended, one way or the other. The journal stays while
    /// something that it names is still to be deleted.
    pub(super) fn end(self) {
        let Self { path, file, plan, library } = self;
        let left = |piece: &Piece| {
            let [_, gone] = old_names(&plan.place(&library, &piece.kind), plan.app_id, &plan.tag);
            exists(&plan.stage(&piece.kind)) || exists(&gone)
        };
        let left = plan.pieces.iter().any(left);
        drop(file);
        if !left {
            let _ = fs::remove_file(path);
        }
    }
}

/// A move that was cut off.
#[derive(Debug)]
pub struct CutOffMove {
    pub app_id: AppId,
    /// The library that the game goes to.
    pub to: PathBuf,
    library: PathBuf,
    path: PathBuf,
}

/// The moves in these libraries that were cut off, from their journals. One
/// that still runs in another Aurora is not among them.
pub fn cut_off_moves(libraries: &[PathBuf]) -> Vec<CutOffMove> {
    let mut found = Vec::new();
    for library in libraries {
        for entry in fs::read_dir(library.join("steamapps")).into_iter().flatten().flatten() {
            let name = entry.file_name();
            if !name.to_str().is_some_and(|n| n.starts_with(".aurora-move-") && n.ends_with(".json")) {
                continue;
            }
            let path = entry.path();
            match open(&path) {
                Some((_, plan, _)) if name.to_str() == Some(&(stage_name(plan.app_id, &plan.tag) + ".json")) && libraries.iter().any(|l| crate::same_library_path(l, &plan.to)) => {
                    found.push(CutOffMove { app_id: plan.app_id, to: plan.to, library: library.clone(), path });
                }
                // The drive of the new library may be back at the next start.
                Some((_, plan, _)) => tracing::warn!("a move of {} to {} was cut off, and that library isn't there", plan.app_id, plan.to.display()),
                None => {}
            }
        }
    }
    found
}

/// The plan in a journal, and whether everything was in place. The file is
/// locked as long as it is open. `None` while a move uses it.
fn open(path: &Path) -> Option<(fs::File, Plan, bool)> {
    let mut file = fs::File::open(path).ok()?;
    if matches!(file.try_lock(), Err(fs::TryLockError::WouldBlock)) {
        return None;
    }
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    let moved = text.ends_with(MOVED);
    let plan = serde_json::Deserializer::from_str(&text).into_iter::<Plan>().next()?.ok().filter(Plan::is_sound)?;
    Some((file, plan, moved))
}

impl CutOffMove {
    /// Finish the move if everything was in its new place, undo it otherwise.
    /// `Err` says where the game is then. `None`: there is nothing to tell, or it
    /// has to wait for another start, because a process uses the files or a drive
    /// isn't there.
    pub fn settle(&self, in_use: &dyn Fn(&Path) -> bool) -> Option<Result<MoveReport, String>> {
        let (file, plan, moved) = open(&self.path)?;
        let journal = Journal { path: self.path.clone(), file, plan, library: self.library.clone() };
        let plan = &journal.plan;
        if ![&self.library, &plan.to].iter().all(|l| l.join("steamapps").is_dir()) {
            return None;
        }
        let places = |piece: &Piece| (plan.place(&self.library, &piece.kind), plan.place(&plan.to, &piece.kind));
        let not_shaders = |p: &&Piece| p.kind != "shadercache";
        if plan.pieces.iter().filter(not_shaders).any(|p| <[_; 2]>::from(places(p)).iter().any(|dir| exists(dir) && in_use(dir))) {
            return None;
        }
        let here = exists(&plan.record(&self.library));
        let as_copied = |piece: &Piece, dir: &Path| piece.kind == "shadercache" || piece.copied.is_some() && piece.copied == print_of(dir);
        // As long as both libraries have a record, the game may have been
        // started from the old one since. Then that is where its saves are.
        let whole = || exists(&plan.record(&plan.to)) && plan.pieces.iter().all(|p| {
            let (from, to) = places(p);
            exists(&to) && (p.copied.is_none() || !exists(&from) || as_copied(p, &from))
        });
        let name = parse_and_validate_acf(&plan.record(&self.library), Some(plan.app_id)).ok().map(|acf| acf.1);
        let result = if moved && (!here || whole()) {
            let mut left_behind = Vec::new();
            left_behind.extend(fs::remove_file(plan.record(&self.library)).err().filter(|_| here).map(|e| not_writable(&self.library.join("steamapps"), e)));
            may_stop_here();
            if exists(&plan.workshop_record(&plan.to)) {
                left_behind.extend(Some(plan.workshop_record(&self.library)).filter(|old| exists(old)).and_then(|old| remove_folder(&old).err()));
            }
            for piece in plan.pieces.iter().filter(|p| p.copied.is_some()) {
                let (from, to) = places(piece);
                let [old, gone] = old_names(&from, plan.app_id, &plan.tag);
                left_behind.extend(remove_folder(&gone).err());
                if exists(&old) && !exists(&from) {
                    let _ = fs::rename(&old, &from);
                }
                // The game may have been uninstalled since, and its saves are here still.
                if exists(&from) && (piece.kind != "compatdata" || exists(&to)) {
                    left_behind.extend(remove_old(&from, plan.app_id, &plan.tag, |dir| as_copied(piece, dir)).err());
                }
            }
            may_stop_here();
            // Without the game itself only its saves were on their way.
            plan.pieces.iter().any(|p| p.kind == "common").then(|| Ok(MoveReport {
                app_id: plan.app_id,
                from_library: self.library.clone(),
                to_library: plan.to.clone(),
                new_install_dir: plan.place(&plan.to, "common"),
                bytes_moved: 0,
                files_moved: 0,
                workshop_moved: plan.pieces.iter().any(|p| p.kind == "workshop/content"),
                used_rename: plan.pieces.iter().all(|p| p.copied.is_none()),
                prefix_stayed: plan.prefix_stayed,
                other_prefix: plan.other_prefix,
                left_behind,
            }))
        } else {
            // Without its record there the game isn't installed twice.
            if here {
                for record in [Plan::record, Plan::workshop_record] {
                    let (old, new) = (record(plan, &self.library), record(plan, &plan.to));
                    if fs::read(&old).is_ok_and(|bytes| fs::read(&new).is_ok_and(|b| b == bytes)) {
                        let _ = fs::remove_file(new);
                        may_stop_here();
                    }
                }
            }
            for piece in plan.pieces.iter().rev() {
                let (from, to) = places(piece);
                let undone = remove_folder(&plan.stage(&piece.kind)).and_then(|()| match (&piece.copied, exists(&from), exists(&to)) {
                    // Without a record here the game was uninstalled since, and what is there may be a new install.
                    _ if !here => Ok(()),
                    (None, false, true) => fs::rename(&to, &from).map_err(|e| format!("{}: {e}", to.display())),
                    // A link to the same prefix may be written in another way.
                    (Some(_), true, true) if as_copied(piece, &to) || fs::symlink_metadata(&to).is_ok_and(|m| m.is_symlink()) && same_folder(&from, &to) => remove_folder(&to),
                    _ => Ok(()),
                });
                if let Err(e) = undone {
                    tracing::warn!("a move of {} was cut off: {e}", plan.app_id);
                }
                may_stop_here();
            }
            name.map(|name| Err(format!("Moving {name} was cut off. The game is still in {}.", self.library.display())))
        };
        for tmp in [&self.library, &plan.to].map(|l| l.join("steamapps")).iter().flat_map(|apps| [apps.clone(), apps.join("workshop")]) {
            let _ = fs::remove_file(tmp.join(format!("{}.tmp", stage_name(plan.app_id, &plan.tag))));
        }
        journal.end();
        result
    }
}
