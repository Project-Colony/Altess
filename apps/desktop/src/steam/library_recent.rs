//! The installed games played last, for the menu of the tray icon.

use super::*;

/// What this view remembers between frames.
#[derive(Default)]
pub(super) struct State {
    /// Games started since the app did, and when (the account's play history
    /// is only read at sign-in).
    started: HashMap<AppId, u64>,
}

impl State {
    pub(super) fn game_started(&mut self, app_id: AppId) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.started.insert(app_id, now);
    }
}

/// The games that were ever played, newest first. Only the official client
/// writes when a game was last played on this PC, so the account's history
/// and the games started just now count too.
fn last_played_first<'a>(games: &'a [InstalledGame], account: &[model::PlayerGame], started: &HashMap<AppId, u64>) -> Vec<&'a InstalledGame> {
    let account: HashMap<AppId, u64> = account.iter().filter_map(|g| Some((g.app_id, g.last_played?))).collect();
    let mut played: Vec<_> = games.iter().filter_map(|g| Some((g.last_played.max(account.get(&g.app_id).copied()).max(started.get(&g.app_id).copied())?, g))).collect();
    played.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    played.into_iter().map(|(_, g)| g).collect()
}

impl Library {
    /// The installed games played last, newest first, with their names. Not
    /// the hidden and the private ones, nor those whose files are gone.
    pub(crate) fn recent_installed(&self, ctx: &Ctx, count: usize) -> Vec<(AppId, String)> {
        let account = ctx.state.player_games.get(&ctx.state.steam_id).and_then(|r| r.as_ref().ok());
        let private = |id| ctx.state.private_apps.as_ref().is_some_and(|apps| apps.contains(&id));
        last_played_first(&ctx.local.games, account.map_or(&[], |l| l.as_slice()), &self.steam.recent.started)
            .into_iter()
            .filter(|g| !self.hidden.contains(&g.app_id) && !private(g.app_id) && g.install_dir.is_dir())
            .take(count)
            .map(|g| (g.app_id, g.name.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::library::steam::bench::Bench;

    #[test]
    fn the_newest_of_every_source_counts() {
        let game = |app_id, last_played| InstalledGame { app_id, name: String::new(), install_dir: Default::default(), library: Default::default(), size_on_disk: 0, last_updated: None, last_update_bytes: None, last_played, playtime_minutes: None, state: model::InstallState::Installed };
        let account = |app_id, last_played| model::PlayerGame { app_id, name: String::new(), playtime_minutes: 0, playtime_2weeks: 0, last_played, icon: None };
        let games = [game(1, Some(50)), game(2, Some(10)), game(3, None), game(4, None), game(5, Some(20))];
        // 2 was played on another PC since, 3 just now, 4 never.
        let order = last_played_first(&games, &[account(2, Some(80)), account(5, Some(5)), account(4, None), account(9, Some(99))], &HashMap::from([(3, 100)]));
        assert_eq!(order.iter().map(|g| g.app_id).collect::<Vec<_>>(), [3, 2, 1, 5]);
    }

    #[test]
    fn only_games_that_can_be_shown_and_played_are_offered() {
        let mut bench = Bench::new(&[(1, 0, 10), (2, 0, 20), (3, 0, 30), (4, 0, 40), (5, 0, 50), (6, 0, 60), (7, 0, 70)], 6);
        bench.local.games.iter_mut().filter(|g| g.app_id != 6).for_each(|g| g.install_dir = std::env::temp_dir());
        bench.library.hidden.insert(5);
        bench.state.private_apps = Some([4].into());
        let ids = |bench: &mut Bench, count| bench.with(|library, ctx| library.recent_installed(ctx, count)).into_iter().map(|g| g.0).collect::<Vec<_>>();
        // 4 is private, 5 hidden, the folder of 6 is gone, 7 isn't installed.
        assert_eq!(ids(&mut bench, 5), [3, 2, 1]);
        bench.library.steam.on_event(&client::Event::GameStarted { app_id: 1 });
        assert_eq!(ids(&mut bench, 2), [1, 3]);
    }
}
