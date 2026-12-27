//! The screenshots in a window of their own: a grid of pictures, a list by day
//! and game, and one picture with what is known about it. From here they are
//! shared and deleted.
//!
//! Steam's window has recordings too, which Aurora doesn't. Without them it is
//! laid out as Steam lays it out where it has no recordings: the title says
//! "Screenshots", and there is no list for the kind of media.
//! The sizes are those of the files of Steam's client; no picture of its window
//! was there to compare with.

use super::*;
use crate::app::SteamApp;
use crate::steam::glyphs::{self, Glyph};
use crate::steam::settings_window;
use client::{ChatAttachment, ChatRecipient};
use egui::{Context, Id, Key, Pos2, Response as Resp, Role, UiBuilder, ViewportId, WidgetInfo, pos2};
use std::rc::Rc;
use extensions::{Action, Env};
use ui::steam_style::{self as s, Look, hex};

/// The smallest window.
const LEAST: [f32; 2] = [675.0, 500.0];
/// The bar over the pictures, with its lower edge.
const BAR: f32 = 116.0;
/// Where the buttons of the bar begin, and how high the buttons here are.
const TOOLS: f32 = 61.0;
const BUTTON: f32 = 36.0;
/// From the edge of the window to the pictures, and between two of them.
const SIDE: f32 = 24.0;
const GAP: f32 = 8.0;
/// The least room that a picture takes in a row.
const TILE: f32 = 312.0;
const SQUARE: CornerRadius = CornerRadius::ZERO;
const ROUND: CornerRadius = CornerRadius::same(2);
const GROUND: Color32 = hex(0x202228);
const DARK: Color32 = hex(0x0e141b);
const SOFT: Color32 = hex(0xb8bcbf);
const WRONG: Color32 = hex(0xde3618);

/// The window, a part of [`crate::steam::State`].
#[derive(Default)]
pub struct Window {
    pub open: bool,
    /// It was asked for: it comes to the front, also when it is open.
    asked: bool,
    /// It is on screen.
    seen: bool,
}

impl Window {
    pub fn show(&mut self) {
        (self.open, self.asked) = (true, true);
    }
}

pub fn window_id() -> ViewportId {
    ViewportId::from_hash_of("screenshots-window")
}

/// Called on every frame, see [`crate::steam::windows`].
pub fn show(app: &mut SteamApp, ctx: &Context, actions: &mut Vec<Action>) {
    // The screenshots were a page of the main window when this theme was chosen there.
    if app.prefs.page == "screenshots" {
        app.prefs.page = "library".into();
        app.current_arg = None;
        app.steam.screenshots.open = true;
    }
    app.back.retain(|step| step.0 != "screenshots");
    app.forward.retain(|step| step.0 != "screenshots");
    // It goes with the account it is about. One that was asked for before the sign-in stays.
    if app.state.phase != client::state::Phase::LoggedIn {
        app.steam.screenshots.open &= !std::mem::take(&mut app.steam.screenshots.seen);
        return;
    }
    if !app.steam.screenshots.open || app.bigpicture.active {
        return;
    }
    let title = t!("Screenshots|steam");
    if std::mem::take(&mut app.steam.screenshots.asked) && app.steam.screenshots.seen && settings_window::raise(ctx, app.tray.wayland(), window_id(), title) {
        return;
    }
    // Steam gives it four fifths of the main window.
    let main = ctx.content_rect().size() * 0.8;
    let first = [main.x.max(LEAST[0]).round(), main.y.max(LEAST[1]).round()];
    let mut open = true;
    ctx.show_viewport_immediate(window_id(), settings_window::builder(ctx, window_id(), title, first, LEAST), |ui, _| {
        open &= settings_window::framed(ui, window_id(), LEAST, 1.0, |ui| {
            let env = Env { state: &app.state, local: &app.local, theme: &app.prefs.theme, zoom: app.prefs.zoom, client: &app.client, actions: &mut *actions };
            app.registry.show_page("screenshots", ui, env);
        });
    });
    if !open {
        settings_window::closed(ctx, window_id());
    }
    (app.steam.screenshots.open, app.steam.screenshots.seen) = (open, open);
}

/// What the window remembers.
#[derive(Default)]
pub struct View {
    /// What the filters let through, as long as it is `fresh`.
    items: Rc<Vec<Item>>,
    fresh: bool,
    by_day: bool,
    /// One day of one game, from the list by day.
    session: Option<(u64, u64)>,
    choosing: bool,
    chosen: HashSet<String>,
    /// The last one that was clicked, for a choice with Shift.
    last: Option<usize>,
    opened: Option<String>,
    /// The file name of a picture to open as soon as it is read.
    wanted: Option<String>,
    search: String,
    sheet: Option<Sheet>,
    /// The bin in the bar asks beside itself; the others ask in a dialog.
    bin: Option<Rect>,
    send: Option<(ChatRecipient, String, Item)>,
    /// A word where something was done, and since when.
    said: Option<(Pos2, f64, String)>,
}

/// What a picture can be shared with, beside the button that asked.
struct Sheet {
    keys: Vec<String>,
    at: Rect,
    /// The list of all chats, with its search.
    chats: Option<String>,
}

impl View {
    pub(super) fn stale(&mut self) {
        self.fresh = false;
    }

    /// Another game: from the beginning, with nothing chosen.
    pub(super) fn show_game(&mut self, wanted: Option<&str>) {
        let by_day = self.by_day;
        *self = View { wanted: wanted.map(String::from), by_day, ..Default::default() };
    }
}

/// The day of a time on the clock of this computer.
fn day(time: u64) -> u64 {
    crate::bigpicture::system::local_time(time) / 86_400
}

/// The rows of the list by day: neighbours of the same game and day, with the
/// game, the day and how many they are.
fn sessions(items: &[Item], day: impl Fn(u64) -> u64) -> Vec<(u64, u64, usize)> {
    let mut out: Vec<(u64, u64, usize)> = Vec::new();
    for item in items {
        let at = (item.game(), day(item.created()));
        match out.last_mut() {
            Some(last) if (last.0, last.1) == at => last.2 += 1,
            _ => out.push((at.0, at.1, 1)),
        }
    }
    out
}

/// Columns, and the size of a picture, in a window `width` wide.
fn grid(width: f32) -> (usize, egui::Vec2) {
    let columns = ((width + GAP - 2.0 * SIDE) / TILE).floor().max(1.0);
    let wide = ((width - 2.0 * SIDE - GAP * (columns - 1.0)) / columns).floor();
    (columns as usize, vec2(wide, (wide * 9.0 / 16.0).round()))
}

impl Screenshots {
    /// The list that the filter asks of the profile. A game that isn't from Steam has none.
    fn asked_of_profile(&self) -> Option<Option<AppId>> {
        match self.filter_app {
            None => Some(None),
            Some(game) => Shot { game, ..Default::default() }.app().map(Some),
        }
    }

    fn load_profile(&mut self, ctx: &Ctx, more: bool) {
        let Some(game) = self.asked_of_profile().filter(|_| ctx.state.online()) else { return };
        let list = self.profile.entry(game).or_default();
        let due = list.page == 0 || more && u64::from(list.page) * 50 < list.total;
        if due && !list.waiting && !list.failed {
            list.waiting = true;
            ctx.send(Command::Screenshots(Request::List { game, page: list.page + 1 }));
        }
    }

    fn rebuild(&mut self) {
        if std::mem::replace(&mut self.view.fresh, true) {
            return;
        }
        let list = self.asked_of_profile().and_then(|game| self.profile.get(&game));
        let mut items = merge(self.shots.as_deref().unwrap_or_default(), list.map_or(&[], |l| &l.items), self.filter_app);
        // The rest of the profile comes when the player gets there. Until then
        // the list ends where that one does, so that nothing is put in between.
        if let Some(l) = list.filter(|l| !l.failed && l.page > 0 && u64::from(l.page) * 50 < l.total)
            && let Some(oldest) = l.items.iter().map(|o| o.file.created).min()
        {
            items.retain(|i| i.created() >= oldest);
        }
        if let Some((game, on)) = self.view.session {
            items.retain(|i| (i.game(), day(i.created())) == (game, on));
        }
        if let Some(name) = &self.view.wanted
            && self.shots.is_some()
        {
            self.view.opened = items.iter().find(|i| i.shot.as_ref().is_some_and(|s| s.name == *name)).map(Item::key);
            self.view.wanted = None;
        }
        self.view.chosen.retain(|key| items.iter().any(|i| i.key() == *key));
        self.view.items = Rc::new(items);
    }

    fn picked(&self, keys: &[String]) -> Vec<Item> {
        self.view.items.iter().filter(|i| keys.contains(&i.key())).cloned().collect()
    }

    pub(super) fn steam_page(&mut self, ui: &mut Ui, ctx: &mut Ctx) {
        if !std::mem::replace(&mut self.loaded_once, true) {
            self.read(ctx);
        }
        self.load_profile(ctx, false);
        self.rebuild();
        let items = self.view.items.clone();
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        // Escape and the arrows belong to what is open over the pictures.
        let menu = egui::Popup::is_any_open(ui.ctx()) || self.view.sheet.is_some();
        let quiet = !menu && self.share.is_none() && self.delete.is_none() && self.view.send.is_none();
        self.sheet(ui, ctx);
        // One that is gone leads back to the others.
        let opened = self.view.opened.as_ref().and_then(|key| items.iter().position(|i| i.key() == *key));
        if let Some(at) = opened {
            self.one(ui, ctx, &items, at, quiet);
        } else {
            self.view.opened = None;
            let all = ui.max_rect();
            s::dialog_ground(ui.painter(), all);
            let waiting = self.shots.is_none() || self.asked_of_profile().and_then(|g| self.profile.get(&g)).is_some_and(|l| l.waiting);
            if items.is_empty() && !waiting {
                self.nothing(ui, all);
            } else if self.view.by_day {
                self.days(ui, ctx, &items);
            } else {
                self.tiles(ui, ctx, &items);
            }
            if quiet && self.view.choosing && ui.input(|i| i.key_pressed(Key::Escape)) {
                self.choose(false);
            }
            self.bar(ui, ctx, &items);
        }
        self.dialogs(ui, ctx);
        self.word(ui);
    }

    fn choose(&mut self, on: bool) {
        (self.view.choosing, self.view.last) = (on, None);
        self.view.chosen.clear();
    }

    /// The bar over the pictures.
    fn bar(&mut self, ui: &mut Ui, ctx: &mut Ctx, items: &[Item]) {
        let all = ui.max_rect();
        let bar = all.with_max_y(all.top() + BAR);
        // What is under it isn't reached through it.
        crate::chrome::drag_area(ui, bar, true);
        let fade = bar.with_min_y(bar.bottom() - 46.0);
        ui.painter().rect_filled(bar.with_max_y(fade.top()), SQUARE, GROUND);
        w::gradient(ui.painter(), fade, GROUND, Color32::TRANSPARENT, false);
        w::gradient(ui.painter(), fade.translate(vec2(0.0, 46.0)).with_max_y(bar.bottom() + 6.0), Color32::from_black_alpha(0x30), Color32::TRANSPARENT, false);
        w::gradient(ui.painter(), bar.with_min_y(bar.bottom() - 1.0), Color32::from_rgba_unmultiplied(0x47, 0x4e, 0x56, 0x80), Color32::from_rgba_unmultiplied(0x47, 0x4e, 0x56, 0x33), true);
        let left = all.left() + SIDE + 3.0;
        s::line(ui.painter(), pos2(left, all.top() + 35.0), Align::Min, &t!("Screenshots|steam").to_uppercase(), w::font_bold(17.0), s::BLUE);

        let y = all.top() + TOOLS;
        let mut x = left;
        for (by_day, glyph, tip) in [(false, glyphs::GRID_9, t!("Grid View")), (true, glyphs::LINES, t!("Session View"))] {
            let button = Rect::from_min_size(pos2(x, y), vec2(48.0, BUTTON));
            if glyph_button(ui, button, glyph, tip, self.view.by_day == by_day, true).clicked() && self.view.by_day != by_day {
                self.choose(false);
                self.view.by_day = by_day;
                if by_day {
                    self.view.session = None;
                    self.view.stale();
                }
            }
            x = button.right() + GAP;
        }
        x = self.game_list(ui, ctx, pos2(x, y)) + GAP;
        if let Some((_, on)) = self.view.session {
            let shown = ui::date(on * 86_400);
            let text = ui.painter().layout_no_wrap(shown.clone(), w::font(12.0), Color32::WHITE);
            let chip = Rect::from_min_size(pos2(x, y), vec2(text.size().x + 24.0 + 6.0 + 16.0, BUTTON));
            ui.painter().rect_filled(chip, ROUND, s::MENU);
            s::galley(ui.painter(), pos2(chip.left() + 12.0, chip.center().y), Align::Min, text, Color32::WHITE);
            let cross = Rect::from_center_size(pos2(chip.right() - 20.0, chip.center().y), egui::Vec2::splat(16.0));
            let resp = ui.interact(cross, ui.scope_id().with("session"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, t!("Close")));
            if resp.hovered() {
                ui.painter().rect_filled(cross, ROUND, hex(0x67707b));
            }
            glyphs::paint(ui, cross.shrink(3.0), glyphs::CLOSE, Color32::WHITE);
            s::focus(ui, &resp, cross, ROUND);
            if resp.clicked() {
                self.view.session = None;
                self.view.stale();
            }
        }

        let mut right = all.right() - SIDE - 1.0;
        let mut place = |wide: f32| {
            let rect = Rect::from_min_size(pos2(right - wide, y), vec2(wide, BUTTON));
            right = rect.left() - GAP;
            rect
        };
        if glyph_button(ui, place(48.0), glyphs::COG, t!("Settings"), false, true).clicked() {
            ctx.navigate("settings", Some("overlay".into()));
        }
        if self.view.by_day {
            return;
        }
        let label = if self.view.choosing { t!("Cancel") } else { t!("Select…") };
        if text_button(ui, place(text_width(ui, label, 12.0)), label, 12.0, true).clicked() {
            self.choose(!self.view.choosing);
        }
        let some = !self.view.chosen.is_empty();
        if self.view.choosing {
            let label = if some { t!("Deselect All") } else { t!("Select All") };
            if text_button(ui, place(text_width(ui, label, 12.0)), label, 12.0, true).clicked() {
                self.view.chosen = if some { HashSet::new() } else { items.iter().map(Item::key).collect() };
            }
        }
        let chosen = || items.iter().filter(|i| self.view.chosen.contains(&i.key()));
        let bin = place(48.0);
        if glyph_button(ui, bin, glyphs::TRASH, t!("Delete"), false, some).clicked() {
            let ask = self.delete.is_none();
            self.delete = ask.then(|| chosen().cloned().collect());
            self.view.bin = ask.then_some(bin);
        }
        let share = place(48.0);
        if glyph_button(ui, share, glyphs::UPLOAD, t!("Share|steam"), false, some).clicked() {
            self.view.sheet = Some(Sheet { keys: chosen().map(Item::key).collect(), at: share, chats: None });
        }
    }

    /// The list of the games. Returns its right end.
    fn game_list(&mut self, ui: &mut Ui, ctx: &Ctx, at: Pos2) -> f32 {
        let all = t!("All Games - Most Recent");
        let shown = match self.filter_app {
            None => all.to_owned(),
            Some(game) => self.game_name(ctx.state, game, self.shortcut(game)),
        };
        let field = choice(ui, at, &shown, 240.0, true);
        let mut games: BTreeMap<u64, Option<&str>> = self.shots.iter().flatten().map(|s| (s.game, s.shortcut.as_deref())).collect();
        self.profile_games.keys().for_each(|id| _ = games.entry(u64::from(*id)).or_default());
        let mut names: Vec<(Option<u64>, String)> = games.iter().map(|(game, shortcut)| (Some(*game), self.game_name(ctx.state, *game, *shortcut))).collect();
        names.sort_by(|a, b| model::cmp_ignore_case(&a.1, &b.1));
        let mut search = std::mem::take(&mut self.view.search);
        if field.clicked() {
            search.clear();
        }
        let mut picked = None;
        choices(&field, |ui| {
            let open = field.clicked();
            search_field(ui, &mut search, t!("Search games…"), open);
            let wanted = search.trim().to_lowercase();
            if wanted.is_empty() {
                names.insert(0, (None, all.to_owned()));
            }
            names.retain(|n| n.1.to_lowercase().contains(&wanted));
            if names.is_empty() {
                s::text(ui, t!("No matches found"), 14.0, 30.0, s::TEXT_DIM);
            }
            for (game, name) in &names {
                if choice_row(ui, name).clicked() {
                    picked = Some(*game);
                    ui.close();
                }
            }
        });
        self.view.search = search;
        if let Some(game) = picked.filter(|g| *g != self.filter_app) {
            self.filter_app = game;
            self.view.show_game(None);
        }
        field.rect.right()
    }

    fn shortcut(&self, game: u64) -> Option<&str> {
        self.shots.iter().flatten().find(|s| s.game == game)?.shortcut.as_deref()
    }

    fn nothing(&self, ui: &Ui, all: Rect) {
        let filtered = self.filter_app.is_some() || self.view.session.is_some();
        // shortcut: F12 is the usual key. Name the chosen one once it can be changed.
        let text = if filtered { t!("No media matches the current filters. Please change the filter options above to see results").to_owned() } else { t!("Press {keys} while in-game to take a screenshot", keys = "F12") };
        let text = ui.painter().layout(text, w::font(14.0), SOFT, all.width() - 2.0 * SIDE);
        s::galley(ui.painter(), pos2(all.center().x, (all.center().y).max(all.top() + BAR + 30.0)), Align::Center, text, SOFT);
    }

    /// The grid.
    fn tiles(&mut self, ui: &mut Ui, ctx: &mut Ctx, items: &[Item]) {
        let all = ui.max_rect();
        let (columns, size) = grid(all.width());
        let waiting = self.shots.is_none();
        let rows = if waiting { 8 } else { items.len().div_ceil(columns) };
        let step = size.y + GAP;
        // The first row begins 19 under the bar.
        let top = BAR + 19.0;
        let t = ctx.theme.clone();
        let mut clicked = None;
        let mut end = false;
        let area = egui::ScrollArea::vertical().id_salt("screenshots").auto_shrink(false).scroll_bar_rect(all.with_min_y(all.top() + BAR + 8.0).with_max_y(all.bottom() - SIDE));
        area.show_viewport(ui, |ui, seen| {
            ui.set_height(top + rows as f32 * step - GAP + SIDE);
            let origin = ui.max_rect().min;
            let row_at = |y: f32| ((y - top) / step).floor().max(0.0) as usize;
            let shown = row_at(seen.top())..(row_at(seen.bottom()) + 1).min(rows);
            end = shown.end >= rows;
            let mut lifted = None;
            for at in shown.start * columns..shown.end * columns {
                let rect = Rect::from_min_size(origin + vec2(SIDE + (at % columns) as f32 * (size.x + GAP), top + (at / columns) as f32 * step), size);
                if waiting {
                    w::skeleton(ui, &t, rect.shrink(2.0), SQUARE);
                    continue;
                }
                let Some(item) = items.get(at) else { break };
                let name = self.game_name(ctx.state, item.game(), None);
                let resp = ui.interact(rect, ui.scope_id().with(("tile", item.key())), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                resp.widget_info(|| WidgetInfo::selected(Role::Image, true, self.view.chosen.contains(&item.key()), format!("{name}, {}", ago(item.created()))));
                if resp.clicked() {
                    clicked = Some((at, ui.input(|i| i.modifiers)));
                }
                self.tile_menu(&resp, item);
                if resp.hovered() {
                    lifted = Some((rect, item, resp));
                } else {
                    self.tile(ui, rect, item, &resp, false);
                }
            }
            // The one under the pointer lies over its neighbours.
            if let Some((rect, item, resp)) = lifted {
                self.tile(ui, rect, item, &resp, true);
                self.tile_tip(&resp, ctx, item);
            }
        });
        if end {
            self.load_profile(ctx, true);
        }
        if let Some((at, keys)) = clicked {
            self.click(items, at, keys.shift, keys.command);
        }
    }

    /// A click on a picture opens it, or takes part in a choice.
    fn click(&mut self, items: &[Item], at: usize, shift: bool, command: bool) {
        let key = items[at].key();
        if !self.view.choosing && !command {
            self.view.opened = Some(key);
            return;
        }
        self.view.choosing = true;
        let from = self.view.last.replace(at);
        if let Some(from) = from.filter(|from| shift && *from < items.len()) {
            self.view.chosen.extend(items[from.min(at)..=from.max(at)].iter().map(Item::key));
        } else if !self.view.chosen.remove(&key) {
            self.view.chosen.insert(key);
        }
    }

    fn tile(&self, ui: &Ui, rect: Rect, item: &Item, resp: &Resp, lifted: bool) {
        let on = self.view.choosing && self.view.chosen.contains(&item.key());
        let k = ui.ctx().animate_bool_with_time(resp.id, lifted && !on, 0.1);
        let rect = rect.expand2(rect.size() * 0.01 * k);
        let picture = rect.shrink(2.0);
        let p = ui.painter();
        if k > 0.0 || on {
            let shade = Color32::from_black_alpha(if on { 0x88 } else { (255.0 * k) as u8 });
            p.add(egui::Shadow { offset: [0, 0], blur: if on { 8 } else { 14 }, spread: 0, color: shade }.as_shape(picture, SQUARE));
        }
        p.rect_filled(picture, SQUARE, Color32::BLACK);
        paint(ui, picture, item);
        if self.deleting.contains(&item.key()) {
            p.rect_filled(picture, SQUARE, Color32::from_black_alpha(0xa0));
            s::busy_ring(ui, picture.center(), 14.0, 3.0);
        }
        if item.uploaded() {
            let cloud = Rect::from_min_size(picture.right_bottom() - vec2(26.0, 24.0), egui::Vec2::splat(20.0));
            glyphs::paint(ui, cloud.translate(vec2(1.0, 1.0)), glyphs::CLOUD_DONE, s::DIALOG);
            glyphs::paint(ui, cloud, glyphs::CLOUD_DONE, Color32::WHITE);
        }
        if self.view.choosing {
            let mark = Rect::from_min_size(picture.min + vec2(6.0, 6.0), egui::Vec2::splat(24.0));
            p.rect_filled(mark, ROUND, if lifted { hex(0x2f343e) } else { s::CARD });
            if on {
                s::tick(p, mark.shrink(3.0), 3.0, s::BLUE, 1.0);
            }
        }
        if on {
            p.rect_stroke(rect, SQUARE, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Inside);
        }
        s::focus(ui, resp, rect, SQUARE);
    }

    /// The card of a picture: its game, what it is and how old.
    fn tile_tip(&self, resp: &Resp, ctx: &Ctx, item: &Item) {
        let mut tip = egui::Tooltip::for_enabled(resp).at_pointer();
        let shadow = egui::Shadow { offset: [10, 10], blur: 5, spread: 0, color: Color32::from_black_alpha(0x88) };
        // Not quite the color of a menu: `ui::steam_style` would take it for a plain tooltip and paint it anew.
        tip.popup = tip.popup.frame(egui::Frame::new().fill(hex(0x3d4451)).inner_margin(12).shadow(shadow));
        tip.show(|ui| {
            ui.set_min_width(116.0);
            let name = self.game_name(ctx.state, item.game(), item.shot.as_ref().and_then(|s| s.shortcut.as_deref()));
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            ui.horizontal(|ui| {
                if let Some(icon) = icon(ctx.state, item.game()) {
                    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(20.0), Sense::hover());
                    w::paint_cover(ui, rect, &icon, SQUARE);
                }
                ui.label(w::text_bold(name, 14.0, Color32::WHITE));
            });
            ui.label(w::text(t!("Screenshot|media"), 13.0, SOFT));
            ui.label(w::text(ago(item.created()), 13.0, Color32::WHITE));
        });
    }

    fn tile_menu(&mut self, resp: &Resp, item: &Item) {
        resp.context_menu(|ui| {
            if s::menu_item(ui, t!("View|picture")).clicked() {
                self.view.opened = Some(item.key());
                ui.close();
            }
            if s::menu_item(ui, t!("Share…|steam")).clicked() {
                self.view.sheet = Some(Sheet { keys: vec![item.key()], at: resp.rect, chats: None });
                ui.close();
            }
            if let Some(shot) = &item.shot
                && s::menu_item(ui, t!("Show on disk")).clicked()
            {
                show_folder(shot);
                ui.close();
            }
            if s::menu_item(ui, t!("Delete")).clicked() {
                (self.delete, self.view.bin) = (Some(vec![item.clone()]), None);
                ui.close();
            }
        });
    }

    /// The list by day and game.
    // shortcut: a row is what was taken of a game on one day. Steam takes the
    // time from the start of the game to its end, which Aurora doesn't keep.
    fn days(&mut self, ui: &mut Ui, ctx: &mut Ctx, items: &[Item]) {
        const DIM: Color32 = hex(0x67707b);
        let all = ui.max_rect();
        ui.painter().rect_filled(all, SQUARE, DARK);
        let mut open = None;
        let mut end = false;
        let area = egui::ScrollArea::vertical().id_salt("screenshots-by-day").auto_shrink(false).scroll_bar_rect(all.with_min_y(all.top() + BAR + 8.0).with_max_y(all.bottom() - SIDE));
        area.show(ui, |ui| {
            // Two columns: when, and at least 296 for the pictures.
            let inside = ui.max_rect().x_range();
            let (left, right) = (inside.min + 28.0, all.right() - 22.0);
            let split = left + ((right - left - 4.0) * 2.0 / 3.0).min(right - left - 300.0).round();
            ui.add_space(BAR - 2.0 + 8.0);
            let (mut before, mut from) = (None, 0);
            for (game, on, count) in sessions(items, day) {
                let (first, rest) = (&items[from], &items[from..from + count]);
                from += count;
                if before.as_ref().is_none_or(|b: &(u64, String)| b.0 != game) {
                    let since = ago(first.created());
                    if before.as_ref().is_none_or(|b| b.1 != since) {
                        ui.add_space(20.0);
                        let (rect, _) = ui.allocate_exact_size(vec2(right - inside.min, 30.0), Sense::hover());
                        s::line(ui.painter(), pos2(left, rect.center().y), Align::Min, &since, w::font_bold(24.0), DIM);
                    }
                    ui.add_space(16.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(right - inside.min, 24.0), Sense::hover());
                    let mut x = left;
                    if let Some(icon) = icon(ctx.state, game) {
                        w::paint_cover(ui, Rect::from_min_size(pos2(x, rect.top()), egui::Vec2::splat(24.0)), &icon, ROUND);
                        x += 32.0;
                    }
                    let name = self.game_name(ctx.state, game, first.shot.as_ref().and_then(|s| s.shortcut.as_deref()));
                    s::line(ui.painter(), pos2(x, rect.center().y), Align::Min, &name, w::font_medium(14.0), DIM);
                    before = Some((game, since));
                }
                ui.add_space(4.0);
                let (row, _) = ui.allocate_exact_size(vec2(right - inside.min, 104.0), Sense::hover());
                if !ui.is_rect_visible(row) {
                    end = false;
                    continue;
                }
                end = true;
                let fill = Color32::from_rgba_unmultiplied(0x3d, 0x44, 0x50, 0x55);
                let (when, what) = (row.with_min_x(left).with_max_x(split), row.with_min_x(split + 4.0).with_max_x(right));
                for rect in [when, what] {
                    ui.painter().rect_filled(rect, SQUARE, fill);
                }
                let time = crate::steam::clock(crate::bigpicture::system::local_time(first.created()) % 86_400);
                let x = when.left() + 16.0;
                if on == day(now()) {
                    s::line(ui.painter(), pos2(x, when.center().y), Align::Min, &time, w::font(14.0), DIM);
                } else {
                    s::line(ui.painter(), pos2(x, when.center().y - 9.0), Align::Min, &ui::date(on * 86_400), w::font_bold(14.0), DIM);
                    s::line(ui.painter(), pos2(x, when.center().y + 9.0), Align::Min, &time, w::font(14.0), DIM);
                }
                let fits = ((what.width() - 32.0) / 148.0).floor().max(1.0) as usize;
                let shown = if count > fits { fits - 1 } else { count };
                for at in 0..shown + usize::from(count > fits) {
                    let rect = Rect::from_min_size(what.min + vec2(16.0 + at as f32 * 152.0, 12.0), vec2(144.0, 80.0));
                    let more = at == shown;
                    let id = ui.scope_id().with(("day", rest[at].key(), more));
                    let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let k = ui.ctx().animate_bool_with_time(id, resp.hovered(), 0.1);
                    let rect = rect.expand2(rect.size() * 0.01 * k);
                    let all_of_it = t!("View All {n}", n = count);
                    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, if more { all_of_it.clone() } else { ago(rest[at].created()) }));
                    if more {
                        ui.painter().rect_filled(rect, SQUARE, w::mix(DARK, Color32::WHITE, 0.05 * k));
                        s::line(ui.painter(), rect.center(), Align::Center, &all_of_it, w::font(14.0), SOFT);
                    } else {
                        ui.painter().rect_filled(rect, SQUARE, DIM);
                        paint_filled(ui, rect, &rest[at]);
                        self.tile_menu(&resp, &rest[at]);
                    }
                    s::focus(ui, &resp, rect, SQUARE);
                    if resp.clicked() {
                        open = Some(if more { Err((game, on)) } else { Ok(rest[at].key()) });
                    }
                }
            }
            ui.add_space(32.0);
        });
        if end {
            self.load_profile(ctx, true);
        }
        match open {
            Some(Ok(key)) => self.view.opened = Some(key),
            Some(Err(session)) => {
                (self.view.session, self.view.by_day) = (Some(session), false);
                self.view.stale();
            }
            None => {}
        }
    }
}

// ---------- one picture ----------

impl Screenshots {
    /// The picture at `at` of `items`, with what is known about it.
    fn one(&mut self, ui: &mut Ui, ctx: &mut Ctx, items: &[Item], at: usize, quiet: bool) {
        let (all, item) = (ui.max_rect(), &items[at]);
        s::dialog_ground(ui.painter(), all);
        crate::chrome::drag_area(ui, all.with_max_y(all.top() + 52.0), true);

        // The name of the game stands in the middle, over the picture.
        let name = self.game_name(ctx.state, item.game(), item.shot.as_ref().and_then(|s| s.shortcut.as_deref()));
        let name = s::cut(ui.painter(), &name, w::font(14.0), SOFT, all.width() - 420.0);
        let icon = icon(ctx.state, item.game());
        let wide = name.size().x + if icon.is_some() { 26.0 } else { 0.0 };
        let mut x = all.center().x - wide / 2.0;
        if let Some(icon) = icon {
            w::paint_cover(ui, Rect::from_min_size(pos2(x, all.top() + 17.0), egui::Vec2::splat(20.0)), &icon, SQUARE);
            x += 26.0;
        }
        s::galley(ui.painter(), pos2(x, all.top() + 27.0), Align::Min, name, SOFT);

        // Under the picture: when it was taken, and the buttons.
        let foot = self.foot(ui, item, all);
        let frame = Rect::from_min_max(pos2(all.left(), all.top() + 52.0), pos2(all.right(), foot - 4.0));
        ui.painter().rect_filled(frame, SQUARE, Color32::from_black_alpha(0x99));
        let resp = ui.interact(frame, ui.scope_id().with("picture"), Sense::click());
        fetch(ui, item);
        if !paint(ui, frame, item) && missing(ui, item) {
            ui.painter().rect_filled(frame, SQUARE, s::MENU);
            let mark = Rect::from_center_size(frame.center() - vec2(0.0, 30.0), egui::Vec2::splat((frame.height() / 3.0).min(120.0)));
            glyphs::paint(ui, mark, glyphs::NO_PICTURE, Color32::WHITE);
            s::line(ui.painter(), pos2(frame.center().x, mark.bottom() + 24.0), Align::Center, t!("There was a problem loading this screenshot"), w::font(14.0), Color32::WHITE);
        }
        resp.context_menu(|ui| {
            if s::menu_item(ui, t!("Copy to Clipboard")).clicked() {
                self.copy(ui, item, frame.center());
                ui.close();
            }
            if let Some(shot) = &item.shot
                && s::menu_item(ui, t!("Show on disk")).clicked()
            {
                show_folder(shot);
                ui.close();
            }
        });

        // The arrows show while the pointer is at their side of the picture.
        let mut turn = 0i32;
        for (step, glyph, tip, there) in [(-1, glyphs::LEFT, t!("Previous Item"), at > 0), (1, glyphs::RIGHT, t!("Next Item"), at + 1 < items.len())] {
            let x = if step < 0 { all.left() } else { all.right() - 100.0 };
            let zone = Rect::from_min_size(pos2(x, all.top() + 60.0), vec2(100.0, all.height() - 260.0));
            let side = ui.interact(zone, ui.scope_id().with(("side", step)), Sense::hover());
            let middle = pos2(if step < 0 { x + 40.0 } else { x + 60.0 }, all.top() + 59.0 + (all.height() * 0.405).round());
            let round = Rect::from_center_size(middle, egui::Vec2::splat(48.0));
            let resp = ui.interact(round, ui.scope_id().with(("turn", step)), if there { Sense::click() } else { Sense::hover() });
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, there, tip));
            let k = ui.ctx().animate_bool_with_time(side.id, side.contains_pointer() || resp.has_focus(), 0.12);
            let lit = there && resp.hovered();
            let radius = if lit && resp.is_pointer_button_down_on() { 21.6 } else if lit { 25.0 } else { 24.0 };
            let (fill, color) = (if lit { hex(0x282c35) } else if there { s::CARD } else { hex(0x1c1e25) }, if there { s::TEXT } else { hex(0x52595f) });
            let p = ui.painter();
            p.add(egui::Shadow { offset: [0, 0], blur: 20, spread: 0, color: Color32::from_black_alpha((136.0 * k) as u8) }.as_shape(round, CornerRadius::same(24)));
            p.circle_filled(middle, radius, fill.gamma_multiply(k));
            glyphs::paint(ui, Rect::from_center_size(middle, egui::Vec2::splat(24.0)), glyph, color.gamma_multiply(k));
            s::focus(ui, &resp, round, CornerRadius::same(24));
            let resp = if there { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
            if s::tip_at(resp, tip, egui::RectAlign::TOP).clicked() {
                turn = step;
            }
        }

        // Back, by the word at the top left, Escape, or the button of the mouse.
        let word = ui.painter().layout_no_wrap(t!("Back|steam").to_owned(), w::font_semibold(16.0), Color32::PLACEHOLDER);
        let back = Rect::from_min_size(pos2(all.left() + 12.0, all.top() + 10.0), vec2(word.size().x + 38.0, 32.0));
        let resp = ui.interact(back, ui.scope_id().with("back"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, t!("Back|steam")));
        let color = if resp.hovered() { s::TEXT } else { s::TEXT_DIM };
        glyphs::paint(ui, Rect::from_min_size(pos2(back.left() + 2.0, back.top() + 5.0), egui::Vec2::splat(22.0)).shrink(3.0), glyphs::LEFT, color);
        s::galley(ui.painter(), pos2(back.left() + 26.0, back.center().y), Align::Min, word, color);
        s::focus(ui, &resp, back, ROUND);
        let mut leave = resp.clicked();
        if quiet && !ui.ctx().egui_wants_keyboard_input() {
            ui.input(|i| {
                leave |= i.key_pressed(Key::Escape) || i.pointer.button_clicked(egui::PointerButton::Extra1);
                if i.key_pressed(Key::ArrowLeft) && at > 0 {
                    turn = -1;
                } else if i.key_pressed(Key::ArrowRight) && at + 1 < items.len() {
                    turn = 1;
                }
            });
        }
        if leave {
            self.view.opened = None;
        } else if turn != 0 {
            self.view.opened = Some(items[at.saturating_add_signed(turn as isize)].key());
        }
        // The next page of the profile, before its end is reached.
        if at + 10 > items.len() {
            self.load_profile(ctx, true);
        }
    }

    /// What stands under the picture. Returns where it begins.
    fn foot(&mut self, ui: &Ui, item: &Item, all: Rect) -> f32 {
        let (left, right) = (all.left() + SIDE, all.right() - SIDE);
        let bottom = all.bottom() - SIDE;
        let taken = when(item.created());
        let taken = t!("Taken: {date} @ {time}", date = taken.0, time = taken.1);
        let taken = if item.bytes() > 0 { format!("{taken} - {}", ui::bytes_short(item.bytes(), 0)) } else { taken };

        let online = item.online.as_ref();
        let note = item.shot.as_ref().map(|s| &s.note);
        let caption = online.map(|o| o.file.description.as_str()).or_else(|| Some(note?.caption.as_str())).filter(|c| !c.is_empty() && item.uploaded());
        // The words of a picture on the profile, and what others say to it, need more than the buttons.
        let mut words = caption.map(|c| ui.painter().layout(format!("\"{c}\""), w::font(14.0), hex(0xb2dfff), (right - left - 420.0).max(120.0)));
        let stats = online.is_some();
        let high = match (&words, stats) {
            (Some(words), true) => words.size().y + 12.0 + 20.0,
            (Some(words), false) => words.size().y,
            (None, true) => 20.0,
            (None, false) => 0.0,
        }
        .max(BUTTON);
        let row = bottom - high;
        let first = row - 12.0 - 8.0;
        s::line(ui.painter(), pos2(left, first), Align::Min, &taken, w::font(12.0), s::TEXT_DIM);

        let page = item.page().map(|id| format!("https://steamcommunity.com/sharedfiles/filedetails/?id={id}"));
        if item.uploaded() {
            // The two values lead to the page of the picture, where they can be changed.
            let (visibility, spoiler) = (online.map_or_else(|| note.map_or(Visibility::Private, |n| n.visibility), |o| o.visibility), online.map_or_else(|| note.is_some_and(|n| n.spoiler), |o| o.file.spoiler));
            let parts = [t!("Visibility: {value}", value = "\u{1}"), name_of(visibility).to_owned(), t!("Spoilers: {value}", value = "\u{1}"), if spoiler { t!("Yes|spoilers") } else { t!("None|spoilers") }.to_owned()];
            let mut x = right;
            for (label, value) in [(&parts[2], &parts[3]), (&parts[0], &parts[1])] {
                let (before, after) = label.split_once('\u{1}').unwrap_or((label, ""));
                let text = ui.painter().layout_no_wrap(value.clone(), w::font(12.0), s::TEXT_DIM);
                x = s::line(ui.painter(), pos2(x, first), Align::Max, after, w::font(12.0), s::TEXT_DIM).left();
                let rect = s::galley(ui.painter(), pos2(x, first), Align::Max, text, s::TEXT_DIM);
                ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, Stroke::new(1.0, s::TEXT_DIM));
                if let Some(page) = &page {
                    let resp = ui.interact(rect, ui.scope_id().with(("value", label)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    resp.widget_info(|| WidgetInfo::labeled(Role::Link, true, value));
                    s::focus(ui, &resp, rect, SQUARE);
                    if resp.clicked() {
                        crate::links::open_http(page);
                    }
                }
                x = s::line(ui.painter(), pos2(rect.left(), first), Align::Max, before, w::font(12.0), s::TEXT_DIM).left();
                if label == &parts[2] {
                    x = s::line(ui.painter(), pos2(x, first), Align::Max, " | ", w::font(12.0), s::TEXT_DIM).left();
                }
            }
            glyphs::paint(ui, Rect::from_min_size(pos2(x - 22.0, first - 9.0), egui::Vec2::splat(18.0)), glyphs::CLOUD_DONE, Color32::WHITE);
        }

        let mut y = row + (BUTTON - high).max(0.0) / 2.0;
        if let Some(words) = words.take() {
            let size = words.size();
            ui.painter().galley_with_override_text_color(pos2(left, y), words, hex(0xb2dfff));
            y += size.y + 12.0;
        }
        if let Some(o) = online {
            let mut x = left;
            for (glyph, count) in [(glyphs::THUMB, u64::from(o.file.votes_up)), (glyphs::BUBBLE, u64::from(o.file.comments)), (glyphs::STAR, o.file.favorited)] {
                glyphs::paint(ui, Rect::from_min_size(pos2(x, y), egui::Vec2::splat(20.0)).shrink(1.0), glyph, s::BLUE);
                x = s::line(ui.painter(), pos2(x + 23.0, y + 10.0), Align::Min, &count.to_string(), w::font(12.0), hex(0xb2dfff)).right() + 12.0;
            }
            for (id, count) in &o.reactions {
                let picture = format!("https://store.steamstatic.com/public/images/loyalty/reactions/still/{id}.png");
                w::paint_contain(ui, Rect::from_min_size(pos2(x, y), egui::Vec2::splat(20.0)), &picture, egui::Align2::CENTER_CENTER);
                x += 20.0;
                if *count > 1 {
                    x = s::line(ui.painter(), pos2(x + 3.0, y + 10.0), Align::Min, &count.to_string(), w::font(12.0), hex(0xb2dfff)).right();
                }
                x += 12.0;
            }
        }

        // The buttons stand in the middle of the row.
        let y = row + (high - BUTTON) / 2.0;
        let mut x = right;
        let size = if item.uploaded() { 12.0 } else { 14.0 };
        let mut place = |wide: f32| {
            let rect = Rect::from_min_size(pos2(x - wide, y), vec2(wide, BUTTON));
            x = rect.left() - 12.0;
            rect
        };
        let share = place(text_width(ui, t!("Share|steam"), size));
        if text_button(ui, share, t!("Share|steam"), size, true).clicked() {
            self.view.sheet = Some(Sheet { keys: vec![item.key()], at: share, chats: None });
        }
        if let Some(page) = page.filter(|_| item.uploaded())
            && text_button(ui, place(text_width(ui, t!("View on my Profile"), size)), t!("View on my Profile"), size, true).clicked()
        {
            crate::links::open_http(&page);
        }
        if glyph_button(ui, place(48.0), glyphs::TRASH, t!("Delete"), false, !self.deleting.contains(&item.key())).clicked() {
            (self.delete, self.view.bin) = (Some(vec![item.clone()]), None);
        }
        first - 8.0
    }
}

// ---------- sharing and deleting ----------

impl Screenshots {
    /// The menu of a "Share" button: Steam, the clipboard, a file, a chat.
    fn sheet(&mut self, ui: &mut Ui, ctx: &mut Ctx) {
        let Some(mut sheet) = self.view.sheet.take() else { return };
        let items = self.picked(&sheet.keys);
        if items.is_empty() {
            return;
        }
        items.iter().for_each(|i| fetch(ui, i));
        let mut open = true;
        let mut done = false;
        let popup = egui::Popup::new(ui.scope_id().with(("share", sheet.chats.is_some())), ui.ctx().clone(), sheet.at, ui.layer_id());
        // The list of all chats is 250 wide, a menu as wide as its longest line or as four chats beside each other.
        let wide = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), w::font(13.0), s::TEXT).size().x + 58.0;
        let lines = [t!("Share on Steam…"), t!("Copy to Clipboard"), t!("Save Image…"), t!("Save Images…")];
        let width = if sheet.chats.is_some() { 242.0 } else { lines.map(wide).into_iter().fold(if items.len() == 1 { 288.0 } else { 0.0 }, f32::max).ceil() };
        let popup = popup.width(width).open_bool(&mut open).align(egui::RectAlign::BOTTOM_START).gap(2.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let shadow = egui::Shadow { offset: [0, 0], blur: 12, spread: 0, color: Color32::from_black_alpha(0x77) };
        popup.frame(s::menu_frame(4).corner_radius(ROUND).shadow(shadow)).show(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.set_width(width);
            if let Some(search) = &mut sheet.chats {
                if let Some(to) = all_chats(ui, ctx.state, search) {
                    self.view.send = Some((to.0, to.1, items[0].clone()));
                    done = true;
                }
                return;
            }
            // One that is there already isn't shared again.
            if (items.len() > 1 || items[0].can_share()) && share_row(ui, glyphs::UPLOAD, t!("Share on Steam…")).clicked() {
                self.share = Some(Share::new(&items));
                ctx.send(Command::Screenshots(Request::Space));
                done = true;
            }
            if let [item] = &items[..] {
                if share_row(ui, glyphs::COPY, t!("Copy to Clipboard")).clicked() {
                    self.copy(ui, item, sheet.at.center_bottom());
                    done = true;
                }
            }
            let save = if items.len() == 1 { t!("Save Image…") } else { t!("Save Images…") };
            if share_row(ui, glyphs::SAVE, save).clicked() {
                done = true;
                if let Err(e) = save_images(ui, &items) {
                    ctx.toast(e);
                }
            }
            if let [item] = &items[..] {
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width().max(1.0), 17.0), Sense::hover());
                ui.painter().hline(line.shrink2(vec2(8.0, 0.0)).x_range(), line.center().y, Stroke::new(1.0, s::TEXT_DEAD));
                let (head, _) = ui.allocate_exact_size(vec2(240.0, 25.0), Sense::hover());
                s::line(ui.painter(), pos2(head.left() + 12.0, head.top() + 13.0), Align::Min, &t!("Share to a chat").to_uppercase(), w::font_bold(12.0), s::TEXT);
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    for (to, name, picture) in recent_chats(ctx.state).into_iter().take(3) {
                        if chat_tile(ui, &name, picture.as_deref(), glyphs::PEOPLE).clicked() {
                            self.view.send = Some((to, name, item.clone()));
                            done = true;
                        }
                    }
                    if chat_tile(ui, t!("All chats"), None, glyphs::BUBBLE).clicked() {
                        sheet.chats = Some(String::new());
                    }
                });
            }
        });
        if open && !done {
            self.view.sheet = Some(sheet);
        } else if self.view.choosing && self.share.is_none() && done {
            self.choose(false);
        }
    }

    fn copy(&mut self, ui: &Ui, item: &Item, at: Pos2) {
        let word = match image_bytes(ui, item).and_then(|bytes| decode(&bytes)) {
            Ok(picture) => {
                ui.ctx().copy_image(picture);
                t!("Copied!").to_owned()
            }
            Err(e) => e,
        };
        self.view.said = Some((at, ui.input(|i| i.time), word));
    }

    /// The word that was said where something was done. It stays for a second.
    fn word(&mut self, ui: &Ui) {
        let Some((at, since, word)) = &self.view.said else { return };
        let age = (ui.input(|i| i.time) - since) as f32;
        if age > 1.2 {
            self.view.said = None;
            return;
        }
        ui.ctx().request_repaint();
        let k = ((1.2 - age) / 0.3).clamp(0.0, 1.0);
        let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::unique("screenshots-word")));
        let text = p.layout_no_wrap(word.clone(), w::font_medium(14.0), Color32::WHITE);
        let rect = Rect::from_center_size(*at - vec2(0.0, 24.0 * age.min(0.5)), text.size() + vec2(24.0, 12.0));
        p.rect_filled(rect, ROUND, s::BLUE.gamma_multiply(k));
        s::galley(&p, rect.center(), Align::Center, text, Color32::WHITE.gamma_multiply(k));
    }

    fn dialogs(&mut self, ui: &mut Ui, ctx: &mut Ctx) {
        self.ask_delete(ui, ctx);
        self.ask_share(ui, ctx);
        if let Some((to, name, item)) = self.view.send.take() {
            let picture = item.shot.as_ref().map(|s| s.name.clone()).unwrap_or_default();
            let mut answer = None;
            let shown = w::modal(ui.ctx(), Id::unique("screenshot-to-chat")).show(ui.ctx(), |ui| {
                ui.set_width(s::dialog_width(ui.ctx(), 440.0));
                s::dialog_title(ui, t!("Share to a chat"), false);
                s::dialog_text(ui, &t!("Send this screenshot to {name}?", name = name));
                ui.add_space(12.0);
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 200.0), Sense::hover());
                ui.painter().rect_filled(rect, SQUARE, Color32::BLACK);
                paint(ui, rect, &item);
                answer = s::dialog_buttons(ui, &[(t!("Send"), Look::Blue, ctx.state.online()), (t!("Cancel"), Look::Grey, true)]);
            });
            match answer {
                Some(0) => {
                    match item.shot {
                        Some(shot) => ctx.send(Command::SendChatAttachment { recipient: to.clone(), attachment: ChatAttachment::Image(shot.path) }),
                        // A picture on the profile goes as its address, as in Steam.
                        None => match (&to, item.online.and_then(|o| o.file.image)) {
                            (ChatRecipient::Friend(id), Some(url)) => ctx.send(Command::SendMessage { to: *id, text: url }),
                            (ChatRecipient::Group { group_id, chat_id }, Some(url)) => ctx.send(Command::SendGroupMessage { group_id: *group_id, chat_id: *chat_id, text: url }),
                            _ => ctx.toast(t!("There was a problem loading this screenshot")),
                        },
                    }
                    match to {
                        ChatRecipient::Friend(id) => ctx.act(Action::OpenChat(id)),
                        ChatRecipient::Group { group_id, chat_id } => ctx.act(Action::OpenGroupChat { group_id, chat_id: Some(chat_id) }),
                    }
                }
                None if !shown.should_close() => self.view.send = Some((to, name, Item { shot: item.shot.map(|s| Shot { name: picture, ..s }), online: item.online })),
                _ => {}
            }
        }
    }

    /// The question before something is deleted: beside the bin of the bar for
    /// a choice of pictures, in a dialog for a single one.
    fn ask_delete(&mut self, ui: &mut Ui, ctx: &mut Ctx) {
        let Some(items) = self.delete.take() else { return };
        let online = items.iter().any(Item::uploaded);
        let mut answer = None;
        if let Some(bin) = self.view.bin {
            let mut open = true;
            // Steam has it 150 before the bin and 26 under it.
            let under = Rect::from_min_size(bin.min - vec2(150.0, 0.0), vec2(336.0, BUTTON + 26.0));
            let popup = egui::Popup::new(ui.scope_id().with("bin"), ui.ctx().clone(), under, ui.layer_id());
            let popup = popup.open_bool(&mut open).align(egui::RectAlign::BOTTOM_START).gap(0.0).width(336.0).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
            let shadow = egui::Shadow { offset: [0, 4], blur: 4, spread: 0, color: Color32::from_black_alpha(0x40) };
            popup.frame(egui::Frame::new().fill(hex(0x2a2e38)).corner_radius(ROUND).shadow(shadow)).show(|ui| {
                let box_ = ui.max_rect().min;
                // The corner that points at the bin.
                let tip = pos2(box_.x + 168.0, box_.y);
                ui.ctx().layer_painter(ui.layer_id()).add(egui::Shape::convex_polygon(vec![tip - vec2(14.0, 0.0), tip - vec2(0.0, 14.0), tip + vec2(14.0, 0.0)], hex(0x2a2e38), Stroke::NONE));
                ui.set_width(336.0);
                let inner = Rect::from_min_max(box_ + vec2(19.0, 24.0), pos2(box_.x + 317.0, f32::INFINITY));
                let used = ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    let n = items.len();
                    let title = if n == 1 { t!("Delete {n} item", n = n) } else { t!("Delete {n} items", n = n) };
                    paragraph(ui, &title, w::font_bold(20.0), 22.0, Color32::WHITE);
                    ui.add_space(16.0);
                    let sure = if n == 1 { t!("Are you sure you want to delete this item?").to_owned() } else { t!("Are you sure you want to delete these {n} items?", n = n) };
                    paragraph(ui, &sure, w::font(14.0), 20.0, s::TEXT);
                    if online {
                        ui.add_space(16.0);
                        paragraph(ui, t!("What is on your Steam profile is deleted there too. This can't be undone."), w::font(14.0), 20.0, hex(0xffc82c));
                        let size: u64 = items.iter().filter(|i| i.uploaded()).map(Item::bytes).sum();
                        if size > 0 {
                            ui.add_space(16.0);
                            paragraph(ui, &t!("{size} of cloud storage will be regained", size = ui::bytes_short(size, 0)), w::font(12.0), 17.0, s::TEXT_DIM);
                        }
                    }
                    ui.add_space(24.0);
                    let (row, _) = ui.allocate_exact_size(vec2(298.0, BUTTON), Sense::hover());
                    let half = vec2(141.0, BUTTON);
                    if flat_button(ui, Rect::from_min_size(row.min, half), t!("Delete"), s::BLUE).clicked() {
                        answer = Some(true);
                    }
                    if flat_button(ui, Rect::from_min_size(row.min + vec2(157.0, 0.0), half), t!("Cancel"), s::MENU).clicked() {
                        answer = Some(false);
                    }
                    ui.add_space(24.0);
                });
                ui.advance_cursor_after_rect(used.response.rect);
            });
            answer = answer.or((!open).then_some(false));
        } else {
            let shown = w::modal(ui.ctx(), Id::unique("delete-screenshot")).show(ui.ctx(), |ui| {
                ui.set_width(s::dialog_width(ui.ctx(), 440.0));
                // Asked from the menu of a picture, Steam calls it an item.
                let (title, sure) = match &self.view.opened {
                    Some(_) => (t!("Delete Screenshot"), t!("Are you sure you want to delete this screenshot?")),
                    None => (t!("Delete"), t!("Are you sure you want to delete this item?")),
                };
                s::dialog_title(ui, title, online || self.view.opened.is_none());
                s::dialog_text(ui, sure);
                if online {
                    ui.add_space(12.0);
                    s::dialog_warning(ui, t!("What is on your Steam profile is deleted there too. This can't be undone."));
                }
                s::dialog_buttons(ui, &[(t!("Delete"), if online { Look::Red } else { Look::Blue }, true), (t!("Cancel"), Look::Grey, true)])
            });
            answer = shown.inner.map(|at| at == 0).or(shown.should_close().then_some(false));
        }
        match answer {
            Some(true) => {
                self.view.opened = None;
                self.choose(false);
                self.delete_now(ctx, items);
            }
            Some(false) => self.view.bin = None,
            None => self.delete = Some(items),
        }
    }

    /// The question before screenshots go to the profile.
    fn ask_share(&mut self, ui: &mut Ui, ctx: &mut Ctx) {
        let Some(mut share) = self.share.take() else { return };
        let (single, sending) = (share.shots.len() == 1 && share.skipped == 0, share.sending());
        let done = share.at.is_some() && !sending;
        let mut answer = None;
        let shown = w::modal(ui.ctx(), Id::unique("share-screenshots")).show(ui.ctx(), |ui| {
            ui.set_width(s::dialog_width(ui.ctx(), 520.0));
            s::dialog_title(ui, t!("Share on Steam"), false);
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            ui.add_space(8.0);
            if share.shots.is_empty() {
                remark(ui, t!("All selected screenshots have already been shared to Steam"), s::TEXT_DIM);
                answer = s::dialog_buttons(ui, &[(t!("Close"), Look::Grey, true)]).map(|_| false);
                return;
            }
            ui.add_enabled_ui(!sending && !done, |ui| {
                if single {
                    caption_field(ui, &mut share.note.caption);
                }
                ui.horizontal(|ui| {
                    ui.set_height(BUTTON);
                    ui.label(w::text(t!("Visibility:"), 14.0, s::TEXT));
                    visibility_list(ui, &mut share.note.visibility);
                    if single {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let before = share.note.spoiler;
                            let switch = s::switch(ui, &mut share.note.spoiler);
                            let name = t!("Tag as potential spoiler");
                            switch.widget_info(|| WidgetInfo::selected(Role::Switch, true, before, name));
                            let text = ui.painter().layout_no_wrap(name.to_owned(), w::font(14.0), s::TEXT);
                            if text.size().x + 8.0 < ui.available_width() {
                                let (rect, _) = ui.allocate_exact_size(text.size(), Sense::hover());
                                ui.painter().galley(rect.min, text, s::TEXT);
                            } else {
                                // A narrow dialog has an eye in place of the words.
                                let (rect, eye) = ui.allocate_exact_size(vec2(25.0, 18.0), Sense::hover());
                                glyphs::paint(ui, Rect::from_center_size(rect.center(), egui::Vec2::splat(22.0)), if share.note.spoiler { glyphs::HIDDEN } else { glyphs::EYE }, Color32::WHITE);
                                s::tip_at(eye, name, egui::RectAlign::TOP);
                            }
                        });
                    }
                });
            });
            // Who will see it stands there before anything is sent.
            remark(ui, meaning(share.note.visibility), SOFT);
            if let Some((used, total)) = self.space.filter(|s| s.1 > 0) {
                let size: u64 = share.shots.iter().map(|s| s.bytes).sum();
                let [size, rest, total] = [size, total.saturating_sub(used), total].map(|n| ui::bytes_short(n, 2));
                remark(ui, &t!("This will use {size} of your remaining {rest} of cloud storage ({total} total)", size = size, rest = rest, total = total), s::TEXT_DIM);
            }
            match share.skipped {
                0 => {}
                1 => remark(ui, &t!("{n} screenshot has already been shared to Steam and will be skipped.", n = 1), s::TEXT_DIM),
                n => remark(ui, &t!("{n} screenshots have already been shared to Steam and will be skipped.", n = n), s::TEXT_DIM),
            }
            if let Some(at) = share.at.filter(|_| sending) {
                progress(ui, at, share.shots.len());
            }
            match (single, share.failed) {
                (_, 0) => {}
                (true, _) if sending => {}
                (true, _) => remark(ui, t!("An error occurred while uploading this content"), WRONG),
                (false, 1) => remark(ui, &t!("{n} screenshot failed to upload", n = 1), WRONG),
                (false, n) => remark(ui, &t!("{n} screenshots failed to upload", n = n), WRONG),
            }
            if let Some(e) = share.error.as_ref().filter(|_| !sending) {
                remark(ui, &i18n::tr_dyn(e), s::TEXT_DIM);
            }
            answer = if done {
                s::dialog_buttons(ui, &[(t!("Close"), Look::Grey, true)]).map(|_| false)
            } else {
                // Steam has the main button at the end here.
                s::dialog_buttons(ui, &[(t!("Cancel"), Look::Grey, !sending), (t!("Upload"), Look::Blue, !sending)]).map(|at| at == 1)
            };
        });
        let answer = answer.or((shown.should_close() && !sending).then_some(false));
        match answer {
            Some(true) => {
                (share.at, share.error) = (Some(0), None);
                self.share = Some(share);
                self.send_next(ctx);
            }
            Some(false) => self.choose(false),
            None => self.share = Some(share),
        }
    }
}

// ---------- pieces ----------

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn ago(time: u64) -> String {
    crate::steam::ago(now().saturating_sub(time))
}

/// The date and the time of a picture on the clock of this computer.
fn when(time: u64) -> (String, String) {
    let there = crate::bigpicture::system::local_time(time);
    (ui::date(there), crate::steam::clock(there % 86_400))
}

fn icon(state: &client::State, game: u64) -> Option<String> {
    let id = u32::try_from(game).ok()?;
    Some(model::art::icon(id, state.apps.as_ref()?.get(&id)?.icon.as_deref()?))
}

pub(super) fn name_of(v: Visibility) -> &'static str {
    match v {
        Visibility::Public => t!("Public|screenshot"),
        Visibility::Friends => t!("Friends Only|screenshot"),
        Visibility::Private => t!("Private|screenshot"),
        Visibility::Unlisted => t!("Unlisted|screenshot"),
    }
}

pub(super) fn meaning(v: Visibility) -> &'static str {
    match v {
        Visibility::Public => t!("Anyone can view this screenshot. It will be shared to your Profile and Activity Feed"),
        Visibility::Friends => t!("This item will only be visible to you and your friends."),
        Visibility::Private => t!("Only you will have access to view this screenshot."),
        Visibility::Unlisted => t!("This item will be visible to everyone, but will not show up in searches or on your profile."),
    }
}

/// The whole picture inside `rect`. False until it is loaded.
fn paint(ui: &Ui, rect: Rect, item: &Item) -> bool {
    let uri = item.picture();
    let there = w::paint_contain(ui, rect, &uri, egui::Align2::CENTER_CENTER);
    if !there && w::image_state(ui, &uri) == w::ImageState::Missing {
        ui.painter().rect_filled(rect, SQUARE, s::MENU);
        let mark = Rect::from_center_size(rect.center(), egui::Vec2::splat((rect.width() / 3.0).min(rect.height() / 2.0)));
        glyphs::paint(ui, mark, glyphs::NO_PICTURE, Color32::WHITE);
    }
    there
}

fn paint_filled(ui: &Ui, rect: Rect, item: &Item) {
    w::paint_cover(ui, rect, &item.picture(), SQUARE);
}

fn missing(ui: &Ui, item: &Item) -> bool {
    w::image_state(ui, &item.picture()) == w::ImageState::Missing
}

fn show_folder(shot: &Shot) {
    if let Some(dir) = shot.path.parent() {
        let _ = open::that_detached(dir);
    }
}

/// Has the file of a picture that is only on the profile at hand for [`image_bytes`].
fn fetch(ui: &Ui, item: &Item) {
    if item.shot.is_none() {
        let _ = ui.ctx().try_load_bytes(&item.picture());
    }
}

/// The file of a picture. The window has the one of the profile, see [`fetch`].
fn image_bytes(ui: &Ui, item: &Item) -> Result<Vec<u8>, String> {
    if let Some(shot) = &item.shot {
        return std::fs::read(&shot.path).map_err(|e| e.to_string());
    }
    match ui.ctx().try_load_bytes(&item.picture()) {
        Ok(egui::load::BytesPoll::Ready { bytes, .. }) => Ok(bytes.to_vec()),
        _ => Err(t!("There was a problem loading this screenshot").to_owned()),
    }
}

fn decode(bytes: &[u8]) -> Result<egui::ColorImage, String> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height, limits.max_alloc) = (Some(16_384), Some(16_384), Some(256 << 20));
    reader.limits(limits);
    let picture = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    Ok(egui::ColorImage::from_rgba_unmultiplied([picture.width() as usize, picture.height() as usize], picture.as_raw()))
}

fn save_images(ui: &Ui, items: &[Item]) -> Result<(), String> {
    let name = |item: &Item| match (&item.shot, &item.online) {
        (Some(shot), _) => shot.name.clone(),
        (None, online) => format!("{}.jpg", online.as_ref().map_or(0, |o| o.file.id)),
    };
    let write = |item: &Item, to: &Path| match &item.shot {
        Some(shot) if shot.path == to => Ok(()),
        Some(shot) => std::fs::copy(&shot.path, to).map(|_| ()).map_err(|e| e.to_string()),
        None => std::fs::write(to, image_bytes(ui, item)?).map_err(|e| e.to_string()),
    };
    if let [item] = items {
        let Some(to) = rfd::FileDialog::new().set_title(t!("Save Image")).set_file_name(name(item)).save_file() else { return Ok(()) };
        return write(item, &to);
    }
    let Some(dir) = rfd::FileDialog::new().pick_folder() else { return Ok(()) };
    for item in items {
        // A file of that name is never replaced here: nobody was asked.
        let to = dir.join(name(item));
        if to.exists() {
            return Err(t!("{file} is already there.", file = to.display()));
        }
        write(item, &to)?;
    }
    Ok(())
}

/// The ground of a button: dark, white under the pointer. Returns the color of
/// what stands on it.
fn button(ui: &Ui, rect: Rect, resp: &Resp, on: bool, enabled: bool) -> Color32 {
    let (fill, color) = match () {
        _ if !enabled => (Color32::from_rgba_unmultiplied(0x3d, 0x43, 0x4d, 0x35), hex(0x464d58)),
        _ if on => (s::BLUE, Color32::WHITE),
        _ if resp.is_pointer_button_down_on() => (s::TEXT_DIM, DARK),
        _ if resp.hovered() => (Color32::WHITE, DARK),
        _ => (s::MENU, Color32::WHITE),
    };
    if enabled {
        ui.painter().add(egui::Shadow { offset: [0, 2], blur: 4, spread: 0, color: Color32::from_black_alpha(0x40) }.as_shape(rect, ROUND));
    }
    ui.painter().rect_filled(rect, ROUND, fill);
    s::focus(ui, resp, rect, ROUND);
    color
}

fn touch(ui: &Ui, rect: Rect, name: &str, enabled: bool) -> Resp {
    let resp = ui.interact(rect, ui.scope_id().with(("button", name)), if enabled { Sense::click() } else { Sense::hover() });
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, name));
    if enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp }
}

fn glyph_button(ui: &Ui, rect: Rect, glyph: Glyph, tip: &str, on: bool, enabled: bool) -> Resp {
    let resp = touch(ui, rect, tip, enabled);
    let color = button(ui, rect, &resp, on, enabled);
    glyphs::paint(ui, Rect::from_center_size(rect.center(), egui::Vec2::splat(20.0)), glyph, color);
    s::tip_under(resp, tip)
}

fn text_width(ui: &Ui, label: &str, size: f32) -> f32 {
    ui.painter().layout_no_wrap(label.to_owned(), w::font(size), Color32::WHITE).size().x.ceil().max(52.0) + 24.0
}

fn text_button(ui: &Ui, rect: Rect, label: &str, size: f32, enabled: bool) -> Resp {
    let resp = touch(ui, rect, label, enabled);
    let color = button(ui, rect, &resp, false, enabled);
    s::line(ui.painter(), rect.center(), Align::Center, label, w::font(size), color);
    resp
}

/// The buttons of the question beside the bin.
fn flat_button(ui: &Ui, rect: Rect, label: &str, fill: Color32) -> Resp {
    let resp = touch(ui, rect, label, true);
    let (fill, color) = if resp.hovered() { (Color32::WHITE, DARK) } else { (fill, Color32::WHITE) };
    ui.painter().rect_filled(rect, ROUND, fill);
    s::line(ui.painter(), rect.center(), Align::Center, label, w::font(12.0), color);
    s::focus(ui, &resp, rect, ROUND);
    resp
}

/// The closed list of a choice: a button with an arrow, as wide as its text up to `most`.
fn choice(ui: &Ui, at: Pos2, shown: &str, most: f32, enabled: bool) -> Resp {
    let text = s::cut(ui.painter(), shown, w::font(12.0), Color32::PLACEHOLDER, most);
    let rect = Rect::from_min_size(at, vec2((text.size().x + 18.0).max(52.0).ceil() + 24.0, BUTTON));
    let resp = touch(ui, rect, shown, enabled);
    let color = button(ui, rect, &resp, false, enabled);
    s::galley(ui.painter(), pos2(rect.left() + 12.0, rect.center().y), Align::Min, text, color);
    s::arrow_down(ui.painter(), pos2(rect.right() - 19.0, rect.center().y), color);
    resp
}

/// The open list under a [`choice`].
fn choices(button: &Resp, add: impl FnOnce(&mut Ui)) {
    let shadow = egui::Shadow { offset: [0, 0], blur: 12, spread: 0, color: Color32::from_black_alpha(0x77) };
    let frame = egui::Frame::new().fill(s::MENU).corner_radius(ROUND).inner_margin(Margin::symmetric(0, 6)).shadow(shadow);
    egui::Popup::menu(button).frame(frame).gap(2.0).width(button.rect.width()).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_min_width(button.rect.width());
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().bottom() - button.rect.bottom() - 30.0).clamp(120.0, 488.0)).show(ui, add);
    });
}

fn choice_row(ui: &mut Ui, label: &str) -> Resp {
    let text = ui.painter().layout_no_wrap(label.to_owned(), w::font(14.0), Color32::WHITE);
    let natural = text.size().x + 24.0;
    let wide = if ui.is_sizing_pass() { natural } else { ui.available_width().max(natural) };
    let (rect, resp) = ui.allocate_exact_size(vec2(wide, 29.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, label));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(rect, ROUND, s::TEXT_DEAD);
    }
    s::galley(ui.painter(), pos2(rect.left() + 12.0, rect.center().y), Align::Min, text, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// The search at the top of an open list.
fn search_field(ui: &mut Ui, value: &mut String, hint: &str, focus: bool) {
    let frame = egui::Frame::new().fill(hex(0x181a21)).stroke(Stroke::new(1.0, DARK)).corner_radius(ROUND).inner_margin(Margin::symmetric(10, 8)).outer_margin(Margin { left: 10, right: 10, top: 0, bottom: 2 });
    frame.show(ui, |ui| {
        ui.spacing_mut().interact_size.y = 0.0;
        let hint = w::text(hint, 14.0, Color32::from_rgba_unmultiplied(0xc6, 0xd4, 0xdf, 0x80));
        let field = egui::TextEdit::singleline(value).frame(egui::Frame::NONE).hint_text(hint).font(w::font(14.0)).text_color(Color32::WHITE).desired_width(ui.available_width().max(150.0));
        let resp = ui.add(field);
        w::autofocus(&resp, focus);
    });
}

fn caption_field(ui: &mut Ui, value: &mut String) {
    egui::Frame::new().fill(s::CARD).corner_radius(ROUND).inner_margin(6).show(ui, |ui| {
        let hint = w::text(t!("Add a caption here"), 12.0, s::TEXT_DEAD).italics();
        let field = egui::TextEdit::multiline(value).frame(egui::Frame::NONE).hint_text(hint).font(w::font(12.0)).text_color(SOFT);
        let resp = ui.add(field.desired_rows(2).desired_width(ui.available_width()).char_limit(client::screenshots::CAPTION_MAX));
        w::autofocus(&resp, true);
    });
}

fn visibility_list(ui: &mut Ui, value: &mut Visibility) {
    let widest = Visibility::ALL.map(|v| ui.painter().layout_no_wrap(name_of(v).to_owned(), w::font(12.0), Color32::WHITE).size().x).into_iter().fold(0.0, f32::max);
    let (rect, _) = ui.allocate_exact_size(vec2((widest + 42.0).max(120.0), BUTTON), Sense::hover());
    let field = choice(ui, rect.min, name_of(*value), 200.0, ui.is_enabled());
    let field = s::tip_at(field, meaning(*value), egui::RectAlign::TOP);
    choices(&field, |ui| {
        for v in Visibility::ALL {
            if choice_row(ui, name_of(v)).clicked() {
                *value = v;
                ui.close();
            }
        }
    });
}

fn paragraph(ui: &mut Ui, text: &str, font: egui::FontId, height: f32, color: Color32) {
    let format = egui::TextFormat { line_height: Some(height), ..egui::TextFormat::simple(font, color) };
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = ui.available_width();
    ui.add(egui::Label::new(job));
}

/// A line under the fields of the question, in slanted letters.
fn remark(ui: &mut Ui, text: &str, color: Color32) {
    ui.add(egui::Label::new(w::text(text, 13.0, color).italics()).wrap());
}

fn progress(ui: &mut Ui, at: usize, count: usize) {
    if count > 1 {
        ui.label(w::text_bold(t!("Uploading screenshot {n} of {all}", n = at + 1, all = count).to_uppercase(), 10.0, s::BLUE));
    }
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 4.0), Sense::hover());
    ui.painter().rect_filled(rect, ROUND, s::MENU);
    // Steam doesn't say how far a single picture is: the bar creeps on until it has arrived.
    let since = ui.ctx().animate_value_with_time(Id::unique(("upload", at)), 0.95, 8.0);
    let part = (at as f32 + since) / count as f32;
    ui.painter().rect_filled(rect.with_max_x(rect.left() + rect.width() * part), ROUND, s::BLUE);
}

fn share_row(ui: &mut Ui, glyph: Glyph, label: &str) -> Resp {
    let text = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), Color32::PLACEHOLDER);
    let natural = text.size().x + 12.0 + 18.0 + 10.0 + 18.0;
    let wide = if ui.is_sizing_pass() { natural } else { ui.available_width().max(natural) };
    let (rect, resp) = ui.allocate_exact_size(vec2(wide, 33.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, label));
    let lit = resp.hovered() || resp.has_focus();
    if lit {
        ui.painter().rect_filled(rect, SQUARE, s::LIT);
    }
    let color = if lit { s::MENU } else { s::TEXT };
    glyphs::paint(ui, Rect::from_min_size(pos2(rect.left() + 12.0, rect.center().y - 9.0), egui::Vec2::splat(18.0)), glyph, color);
    s::galley(ui.painter(), pos2(rect.left() + 40.0, rect.center().y), Align::Min, text, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A chat, its name and the address of its picture.
type Chat = (ChatRecipient, String, Option<String>);

fn friend_chat(state: &client::State, id: model::SteamId) -> Chat {
    let p = state.persona(id);
    (ChatRecipient::Friend(id), p.display_name().to_string(), Some(model::art::avatar(p.avatar_hash.as_deref())))
}

fn group_chat(state: &client::State, g: &model::ChatGroup) -> Chat {
    (ChatRecipient::Group { group_id: g.id, chat_id: g.default_chat_id }, state.group_display_name(g), g.avatar_url.clone())
}

/// The chats of this session, the one with the newest message first.
fn recent_chats(state: &client::State) -> Vec<Chat> {
    let mut all: Vec<(u64, Chat)> = Vec::new();
    for id in state.friends.keys() {
        if let Some(last) = state.chats.get(id).and_then(|c| c.last()) {
            all.push((last.time, friend_chat(state, *id)));
        }
    }
    for g in state.chat_groups.values() {
        if let Some(last) = state.group_messages.get(&(g.id, g.default_chat_id)).and_then(|c| c.last()) {
            all.push((last.time, group_chat(state, g)));
        }
    }
    all.sort_by_key(|c| std::cmp::Reverse(c.0));
    all.into_iter().map(|c| c.1).collect()
}

/// A chat of the share menu. `empty` stands for one without a picture.
fn chat_tile(ui: &mut Ui, name: &str, picture: Option<&str>, empty: Glyph) -> Resp {
    let (rect, resp) = ui.allocate_exact_size(vec2(70.0, 68.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, name));
    let lit = resp.hovered() || resp.has_focus();
    if lit {
        ui.painter().rect_filled(rect, SQUARE, s::LIT);
    }
    let color = if lit { s::MENU } else { s::TEXT };
    let face = Rect::from_center_size(pos2(rect.center().x, rect.top() + 24.0), egui::Vec2::splat(32.0));
    match picture {
        Some(url) => _ = w::paint_cover(ui, face, url, SQUARE),
        None => glyphs::paint(ui, face.shrink(4.0), empty, color),
    }
    let text = s::cut(ui.painter(), name, w::font(12.0), color, 54.0);
    s::galley(ui.painter(), pos2(rect.center().x, rect.top() + 53.0), Align::Center, text, color);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// All friends and groups, with a search by name.
fn all_chats(ui: &mut Ui, state: &client::State, search: &mut String) -> Option<(ChatRecipient, String)> {
    ui.add_space(8.0);
    search_field(ui, search, t!("Search by name…"), true);
    let friends = state.friends.iter().filter(|(_, r)| **r == model::Relationship::Friend).map(|(id, _)| friend_chat(state, *id));
    let mut all: Vec<Chat> = friends.chain(state.chat_groups.values().map(|g| group_chat(state, g))).collect();
    let wanted = search.trim().to_lowercase();
    all.retain(|c| c.1.to_lowercase().contains(&wanted));
    all.sort_by(|a, b| model::cmp_ignore_case(&a.1, &b.1));
    let mut picked = None;
    let high = (ui.ctx().content_rect().height() / 2.0 - 70.0).clamp(96.0, 432.0);
    egui::ScrollArea::vertical().max_height(high).min_scrolled_height(high).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if all.is_empty() {
            ui.add_space(6.0);
            remark(ui, t!("0 results match your search"), s::TEXT);
        }
        for (to, name, picture) in all {
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            resp.widget_info(|| WidgetInfo::labeled(Role::MenuItem, true, &name));
            let lit = resp.hovered() || resp.has_focus();
            if lit {
                ui.painter().rect_filled(rect, SQUARE, s::LIT);
            }
            let color = if lit { s::MENU } else { s::TEXT };
            let face = Rect::from_min_size(rect.min + vec2(12.0, 8.0), egui::Vec2::splat(32.0));
            match &picture {
                Some(url) => _ = w::paint_cover(ui, face, url, SQUARE),
                None => glyphs::paint(ui, face.shrink(4.0), glyphs::PEOPLE, color),
            }
            let text = s::cut(ui.painter(), &name, w::font(12.0), color, rect.width() - 62.0);
            s::galley(ui.painter(), pos2(rect.left() + 50.0, rect.center().y), Align::Min, text, color);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                picked = Some((to, name));
            }
        }
    });
    picked
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::tests::shot;
    use egui::{Event as Input, PointerButton, RawInput};

    const PAGE: egui::Vec2 = vec2(1014.0, 1107.0);

    /// The window with invented pictures, and what it asks the client for.
    struct Bench {
        egui: Context,
        page: Screenshots,
        state: client::State,
        theme: ui::Theme,
        sent: Vec<Request>,
        time: f64,
    }

    impl Bench {
        fn new(shots: Vec<Shot>) -> Self {
            let egui = Context::default();
            egui_extras::install_image_loaders(&egui);
            ui::install_fonts(&egui);
            egui.add_plugin(settings_window::Wheel::new(Default::default()));
            let theme = ui::Theme { widget_style: ui::WidgetStyle::Steam, ..ui::Theme::nevko() };
            theme.apply(&egui);
            let mut state = client::State::default();
            state.apply(&Event::LoggedIn { steam_id: 76561197960265729, account: "a".into() });
            let mut bench = Self { page: Screenshots::default(), egui, state, theme, sent: Vec::new(), time: 0.0 };
            bench.answer(Response::Local(shots));
            bench
        }

        fn with<R>(&mut self, f: impl FnOnce(&mut Screenshots, &mut Ctx) -> R) -> R {
            let (tx, mut sent) = tokio::sync::mpsc::unbounded_channel();
            let (client, local) = (client::Client::from_sender(tx), local::LocalState::default());
            let (mut registry, mut actions) = (extensions::Registry::default(), Vec::new());
            let out = f(&mut self.page, &mut Ctx::new(&self.state, &local, &self.theme, 1.0, &client, &mut registry, &mut actions));
            self.sent.extend(std::iter::from_fn(|| sent.try_recv().ok()).filter_map(|c| if let Command::Screenshots(r) = c { Some(r) } else { None }));
            out
        }

        fn answer(&mut self, response: Response) {
            self.with(|page, ctx| page.on_event(&Event::Screenshots(response), ctx));
        }

        fn frame(&mut self, events: Vec<Input>) -> Vec<egui::epaint::ClippedShape> {
            self.time += 0.4;
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, PAGE)), time: Some(self.time), events, ..Default::default() };
            let egui = self.egui.clone();
            let mut out = self.with(|page, ctx| egui.run_ui(input, |ui| page.steam_page(ui, ctx)));
            out.textures_delta.clear();
            out.shapes
        }

        fn click(&mut self, at: Pos2) {
            let press = |pressed| Input::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() };
            for events in [vec![Input::PointerMoved(at)], vec![press(true)], vec![press(false)], vec![]] {
                self.frame(events);
            }
        }

        /// Where a text stands now.
        fn text(&mut self, text: &str) -> Pos2 {
            self.frame(vec![]);
            let all = settings_window::texts(&self.frame(vec![]));
            all.iter().rev().find(|t| t.0 == text).unwrap_or_else(|| panic!("no {text:?} in {:?}", all.iter().map(|t| &t.0).collect::<Vec<_>>())).1.center()
        }

        fn has(&mut self, text: &str) -> bool {
            settings_window::texts(&self.frame(vec![])).iter().any(|t| t.0 == text)
        }

        /// What was asked for, without the lists.
        fn asked(&mut self) -> Vec<Request> {
            std::mem::take(&mut self.sent).into_iter().filter(|r| matches!(r, Request::Upload { .. } | Request::Delete { .. })).collect()
        }
    }

    fn uploaded(name: &str, created: u64) -> Shot {
        let mut shot = shot(620, name, created);
        (shot.note.published, shot.note.handle, shot.note.visibility) = (Some(5), Some(6), Visibility::Friends);
        shot
    }

    #[test]
    fn the_pictures_fill_the_window_as_in_steam() {
        // Three beside each other in the window as it opens, 8 apart and 24 from the sides.
        assert_eq!(grid(1014.0), (3, vec2(316.0, 178.0)));
        assert_eq!(grid(675.0).0, 2);
        assert_eq!(grid(300.0).0, 1, "never none");
        let mut bench = Bench::new(vec![shot(620, "a.jpg", 900_000), uploaded("b.jpg", 800_000)]);
        let shapes = bench.frame(vec![]);
        let black: Vec<Rect> = shapes.iter().filter_map(|s| if let egui::Shape::Rect(r) = &s.shape { Some(r) } else { None }).filter(|r| r.fill == Color32::BLACK && r.rect.width() > 100.0).map(|r| r.rect).collect();
        assert_eq!(black[0], Rect::from_min_size(pos2(26.0, 137.0), vec2(312.0, 174.0)));
        assert_eq!(black[1].left(), 26.0 + 316.0 + 8.0);
        let bar = |fill| shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == fill && r.rect == Rect::from_min_size(pos2(27.0, 61.0), vec2(48.0, 36.0))));
        assert!(bar(s::BLUE), "the grid is the view that is on");
    }

    #[test]
    fn a_row_is_a_day_of_a_game() {
        let at = |game, created| Item { shot: Some(shot(game, "a.jpg", created)), online: None };
        let items = [at(620, 290), at(620, 210), at(440, 205), at(620, 201), at(620, 150)];
        assert_eq!(sessions(&items, |t| t / 100), [(620, 2, 2), (440, 2, 1), (620, 2, 1), (620, 1, 1)]);
    }

    #[test]
    fn nothing_is_uploaded_before_the_visibility_was_shown() {
        let mut bench = Bench::new(vec![shot(620, "a.jpg", 900_000)]);
        bench.click(pos2(180.0, 230.0));
        let share = bench.text("Share");
        bench.click(share);
        let on_steam = bench.text("Share on Steam…");
        bench.click(on_steam);
        assert!(bench.asked().is_empty());
        assert!(bench.has("Private") && bench.has("Only you will have access to view this screenshot."));
        // Another choice says at once who will see it.
        let list = bench.text("Private");
        bench.click(list);
        let friends = bench.text("Friends Only");
        bench.click(friends);
        assert!(bench.has("This item will only be visible to you and your friends."));
        let upload = bench.text("Upload");
        bench.click(upload);
        let [Request::Upload { shot: sent, note, .. }] = &bench.asked()[..] else { panic!("one upload") };
        assert_eq!((sent.name.as_str(), note.visibility), ("a.jpg", Visibility::Friends));
        bench.answer(Response::Uploaded { path: sent.path.clone(), result: Err("busy".into()) });
        assert!(bench.has("An error occurred while uploading this content"), "and it can be tried again");
        let again = bench.text("Upload");
        bench.click(again);
        assert_eq!(bench.asked().len(), 1);
        bench.answer(Response::Uploaded { path: "/shots/620/a.jpg".into(), result: Ok(()) });
        assert!(!bench.has("Upload"));
        // The next one is for oneself again.
        bench.answer(Response::Local(vec![shot(620, "b.jpg", 900_000)]));
        bench.page.share = Some(Share::new(&bench.page.view.items));
        assert!(bench.has("Private"));
    }

    #[test]
    fn deleting_asks_and_says_what_is_gone_for_good() {
        const FOR_GOOD: &str = "What is on your Steam profile is deleted there too. This can't be undone.";
        let mut bench = Bench::new(vec![uploaded("a.jpg", 900_000), shot(620, "b.jpg", 800_000)]);
        // The bin stands before the link to the profile and "Share".
        let bin = |bench: &mut Bench, before: &str| bench.text(before) - vec2(110.0, 0.0);
        bench.click(pos2(180.0, 230.0));
        let at = bin(&mut bench, "View on my Profile");
        bench.click(at);
        assert!(bench.has(FOR_GOOD) && bench.asked().is_empty());
        let cancel = bench.text("Cancel");
        bench.click(cancel);
        assert!(!bench.has(FOR_GOOD) && bench.asked().is_empty());
        let at = bin(&mut bench, "View on my Profile");
        bench.click(at);
        let delete = bench.text("Delete");
        bench.click(delete);
        let [Request::Delete { published: Some(5), shot: Some(shot), .. }] = &bench.asked()[..] else { panic!("one deletion") };
        assert_eq!(shot.name, "a.jpg");
        // It leaves the list when Steam has agreed, and stays when it hasn't.
        bench.answer(Response::Deleted { published: Some(5), path: Some("/shots/620/a.jpg".into()), result: Err("no".into()) });
        assert_eq!(bench.page.shots.as_ref().unwrap().len(), 2);
        bench.answer(Response::Deleted { published: Some(5), path: Some("/shots/620/a.jpg".into()), result: Ok(()) });
        assert_eq!(bench.page.shots.as_ref().unwrap().len(), 1);
        // A picture that never left the computer is no matter of the profile.
        bench.click(pos2(180.0, 230.0));
        let at = bin(&mut bench, "Share") + vec2(30.0, 0.0);
        bench.click(at);
        assert!(bench.has("Are you sure you want to delete this screenshot?") && !bench.has(FOR_GOOD));
    }

    #[test]
    fn several_pictures_are_chosen_and_deleted_together() {
        let mut bench = Bench::new((0..4).map(|n| shot(620, &format!("{n}.jpg"), 900_000 - n)).collect());
        let select = bench.text("Select…");
        bench.click(select);
        bench.click(pos2(180.0, 230.0));
        bench.click(pos2(500.0, 230.0));
        assert_eq!((bench.page.view.chosen.len(), bench.page.view.opened.is_some()), (2, false));
        bench.click(pos2(180.0, 230.0));
        assert_eq!(bench.page.view.chosen.len(), 1);
        let all = bench.text("Deselect All");
        bench.click(all);
        let all = bench.text("Select All");
        bench.click(all);
        assert_eq!(bench.page.view.chosen.len(), 4);
        let bin = bench.text("Deselect All") - vec2(100.0, 0.0);
        bench.click(bin);
        assert!(bench.has("Delete 4 items"));
        let delete = bench.text("Delete");
        bench.click(delete);
        assert_eq!(bench.asked().len(), 4);
        assert!(!bench.page.view.choosing);
    }

    #[test]
    fn another_account_has_other_pictures() {
        let mut bench = Bench::new(vec![]);
        let sign_in = |bench: &mut Bench, steam_id| bench.with(|page, ctx| page.on_event(&Event::LoggedIn { steam_id, account: "a".into() }, ctx));
        sign_in(&mut bench, 1);
        bench.answer(Response::Local(vec![shot(620, "a.jpg", 900_000)]));
        bench.page.share = Some(Share::default());
        sign_in(&mut bench, 1);
        assert!(bench.page.shots.is_some() && bench.page.share.is_some(), "the connection was lost for a moment");
        sign_in(&mut bench, 2);
        assert!(bench.page.shots.is_none() && bench.page.share.is_none());
    }

    #[test]
    fn the_arrows_turn_the_pictures_and_escape_leads_back() {
        let mut bench = Bench::new((0..3).map(|n| shot(620, &format!("{n}.jpg"), 900_000 - n)).collect());
        let press = |key| vec![Input::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
        let opened = |bench: &Bench| bench.page.view.opened.clone().map(|key| key.rsplit('/').next().unwrap().to_owned());
        bench.click(pos2(180.0, 230.0));
        for (key, there) in [(Key::ArrowLeft, "0.jpg"), (Key::ArrowRight, "1.jpg"), (Key::ArrowRight, "2.jpg"), (Key::ArrowRight, "2.jpg"), (Key::ArrowLeft, "1.jpg")] {
            bench.frame(press(key));
            assert_eq!(opened(&bench).as_deref(), Some(there));
        }
        // The keys belong to a question as long as it is open.
        let share = bench.text("Share");
        bench.click(share);
        bench.frame(press(Key::ArrowLeft));
        assert_eq!(opened(&bench).as_deref(), Some("1.jpg"));
        bench.frame(press(Key::Escape));
        assert!(bench.page.view.sheet.is_none() && opened(&bench).is_some());
        bench.frame(vec![]);
        bench.frame(press(Key::Escape));
        assert_eq!(opened(&bench), None);
        // A picture that a link names is opened as soon as the pictures are read.
        bench.page.on_navigate("screenshots", Some("620/2.jpg"));
        bench.frame(vec![]);
        assert_eq!((bench.page.filter_app, opened(&bench).as_deref()), (Some(620), Some("2.jpg")));
    }

    #[test]
    fn the_profile_is_read_as_far_as_one_looks() {
        let online = |id: u64, created| Online { file: client::hub::FileEntry { id, app_id: 620, created, ..Default::default() }, handle: id, ..Default::default() };
        let mut bench = Bench::new(vec![shot(620, "new.jpg", 9_000), shot(620, "old.jpg", 10)]);
        bench.state.apply(&Event::Link(client::Link::Online));
        bench.frame(vec![]);
        let pages = |bench: &mut Bench| std::mem::take(&mut bench.sent).into_iter().filter_map(|r| if let Request::List { page, .. } = r { Some(page) } else { None }).collect::<Vec<_>>();
        assert_eq!(pages(&mut bench), [1]);
        let page = client::screenshots::Page { total: 60, items: (0..50).map(|n| online(n, 8_000 - n)).collect(), games: vec![] };
        bench.answer(Response::List { game: None, page: 1, result: Ok(page) });
        bench.frame(vec![]);
        assert_eq!(bench.page.view.items.len(), 51, "the old one waits until what lies between is known");
        assert_eq!(pages(&mut bench), [0; 0], "the end is out of sight");
        bench.frame(vec![Input::PointerMoved(pos2(500.0, 600.0))]);
        for _ in 0..20 {
            let delta = vec2(0.0, -2000.0);
            bench.frame(vec![Input::MouseWheel { unit: egui::MouseWheelUnit::Point, delta, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() }]);
        }
        assert_eq!(pages(&mut bench), [2], "once");
        let page = client::screenshots::Page { total: 60, items: (50..60).map(|n| online(n, 100 - n)).collect(), games: vec![] };
        bench.answer(Response::List { game: None, page: 2, result: Ok(page) });
        bench.frame(vec![]);
        assert_eq!(bench.page.view.items.len(), 62);
    }
}
