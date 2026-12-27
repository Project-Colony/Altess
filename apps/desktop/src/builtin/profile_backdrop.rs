//! Pictures that move behind a profile and behind the card of a friend. One
//! plays for as long as its window draws it. Then it is stopped and freed, as
//! in SteamInRust `c23b851` by `madonchik123`.

use egui::{Context, Rect, TextureId, Ui, Vec2, ViewportId, pos2, vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// How often to look for what is not drawn any more, while there is something.
const LOOK: Duration = Duration::from_millis(250);
/// After this long without a frame its window is hidden, or gone.
const HIDDEN: Duration = Duration::from_secs(1);

struct Playing<P> {
    player: P,
    /// The pass of its window that drew it last, and when that was.
    pass: u64,
    at: Instant,
    /// Looks since then.
    looks: u32,
}

/// The players by window and address.
struct Films<P>(HashMap<(ViewportId, String), Playing<P>>);

impl<P> Films<P> {
    fn get(&mut self, window: ViewportId, url: &str, pass: u64, now: Instant, make: impl FnOnce() -> P) -> &mut P {
        let film = self.0.entry((window, url.to_owned())).or_insert_with(|| Playing { player: make(), pass, at: now, looks: 0 });
        (film.pass, film.at, film.looks) = (pass, now, 0);
        &mut film.player
    }

    /// Lets go of what the last pass of its window did not draw. `passes`: how
    /// many a window has completed. A window that gets no frames does not count
    /// any further, so there the time decides, and the looks tell it from a
    /// frame that took long.
    fn drop_hidden(&mut self, now: Instant, passes: impl Fn(ViewportId) -> u64) {
        self.0.retain(|(window, _), film| {
            film.looks += 1;
            (film.pass..=film.pass + 1).contains(&passes(*window)) && (film.looks <= 2 || now - film.at < HIDDEN)
        });
    }
}

static RUNTIME: OnceLock<tokio::runtime::Handle> = OnceLock::new();

thread_local! {
    static FILMS: RefCell<Films<video::Player>> = RefCell::new(Films(HashMap::new()));
}

/// Where the films are loaded. Until this is called none plays.
pub fn set_runtime(rt: tokio::runtime::Handle) {
    let _ = RUNTIME.set(rt);
}

/// Called before every frame of the main window, and while it gets none.
pub fn drop_hidden(ctx: &Context) {
    FILMS.with_borrow_mut(|films| {
        films.drop_hidden(Instant::now(), |window| ctx.cumulative_pass_nr_for(window));
        if !films.0.is_empty() {
            ctx.request_repaint_after_for(LOOK, ViewportId::ROOT);
        }
    });
}

/// The film at `url` as it is now, and its size. `None`: it has no picture yet,
/// or can't be played, and the still one stays.
pub(crate) fn picture(ui: &Ui, url: &str) -> Option<(TextureId, Vec2)> {
    #[cfg(test)]
    if let Some(shown) = tests::SHOWN.with_borrow(|s| s.get(url).copied()) {
        return Some(shown);
    }
    let rt = RUNTIME.get().filter(|_| video::supported())?;
    let ctx = ui.ctx();
    FILMS.with_borrow_mut(|films| {
        let player = films.get(ctx.viewport_id(), url, ctx.cumulative_pass_nr(), Instant::now(), || {
            // The look at the films comes with the frames of the main window, which may rest.
            ctx.request_repaint_after_for(LOOK, ViewportId::ROOT);
            video::Player::backdrop(rt, ctx, url.to_owned())
        });
        player.poll(ctx);
        player.texture()
    })
}

/// Paints the film over the still picture of a profile: from the same top, as
/// wide, and as high as it is itself.
pub(crate) fn paint(ui: &Ui, url: &str, still: Rect) {
    if let Some((texture, size)) = picture(ui, url) {
        let rect = Rect::from_min_size(still.min, vec2(still.width(), still.width() * size.y / size.x.max(1.0)));
        ui.painter().image(texture, rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::rc::Rc;

    thread_local! {
        /// Pictures that stand in for films: a test neither loads nor decodes one.
        pub(crate) static SHOWN: RefCell<HashMap<String, (TextureId, Vec2)>> = RefCell::default();
    }

    #[test]
    fn a_film_lives_as_long_as_its_window_draws_it() {
        let (root, friends) = (ViewportId::ROOT, ViewportId::from_hash_of("friends"));
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut films = Films(HashMap::new());
        let made = Rc::new(());
        let make = || made.clone();
        // Drawn in every pass of the main window, however long one takes.
        for pass in 0..5 {
            films.get(root, "a", pass, at(3000 * pass), make);
            films.drop_hidden(at(3000 * (pass + 1)), |_| pass + 1);
            assert_eq!(Rc::strong_count(&made), 2, "the same one plays on");
        }
        // A pass without it.
        films.drop_hidden(at(15_010), |_| 6);
        assert_eq!(Rc::strong_count(&made), 1, "freed");

        // The friends window rests between two pictures while the main one goes on.
        films.get(friends, "a", 7, at(16_000), make);
        for i in 1..=8 {
            films.drop_hidden(at(16_000 + 10 * i), |window| if window == friends { 8 } else { 100 + i });
        }
        assert_eq!(Rc::strong_count(&made), 2);
        // Closed: egui doesn't know it any more.
        films.drop_hidden(at(16_100), |window| if window == friends { 0 } else { 109 });
        assert_eq!(Rc::strong_count(&made), 1);

        // Minimized or in the tray: no pass at all, only looks.
        films.get(root, "a", 200, at(20_000), make);
        for (ms, left) in [(250, 2), (500, 2), (750, 2), (1000, 1)] {
            films.drop_hidden(at(20_000 + ms), |_| 201);
            assert_eq!(Rc::strong_count(&made), left, "after {ms} ms");
        }
    }

    #[test]
    fn without_a_player_the_still_picture_stays() {
        let ctx = Context::default();
        let mut found = Some((TextureId::default(), Vec2::ZERO));
        let mut out = ctx.run_ui(Default::default(), |ui| found = picture(ui, "https://example.com/a.mp4"));
        out.textures_delta.clear();
        assert_eq!(found, None);
    }
}
