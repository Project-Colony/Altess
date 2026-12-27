//! The Points Shop in the Steam interface: a child module of
//! `builtin::store::points`, which asks for the items. The front has a row of
//! each kind, a kind has a page of its own. An item leads to Steam's page,
//! where the points are spent.

use super::{Load, Shared, Shelf, Store, class, kind_name};
use crate::steam::web_parts as parts;
use crate::steam::web_style as web;
use egui::{Align, Color32, CornerRadius, Rect, Sense, Shape, Stroke, Ui, Vec2, pos2, vec2};
use extensions::Ctx;
use i18n::t;
use std::sync::Arc;
use store::points::{RewardItem, RewardPage};
use ui::steam_style::{self as s, hex};
use ui::{Theme, widgets as w};

/// The column at the left, and where the rows begin.
const SIDE: f32 = 266.5;
const LEFT: f32 = 296.5;
/// Text of this shop, and the blue of what is chosen.
const TEXT: Color32 = hex(0xc5cbd8);
const BLUE: Color32 = hex(0x1999ff);
const CARD: Vec2 = Vec2::new(168.0, 256.0);

/// The rows of the front: what is asked for with the kinds of each.
fn rows() -> [(u32, &'static str, &'static str); 9] {
    [
        (class::BACKGROUND, t!("Profile backgrounds"), t!("Give your profile a background of its own.")),
        (class::STARTUP_MOVIE, t!("Startup movies"), t!("Choose what plays when Steam Deck or Big Picture starts.")),
        (class::PROFILE, t!("Game profiles"), t!("A whole profile in the style of a game.")),
        (class::AVATAR, t!("Animated avatars"), t!("Move with your picture.")),
        (class::AVATAR_FRAME, t!("Avatar frames"), t!("Put a frame around your picture.")),
        (class::MINI_BACKGROUND, t!("Mini-profile backgrounds"), t!("Shown when friends point at your name.")),
        (class::STICKER, t!("Animated stickers"), t!("Send them in a chat.")),
        (class::EMOTICON, t!("Emoticons"), t!("Use them in chats, in comments and on your profile.")),
        (class::KEYBOARD, t!("Keyboards"), t!("A new look for the keyboard on the screen.")),
    ]
}

/// The list at the left, in Steam's order.
fn menu() -> [(&'static str, Vec<(Shelf, &'static str)>); 4] {
    [
        (t!("Featured"), vec![(Shelf::Featured, t!("Featured")), (Shelf::YourGames, t!("Items from your games"))]),
        (t!("Interface"), vec![(Shelf::Kind(class::KEYBOARD), t!("Keyboards")), (Shelf::Kind(class::STARTUP_MOVIE), t!("Startup movies"))]),
        (
            t!("Profile"),
            vec![
                (Shelf::Kind(class::AVATAR), t!("Animated avatars")),
                (Shelf::Kind(class::AVATAR_FRAME), t!("Avatar frames")),
                (Shelf::Kind(class::BACKGROUND), t!("Backgrounds")),
                (Shelf::Kind(class::MINI_BACKGROUND), t!("Mini-profile backgrounds")),
                (Shelf::Kind(class::PROFILE), t!("Game profiles")),
            ],
        ),
        (
            t!("Chat"),
            vec![(Shelf::Kind(class::STICKER), t!("Animated stickers")), (Shelf::Kind(class::CHAT_EFFECT), t!("Chat effects")), (Shelf::Kind(class::EMOTICON), t!("Emoticons"))],
        ),
    ]
}

/// The first items of each kind, for the front.
#[derive(Default)]
pub(super) struct Front {
    rows: Vec<Shared<Arc<RewardPage>>>,
    /// The first card of each row.
    at: [usize; 9],
}

fn ready(slot: &Shared<Arc<RewardPage>>) -> Option<Result<Arc<RewardPage>, String>> {
    match &*slot.lock().unwrap() {
        Load::Loading => None,
        Load::Ready(p) => Some(Ok(p.clone())),
        Load::Failed(e) => Some(Err(e.clone())),
    }
}

impl Store {
    pub(in super::super) fn steam_points(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        let from = ui.cursor().min;
        let wide = ui.available_width();
        // Blue light at the top, the dark ground below.
        ui.painter().rect_filled(ui.clip_rect().with_min_y(from.y), CornerRadius::ZERO, hex(0x161a1f));
        let sky = Rect::from_min_size(from, vec2(wide, 1200.0));
        ui.painter().add(s::shaded(sky, 16, 16, 0.0, |at| {
            let (x, y) = ((at.x - sky.center().x) / (wide * 0.64), (at.y - from.y - 150.0) / 1024.0);
            w::mix(hex(0x213d68), hex(0x161a1f), (x * x + y * y).sqrt().min(1.0))
        }));
        if !self.points.balance_asked && ctx.state.steam_id != 0 {
            self.points.balance_asked = true;
            ctx.send(client::Command::LoadPointsBalance);
        }
        self.points_head(ui, ctx);
        let top = from.y + 234.0;
        self.points_menu(ui, pos2(from.x, from.y + 188.0));
        let main = Rect::from_min_max(pos2(from.x + LEFT, top + 20.0), pos2(from.x + wide - 12.0, f32::INFINITY));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(main));
        child.spacing_mut().item_spacing = Vec2::ZERO;
        if self.points.shelf == Shelf::Featured {
            self.points_front(&mut child, t);
        } else {
            self.points_shelf(&mut child, t, ctx);
        }
        let bottom = child.min_rect().bottom().max(from.y + 900.0);
        ui.allocate_rect(Rect::from_min_max(from, pos2(from.x + wide, bottom)), Sense::hover());
    }

    /// The name of the shop and what it is for; the points of the account.
    fn points_head(&mut self, ui: &mut Ui, ctx: &Ctx) {
        let from = ui.cursor().min;
        let wide = ui.available_width();
        let p = ui.painter().clone();
        let x = from.x + (wide * 0.4825).min(604.0);
        // Steam has drawings of its own at the left. Three items stand there, of
        // kinds that have a picture Aurora can read.
        let shown = |i: &&RewardItem| !i.image.is_empty() && (video::avif::supported() || !i.image.ends_with(".avif"));
        let items = self.points.front.rows.iter().filter_map(|r| ready(r)?.ok()).filter_map(|p| p.items.iter().find(shown).cloned()).take(3);
        for (i, item) in items.enumerate() {
            let slot = Rect::from_center_size(pos2(x - 238.0 + 88.0 * i as f32, from.y + 112.0), Vec2::splat(80.0));
            w::paint_contain(ui, slot, &item.image, egui::Align2::CENTER_CENTER);
        }
        let shade = |text: &str, size: f32, y: f32, color: Color32| s::galley(&p, pos2(x, from.y + y), Align::Min, web::cut(&p, text, w::font_bold(size), color, wide - (x - from.x) - 20.0), color);
        shade(&t!("Points Shop|steam").to_uppercase(), 32.0, 69.0, hex(0xa3c4ea));
        shade(t!("Buy games to earn points"), 16.0, 104.0, hex(0xb4cfee));
        shade(t!("Personalize your Steam presence with Points Shop items"), 16.0, 127.0, hex(0xa3c4ea));
        let label = t!("How do points work|button");
        let button = Rect::from_min_size(pos2(x, from.y + 148.5), vec2(p.layout_no_wrap(label.to_owned(), w::font(12.0), TEXT).size().x + 20.0, 31.0));
        let resp = web::spot(ui, "points-how", button, label);
        let k = web::over(ui, &resp);
        p.rect_filled(button, CornerRadius::same(3), hex(0x78a9e2).gamma_multiply(0.8 * k));
        parts::frame(&p, button, hex(0x78a9e2), 3);
        s::line(&p, button.center(), Align::Center, label, w::font(12.0), w::mix(hex(0x78a9e2), Color32::WHITE, k));
        if resp.clicked() {
            crate::links::open_http("https://store.steampowered.com/points/howitworks");
        }
        if let Some(points) = ctx.state.points_balance {
            let text = t!("Your balance: {n}", n = web::count(points));
            s::line(&p, pos2(button.right() + 16.0, button.center().y), Align::Min, &text, w::font_medium(14.0), hex(0xd7e9f1));
        }
        ui.add_space(188.0);
    }

    /// The column with every kind of item.
    fn points_menu(&mut self, ui: &mut Ui, min: egui::Pos2) {
        let menu = menu();
        let high = menu.iter().map(|(_, e)| 46.0 + 29.0 * e.len() as f32).sum::<f32>() + 52.0;
        let rect = Rect::from_min_size(min, vec2(SIDE, high.round()));
        let p = ui.painter().clone();
        p.rect_filled(rect, CornerRadius::same(2), hex(0x20232e));
        let mut y = min.y;
        for (title, entries) in menu {
            s::line(&p, pos2(min.x + 20.0, y + 30.0), Align::Min, &title.to_uppercase(), w::font_bold(14.0), BLUE);
            y += 41.0;
            for (shelf, label) in entries {
                let row = Rect::from_min_size(pos2(min.x, y), vec2(SIDE, 29.0));
                let resp = web::spot(ui, ("points", label), row, label);
                let on = self.points.shelf == shelf;
                let k = web::over(ui, &resp);
                p.rect_filled(row, CornerRadius::ZERO, Color32::from_white_alpha((12.0 * k) as u8));
                s::line(&p, pos2(min.x + 30.0, row.center().y), Align::Min, label, w::font(12.0), if on { Color32::WHITE } else { w::mix(TEXT, Color32::WHITE, k) });
                if resp.clicked() {
                    self.points.shelf = shelf;
                }
                y += 29.0;
            }
            y += 5.0;
        }
        if web::link_at(ui, "points-faq", pos2(min.x + 30.0, y + 26.0), t!("How do points work?"), w::font(12.0), TEXT).clicked() {
            crate::links::open_http("https://store.steampowered.com/points/howitworks");
        }
    }

    /// A row of each kind with arrows, as Steam's front has them under its events.
    fn points_front(&mut self, ui: &mut Ui, t: &Theme) {
        if self.points.front.rows.is_empty() {
            for (kind, ..) in rows() {
                let api = self.api.clone();
                let slot = self.fetch(async move { api.reward_items(&[kind], &[], None, 15).await.map(Arc::new) });
                self.points.front.rows.push(slot);
            }
        }
        let mut open = None;
        let pages: Vec<_> = self.points.front.rows.iter().map(ready).collect();
        if let Some(Some(Err(e))) = pages.iter().find(|p| matches!(p, Some(Err(_)))).filter(|_| pages.iter().all(|p| matches!(p, Some(Err(_))))) {
            web::paragraph(ui, t!("The Points Shop didn't load"), w::font_bold(18.0), 28.0, TEXT, 0);
            web::paragraph(ui, &i18n::tr_dyn(e), w::font(13.0), 20.0, web::GREY, 0);
            ui.add_space(12.0);
            if web::button(ui, t!("Try again"), web::Look::Tint).clicked() {
                self.points.front.rows.clear();
            }
            return;
        }
        for (i, ((kind, title, under), page)) in rows().into_iter().zip(pages).enumerate() {
            let page = match page {
                Some(Ok(page)) if !page.items.is_empty() => page,
                Some(_) => continue,
                None => {
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 341.0), Sense::hover());
                    for c in 0..((rect.width() + 10.0) / (CARD.x + 10.0)) as usize {
                        w::skeleton(ui, t, Rect::from_min_size(rect.min + vec2(178.0 * c as f32, 69.0), CARD), CornerRadius::same(5));
                    }
                    continue;
                }
            };
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 69.0), Sense::hover());
            let p = ui.painter().clone();
            let y = head.top() + 16.0;
            let name = s::capitals(&p, title, w::font_bold(13.5), 1.0, TEXT);
            let end = s::galley(&p, pos2(head.left(), y), Align::Min, name, TEXT).right();
            if see_all(ui, i, pos2(end + 8.0, y), page.total) {
                open = Some(Shelf::Kind(kind));
            }
            let count = p.layout_no_wrap(t!("See all ({n})", n = web::count(page.total)), w::font(12.0), TEXT).size().x + 14.0;
            let arrows = head.right() - 46.0;
            p.hline(end + 16.0 + count..=arrows - 10.0, y, Stroke::new(1.0, hex(0x5b6266)));
            s::galley(&p, pos2(head.left(), head.top() + 45.0), Align::Min, web::cut(&p, under, s::font_light(13.0), TEXT, head.width()), TEXT);
            // Whole cards only.
            let fit = ((ui.available_width() + 10.0) / (CARD.x + 10.0)).floor().max(1.0) as usize;
            let last = page.items.len().saturating_sub(fit);
            let at = &mut self.points.front.at[i];
            *at = (*at).min(last);
            for (forward, x) in [(false, arrows + 8.0), (true, arrows + 34.0)] {
                let on = if forward { *at < last } else { *at > 0 };
                let resp = web::spot(ui, ("points-step", i, forward), Rect::from_center_size(pos2(x, y), vec2(24.0, 30.0)), if forward { t!("Next") } else { t!("Previous") });
                let sign = |v: f32| x + if forward { v } else { -v };
                p.add(Shape::line(vec![pos2(sign(-4.0), y - 10.0), pos2(sign(5.0), y), pos2(sign(-4.0), y + 10.0)], Stroke::new(2.0, Color32::WHITE.gamma_multiply(if on { 1.0 } else { 0.35 }))));
                if resp.clicked() && on {
                    *at = if forward { (*at + fit).min(last) } else { at.saturating_sub(fit) };
                }
            }
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), CARD.y + 52.0), Sense::hover());
            if ui.is_rect_visible(line) {
                for (c, item) in page.items.iter().skip(*at).take(fit).enumerate() {
                    card(ui, t, ("points-row", i, c), Rect::from_min_size(line.min + vec2(178.0 * c as f32, 0.0), CARD), item);
                }
            }
        }
        if let Some(shelf) = open {
            self.points.shelf = shelf;
        }
    }

    /// One kind, or the items of one or all of the account's games.
    fn points_shelf(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        let nothing = self.points_load(ctx);
        let title = match self.points.shelf {
            Shelf::Game(id) => ctx.state.app_name(id).map(str::to_owned).unwrap_or_default(),
            shelf => menu().iter().flat_map(|m| m.1.iter()).find(|e| e.0 == shelf).map_or("", |e| e.1).to_owned(),
        };
        let pages: Vec<_> = self.points.pages.iter().map(ready).collect();
        let total = pages.iter().find_map(|p| p.as_ref()?.as_ref().ok()).map_or(0, |p| p.total);
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 69.0), Sense::hover());
        s::line(ui.painter(), pos2(head.left(), head.top() + 22.0), Align::Min, &title, w::font_bold(28.0), TEXT);
        if total > 0 {
            s::line(ui.painter(), pos2(head.left(), head.top() + 51.0), Align::Min, &t!("{n} items", n = web::count(total)), s::font_light(13.0), TEXT);
        }
        let items: Vec<&RewardItem> = pages.iter().filter_map(|p| p.as_ref()?.as_ref().ok()).flat_map(|p| p.items.iter()).collect();
        let why = match pages.first() {
            _ if nothing => Some(t!("Sign in to browse Points Shop items from games you own.").to_owned()),
            Some(Some(Err(e))) => Some(i18n::tr_dyn(e)),
            Some(Some(Ok(_))) if items.is_empty() => Some(t!("Steam has no items of this kind right now.").to_owned()),
            _ => None,
        };
        if let Some(why) = why {
            web::paragraph(ui, &why, w::font(14.0), 22.0, web::GREY, 0);
            ui.add_space(12.0);
            if !nothing && web::button(ui, t!("Try again"), web::Look::Tint).clicked() {
                self.points.key = None;
            }
            return;
        }
        let fit = ((ui.available_width() + 10.0) / (CARD.x + 10.0)).floor().max(1.0) as usize;
        for (r, row) in items.chunks(fit).enumerate() {
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), CARD.y + 10.0), Sense::hover());
            if !ui.is_rect_visible(line.expand(200.0)) {
                continue;
            }
            for (c, item) in row.iter().enumerate() {
                card(ui, t, ("points-item", r, c), Rect::from_min_size(line.min + vec2(178.0 * c as f32, 0.0), CARD), item);
            }
        }
        match pages.last() {
            Some(None) => w::loading(ui, t, t!("Loading…")),
            // The next ones come as the end comes near.
            Some(Some(Ok(p))) if p.next.is_some() && ui.cursor().top() < ui.clip_rect().bottom() + 400.0 => self.points_more(p.next.clone()),
            _ => {}
        }
    }
}

/// The grey button "See all (92)" beside the name of a row.
fn see_all(ui: &Ui, i: usize, at: egui::Pos2, total: u64) -> bool {
    let label = t!("See all ({n})", n = web::count(total));
    let text = ui.painter().layout_no_wrap(label.clone(), s::font_light(12.0), Color32::PLACEHOLDER);
    let rect = Rect::from_min_size(pos2(at.x, at.y - 11.0), vec2(text.size().x + 14.0, 22.0));
    let resp = web::spot(ui, ("points-all", i), rect, &label);
    ui.painter().rect_filled(rect, CornerRadius::same(3), w::mix(hex(0x474e58), hex(0x67707b), web::over(ui, &resp)));
    s::galley(ui.painter(), rect.center(), Align::Center, text, TEXT);
    resp.clicked()
}

/// An item: its picture, name, kind and what it costs.
fn card(ui: &mut Ui, t: &Theme, id: impl std::hash::Hash + std::fmt::Debug, rect: Rect, item: &RewardItem) {
    let resp = web::spot(ui, id, rect, &item.name);
    let k = web::over(ui, &resp);
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(5), w::mix(hex(0x233a5e), hex(0x35588c), k).gamma_multiply(0.8));
    let picture = Rect::from_min_size(rect.min, vec2(CARD.x, 173.5));
    p.add(s::shaded(picture.shrink(1.0), 6, 6, 0.0, |at| {
        let v = ((at.x - picture.left()) / picture.width() + (at.y - picture.top()) / picture.height()) / 2.0;
        hex(0x527deb).gamma_multiply(0.3 * ((v - 0.5) * 2.0).max(0.0))
    }));
    // What covers the whole picture on a profile covers the card too.
    let full = matches!(item.class, class::PROFILE | class::STARTUP_MOVIE | class::KEYBOARD);
    let inner = if full { picture } else { Rect::from_center_size(picture.center(), Vec2::splat(if item.class == class::EMOTICON { 54.0 } else { 118.0 })) };
    let shown = if full { w::paint_cover(ui, inner, &item.image, CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }) } else { w::paint_contain(ui, inner, &item.image, egui::Align2::CENTER_CENTER) };
    // The pictures of startup movies are AV1 files, which Aurora reads with ffmpeg only.
    if !shown && item.image.ends_with(".avif") {
        s::play_glyph(&p, Rect::from_center_size(picture.center(), Vec2::splat(34.0)), hex(0x5f87b0));
    } else if !shown && !item.image.is_empty() {
        w::skeleton(ui, t, inner, CornerRadius::same(2));
    }
    let left = rect.left() + 12.0;
    let y = picture.bottom();
    let name = s::cut_job(&p, egui::text::LayoutJob::single_section(item.name.to_uppercase(), egui::TextFormat { extra_letter_spacing: 1.0, ..egui::TextFormat::simple(w::font_medium(10.5), TEXT) }), CARD.x - 24.0);
    s::galley(&p, pos2(left, y + 17.5), Align::Min, name, TEXT);
    // A small sign for its kind.
    let sign = Rect::from_center_size(pos2(left + 8.0, y + 38.5), vec2(15.0, 11.0));
    parts::frame(&p, sign, hex(0x8f98a0), 1);
    p.rect_filled(sign.shrink(3.0), CornerRadius::ZERO, hex(0x5b6677));
    let kind = s::cut_job(&p, egui::text::LayoutJob::single_section(kind_name(item.class).to_owned(), egui::TextFormat { extra_letter_spacing: 1.0, ..egui::TextFormat::simple(w::font(9.5), TEXT) }), CARD.x - 46.0);
    s::galley(&p, pos2(left + 22.0, y + 38.5), Align::Min, kind, TEXT);
    let cost = s::line(&p, pos2(rect.right() - 8.0, rect.bottom() - 15.0), Align::Max, &web::count(item.cost), w::font(12.0), hex(0xd7e9f1));
    let coin = pos2(cost.left() - 11.0, rect.bottom() - 15.0);
    p.circle_filled(coin, 7.5, hex(0x8fb4d8));
    p.circle_filled(coin, 5.5, hex(0xc3d9ee));
    p.circle_filled(coin, 2.5, hex(0x5f87b0));
    let resp = if item.description.is_empty() { resp } else { resp.on_hover_text(&item.description) };
    if resp.clicked() {
        crate::links::open_http(&format!("https://store.steampowered.com/points/shop/app/{}", item.app_id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_of_the_front_has_an_entry_at_the_left() {
        let kinds: Vec<Shelf> = menu().into_iter().flat_map(|m| m.1).map(|e| e.0).collect();
        for (kind, ..) in rows() {
            assert!(kinds.contains(&Shelf::Kind(kind)), "{kind}");
        }
        assert_eq!(rows().len(), Front::default().at.len());
    }

    #[test]
    fn an_item_is_a_card_of_168_by_256() {
        let item = RewardItem { name: "Snow".into(), cost: 1000, class: class::EMOTICON, ..Default::default() };
        let rect = Rect::from_min_size(pos2(10.0, 10.0), CARD);
        let found = web::painted(|ui| {
            card(ui, &Theme::nevko(), "item", rect, &item);
        });
        assert!(found.iter().any(|f| f.0 == rect && f.1 != Color32::TRANSPARENT));
    }
}
