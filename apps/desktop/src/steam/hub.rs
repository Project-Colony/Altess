//! The head of a game's community pages in the Steam interface: a child module
//! of `builtin::hub`. What stands under it keeps Aurora's form.

use super::*;
use crate::steam::web_style::{self as web, Look};
use ui::steam_style::{self as s, hex};

/// The width of Steam's community pages.
pub(super) const WIDE: f32 = 948.0;

/// The games whose hub was on screen in this session, the last one first.
static SEEN: Mutex<Vec<AppId>> = Mutex::new(Vec::new());

pub fn seen() -> Vec<AppId> {
    SEEN.lock().unwrap().clone()
}

fn note(list: &mut Vec<AppId>, app: AppId) {
    if list.first() != Some(&app) {
        list.retain(|a| *a != app);
        list.insert(0, app);
        list.truncate(8);
    }
}

/// The picture of the game at the back, its name, the way to the store and the tabs.
pub(super) fn header(ui: &mut Ui, io: &mut Io, app: AppId, active: HubTab) {
    note(&mut SEEN.lock().unwrap(), app);
    let name = io.state.app_name(app).map(String::from).unwrap_or_default();
    let back = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 380.0));
    if w::paint_cover(ui, back, &art::hero(app), CornerRadius::ZERO) {
        ui.painter().rect_filled(back, CornerRadius::ZERO, web::GROUND.gamma_multiply(0.72));
    }
    w::fade_down(ui, back, web::GROUND, 0.0);
    let spacing = ui.spacing().item_spacing;
    w::centered(ui, WIDE, 24.0, |ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 97.0), Sense::hover());
        let label = t!("Store Page|store");
        let wide = web::button_width(ui, label, Look::Tint);
        let button = Rect::from_min_size(egui::pos2(head.right() - wide, head.top() + 38.0), vec2(wide, 32.0));
        if web::button_at(ui, "store", button, label, Look::Tint).clicked() {
            io.go(View::Page("store".into(), Some(format!("app:{app}"))));
        }
        let title = web::cut(ui.painter(), &name, w::font(26.0), Color32::WHITE, button.left() - head.left() - 20.0);
        s::galley(ui.painter(), head.min + vec2(0.0, 38.0), Align::Min, title, Color32::WHITE);
        s::line(ui.painter(), head.min + vec2(0.0, 69.0), Align::Min, t!("Community Hub|store"), w::font(16.0), web::GREY);
        let bar = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 40.0));
        ui.painter().rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(80));
        ui.add_space(9.0);
        let tabs: Vec<(HubTab, String)> = HubTab::ALL.iter().map(|tab| (*tab, match tab {
            HubTab::Artwork => t!("Artwork|steam").to_owned(),
            HubTab::Workshop => t!("Workshop|steam").to_owned(),
            other => other.label(),
        })).collect();
        ui.horizontal(|ui| {
            ui.add_space(14.0);
            ui.vertical(|ui| {
                if let Some(tab) = web::word_tabs(ui, active, &tabs) {
                    io.go(match tab {
                        HubTab::Discussions => View::Forum { app, forum: String::new() },
                        HubTab::Guides => View::Guides(app),
                        HubTab::Workshop => View::Page("workshop".into(), Some(app.to_string())),
                        tab => View::Hub { app, tab },
                    });
                }
            });
        });
        ui.painter().hline(bar.x_range(), bar.bottom(), egui::Stroke::new(1.0, hex(0x2a3b4d)));
        ui.add_space(24.0);
        ui.spacing_mut().item_spacing = spacing;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_hub_seen_comes_first_and_only_once() {
        let mut list = Vec::new();
        for app in [620, 570, 620, 620, 730] {
            note(&mut list, app);
        }
        assert_eq!(list, [730, 620, 570]);
        (1..20).for_each(|app| note(&mut list, app));
        assert_eq!(list.len(), 8);
    }
}
