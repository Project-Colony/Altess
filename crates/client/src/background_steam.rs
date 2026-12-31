//! The official client while a game runs that needs it (anti-cheat, Steam DRM).
//!
//! Its window stays closed, but its web pages run all the same: 1.2 to 1.4 GB in
//! 27 processes on Linux in December 2026. Nobody looks at them during the game,
//! so Linux is asked to move what Steam doesn't touch into swap, which most
//! desktops keep compressed in memory. After that Steam had 500 to 900 MB, and
//! what was put away took about a third of its size.
//!
//! Only Steam is asked for. It runs in a scope of its own for this, and it starts
//! every game in another one (`app-app<id>.slice/app-steam-app<id>-<pid>.scope`):
//! the game and its anti-cheat are left alone. Without a scope of the game nothing
//! is put away.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// How the scope is called that holds nothing but the Steam we started.
const SCOPE: &str = "altess-steam-";

/// Starts `exe` in a scope of its own, or as usual where there is no systemd.
pub fn command(exe: &Path) -> Command {
    let scoped = |unit: &str| {
        let mut cmd = Command::new("systemd-run");
        cmd.args(["--user", "--scope", "--quiet", "--collect"]).arg(format!("--unit={unit}")).arg("--");
        cmd
    };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
    let works = super::launch::quiet(scoped(&format!("{SCOPE}test-{now}")).arg("true")).status().is_ok_and(|status| status.success());
    if !works {
        return Command::new(exe);
    }
    let mut cmd = scoped(&format!("{SCOPE}{now}"));
    cmd.arg(exe);
    cmd
}

/// When the memory of Steam is put away: once the game has had time to load, a
/// second time after what Steam still needed has come back, then now and then.
/// One round takes 3 to 4 seconds of one core.
#[derive(Default)]
pub struct Rounds {
    since: Option<Instant>,
    done: u32,
}

impl Rounds {
    /// True when it is time for a round. Another game starts from the beginning.
    pub fn due(&mut self, playing: bool, now: Instant) -> bool {
        if !playing {
            *self = Self::default();
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let next = match self.done {
            0 => 30,
            1 => 90,
            n => 600 * u64::from(n - 1),
        };
        let due = now.saturating_duration_since(since) >= Duration::from_secs(next);
        self.done += u32::from(due);
        due
    }
}

/// The folder of the scope that `cgroup`, the text of `/proc/<pid>/cgroup`,
/// names. `None` when it isn't one of ours: then other programs are in it.
fn scope_of(cgroup: &str) -> Option<PathBuf> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let name = path.rsplit('/').next()?;
    (name.starts_with(SCOPE) && name.ends_with(".scope") && !path.split('/').any(|part| part == "..")).then(|| Path::new("/sys/fs/cgroup").join(path))
}

/// The number behind `key` in a file such as `memory.stat` or `/proc/meminfo`.
fn number(text: &str, key: &str) -> Option<u64> {
    text.lines().find_map(|line| line.strip_prefix(key)?.split_whitespace().next()?.parse().ok())
}

/// Whether a game runs in a scope of its own beside `scope`, or in a slice there.
fn game_is_apart(scope: &Path) -> bool {
    let names = |dir: &Path| -> Vec<String> { dir.read_dir().into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect() };
    let game = |name: &String| name.starts_with("app-steam-app") && name.ends_with(".scope");
    scope.parent().is_some_and(|slice| {
        let beside = names(slice);
        beside.iter().any(game) || beside.iter().filter(|name| name.ends_with(".slice")).any(|name| names(&slice.join(name)).iter().any(game))
    })
}

/// Ask Linux to put the memory of this Steam into swap. Nothing happens without
/// both scopes, without room in swap, or with a Linux too old for the question
/// (`swappiness=max` in `memory.reclaim`).
pub fn put_away(steam: u32) {
    let Some(scope) = std::fs::read_to_string(format!("/proc/{steam}/cgroup")).ok().and_then(|text| scope_of(&text)) else { return };
    if !game_is_apart(&scope) {
        return;
    }
    let Some(used) = std::fs::read_to_string(scope.join("memory.stat")).ok().and_then(|text| number(&text, "anon ")) else { return };
    let room = std::fs::read_to_string("/proc/meminfo").ok().and_then(|text| number(&text, "SwapFree:")).unwrap_or(0) * 1024;
    if room < used * 2 {
        return;
    }
    let begun = Instant::now();
    // An error also means that only a part could be put away.
    let all = std::fs::write(scope.join("memory.reclaim"), format!("{used} swappiness=max")).is_ok();
    tracing::info!("put away what Steam doesn't use during the game: {} MB asked for, {} in {:.1} s", used >> 20, if all { "done" } else { "not all of it" }, begun.elapsed().as_secs_f32());
}

/// This thread only works when nothing else wants to: a round must not take
/// time from the game.
pub fn step_back() {
    // SAFETY: a plain call. On Linux 0 is the calling thread, not the process.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_scope_of_ours_is_touched() {
        let own = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/altess-steam-1798.scope\n";
        assert_eq!(scope_of(own).unwrap(), Path::new("/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/altess-steam-1798.scope"));
        for other in [
            "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-steam-app3489700-99884.scope\n",
            "0::/user.slice/user-1000.slice/session-2.scope\n",
            "0::/user.slice/altess-steam-1.scope/game\n",
            "0::/../altess-steam-1.scope\n",
            "1:name=systemd:/altess-steam-1.scope\n",
            "",
        ] {
            assert_eq!(scope_of(other), None, "{other}");
        }
        assert_eq!(number("anon_thp 5\nanon 849346560\nfile 3", "anon "), Some(849346560));
        assert_eq!(number("MemFree: 1 kB\nSwapFree:        7340032 kB\n", "SwapFree:"), Some(7340032));
    }

    #[test]
    fn nothing_is_put_away_while_the_game_could_be_in_the_same_scope() {
        let slice = std::env::temp_dir().join(format!("altess-scopes-{}", std::process::id()));
        let steam = slice.join("altess-steam-1.scope");
        std::fs::create_dir_all(&steam).unwrap();
        // The slice of a game that has ended may stay for a moment.
        std::fs::create_dir(slice.join("app-app480.slice")).unwrap();
        assert!(!game_is_apart(&steam));
        // As Steam did it in December 2026, and as it did before.
        for game in ["app-app480.slice/app-steam-app480-7.scope", "app-steam-app480-7.scope"] {
            std::fs::create_dir(slice.join(game)).unwrap();
            assert!(game_is_apart(&steam), "{game}");
            std::fs::remove_dir(slice.join(game)).unwrap();
        }
        std::fs::remove_dir_all(&slice).unwrap();
    }

    #[test]
    fn rounds_follow_the_game() {
        let (mut rounds, t0) = (Rounds::default(), Instant::now());
        let at = |s| t0 + Duration::from_secs(s);
        assert!(!rounds.due(true, at(0)) && !rounds.due(true, at(29)));
        assert!(rounds.due(true, at(30)) && !rounds.due(true, at(31)));
        assert!(rounds.due(true, at(90)) && !rounds.due(true, at(599)));
        assert!(rounds.due(true, at(600)) && !rounds.due(true, at(1199)) && rounds.due(true, at(1200)));
        // The game ends, and another one starts.
        assert!(!rounds.due(false, at(1300)) && !rounds.due(true, at(1301)) && rounds.due(true, at(1331)));
    }
}
