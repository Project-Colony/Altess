//! The panel of the bell and the toasts.

use crate::app::SteamApp;
use crate::shell::{notification_cover, notification_text, notifications_waiting, open_notification};
use client::Command;
use egui::{Align, Color32, CornerRadius, Rect, Role, Sense, Ui, Vec2, WidgetInfo, pos2, vec2};
use extensions::Action;
use i18n::t;
use ui::Theme;
use ui::steam_style::{self as s, hex};
use ui::widgets as w;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The panel under the bell.
pub fn panel(app: &SteamApp, bell: &egui::Response, _t: &Theme, data: &model::Notifications, actions: &mut Vec<Action>) -> bool {
    s::panel_under(bell, 300.0, |ui| {
        if heading(ui) {
            crate::links::open_http(&format!("https://steamcommunity.com/profiles/{}/notifications", app.state.steam_id));
            ui.close();
        }
        list(ui, &app.state, &app.client, data, actions);
    });
    true
}

/// "Notifications" and "View All". True when that was clicked.
fn heading(ui: &mut Ui) -> bool {
    ui.spacing_mut().item_spacing.y = 2.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 49.0), Sense::hover());
    s::line(ui.painter(), pos2(rect.left() + 15.0, rect.top() + 24.0), Align::Min, t!("Notifications"), w::font_bold(16.0), Color32::WHITE);
    let label = t!("View All");
    let word = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), Color32::PLACEHOLDER);
    let size = vec2((word.size().x + 20.0).ceil(), 29.0);
    let button = Rect::from_min_size(pos2(rect.right() - 4.0 - size.x, rect.top() + 10.0), size);
    let resp = ui.interact(button, ui.scope_id().with("view-all"), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let k = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.25);
    ui.painter().rect_filled(button, CornerRadius::same(2), w::mix(s::MENU, s::TEXT_DEAD, k));
    s::galley(ui.painter(), button.center(), Align::Center, word, Color32::WHITE);
    s::focus(ui, &resp, button, CornerRadius::same(2));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

fn list(ui: &mut Ui, state: &client::State, client: &client::Client, data: &model::Notifications, actions: &mut Vec<Action>) {
    let waiting = notifications_waiting(data);
    if waiting.is_empty() && data.items.is_empty() {
        return empty(ui);
    }
    ui.add_space(4.0);
    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        for (icon, text, kind) in waiting {
            let n = model::Notification { kind, ..Default::default() };
            if row(ui, state, &n, icon, &text) {
                open_notification(state, &n, actions);
                ui.close();
            }
        }
        for n in data.items.iter().take(40) {
            let (icon, text) = notification_text(state, n);
            if row(ui, state, n, icon, &text) {
                if !n.read {
                    client.send(Command::MarkNotificationsRead { ids: vec![n.id] });
                }
                open_notification(state, n, actions);
                ui.close();
            }
        }
    });
    // Steam's panel does not have this one.
    if data.unread > 0 && ui.vertical_centered(|ui| s::button_sized(ui, t!("Mark all as read"), s::Look::Bare, 28.0, 12.0, 0.0)).inner.clicked() {
        client.send(Command::MarkNotificationsRead { ids: vec![] });
    }
}

/// One notification, 70 points high. Steam names its kind in the first line;
/// Aurora's sentences say that already, so here it has the glyph and the age.
fn row(ui: &mut Ui, state: &client::State, n: &model::Notification, icon: &str, text: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 70.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, text));
    if !ui.is_rect_visible(rect) {
        return false;
    }
    let k = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.1);
    let square = CornerRadius::ZERO;
    ui.painter().rect_filled(rect, square, w::mix(Color32::from_black_alpha(51), hex(0x474f5c), k));
    let picture = Rect::from_center_size(pos2(rect.left() + 32.0, rect.center().y), Vec2::splat(44.0));
    if !notification_cover(ui, state, n, picture, square) {
        ui.painter().rect_filled(picture, square, s::MENU);
        ui.painter().text(picture.center(), egui::Align2::CENTER_CENTER, icon, w::font(20.0), s::TEXT_DIM);
    }
    let left = picture.right() + 14.0;
    let color = if n.read { s::TEXT_DIM } else { s::TEXT };
    let mut job = egui::text::LayoutJob::simple(text.to_owned(), w::font(14.0), color, rect.right() - 24.0 - left);
    job.wrap.max_rows = 2;
    job.wrap.overflow_character = Some('…');
    let p = ui.painter();
    let words = p.layout_job(job);
    let aged = n.time > 0;
    let top = rect.center().y - (words.size().y + if aged { 16.0 } else { 0.0 }) / 2.0;
    if aged {
        p.text(pos2(left + 6.5, top + 7.0), egui::Align2::CENTER_CENTER, icon, w::font(13.0), s::TEXT_DIM);
        s::line(p, pos2(left + 19.0, top + 7.0), Align::Min, &ui::ago(n.time), w::font(11.0), s::TEXT_DEAD);
    }
    p.galley(pos2(left, top + if aged { 16.0 } else { 0.0 }), words, color);
    if !n.read {
        p.circle_filled(pos2(rect.right() - 12.0, rect.center().y), 4.0, s::BLUE);
    }
    s::focus(ui, &resp, rect.shrink(3.0), square);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// What the panel says while there is nothing in it.
fn empty(ui: &mut Ui) {
    egui::Frame::new().inner_margin(20).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.spacing_mut().item_spacing.y = 15.0;
            ui.label(w::text(t!("You have no new notifications at this time."), 12.0, s::TEXT));
            let more = t!("This is where you'll be able to see Steam notifications regarding your Wishlist, Friends, Games, Inventory, and more.");
            ui.label(w::text(more, 12.0, hex(0xb8bcbf)));
        });
    });
}

/// The boxes that slide in at the bottom right.
pub fn toasts(_app: &mut SteamApp, _ctx: &egui::Context, _keyboard_inset: f32) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_is_as_wide_as_steams_and_its_rows_are_70_high() {
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        Theme { widget_style: ui::WidgetStyle::Steam, ..Theme::nevko() }.apply(&ctx);
        let client = client::Client::from_sender(tokio::sync::mpsc::unbounded_channel().0);
        let data = model::Notifications { items: vec![model::Notification { kind: 6, time: 1, ..Default::default() }], unread: 1, pending_gifts: 2, ..Default::default() };
        let mut state = client::State::default();
        state.steam_id = 1;
        // egui measures a new popup in the first frame and shows it in the next.
        for (i, data) in [&data, &data, &model::Notifications::default()].into_iter().enumerate() {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(1268.0, 1384.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), time: Some(i as f64), ..Default::default() }, |ui| {
                let bell = ui.interact(Rect::from_min_max(pos2(907.0, 7.0), pos2(955.0, 30.0)), ui.scope_id().with("bell"), Sense::click());
                egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&bell));
                s::panel_under(&bell, 300.0, |ui| {
                    heading(ui);
                    list(ui, &state, &client, data, &mut Vec::new());
                });
            });
            out.textures_delta.clear();
            let rects = |fill: Color32| out.shapes.iter().filter_map(move |s| match &s.shape { egui::Shape::Rect(r) if r.fill == fill => Some(r.rect), _ => None }).collect::<Vec<_>>();
            if i == 1 {
                let frame = rects(s::DIALOG)[0];
                assert_eq!((frame.left(), frame.right(), frame.top()), (655.0, 955.0, 30.0), "with its border");
                let rows = rects(Color32::from_black_alpha(51));
                assert_eq!(rows.iter().map(Rect::height).collect::<Vec<_>>(), [70.0, 70.0], "the gifts and the sale");
                assert_eq!(rows[0].top(), 88.0);
            } else if i == 2 {
                assert!(rects(Color32::from_black_alpha(51)).is_empty());
            }
        }
    }
}
