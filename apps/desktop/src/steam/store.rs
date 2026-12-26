//! The store in the Steam interface: a child module of `builtin::store`, so
//! that its views reach the state and the requests of the store. The pages of
//! the discovery queue and of the Points Shop keep Aurora's own form.

use super::*;
use crate::steam::glyphs;
use crate::steam::web_style::{self as web, Look, Mark};
use egui::{Id, Pos2, Response, Vec2};
use ui::steam_style::{self as s, hex};

#[path = "store_bar.rs"]
mod bar;
#[path = "store_cart.rs"]
mod cart;
#[path = "store_game.rs"]
mod game;
#[path = "store_home.rs"]
mod home;
#[path = "store_lists.rs"]
mod lists;

pub(super) use bar::field;

/// What the views remember between frames. It is the field `steam` of [`Store`].
#[derive(Default)]
pub(super) struct State {
    bar: bar::State,
    lists: lists::State,
    game: game::State,
    /// The games on the wishlist, read once per frame.
    wished: HashSet<AppId>,
}

impl State {
    /// Another page of the store opens: the panel of the bar goes.
    pub(super) fn close_menu(&mut self) {
        self.bar = Default::default();
    }
}

/// The widest a page gets, and the front page, whose arrows stand beside it.
const WIDE: f32 = 1200.0;
const FRONT: f32 = 1152.0;

impl Store {
    /// The whole page inside its scroll area. `false`: another theme.
    pub(super) fn steam_page(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) -> bool {
        if !ui::steam(t) {
            return false;
        }
        self.steam.wished = self.wishlist_entries(ctx).unwrap_or_default().into_iter().map(|w| w.0).collect();
        let top = ui.cursor().top();
        let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing);
        self.steam_bar(ui, t, ctx);
        match self.view.clone() {
            View::Home => self.steam_home(ui),
            View::App(id) => match if self.allowed.contains(&id) { Some(false) } else { self.gated(id) } {
                Some(false) => self.app_page(ui, t, ctx, id),
                gate => {
                    ui.spacing_mut().item_spacing = spacing;
                    match gate {
                        Some(_) => self.mature_gate(ui, t, id),
                        None => w::loading(ui, t, t!("Loading game…")),
                    }
                }
            },
            View::Discovery(pos) => {
                ui.add_space(8.0);
                ui.spacing_mut().item_spacing = spacing;
                self.discovery_page(ui, t, ctx, pos);
            }
            View::Points => {
                ui.add_space(20.0);
                w::centered(ui, WIDE, 26.0, |ui| self.points_page(ui, t, ctx));
            }
            View::Section(id) => self.steam_section(ui, t, &id),
            View::Search(_) | View::Creator(..) => self.steam_results(ui),
            View::Browse => self.browse_page(ui, t, ctx),
            View::Wishlist => self.steam_wishlist(ui, t, ctx),
            View::Cart => self.steam_cart(ui, t, ctx),
        }
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        // The links stand at the end of the window when the page is short. One point
        // more than it holds: without a scroll bar the middle would lie elsewhere.
        let room = ui.clip_rect().height() - 281.0 - (ui.cursor().top() - top);
        ui.add_space(room.max(60.0));
        web::footer(ui, Some(hex(0x111b25)));
        true
    }

    fn steam_mark(&self, id: AppId) -> Mark {
        if self.owned.contains(&id) {
            Mark::Owned
        } else if self.steam.wished.contains(&id) {
            Mark::Wished
        } else {
            Mark::None
        }
    }

    /// The suggestions under the search field, with the marks of the account.
    pub(super) fn steam_suggestions(&mut self, ctx: &egui::Context, field: Rect, items: &[Item], loading: bool) -> (Option<usize>, bool) {
        let marked: Vec<(Item, Mark)> = items.iter().map(|i| (i.clone(), self.steam_mark(i.app_id))).collect();
        bar::suggestions(ctx, field, &marked, loading, &mut self.suggest.sel)
    }

    /// A card of the front page. A click opens the game.
    fn steam_card(&mut self, ui: &mut Ui, id: impl std::hash::Hash + std::fmt::Debug, rect: Rect, item: &Item) {
        if self.safe(item.app_id).is_none() {
            // Its content is not known yet: no picture before that.
            ui.painter().rect_filled(rect.with_max_y(rect.bottom() - 28.0), web::SQUARE, hex(0x16283a));
            return;
        }
        let pictures = [item.large.as_deref().unwrap_or(&item.header), item.header.as_str()];
        let (resp, picture) = web::card(ui, id, rect, &item.name, &pictures, &item.price, self.steam_mark(item.app_id));
        self.micro(ui, item.app_id, picture, web::SQUARE, resp.hovered());
        if resp.clicked() {
            self.open(View::App(item.app_id));
        }
    }

    /// Rows of `columns` cards, 12 apart.
    fn steam_grid(&mut self, ui: &mut Ui, id: &str, items: &[Item], columns: usize) {
        let size = card_size(ui.available_width(), columns);
        for (r, row) in items.chunks(columns).enumerate() {
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), size.y + 12.0), Sense::hover());
            if !ui.is_rect_visible(line) {
                continue;
            }
            for (i, item) in row.iter().enumerate() {
                let rect = Rect::from_min_size(line.min + vec2(i as f32 * (size.x + 12.0), 0.0), size);
                self.steam_card(ui, (id, r, i), rect, item);
            }
        }
    }
}

/// `columns` cards side by side in `width`, 12 apart.
fn card_size(width: f32, columns: usize) -> Vec2 {
    let wide = ((width - 12.0 * (columns as f32 - 1.0)) / columns as f32).floor();
    vec2(wide, web::card_height(wide))
}

/// Text in the middle of an empty page.
fn note(ui: &mut Ui, title: &str, body: &str) {
    ui.add_space(60.0);
    for (text, font, color) in [(title, w::font(20.0), Color32::WHITE), (body, w::font(14.0), web::GREY)] {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        s::galley(ui.painter(), rect.center(), Align::Center, web::cut(ui.painter(), text, font, color, rect.width()), color);
    }
    ui.add_space(40.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_have_the_sizes_of_the_front_page() {
        assert_eq!(card_size(FRONT, 4), vec2(279.0, 188.0));
        // In a panel, which takes 16 at each side.
        assert_eq!(card_size(FRONT - 32.0, 3), vec2(365.0, 237.0));
        assert_eq!(card_size(FRONT - 32.0, 5), vec2(214.0, 151.0));
    }
}
