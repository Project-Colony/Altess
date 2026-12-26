//! Linux desktop entries Aurora writes for its user: the handler of
//! `steam://` links, and the one that starts Aurora with the session.
//!
//! The packaged entry has no `MimeType` on purpose: a desktop may pick any
//! installed handler, so installing Aurora could take the links away from the
//! official client. Only the switch in Settings > Interface does that.

use std::path::{Path, PathBuf};

const SCHEME: &str = "x-scheme-handler/steam";
const HANDLER: &str = "aurora-steam-links.desktop";
/// The official client's own entry, as a package and as a Flatpak.
const OFFICIAL: [&str; 2] = ["steam.desktop", "com.valvesoftware.Steam.desktop"];

/// In a Flatpak these files would land in the sandbox, where nobody reads them.
pub fn supported() -> bool {
    !Path::new("/.flatpak-info").exists()
}

fn base() -> Result<directories::BaseDirs, String> {
    directories::BaseDirs::new().ok_or_else(|| "No home folder found".into())
}

/// The file to start: the AppImage itself, not the program inside its mount.
fn program() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let image = std::env::var_os("APPDIR")
        .filter(|dir| exe.starts_with(dir))
        .and_then(|_| std::env::var_os("APPIMAGE"))
        .map(PathBuf::from);
    Ok(image.unwrap_or(exe))
}

/// An `Exec` line for `program`. Quotes only where the path needs them:
/// GNOME and KDE read them, xdg-utils' own parser doesn't.
fn exec_line(program: &Path, arg: &str) -> Result<String, String> {
    let path = program.to_str().filter(|p| !p.contains(char::is_control)).ok_or("Aurora's path can't be written in a desktop entry")?;
    let mut out = String::new();
    for c in path.chars() {
        match c {
            // Escaped once for the quotes, once more for the file format.
            '"' | '`' | '$' => {
                out.push_str("\\\\");
                out.push(c);
            }
            '\\' => out.push_str("\\\\\\\\"),
            '%' => out.push_str("%%"),
            _ => out.push(c),
        }
    }
    let plain = path.chars().all(|c| c.is_alphanumeric() || matches!(c, '/' | '.' | '-' | '_' | '+' | '%'));
    Ok(format!("Exec={}{}{arg}", if plain { out } else { format!("\"{out}\"") }, if arg.is_empty() { "" } else { " " }))
}

fn write(path: &Path, lines: &[&str]) -> Result<(), String> {
    let dir = path.parent().ok_or("No folder for the desktop entry")?;
    std::fs::create_dir_all(dir).and_then(|_| std::fs::write(path, lines.join("\n") + "\n")).map_err(|e| format!("{}: {e}", path.display()))
}

fn remove(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
        _ => Ok(()),
    }
}

// ------------------------------------------------------------ steam:// links

fn xdg_mime(args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("xdg-mime").args(args).output().map_err(|_| "xdg-mime is missing. Install the xdg-utils package.")?;
    if !out.status.success() {
        return Err(format!("xdg-mime failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn handler_file() -> Result<PathBuf, String> {
    Ok(base()?.data_dir().join("applications").join(HANDLER))
}

/// The handler from before Aurora, to give the links back to.
fn previous_file() -> PathBuf {
    client::store::config_dir().join("steam-protocol-backup.txt")
}

fn installed(entry: &str) -> bool {
    let system = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let own = base().map(|b| b.data_dir().to_path_buf()).ok();
    own.into_iter().chain(system.split(':').map(PathBuf::from)).any(|dir| dir.join("applications").join(entry).is_file())
}

pub fn is_default_handler() -> bool {
    // A default can still name an entry that is gone.
    handler_file().is_ok_and(|f| f.is_file()) && xdg_mime(&["query", "default", SCHEME]).is_ok_and(|h| h == HANDLER)
}

/// Make Aurora open `steam://` links (saves the old handler first).
pub fn register() -> Result<(), String> {
    let old = xdg_mime(&["query", "default", SCHEME])?;
    if !old.is_empty() && old != HANDLER {
        write(&previous_file(), &[&old])?;
    }
    let exec = exec_line(&program()?, "%u")?;
    let mime = format!("MimeType={SCHEME};");
    write(
        &handler_file()?,
        &["[Desktop Entry]", "Type=Application", "Name=Aurora", "Comment=Opens steam:// links", &exec, "Terminal=false", "NoDisplay=true", "StartupNotify=true", &mime],
    )?;
    xdg_mime(&["default", HANDLER, SCHEME])?;
    if is_default_handler() {
        return Ok(());
    }
    let _ = unregister();
    Err("Your desktop kept its own choice for steam:// links.".into())
}

/// Give `steam://` links back to whatever handled them before, or else to the
/// official client.
pub fn unregister() -> Result<(), String> {
    let previous = std::fs::read_to_string(previous_file()).unwrap_or_default();
    let next = std::iter::once(previous.trim()).chain(OFFICIAL).find(|entry| !entry.is_empty() && installed(entry));
    if let Some(entry) = next {
        xdg_mime(&["default", entry, SCHEME])?;
    }
    remove(&handler_file()?)?;
    let _ = remove(&previous_file());
    if next.is_some() { Ok(()) } else { Err("Aurora no longer opens steam:// links. The official Steam client wasn't found, so nothing opens them now.".into()) }
}

// -------------------------------------------------------- start with the computer

fn autostart_file() -> Result<PathBuf, String> {
    Ok(base()?.config_dir().join("autostart").join("aurora.desktop"))
}

/// Whether Aurora starts with the session, and then whether in the tray.
pub fn autostart() -> Option<bool> {
    let text = std::fs::read_to_string(autostart_file().ok()?).ok()?;
    // Desktops turn an entry off with one of these instead of deleting it.
    let off = text.lines().any(|l| matches!(l.trim(), "Hidden=true" | "X-GNOME-Autostart-enabled=false"));
    (!off).then(|| text.lines().any(|l| l.starts_with("Exec=") && l.trim_end().ends_with(crate::tray::START_ARG)))
}

/// Start with the session (`Some(true)`: in the tray), or no longer (`None`).
pub fn set_autostart(tray: Option<bool>) -> Result<(), String> {
    let Some(tray) = tray else { return remove(&autostart_file()?) };
    let exec = exec_line(&program()?, if tray { crate::tray::START_ARG } else { "" })?;
    write(&autostart_file()?, &["[Desktop Entry]", "Type=Application", "Name=Aurora", "Comment=Unofficial Steam client written in Rust", &exec, "Terminal=false"])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the test `name` of this module again, in a process of its own with
    /// empty home, settings and data folders: nothing of the person running the
    /// tests is read or changed. `None` in that process, the folder otherwise.
    fn in_private_home(name: &str) -> Option<PathBuf> {
        if std::env::var_os("AURORA_PRIVATE_HOME").is_some() {
            return None;
        }
        let home = std::env::temp_dir().join(format!("aurora-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let run = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("desktop_entry::tests::{name}"), "--nocapture"])
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("AURORA_PRIVATE_HOME", "1")
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_DATA_DIRS", home.join("system"))
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&home);
        assert!(run.status.success(), "{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        Some(home)
    }

    #[test]
    fn links_come_to_aurora_and_go_back() {
        if in_private_home("links_come_to_aurora_and_go_back").is_some() {
            return;
        }
        if xdg_mime(&["--version"]).is_err() {
            eprintln!("skipped: no xdg-mime here");
            return;
        }
        let dir = |var: &str| PathBuf::from(std::env::var_os(var).unwrap());
        let (config, system) = (dir("XDG_CONFIG_HOME"), dir("XDG_DATA_DIRS").join("applications"));
        let handler = || xdg_mime(&["query", "default", SCHEME]).unwrap();
        // The official client is installed and nobody chose a handler. (Its
        // program is `sh` because xdg-mime skips entries whose program is missing.)
        write(&system.join("steam.desktop"), &["[Desktop Entry]", "Type=Application", "Name=Steam", "Exec=sh %U", "MimeType=x-scheme-handler/steam;"]).unwrap();
        write(&system.join("mimeinfo.cache"), &["[MIME Cache]", "x-scheme-handler/steam=steam.desktop;"]).unwrap();
        write(&config.join("mimeapps.list"), &["[Default Applications]", "text/plain=editor.desktop"]).unwrap();
        assert_eq!(handler(), "steam.desktop");
        assert!(!is_default_handler());

        // Twice: the second time must not save Aurora as the one before.
        register().unwrap();
        register().unwrap();
        assert!(is_default_handler());
        let entry = std::fs::read_to_string(handler_file().unwrap()).unwrap();
        assert!(entry.contains(&format!("Exec={} %u\n", std::env::current_exe().unwrap().display())), "{entry}");
        assert!(std::fs::read_to_string(config.join("mimeapps.list")).unwrap().contains("text/plain=editor.desktop"));

        unregister().unwrap();
        assert_eq!(handler(), "steam.desktop");
        assert!(!is_default_handler() && !handler_file().unwrap().exists() && !previous_file().exists());

        // Another handler was chosen before: it gets the links back.
        write(&system.join("other.desktop"), &["[Desktop Entry]", "Type=Application", "Name=Other", "Exec=sh %u"]).unwrap();
        xdg_mime(&["default", "other.desktop", SCHEME]).unwrap();
        register().unwrap();
        unregister().unwrap();
        assert_eq!(handler(), "other.desktop");

        // It was removed meanwhile: the official client gets them.
        register().unwrap();
        std::fs::remove_file(system.join("other.desktop")).unwrap();
        unregister().unwrap();
        assert_eq!(handler(), "steam.desktop");

        // Nobody left: the switch says so, and shows as off.
        register().unwrap();
        std::fs::remove_file(system.join("steam.desktop")).unwrap();
        assert!(unregister().is_err());
        assert!(!is_default_handler());
    }

    #[test]
    fn autostart_is_what_its_file_says() {
        if in_private_home("autostart_is_what_its_file_says").is_some() {
            return;
        }
        assert_eq!(autostart(), None);
        set_autostart(None).unwrap(); // nothing to remove is fine
        for tray in [false, true, false] {
            set_autostart(Some(tray)).unwrap();
            assert_eq!(autostart(), Some(tray));
        }
        let file = autostart_file().unwrap();
        assert!(file.ends_with("config/autostart/aurora.desktop"));
        let text = std::fs::read_to_string(&file).unwrap();
        // Turned off with the desktop's own tool.
        std::fs::write(&file, format!("{text}X-GNOME-Autostart-enabled=false\n")).unwrap();
        assert_eq!(autostart(), None);
        set_autostart(Some(true)).unwrap();
        assert_eq!(autostart(), Some(true));
        set_autostart(None).unwrap();
        assert!(autostart().is_none() && !file.exists());
    }

    #[test]
    fn exec_lines_quote_only_what_needs_it() {
        let line = |p: &str, arg: &str| exec_line(Path::new(p), arg).unwrap();
        assert_eq!(line("/opt/aurora/aurora", "%u"), "Exec=/opt/aurora/aurora %u");
        assert_eq!(line("/home/é/Aurora-1.0_x86+1.AppImage", ""), "Exec=/home/é/Aurora-1.0_x86+1.AppImage");
        assert_eq!(line("/my games/aurora", "%u"), "Exec=\"/my games/aurora\" %u");
        assert_eq!(line("/100%/aurora", "%u"), "Exec=/100%%/aurora %u");
        assert_eq!(line("/a$b`c\"d\\e", ""), r#"Exec="/a\\$b\\`c\\"d\\\\e""#);
        // A line break would start a new key in the file.
        assert!(exec_line(Path::new("/a\nExec=evil"), "").is_err());
    }
}
