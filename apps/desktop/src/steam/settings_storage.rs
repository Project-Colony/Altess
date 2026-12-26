//! The storage page of the settings: a drive, what fills it, and its games.

use super::*;
use egui::{Id, ScrollArea, Shape, Stroke, Vec2};
use model::{AppId, InstalledGame};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use ui::steam_style::{List, Look, hex};

const GAMES: Color32 = s::BLUE;
const OTHER: Color32 = hex(0xffc82c);
const FREE: Color32 = s::MENU;
const VALUE: Color32 = hex(0xb8bcbf);

/// The order of the games.
#[derive(Clone, Copy, PartialEq, Default)]
enum Order {
    Name,
    Played,
    #[default]
    Size,
}

/// A library folder and the drive it is on.
struct Drive {
    path: PathBuf,
    name: String,
    free: u64,
    total: u64,
}

/// What this view remembers between frames.
#[derive(Default)]
pub(super) struct State {
    drives: Vec<Drive>,
    /// When the drives were looked at.
    read: Option<Instant>,
    /// The folder on screen.
    folder: PathBuf,
    order: Order,
    /// The game with a tick. shortcut: one at a time, because moving and
    /// removing ask for each game; several need dialogs that take a list.
    ticked: Option<AppId>,
}

/// The drive of a folder: where it is mounted, or its letter.
fn volume(path: &Path) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let device = |p: &Path| p.metadata().ok().map(|m| m.dev());
        let own = device(path);
        let root = path.ancestors().take_while(|p| own.is_some() && device(p) == own).last().unwrap_or(path);
        root.display().to_string()
    }
    #[cfg(not(unix))]
    path.components().next().map_or_else(|| path.display().to_string(), |c| c.as_os_str().to_string_lossy().into_owned())
}

fn sort(games: &mut [&InstalledGame], order: Order) {
    match order {
        Order::Name => games.sort_by_cached_key(|g| g.name.to_lowercase()),
        Order::Played => games.sort_by_key(|g| std::cmp::Reverse(g.last_played)),
        Order::Size => games.sort_by_key(|g| std::cmp::Reverse(g.size_on_disk)),
    }
}

/// How wide `bytes` of `total` are on a bar of `width` points.
fn share(bytes: u64, total: u64, width: f32) -> f32 {
    (bytes as f64 / total.max(1) as f64).min(1.0) as f32 * width
}

impl State {
    pub(super) fn show(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, dialog: &mut Option<StorageDialog>) {
        let folders = &ctx.local.libraries;
        if self.read.is_none_or(|at| at.elapsed() > Duration::from_secs(5)) || !self.drives.iter().map(|d| &d.path).eq(folders) {
            let space = |path: &Path, of: fn(&Path) -> Option<u64>| of(path).unwrap_or(0);
            self.drives = folders.iter().map(|path| Drive {
                path: path.clone(),
                name: volume(path),
                free: space(path, local::manage::available_space),
                total: space(path, local::manage::total_space),
            }).collect();
            self.read = Some(Instant::now());
        }
        if !ctx.state.moving.is_empty() || ctx.state.restoring.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        let shown = |view: &Self| view.drives.iter().position(|d| d.path == view.folder).unwrap_or(0);
        let local = ctx.local;
        let mut games = Vec::new();
        if !self.drives.is_empty() {
            self.folder = self.drives[shown(self)].path.clone();
            self.choice(ui, ctx, shown(self));
            // The list may have chosen another one.
            let at = shown(self);
            games = local.games.iter().filter(|g| g.library == self.folder).collect();
            self.space(ui, ctx, at, &games, dialog);
            self.heading(ui, games.len());
            sort(&mut games, self.order);
        }
        // Only the games scroll: what is over them and the two buttons under them stay.
        let page = ui.available_rect_before_wrap();
        let foot = if self.drives.is_empty() { 0.0 } else { 34.0 + 26.0 };
        // The bar stands at the edge of the window, outside the width of the cards.
        let list = Rect::from_min_max(page.min, pos2(ui.clip_rect().right(), (page.bottom() - foot - 8.0).max(page.top())));
        let mut inner = ui.new_child(egui::UiBuilder::new().id_salt(&self.folder).max_rect(list));
        inner.set_clip_rect(list.intersect(ui.clip_rect()));
        ScrollArea::vertical().auto_shrink(false).show(&mut inner, |ui| {
            ui.set_max_width(page.width());
            if let Some(progress) = &ctx.state.restoring {
                crate::builtin::storage_ui::restore_progress_card(ui, t, ctx, progress);
                s::gap(ui, 12.0);
            }
            if self.drives.is_empty() && button(ui, t!("No library folders found"), t!("Add a folder to install games into."), t!("Add Drive")) {
                add_library_folder(ctx);
            }
            for game in games {
                self.game(ui, ctx, game);
            }
            ui.add_space(14.0);
            cache(ui);
        });
        if !self.drives.is_empty() {
            self.actions(ui, ctx, page.with_min_y(page.bottom() - foot), dialog);
        }
        if let Some(mut open) = dialog.take()
            && open.show(ui, t, ctx, "settings")
        {
            *dialog = Some(open);
        }
    }

    /// The folder, the bar and its legend, and the menu of the folder.
    fn space(&self, ui: &mut Ui, ctx: &Ctx, at: usize, games: &[&InstalledGame], dialog: &mut Option<StorageDialog>) {
        let drive = &self.drives[at];
        let used: u64 = games.iter().map(|g| g.size_on_disk).sum();
        let (rect, ground) = ui.allocate_exact_size(vec2(ui.available_width(), 101.0), Sense::hover());
        let inner = rect.shrink2(vec2(8.0, 0.0));
        let p = ui.painter();
        let path = caps(p, 12.0, &[(&drive.path.display().to_string(), s::TEXT_DEAD)], inner.width());
        let whole = !path.elided;
        s::galley(p, pos2(inner.left(), rect.top() + 34.5), Align::Min, path, s::TEXT_DEAD);
        if !whole {
            ui.interact(inner.with_max_y(rect.top() + 46.0), ground.id.with("path"), Sense::hover()).on_hover_text(drive.path.display().to_string());
        }
        let bar = Rect::from_min_size(pos2(inner.left(), rect.top() + 50.0), vec2(inner.width() - 44.0, 8.0));
        let other = drive.total.saturating_sub(drive.free).saturating_sub(used);
        paint_bar(ui.painter(), bar, [used, other, drive.free], drive.total);
        let mut x = bar.left();
        for (color, name, bytes) in [(GAMES, t!("Games"), used), (OTHER, t!("Non-Steam|storage"), other), (FREE, t!("Free|storage"), drive.free)] {
            if bytes == 0 {
                continue;
            }
            let y = rect.top() + 74.0;
            let size = format!(" {}", ui::bytes_short(bytes, 2));
            let text = caps(ui.painter(), 10.0, &[(name, Color32::WHITE), (&size, VALUE)], bar.right() - x - 12.0);
            ui.painter().circle_filled(pos2(x + 4.0, y), 4.0, color);
            x = s::galley(ui.painter(), pos2(x + 12.0, y), Align::Min, text, color).right() + 10.0;
            if x > bar.right() - 20.0 {
                break;
            }
        }
        let spot = Rect::from_min_size(pos2(inner.right() - 28.0, rect.top() + 49.0), Vec2::splat(28.0));
        let more = ui.interact(spot, ground.id.with("more"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        more.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, t!("Folder options")));
        ui.painter().rect_filled(spot, 2.0, if more.hovered() { hex(0x464d58) } else { s::MENU });
        g::paint(ui, spot.shrink(6.0), g::DOTS, Color32::WHITE);
        s::focus(ui, &more, spot, 2.0);
        s::menu_under(&more, 4, |ui| {
            if s::menu_item(ui, t!("Browse Folder")).clicked() {
                local::open_folder(&drive.path);
                ui.close();
            }
            if s::menu_item(ui, t!("Restore game backup…|steam")).clicked() {
                *dialog = Some(StorageDialog::Restore(RestoreDialog::new(ctx)));
                ui.close();
            }
        });
    }

    /// The drive on screen. A click opens the list of all.
    fn choice(&mut self, ui: &mut Ui, ctx: &mut Ctx, at: usize) {
        let room = |d: &Drive| t!("{free} free of {total}", free = ui::bytes_short(d.free, 1), total = ui::bytes_short(d.total, 1));
        let drive = &self.drives[at];
        let (rect, field) = ui.allocate_exact_size(vec2(ui.available_width(), 39.0), Sense::click());
        let field = field.on_hover_cursor(egui::CursorIcon::PointingHand);
        field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &drive.name));
        let k = ui.ctx().animate_bool_with_time(field.id.with("over"), field.hovered(), 0.2);
        let y = rect.top() + 20.0;
        let p = ui.painter();
        p.rect_filled(rect, 2.0, w::mix(hex(0x292e36), s::MENU, k));
        g::paint(ui, Rect::from_min_size(pos2(rect.left() + 16.0, y - 10.0), Vec2::splat(20.0)), g::DRIVE, Color32::WHITE);
        let text = caps(p, 12.0, &[(&room(drive), Color32::WHITE)], rect.width() - 43.0 - 65.0 - 20.0);
        let end = s::galley(p, pos2(rect.right() - 43.0, y), Align::Max, text, Color32::WHITE).left();
        let name = short(p, &drive.name, end - rect.left() - 65.0);
        let name = s::galley(p, pos2(rect.left() + 49.0, y), Align::Min, name, Color32::WHITE);
        p.hline(name.x_range(), y + 6.5, Stroke::new(1.0, Color32::WHITE));
        s::arrow_down(p, pos2(rect.right() - 21.5, y), hex(0x189cff));
        s::focus(ui, &field, rect, 2.0);
        s::drop_list(&field, List::SETTINGS, |ui| {
            for (i, drive) in self.drives.iter().enumerate() {
                if s::drop_row(ui, List::SETTINGS, &format!("{}    {}", drive.path.display(), room(drive)), i == at).clicked() {
                    self.folder = drive.path.clone();
                    self.ticked = None;
                    ui.close();
                }
            }
            if s::drop_row(ui, List::SETTINGS, t!("Add Drive"), false).clicked() {
                ui.close();
                add_library_folder(ctx);
            }
        });
    }

    /// The number of games and their order.
    fn heading(&mut self, ui: &mut Ui, count: usize) {
        let (rect, ground) = ui.allocate_exact_size(vec2(ui.available_width(), 29.0), Sense::hover());
        let inner = rect.shrink2(vec2(8.0, 0.0));
        let y = rect.top() + 15.0;
        let p = ui.painter();
        let name = s::line(p, pos2(inner.left(), y), Align::Min, t!("Items|storage"), w::font_medium(16.0), Color32::WHITE);
        let number = s::line(p, pos2(name.right() + 9.0, y), Align::Min, &count.to_string(), w::font_medium(16.0), s::TEXT_DIM);
        let orders = [(Order::Name, t!("Alphabetical|storage")), (Order::Played, t!("Last Played|sort")), (Order::Size, t!("Size on Disk|storage"))];
        let shown = orders.iter().find(|o| o.0 == self.order).map_or("", |o| o.1);
        for (i, width) in [14.0, 11.0, 8.0].into_iter().enumerate() {
            let line = Rect::from_min_size(pos2(inner.right() - 15.0, y - 6.0 + 5.0 * i as f32), vec2(width, 2.0));
            p.rect_filled(line, 0.0, Color32::WHITE);
        }
        let text = s::cut(p, shown, w::font(16.0), Color32::WHITE, inner.right() - 29.0 - number.right() - 40.0);
        let text = s::galley(p, pos2(inner.right() - 29.0, y), Align::Max, text, Color32::WHITE);
        let tip = pos2(text.left() - 16.0, y + 4.0);
        p.add(Shape::convex_polygon(vec![tip - vec2(7.0, 7.0), tip + vec2(7.0, -7.0), tip], Color32::WHITE, Stroke::NONE));
        p.hline(egui::Rangef::new(number.right() + 10.0, (tip.x - 18.0).max(number.right() + 10.0)), y, Stroke::new(2.0, hex(0x2f363f)));
        let spot = Rect::from_min_max(pos2(tip.x - 11.0, rect.top()), pos2(inner.right(), rect.bottom()));
        let field = ui.interact(spot, ground.id.with("order"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, shown));
        s::focus(ui, &field, spot, 2.0);
        s::drop_list(&field, List::SETTINGS, |ui| {
            for (order, name) in orders {
                if s::drop_row(ui, List::SETTINGS, name, order == self.order).clicked() {
                    self.order = order;
                    ui.close();
                }
            }
        });
    }

    /// A row, which is one large check box.
    fn game(&mut self, ui: &mut Ui, ctx: &Ctx, game: &InstalledGame) {
        let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
        let on = self.ticked == Some(game.app_id);
        if resp.clicked() {
            self.ticked = (!on).then_some(game.app_id);
        }
        if resp.gained_focus() {
            resp.scroll_to_me(None);
        }
        if !ui.is_rect_visible(row) {
            return;
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &game.name));
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let over = ui.ctx().animate_bool_with_time(resp.id.with("over"), resp.hovered(), 0.2);
        ui.painter().rect_filled(row, 0.0, Color32::from_rgba_unmultiplied(0x3d, 0x44, 0x50, (0x94 as f32 * over) as u8));
        let inner = row.shrink2(vec2(8.0, 0.0));
        let y = row.top() + 29.0;
        let picture = Rect::from_min_size(pos2(inner.left(), y - 22.5), vec2(98.0, 45.0));
        if !w::paint_cover(ui, picture, &model::art::header(game.app_id), egui::CornerRadius::ZERO) {
            ui.painter().rect_filled(picture, 0.0, s::MENU);
        }
        let spot = Rect::from_center_size(pos2(inner.right() - 17.0, y), Vec2::splat(18.0));
        let p = ui.painter();
        p.rect_filled(spot, 2.0, if resp.hovered() { s::TEXT_DEAD } else { s::MENU });
        let k = ui.ctx().animate_bool_with_time(resp.id.with("on"), on, 0.18);
        if k > 0.0 {
            s::check_mark(p, spot, k, resp.hovered(), true);
        }
        s::focus(ui, &resp, spot, 2.0);
        let size = match ctx.state.moving.get(&game.app_id) {
            Some(moving) => t!("Moving… {percent} %", percent = (moving.fraction() * 100.0) as u32),
            None => ui::bytes_short(game.size_on_disk, 2),
        };
        let size = caps(p, 12.0, &[(&size, Color32::WHITE)], inner.width() / 2.0);
        let end = s::galley(p, pos2(inner.right() - 42.0, y), Align::Max, size, Color32::WHITE).left();
        let left = picture.right() + 16.0;
        let name = |y: f32| {
            s::galley(p, pos2(left, y), Align::Min, short(p, &game.name, end - left - 12.0), Color32::WHITE);
        };
        let Some(played) = game.last_played else { return name(y) };
        name(y - 11.0);
        g::paint(ui, Rect::from_center_size(pos2(left + 8.0, y + 10.0), Vec2::splat(14.7)), g::CLOCK, s::TEXT_DIM);
        let date = format!(" {}", ui::date(played));
        let line = caps(p, 12.0, &[(t!("Last Played|storage"), s::TEXT_DIM), (&date, s::TEXT_DEAD)], end - left - 20.0 - 12.0);
        s::galley(p, pos2(left + 20.0, y + 10.0), Align::Min, line, s::TEXT_DIM);
    }

    /// The two buttons at the bottom of the window, and what they are about.
    fn actions(&mut self, ui: &mut Ui, ctx: &mut Ctx, foot: Rect, dialog: &mut Option<StorageDialog>) {
        let game = self.ticked.and_then(|id| ctx.local.games.iter().find(|g| g.app_id == id && g.library == self.folder)).cloned();
        let busy = game.as_ref().is_some_and(|g| ctx.state.moving.contains_key(&g.app_id) || ctx.state.playing == Some(g.app_id));
        let row = foot.with_max_y(foot.top() + 34.0);
        let width = ((row.width() - 48.0) / 2.0).min(140.0);
        if let Some(game) = &game {
            let text = t!("Selected {n} app ({size})", n = 1, size = ui::bytes_short(game.size_on_disk, 1));
            let format = egui::TextFormat { extra_letter_spacing: 0.5, ..egui::TextFormat::simple(w::font(12.0), Color32::WHITE) };
            let text = s::cut_job(ui.painter(), egui::text::LayoutJob::single_section(text.to_uppercase(), format), row.width() - 2.0 * width - 64.0);
            s::galley(ui.painter(), pos2(row.left() + 16.0, row.center().y), Align::Min, text, Color32::WHITE);
        }
        // Lighter than the buttons of a card, once they can be used.
        let look = |ready: bool| if ready { Look::Grey } else { Look::Card };
        let (removes, moves) = (game.is_some() && !busy, game.is_some() && !busy && self.drives.len() > 1);
        let mut side = ui.new_child(egui::UiBuilder::new().max_rect(row.shrink2(vec2(16.0, 0.0))).layout(Layout::right_to_left(Align::Min)));
        side.spacing_mut().item_spacing.x = 16.0;
        side.add_enabled_ui(moves, |ui| {
            if s::button_sized(ui, t!("Move|steam"), look(moves), 34.0, 13.0, width).clicked()
                && let Some(game) = game.clone()
            {
                let name = game.name.clone();
                *dialog = Some(StorageDialog::Move(crate::builtin::storage_ui::MoveDialog::new(game, name, ctx)));
            }
        });
        side.add_enabled_ui(removes, |ui| {
            if s::button_sized(ui, t!("Uninstall"), look(removes), 34.0, 13.0, width).clicked()
                && let Some(game) = &game
            {
                ctx.navigate("library", Some(format!("uninstall:{}", game.app_id)));
            }
        });
    }
}

/// A name in at most `width` points.
fn short(p: &egui::Painter, name: &str, width: f32) -> Arc<egui::Galley> {
    s::cut(p, name, w::font_medium(14.0), Color32::WHITE, width.max(20.0))
}

/// Bold capitals in at most `width` points.
fn caps(p: &egui::Painter, size: f32, parts: &[(&str, Color32)], width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    for (text, color) in parts {
        job.append(&text.to_uppercase(), 0.0, egui::TextFormat { extra_letter_spacing: 0.5, ..egui::TextFormat::simple(w::font_bold(size), *color) });
    }
    s::cut_job(p, job, width)
}

/// `parts` of `total`: the games, what else is on the drive, and free space with its stripes.
fn paint_bar(p: &egui::Painter, bar: Rect, parts: [u64; 3], total: u64) {
    p.rect_filled(bar, 4.0, FREE);
    let games = share(parts[0], total, bar.width());
    let used = share(parts[0] + parts[1], total, bar.width());
    let free = bar.with_min_x(bar.left() + used).with_max_x(bar.right() - 4.0);
    let clipped = p.with_clip_rect(p.clip_rect().intersect(free));
    let mut x = free.left() + 7.0;
    while x < free.right() {
        let (top, bottom) = (free.top(), free.bottom());
        let stripe = vec![pos2(x + 4.0, top), pos2(x + 18.0, top), pos2(x + 10.0, bottom), pos2(x - 4.0, bottom)];
        clipped.add(Shape::convex_polygon(stripe, hex(0x363d48), Stroke::NONE));
        x += 28.0;
    }
    let round = egui::CornerRadius { nw: 4, sw: 4, ne: 0, se: 0 };
    p.rect_filled(bar.with_max_x(bar.left() + used), round, OTHER);
    p.rect_filled(bar.with_max_x(bar.left() + games), round, GAMES);
}

/// Pictures of the store and the library that Aurora keeps on the disk.
fn cache(ui: &mut Ui) {
    let id = Id::unique("image-cache-size");
    let size = ui.data(|d| d.get_temp::<u64>(id)).unwrap_or_else(|| {
        let size = crate::image_cache::size();
        ui.data_mut(|d| d.insert_temp(id, size));
        size
    });
    let help = t!("{size} of store and library pictures, kept so pages open instantly and work offline.", size = ui::bytes(size));
    if button(ui, t!("Picture cache"), &help, t!("Clear")) {
        crate::image_cache::clear(ui.ctx());
        ui.data_mut(|d| d.insert_temp(id, 0u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn games_come_in_the_order_that_was_chosen() {
        let game = |app_id, name: &str, size_on_disk, last_played| InstalledGame {
            app_id,
            name: name.into(),
            install_dir: PathBuf::new(),
            library: PathBuf::new(),
            size_on_disk,
            last_updated: None,
            last_update_bytes: None,
            last_played,
            playtime_minutes: None,
            state: model::InstallState::Installed,
        };
        let games = [game(1, "beta", 10, Some(5)), game(2, "Alpha", 30, None), game(3, "gamma", 20, Some(9))];
        let ids = |order| {
            let mut list: Vec<_> = games.iter().collect();
            sort(&mut list, order);
            list.iter().map(|g| g.app_id).collect::<Vec<_>>()
        };
        assert_eq!(ids(Order::Name), [2, 1, 3]);
        assert_eq!(ids(Order::Played), [3, 1, 2]);
        assert_eq!(ids(Order::Size), [2, 3, 1]);
    }

    #[test]
    fn a_bar_never_gets_longer_than_the_drive() {
        assert_eq!(share(25, 100, 200.0), 50.0);
        assert_eq!(share(300, 100, 200.0), 200.0);
        // A drive that cannot be read has no size.
        assert_eq!(share(0, 0, 200.0), 0.0);
        assert!(!volume(&std::env::temp_dir()).is_empty());
    }
}
