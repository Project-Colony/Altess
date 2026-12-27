//! The product keys of a game, on request from its menu. They are asked from
//! Steam each time and forgotten with the dialog.

use super::*;
use model::Secret;
use ui::steam_style::{self as s, Look, hex};

/// The keys have at most this height, then they scroll.
const HIGHEST: f32 = 160.0;
const ROW: f32 = 28.0;
/// For how long a key that was copied says so.
const SAID: f64 = 2.0;

/// The dialog, while it is open.
pub(super) struct Keys {
    game: AppId,
    /// The game first, then the DLC the account has: the name, and the key once Steam has answered.
    keys: Vec<(AppId, String, Option<Result<Secret, String>>)>,
    /// The key that was copied, and when.
    copied: Option<(usize, f64)>,
}

/// Whether the menu of a game offers its keys.
pub(super) fn offered(ctx: &Ctx, id: AppId) -> bool {
    ctx.state.apps.as_ref().and_then(|a| a.get(&id)?.cd_key.as_ref()).is_some_and(|k| k.menu)
}

impl Library {
    pub(super) fn steam_ask_keys(&mut self, ctx: &Ctx, game: AppId) {
        let Some(apps) = &ctx.state.apps else { return };
        let mut with_key: Vec<_> = apps.values().filter(|a| a.cd_key.is_some() && (a.app_id == game || a.parent == Some(game))).collect();
        with_key.sort_by_key(|a| (a.app_id != game, a.app_id));
        let mut keys = Vec::new();
        for app in with_key {
            let key = app.cd_key.clone().unwrap_or_default();
            // The answer names the app that has the key.
            keys.push((key.of.unwrap_or(app.app_id), app.name.clone(), None));
            ctx.send(Command::LoadCdKey { app_id: app.app_id, key });
        }
        self.steam.cd_keys = Some(Keys { game, keys, copied: None });
    }

    pub(super) fn steam_cd_keys(&mut self, ui: &Ui, ctx: &Ctx) {
        let Some(open) = &mut self.steam.cd_keys else { return };
        let app = ctx.state.apps.as_ref().and_then(|a| a.get(&open.game));
        let name = app.map(|a| a.name.clone()).unwrap_or_default();
        let copy = app.and_then(|a| a.cd_key.as_ref()).is_some_and(|k| k.copy);
        let modal = w::modal(ui.ctx(), egui::Id::unique("steam-cd-keys")).show(ui.ctx(), |ui| {
            ui.set_width(s::dialog_width(ui.ctx(), 550.0));
            s::dialog_title(ui, t!("CD Keys"), false);
            s::dialog_text(ui, &if copy {
                t!("These are your activation keys for {name}. You may need to enter these keys after the application has launched. You can write them down, or select any of them to copy the key to the clipboard.", name = name)
            } else {
                t!("These are your activation keys for {name}. You may want to write them down in case you need to enter these keys after the application has launched.", name = name)
            });
            s::gap(ui, 20.0);
            open.rows(ui, copy);
            s::dialog_buttons(ui, &[(t!("Close"), Look::Grey, true)]).is_some()
        });
        if modal.inner || modal.should_close() {
            self.steam.cd_keys = None;
        }
    }
}

impl Keys {
    pub(super) fn answered(&mut self, app: AppId, result: &Result<Secret, String>) {
        for key in self.keys.iter_mut().filter(|k| k.0 == app) {
            key.2 = Some(result.clone());
        }
    }

    fn rows(&mut self, ui: &mut Ui, copy: bool) {
        let now = ui.input(|i| i.time);
        self.copied = self.copied.filter(|c| now - c.1 < SAID);
        let found: Vec<_> = self.keys.iter().enumerate().filter_map(|(i, k)| Some((i, &k.1, k.2.as_ref()?.as_ref().ok()?))).collect();
        if found.is_empty() {
            let failed = self.keys.iter().find_map(|k| k.2.as_ref()?.as_ref().err());
            let waits = self.keys.iter().any(|k| k.2.is_none());
            let said = match failed {
                _ if waits => t!("Loading…").to_owned(),
                Some(e) => i18n::tr_dyn(e),
                None => t!("Steam has no product key for this game").to_owned(),
            };
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
            s::line(ui.painter(), rect.center(), Align::Center, &said, w::font(14.0), s::TEXT_DIM);
            return;
        }
        let mut pressed = None;
        egui::ScrollArea::vertical().id_salt("cd-keys").max_height(HIGHEST).auto_shrink([false, true]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            for (i, name, key) in found {
                let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), if copy { Sense::click() } else { Sense::hover() });
                let (left, right) = rect.split_left_right_at_fraction(0.5);
                let p = ui.painter();
                p.rect_filled(left, CornerRadius::ZERO, hex(0x222222));
                // Steam lets the ground fade back in the second after the click.
                let fresh = self.copied.filter(|c| c.0 == i).map(|c| (1.0 - (now - c.1)).clamp(0.0, 1.0) as f32);
                p.rect_filled(right, CornerRadius::ZERO, hex(0x333333).lerp_to_gamma(hex(0x666666), fresh.unwrap_or(0.0)));
                let name = s::cut(p, name, w::font(14.0), hex(0xb8bcbf), left.width() - 16.0);
                s::galley(p, left.center(), Align::Center, name, hex(0xb8bcbf));
                let text = if fresh.is_some() { t!("Copied key to clipboard") } else { key.0.as_str() };
                let text = s::cut(p, text, w::font(14.0), s::TEXT, right.width() - 16.0);
                s::galley(p, right.center(), Align::Center, text, s::TEXT);
                if fresh.is_some() {
                    ui.ctx().request_repaint();
                }
                if copy {
                    // A screen reader says what a click does, not the key.
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t!("Copy")));
                    s::focus(ui, &resp, rect, 0.0);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        ui.ctx().copy_text(key.0.clone());
                        pressed = Some(i);
                    }
                }
            }
        });
        self.copied = pressed.map(|i| (i, now)).or(self.copied);
    }
}

#[cfg(test)]
mod tests {
    use super::bench::Bench;
    use super::*;

    #[test]
    fn a_key_is_asked_for_shown_copied_and_forgotten() {
        let mut bench = Bench::new(&[(10, 0, 0), (11, 0, 0), (12, 0, 0)], 1);
        let apps = bench.state.apps.as_mut().unwrap();
        let key = model::CdKey { menu: true, copy: true, of: None, system: 0 };
        apps.get_mut(&10).unwrap().cd_key = Some(key.clone());
        let addon = apps.get_mut(&11).unwrap();
        (addon.parent, addon.cd_key) = (Some(10), Some(model::CdKey { menu: false, ..key }));
        bench.with(|_, ctx| assert_eq!([10, 11, 12].map(|id| offered(ctx, id)), [true, false, false]));

        bench.with(|library, ctx| library.steam_ask_keys(ctx, 10));
        let asked: Vec<_> = bench.sent.drain(..).filter_map(|c| if let Command::LoadCdKey { app_id, .. } = c { Some(app_id) } else { None }).collect();
        assert_eq!(asked, [10, 11]);
        // The first frame of a dialog only measures it.
        bench.keys(vec![]);
        assert!(bench.keys(vec![]).0.has("Loading…"));

        let answer = client::Event::CdKey { app_id: 10, result: Ok(Secret("AAAA-1111".into())) };
        assert!(!format!("{answer:?}").contains("AAAA"), "a log must not show it");
        bench.library.steam.on_event(&answer);
        bench.library.steam.on_event(&client::Event::CdKey { app_id: 11, result: Err("no".into()) });
        let (shown, _) = bench.keys(vec![]);
        assert!(shown.has("AAAA-1111") && !shown.has("Game 11") && !shown.has("Loading…"));
        let copied = bench.press_key(shown.text("AAAA-1111").center());
        assert_eq!(copied, ["AAAA-1111"]);
        assert!(bench.keys(vec![]).0.has("Copied key to clipboard"));

        let key = |pressed| egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        bench.keys(vec![key(true)]);
        assert!(bench.library.steam.cd_keys.is_none());
    }

    impl Bench {
        /// A frame of the dialog, with the texts that went to the clipboard.
        fn keys(&mut self, events: Vec<egui::Event>) -> (super::bench::Painted, Vec<String>) {
            self.over(events, |library, ui, ctx| library.steam_cd_keys(ui, ctx))
        }

        fn press_key(&mut self, at: egui::Pos2) -> Vec<String> {
            let button = |pressed| super::bench::press(egui::PointerButton::Primary, at, pressed);
            [vec![egui::Event::PointerMoved(at)], vec![button(true)], vec![button(false)]].into_iter().flat_map(|e| self.keys(e).1).collect()
        }
    }
}
