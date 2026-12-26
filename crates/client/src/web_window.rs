//! Steam's own web pages in a window of Aurora, drawn by `aurora-html-helper`
//! with the WebKitGTK of the system.
//!
//! The helper gets the web session through its standard input, a pipe that
//! only this process writes to. The cookies are not in its arguments or its
//! environment, and neither side logs them or writes them to disk.

use crate::market::{STEAM_WEB_HOSTS, Web};
use crate::{Event, Sink};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};

/// Paying needs the session as well.
const CHECKOUT: &str = "checkout.steampowered.com";
/// Shown in the window without the session: it only passes sign-ins on.
const SIGN_IN: &str = "login.steampowered.com";

/// A page of Steam's website to show in Aurora's own window.
#[derive(Clone, Debug)]
pub struct WebPage {
    pub url: String,
    /// The language of the page: Steam's name for it, and its short code.
    pub language: &'static str,
    pub code: &'static str,
    /// What the window says, with a tab between the words: back, forward,
    /// reload, copied, not secure, minimize, maximize, close, and why a page
    /// with a wrong certificate is not shown.
    pub words: String,
}

/// Whether this is a page for the window, once its scheme is `https`.
pub fn is_steam_page(url: &reqwest::Url) -> bool {
    let named = url.host_str().is_some_and(|host| STEAM_WEB_HOSTS.contains(&host) || host == CHECKOUT);
    named && matches!(url.scheme(), "https" | "http") && url.port().is_none() && url.username().is_empty() && url.password().is_none()
}

struct Helper {
    pid: u32,
    input: ChildStdin,
}

/// The window while it is open. It closes when the last copy of this is
/// dropped: at a sign-out and when Aurora ends.
#[derive(Clone, Default)]
pub struct Window(Arc<Mutex<Option<Helper>>>);

impl Window {
    /// Show `page`, in the window that is open if there is one. A helper that
    /// starts and cannot open a window says so later, with [`Event::WebPageFailed`].
    pub fn open(&self, web: &Web, page: &WebPage, sink: &Sink) -> Result<(), String> {
        if !cfg!(target_os = "linux") {
            return Err("only on Linux".into());
        }
        self.open_with(&helper_bin().ok_or("aurora-html-helper is missing")?, web, page, sink)
    }

    fn open_with(&self, helper: &Path, web: &Web, page: &WebPage, sink: &Sink) -> Result<(), String> {
        let mut slot = self.0.lock().unwrap();
        let load = format!("LOAD {}\n", page.url);
        if let Some(open) = slot.as_mut() {
            // A fresh token, but the first `sessionid`: pages that are still
            // open send it along with their forms.
            if open.input.write_all((cookies(web, false) + &load).as_bytes()).is_ok() {
                return Ok(());
            }
        }
        let hosts: String = STEAM_WEB_HOSTS.iter().chain([&CHECKOUT, &SIGN_IN]).map(|host| format!("HOST {host}\n")).collect();
        let language: String = signed_hosts().map(|host| format!("COOKIE {host} Steam_Language {}\n", page.language)).collect();
        let first = format!("{hosts}{}{language}LANGUAGES {} en\nWORDS {}\n{load}", cookies(web, true), page.code, page.words);

        let mut child = Command::new(helper)
            .arg("--pages")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let (pid, input, output) = (child.id(), child.stdin.take().expect("piped"), child.stdout.take().expect("piped"));
        let (window, sink, url) = (Arc::downgrade(&self.0), sink.clone(), page.url.clone());
        std::thread::spawn(move || {
            let mut ready = false;
            for line in std::io::BufReader::new(output).lines().map_while(Result::ok) {
                match line.split_once(' ') {
                    None if line == "READY" => ready = true,
                    Some(("LINK", link)) => sink(Event::WebLink(link.into())),
                    _ => {}
                }
            }
            if let Some(window) = window.upgrade() {
                let mut slot = window.lock().unwrap();
                if slot.as_ref().is_some_and(|open| open.pid == pid) {
                    *slot = None;
                }
            }
            let _ = child.wait();
            if !ready {
                sink(Event::WebPageFailed(url));
            }
        });
        // When it has already ended, the thread above says so.
        let mut helper = Helper { pid, input };
        let _ = helper.input.write_all(first.as_bytes());
        *slot = Some(helper);
        Ok(())
    }
}

fn signed_hosts() -> impl Iterator<Item = &'static str> {
    STEAM_WEB_HOSTS.into_iter().chain([CHECKOUT])
}

/// The lines that hand over the session. None for a signed-out one.
fn cookies(web: &Web, first: bool) -> String {
    let mut lines = String::new();
    for host in signed_hosts().filter(|_| !web.login.is_empty()) {
        lines += &format!("COOKIE {host} steamLoginSecure {}\n", web.login);
        if first {
            lines += &format!("COOKIE {host} sessionid {}\n", web.session_id);
        }
    }
    lines
}

/// The helper is shipped beside the app. In dev both are in target/<profile>/.
fn helper_bin() -> Option<PathBuf> {
    let named = std::env::var_os("AURORA_HTML_HELPER").map(PathBuf::from);
    let beside = || Some(std::env::current_exe().ok()?.parent()?.join("aurora-html-helper"));
    named.filter(|p| p.is_file()).or_else(|| beside().filter(|p| p.is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_pages_of_steam_open_in_the_window() {
        let shown = |url: &str| is_steam_page(&url.parse().unwrap());
        for page in ["https://steamcommunity.com/market/", "http://steamcommunity.com/app/440", "https://help.steampowered.com/", "https://store.steampowered.com:443/account"] {
            assert!(shown(page), "{page}");
        }
        for other in [
            "https://steamcommunity.com.evil.example/",
            "https://www.steamcommunity.com/",
            "https://steamcommunity.com:8443/",
            "https://steamcommunity.com@evil.example/",
            "https://me@steamcommunity.com/",
            "https://example.com/?https://steamcommunity.com/",
            "ftp://steamcommunity.com/",
        ] {
            assert!(!shown(other), "{other}");
        }
    }

    /// A stand-in for the helper that writes down what it gets.
    #[cfg(unix)]
    fn stand_in(dir: &Path, says: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let file = dir.join("helper");
        std::fs::write(&file, format!("#!/bin/sh\ncd \"$(dirname \"$0\")\"\necho \"$@\" > args\nenv > env\n{says}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        file
    }

    #[cfg(unix)]
    #[test]
    fn the_session_goes_through_the_pipe_and_nowhere_else() {
        let dir = tempfile::tempdir().unwrap();
        let helper = stand_in(dir.path(), "echo READY\necho 'LINK https://example.com/a b'\ncat > input\necho CLOSED\ntouch ended");
        let (tx, rx) = std::sync::mpsc::channel();
        let sink: Sink = Arc::new(move |e| _ = tx.send(e));
        let web = Web { login: "765%7C%7Csecret-token".into(), session_id: "secret-session".into(), ..Web::anonymous() };
        let page = |url: &str| WebPage { url: url.into(), language: "french", code: "fr", words: "Précédent\tSuivant".into() };

        let window = Window::default();
        window.open_with(&helper, &web, &page("https://steamcommunity.com/market/"), &sink).unwrap();
        let wait = std::time::Duration::from_secs(20);
        assert!(matches!(rx.recv_timeout(wait), Ok(Event::WebLink(url)) if url == "https://example.com/a b"));
        // The second page goes to the same helper.
        window.open_with(Path::new("/nonexistent"), &web, &page("https://help.steampowered.com/"), &sink).unwrap();
        drop(window);
        let ended = std::time::Instant::now() + wait;
        while !dir.path().join("ended").exists() {
            assert!(std::time::Instant::now() < ended, "the helper goes on after the window is dropped");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        let read = |name: &str| std::fs::read_to_string(dir.path().join(name)).unwrap();
        assert_eq!(read("args"), "--pages\n");
        assert!(!read("env").contains("secret"));
        let input = read("input");
        for host in ["steamcommunity.com", "store.steampowered.com", "help.steampowered.com", CHECKOUT] {
            assert_eq!(input.matches(&format!("COOKIE {host} steamLoginSecure 765%7C%7Csecret-token\n")).count(), 2, "{host}");
            assert_eq!(input.matches(&format!("COOKIE {host} sessionid secret-session\n")).count(), 1, "{host}");
        }
        assert!(input.contains("HOST login.steampowered.com\n") && !input.contains("COOKIE login"));
        assert!(input.contains("WORDS Précédent\tSuivant\nLOAD https://steamcommunity.com/market/\n"));
        assert!(input.ends_with("LOAD https://help.steampowered.com/\n"));
        assert!(rx.try_recv().is_err(), "a window that opened has not failed");
    }

    #[cfg(unix)]
    #[test]
    fn a_helper_without_a_window_gives_the_page_back() {
        let dir = tempfile::tempdir().unwrap();
        let helper = stand_in(dir.path(), "echo CLOSED");
        let (tx, rx) = std::sync::mpsc::channel();
        let sink: Sink = Arc::new(move |e| _ = tx.send(e));
        let page = WebPage { url: "https://steamcommunity.com/market/".into(), language: "english", code: "en", words: String::new() };
        let window = Window::default();
        assert!(window.open_with(Path::new("/nonexistent"), &Web::anonymous(), &page, &sink).is_err());
        window.open_with(&helper, &Web::anonymous(), &page, &sink).unwrap();
        assert!(matches!(rx.recv_timeout(std::time::Duration::from_secs(20)), Ok(Event::WebPageFailed(url)) if url == page.url));
    }
}
