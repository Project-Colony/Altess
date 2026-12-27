//! The cart: its lines at the left, the way to the payment at the right.
//! Steam takes the payment on its own page only.

use super::*;
use super::more::CartAct;

/// The box at the right with the button to the payment.
const SIDE: f32 = 316.0;

impl Store {
    pub(super) fn steam_cart(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        web::glow(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 300.0)), true);
        w::centered(ui, WIDE, 26.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(28.0);
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
            s::line(ui.painter(), head.left_top() + vec2(0.0, 20.0), Align::Min, t!("Your cart|steam"), w::font(26.0), Color32::WHITE);
            self.cart_page(ui, t, ctx);
        });
    }

    /// The lines of the cart, once `cart_page` has them. `names`: package, name, picture and game.
    pub(in super::super) fn steam_cart_lines(&mut self, ui: &mut Ui, ctx: &mut Ctx, lines: &[model::CartLine], names: &[(u32, String, String, AppId)]) {
        let all = ui.available_rect_before_wrap();
        let mut acts = Vec::new();
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(all.with_max_x(all.right() - SIDE - 16.0)).layout(Layout::top_down(Align::Min)));
        left.spacing_mut().item_spacing = Vec2::ZERO;
        for line in lines {
            let known = names.iter().find(|n| n.0 == line.package_id);
            let app = known.map_or(0, |n| n.3);
            // One copy goes to the account: not when it has the game or another line is that copy.
            let taken = lines.iter().any(|l| l.package_id == line.package_id && l.line_item_id != line.line_item_id && !l.is_gift);
            let mine = !(taken || app != 0 && self.owned.contains(&app));
            let (name, picture) = known.map_or(("", ""), |n| (n.1.as_str(), n.2.as_str()));
            if let Some(act) = cart_line(&mut left, ctx.state, line, name, picture, mine) {
                acts.push((act, app, line.package_id, name.to_owned()));
            }
            left.add_space(8.0);
        }
        // The other way to pay takes a line of its own, where there are two.
        let other = if crate::links::in_window() { 26.0 } else { 0.0 };
        let side = Rect::from_min_size(pos2(all.right() - SIDE, all.top()), vec2(SIDE, 150.0 + other));
        let p = ui.painter();
        p.rect_filled(side, CornerRadius::same(2), web::ROW);
        s::line(p, side.min + vec2(16.0, 25.0), Align::Min, &t!("{n} item(s) in your cart", n = lines.len()), w::font_medium(14.0), Color32::WHITE);
        let help = p.layout(t!("Payment happens on Steam's checkout page. Your cart is already there.").to_owned(), w::font(12.0), web::GREY, SIDE - 32.0);
        p.galley(side.min + vec2(16.0, 44.0), help, web::GREY);
        let button = Rect::from_min_max(pos2(side.left() + 16.0, side.bottom() - 52.0 - other), side.max - vec2(16.0, 16.0 + other));
        if web::button_at(ui, "checkout", button, t!("Continue to payment"), Look::Main).clicked() {
            crate::links::open_http(super::more::CART);
        }
        if other > 0.0 && web::link_at(ui, "browser", button.left_bottom() + vec2(0.0, 21.0), t!("Pay in the browser instead"), w::font(12.0), web::LINK).clicked() {
            crate::links::open_in_browser(super::more::CART);
        }
        let on = Rect::from_min_size(pos2(side.left(), side.bottom() + 10.0), vec2(SIDE, 32.0));
        if web::button_at(ui, "shop", on, t!("Continue shopping"), Look::Tint).clicked() {
            self.open(View::Home);
        }
        for (act, app, package, name) in acts {
            self.cart_act(ctx, act, app, package, &name);
        }
        ui.allocate_rect(all.with_max_y(left.min_rect().bottom().max(on.bottom())), Sense::hover());
    }
}

/// One line: picture, name, whom it is for, price, and the links to add or remove.
fn cart_line(ui: &mut Ui, state: &client::State, line: &model::CartLine, name: &str, picture: &str, mine: bool) -> Option<CartAct> {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 118.0), Sense::hover());
    let mut act = None;
    ui.painter().rect_filled(row, CornerRadius::same(2), web::ROW);
    let slot = Rect::from_min_size(row.min + vec2(16.0, 16.0), vec2(184.0, 86.0));
    if !w::paint_cover(ui, slot, picture, web::SQUARE) {
        ui.painter().rect_filled(slot, web::SQUARE, hex(0x0f1a26));
    }
    let (left, right) = (slot.right() + 16.0, row.right() - 16.0);
    let p = ui.painter();
    s::galley(p, pos2(left, row.top() + 26.0), Align::Min, web::cut(p, name, w::font(16.0), Color32::WHITE, right - left - 110.0), Color32::WHITE);
    s::line(p, pos2(right, row.top() + 26.0), Align::Max, &line.price, w::font_medium(14.0), Color32::WHITE);

    let current = if line.is_gift { t!("This is a gift") } else { t!("For my account") };
    let text = web::cut(p, current, w::font(12.0), web::LINK, 200.0);
    let drop = Rect::from_min_size(pos2(left, row.bottom() - 40.0), vec2((text.size().x + 44.0).round(), 24.0));
    let resp = web::spot(ui, ("for", line.line_item_id), drop, current);
    ui.painter().rect_filled(drop, web::SQUARE, w::mix(web::TINT, hex(0x2f5d7c), web::over(ui, &resp)));
    s::galley(ui.painter(), drop.left_center() + vec2(8.0, 0.0), Align::Min, text, web::LINK);
    s::arrow_down(ui.painter(), pos2(drop.right() - 13.0, drop.center().y), Color32::WHITE);
    let list = s::List { fill: hex(0x2b4a5f), pad: [0, 0], row: 24.0, indent: 8.0, text: 12.0 };
    s::drop_list(&resp, list, |ui| {
        let own = ui.add_enabled_ui(mine || !line.is_gift, |ui| s::drop_row(ui, list, t!("For my account"), !line.is_gift)).inner;
        if own.clicked() && line.is_gift {
            act = Some(CartAct::SetGift(line.line_item_id, false));
            ui.close();
        }
        if s::drop_row(ui, list, t!("This is a gift"), line.is_gift).clicked() && !line.is_gift {
            act = Some(CartAct::SetGift(line.line_item_id, true));
            ui.close();
        }
    });
    if line.is_gift {
        let to = line.gift_to.map(|account| state.steam_id & 0xFFFF_FFFF_0000_0000 | u64::from(account));
        let words = to.map_or_else(|| t!("Choose a friend…").to_owned(), |to| t!("For {name}", name = state.persona(to).name));
        if web::link_at(ui, ("friend", line.line_item_id), pos2(drop.right() + 14.0, drop.center().y), &words, w::font(12.0), web::LINK).clicked() {
            act = Some(CartAct::ChooseFriend(line.line_item_id, to));
        }
    }
    let wide = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), w::font(12.0), web::GREY).size().x;
    let (add, gone) = (t!("Add"), t!("Remove"));
    let x = right - wide(gone);
    if web::link_at(ui, ("remove", line.line_item_id), pos2(x, drop.center().y), gone, w::font(12.0), web::GREY).clicked() {
        act = Some(CartAct::Remove(line.line_item_id));
    }
    s::line(ui.painter(), pos2(x - 9.0, drop.center().y), Align::Center, "|", w::font(12.0), hex(0x3d4a57));
    let more = web::link_at(ui, ("add", line.line_item_id), pos2(x - 18.0 - wide(add), drop.center().y), add, w::font(12.0), web::GREY);
    if more.on_hover_text(t!("Another copy, as a gift")).clicked() {
        act = Some(CartAct::AddCopy);
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cart_names_the_browser_only_beside_the_window() {
        let _one = crate::links::WINDOW_IN_TESTS.lock().unwrap();
        let line = model::CartLine { line_item_id: 1, package_id: 2, ..Default::default() };
        let mut bench = Bench::new();
        let mut at = |text: &str| {
            let texts = bench.frame(|store, ui, _, ctx| store.steam_cart_lines(ui, ctx, std::slice::from_ref(&line), &[])).1;
            texts.iter().find(|t| t.1 == text).map(|t| t.0)
        };
        let alone = at("Continue to payment").expect("the button");
        assert_eq!(at("Pay in the browser instead"), None);
        crate::links::use_web_window(Some(&client::Client::from_sender(tokio::sync::mpsc::unbounded_channel().0)));
        let (button, other) = (at("Continue to payment"), at("Pay in the browser instead"));
        crate::links::use_web_window(None);
        assert_eq!(button, Some(alone), "the button stays where it is");
        assert!(other.expect("the other way").top() > alone.bottom());
    }

    #[test]
    fn the_way_to_the_payment_fits_a_narrow_window_in_auroras_own_look() {
        let _one = crate::links::WINDOW_IN_TESTS.lock().unwrap();
        crate::links::use_web_window(Some(&client::Client::from_sender(tokio::sync::mpsc::unbounded_channel().0)));
        let mut bench = Bench::new();
        bench.theme = Theme::nevko();
        bench.state.cart = Some(vec![model::CartLine { line_item_id: 1, package_id: 2, ..Default::default() }]);
        let width = 620.0;
        let texts = bench.frame(|store, ui, t, ctx| _ = ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))), |ui| store.cart_page(ui, t, ctx))).1;
        crate::links::use_web_window(None);
        let row: Vec<_> = texts.iter().filter(|t| t.1.starts_with("Pay in the browser") || t.1.starts_with("Payment happens")).collect();
        assert!(row.len() == 2 && row.iter().all(|t| t.0.right() <= width), "{row:?}");
    }

    #[test]
    fn a_line_of_the_cart_is_a_dark_row_with_its_picture() {
        let line = model::CartLine { line_item_id: 1, package_id: 2, price: "€1.99".into(), ..Default::default() };
        let found = web::painted(|ui| {
            assert!(cart_line(ui, &client::State::default(), &line, "Game", "", true).is_none());
        });
        assert!(found.iter().any(|f| f.1 == web::ROW && f.0.height() == 118.0));
        assert!(found.iter().any(|f| f.0.size() == vec2(184.0, 86.0)));
    }
}
