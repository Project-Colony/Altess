//! Lists of games in the store: the results of a search, the page with
//! filters, a whole list of the front page, and the wishlist.

use super::*;
use super::more::{Rest, WishSort};
use std::cmp::Reverse;
use store::query::{Filters, QueryItem, Sort};

/// Steam's column of filters, and the space before it.
const SIDE: f32 = 310.0;
const GAP: f32 = 12.0;
/// A row of results, and from one to the next.
const ROW: f32 = 72.0;
const STEP: f32 = 77.0;

/// Upper limits of the price slider in hundredths, before "any price".
const LIMITS: [u32; 9] = [0, 500, 1000, 1500, 2000, 2500, 3000, 4000, 6000];

/// Tags offered as filters while the results do not count them.
const TAGS: [u32; 10] = [19, 492, 21, 122, 597, 599, 9, 4182, 3859, 1685];

type Found = (Vec<AppId>, Shared<Arc<[QueryItem]>>);

#[derive(Default)]
pub(in super::super) struct State {
    /// What Steam says about the games of the search on screen: date, systems, reviews.
    found: Option<Found>,
    /// Filters over the results of a search. Steam's search takes none from Aurora.
    narrow: Narrow,
    /// What is written in the field over the results, and for which view.
    term: (String, String),
}

#[derive(Default, Clone, PartialEq)]
struct Narrow {
    /// Hundredths; `None`: any price.
    max: Option<u32>,
    on_sale: bool,
    no_free: bool,
    no_owned: bool,
    no_wished: bool,
    tags: Vec<u32>,
    systems: [bool; 3],
    order: By,
}

/// The order of the results of a search. The first is Steam's own.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
enum By {
    #[default]
    Relevance,
    Released,
    Name,
    PriceLow,
    PriceHigh,
    Reviews,
}

const ORDERS: [(By, &str); 6] = [
    (By::Relevance, "Relevance|store"),
    (By::Released, "Release date|store"),
    (By::Name, "Name|store"),
    (By::PriceLow, "Lowest price"),
    (By::PriceHigh, "Highest price"),
    (By::Reviews, "User reviews|store"),
];

impl Narrow {
    fn keeps(&self, item: &QueryItem, mark: Mark) -> bool {
        let price = item.price.final_;
        let free = item.is_free || price == Some(0);
        let (windows, mac, linux) = item.platforms;
        self.max.is_none_or(|max| free || price.is_some_and(|p| p <= max.into()))
            && !(self.on_sale && item.price.discount == 0)
            && !(self.no_free && free)
            && !(self.no_owned && mark == Mark::Owned)
            && !(self.no_wished && mark == Mark::Wished)
            && self.tags.iter().all(|tag| item.tags.contains(tag))
            && self.systems.iter().zip([windows, mac, linux]).all(|(want, has)| !want || has)
    }

    fn sort(&self, items: &mut [QueryItem]) {
        match self.order {
            By::Relevance => {}
            By::Released => items.sort_by_key(|i| Reverse(i.released)),
            By::Name => items.sort_by(|a, b| model::cmp_ignore_case(&a.name, &b.name)),
            By::PriceLow => items.sort_by_key(|i| i.price.final_.unwrap_or(u64::MAX)),
            By::PriceHigh => items.sort_by_key(|i| Reverse(i.price.final_.unwrap_or(0))),
            By::Reviews => items.sort_by_key(|i| Reverse((i.review_percent, i.review_count))),
        }
    }
}

/// How often each tag stands on these games, the most frequent first.
fn count_tags(items: &[QueryItem]) -> Vec<(u32, usize)> {
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for tag in items.iter().flat_map(|i| &i.tags) {
        *counts.entry(*tag).or_default() += 1;
    }
    let mut counts: Vec<(u32, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|(tag, n)| (Reverse(*n), *tag));
    counts
}

fn snapshot<T: Clone>(slot: &Shared<T>) -> Option<Result<T, String>> {
    match &*slot.lock().unwrap() {
        Load::Loading => None,
        Load::Ready(v) => Some(Ok(v.clone())),
        Load::Failed(e) => Some(Err(e.clone())),
    }
}

/// A row with what the search alone has told.
fn plain(item: &Item) -> QueryItem {
    QueryItem { app_id: item.app_id, name: item.name.clone(), header: item.header.clone(), price: item.price.clone(), platforms: (item.windows, false, false), ..Default::default() }
}

impl Store {
    // ---------- search ----------

    /// The results of a search, or the games of a developer.
    pub(super) fn steam_results(&mut self, ui: &mut Ui) {
        let Some((term, slot)) = self.search.as_ref().map(|(q, s)| (q.clone(), snapshot(s))) else { return };
        let shown = match &self.view {
            View::Creator(_, name) => name.clone(),
            _ => format!("\"{term}\""),
        };
        if self.chips(ui, &[shown]).is_some() {
            self.filters = Filters::default();
            self.open(View::Browse);
        }
        let items: Vec<Item> = match &slot {
            Some(Ok(items)) => items.iter().filter(|i| self.safe(i.app_id) == Some(true)).cloned().collect(),
            _ => Vec::new(),
        };
        let ids: Vec<AppId> = items.iter().map(|i| i.app_id).collect();
        if !ids.is_empty() && self.steam.lists.found.as_ref().is_none_or(|(key, _)| *key != ids) {
            let (api, asked) = (self.api.clone(), ids.clone());
            self.steam.lists.found = Some((ids, self.fetch(async move { api.items(&asked).await.map(Arc::from) })));
        }
        let known = self.steam.lists.found.as_ref().and_then(|(_, s)| snapshot(s)).and_then(Result::ok);
        let all: Vec<QueryItem> = items.iter().map(|i| known.as_ref().and_then(|k| k.iter().find(|q| q.app_id == i.app_id)).cloned().unwrap_or_else(|| plain(i))).collect();
        let narrow = self.steam.lists.narrow.clone();
        let mut rows: Vec<QueryItem> = all.iter().filter(|i| narrow.keeps(i, self.steam_mark(i.app_id))).cloned().collect();
        narrow.sort(&mut rows);
        let failed = slot.as_ref().and_then(|r| r.as_ref().err()).cloned();
        let total = match &slot {
            Some(Ok(found)) => found.len(),
            _ => 0,
        };
        let waiting = slot.is_none() || total > 0 && items.is_empty() && !self.ratings_pending.is_empty();
        self.columns(
            ui,
            |store, ui| {
                let order = ORDERS.iter().position(|o| o.0 == narrow.order).unwrap_or(0);
                if let Some(picked) = store.form(ui, &ORDERS.map(|o| o.1), order) {
                    store.steam.lists.narrow.order = ORDERS[picked].0;
                }
                let mut line = t!("{n} results match your search.", n = rows.len());
                if total > rows.len() {
                    line = format!("{line} {}", t!("{n} titles have been excluded based on your preferences.", n = total - rows.len()));
                }
                count_line(ui, &if waiting { t!("Searching…").to_owned() } else { line });
                if let Some(e) = failed {
                    note(ui, t!("Search failed"), &e);
                }
                store.rows(ui, &rows);
            },
            |store, ui| store.narrow_blocks(ui, &all),
        );
    }

    /// The filters over the results of a search.
    fn narrow_blocks(&mut self, ui: &mut Ui, all: &[QueryItem]) {
        let currency = self.currency();
        let tags: Vec<(u32, usize, String)> = count_tags(all).into_iter().filter_map(|(tag, n)| Some((tag, n, self.tag_name(tag)?))).take(8).collect();
        let n = &mut self.steam.lists.narrow;
        web::filter_block(ui, t!("Narrow by price"), true, |ui| {
            price_slider(ui, &mut n.max, &currency);
            flip(ui, t!("Special offers"), None, &mut n.on_sale);
            flip(ui, t!("Hide free to play items"), None, &mut n.no_free);
        });
        web::filter_block(ui, t!("Narrow by preferences"), true, |ui| {
            flip(ui, t!("Hide items in my library"), None, &mut n.no_owned);
            flip(ui, t!("Hide items on my wishlist"), None, &mut n.no_wished);
        });
        if !tags.is_empty() {
            web::filter_block(ui, t!("Narrow by tag"), true, |ui| tag_rows(ui, &mut n.tags, &tags));
        }
        web::filter_block(ui, t!("Narrow by OS"), true, |ui| {
            for (on, name) in n.systems.iter_mut().zip(["Windows", "macOS", "SteamOS + Linux"]) {
                flip(ui, name, None, on);
            }
        });
    }

    // ---------- the page with filters ----------

    /// The page with filters, once `browse_page` has asked for what it shows.
    pub(in super::super) fn steam_browse(&mut self, ui: &mut Ui) {
        let tags: Vec<(u32, String)> = self.filters.tags.clone().into_iter().filter_map(|tag| Some((tag, self.tag_name(tag)?))).collect();
        let names: Vec<String> = tags.iter().map(|t| t.1.clone()).collect();
        if let Some(i) = self.chips(ui, &names) {
            self.filters.tags.retain(|tag| *tag != tags[i].0);
            self.browse_page = 0;
        }
        let Some(slot) = self.query.as_ref().map(|q| snapshot(&q.2)) else { return };
        if let Some(Ok(result)) = &slot
            && let Rest::Next(Some(next)) = result.1
        {
            // With a price limit only Steam's answer tells where the next page starts.
            self.page_starts.resize(self.browse_page as usize + 1, 0);
            self.page_starts.push(next);
        }
        let no_wished = self.steam.lists.narrow.no_wished;
        let rows: Vec<QueryItem> = match &slot {
            Some(Ok(result)) => {
                let kept = |mark| !(self.hide_owned && mark == Mark::Owned || no_wished && mark == Mark::Wished);
                let rows: Vec<QueryItem> = result.0.iter().filter(|i| kept(self.steam_mark(i.app_id))).cloned().collect();
                rows.into_iter().filter(|i| !self.ai_filter_on() || self.safe(i.app_id) != Some(false)).collect()
            }
            _ => Vec::new(),
        };
        let before = self.filters.clone();
        let mut page = self.browse_page;
        self.columns(
            ui,
            |store, ui| {
                let order = Sort::ALL.iter().position(|o| *o == store.filters.sort).unwrap_or(0);
                if let Some(picked) = store.form(ui, &Sort::ALL.map(|o| o.label()), order) {
                    store.filters.sort = Sort::ALL[picked];
                }
                let line = match &slot {
                    None => t!("Searching…").to_owned(),
                    Some(Ok(result)) => match result.1 {
                        Rest::Total(total) => t!("{n} results match your search.", n = web::count(total)),
                        Rest::Next(_) => t!("{n} results on this page.", n = rows.len()),
                    },
                    Some(Err(_)) => t!("Search failed").to_owned(),
                };
                count_line(ui, &line);
                store.rows(ui, &rows);
                if let Some(Ok(result)) = &slot {
                    page = pages(ui, page, result.1);
                }
            },
            |store, ui| store.browse_blocks(ui),
        );
        self.browse_page = if self.filters == before { page } else { 0 };
    }

    fn browse_blocks(&mut self, ui: &mut Ui) {
        let currency = self.currency();
        let mut shown: Vec<u32> = self.filters.tags.clone();
        let query = self.tag_query.trim().to_owned();
        if query.chars().count() >= 2 {
            shown.extend(self.find_tags(&query).into_iter().map(|t| t.0).take(8));
        } else {
            shown.extend(TAGS);
        }
        let mut seen = HashSet::new();
        shown.retain(|tag| seen.insert(*tag));
        let tags: Vec<(u32, usize, String)> = shown.into_iter().filter_map(|tag| Some((tag, 0, self.tag_name(tag)?))).collect();
        let f = &mut self.filters;
        web::filter_block(ui, t!("Narrow by price"), true, |ui| {
            let mut max = if f.only_free { Some(0) } else { f.max_price };
            price_slider(ui, &mut max, &currency);
            (f.only_free, f.max_price) = (max == Some(0), max.filter(|m| *m > 0));
            flip(ui, t!("Special offers"), None, &mut f.only_discounted);
        });
        web::filter_block(ui, t!("Narrow by preferences"), true, |ui| {
            flip(ui, t!("Hide items in my library"), None, &mut self.hide_owned);
            flip(ui, t!("Hide items on my wishlist"), None, &mut self.steam.lists.narrow.no_wished);
        });
        web::filter_block(ui, t!("Narrow by tag"), true, |ui| {
            tag_rows(ui, &mut f.tags, &tags);
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add_space(9.0);
                web::field(ui, Id::unique("steam-store-tags"), &mut self.tag_query, t!("Search for more tags"), vec2(214.0, 28.0));
            });
        });
        web::filter_block(ui, t!("Narrow by type"), true, |ui| {
            for (on, name) in [
                (&mut f.games, t!("Games")),
                (&mut f.software, t!("Software")),
                (&mut f.demos, t!("Demos|store")),
                (&mut f.soundtracks, t!("Soundtracks")),
                (&mut f.dlc, t!("DLC")),
                (&mut f.coming_soon, t!("Coming soon only")),
            ] {
                flip(ui, name, None, on);
            }
        });
        web::filter_block(ui, t!("Narrow by user reviews"), true, |ui| {
            for (min, name) in [(7, t!("Mostly positive and up")), (8, t!("Very positive and up"))] {
                let mut on = f.min_review_score == Some(min);
                if flip(ui, name, None, &mut on) {
                    f.min_review_score = on.then_some(min);
                }
            }
        });
    }

    // ---------- shared parts ----------

    /// The light at the top of a list with what it is narrowed to. Returns the one that was taken away.
    fn chips(&mut self, ui: &mut Ui, names: &[String]) -> Option<usize> {
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 106.0), Sense::hover());
        web::glow(ui.painter(), head.with_max_y(head.top() + 86.0), false);
        let mut gone = None;
        let mut x = head.left() + ((head.width() - WIDE) / 2.0).max(26.0);
        for (i, name) in names.iter().enumerate() {
            let text = web::cut(ui.painter(), name, w::font(12.0), web::LINK, 300.0);
            let chip = Rect::from_min_size(pos2(x, head.top() + 36.0), vec2((text.size().x + 45.0).round(), 30.0));
            let resp = web::spot(ui, ("chip", i), chip, &t!("Remove {name}", name = name));
            ui.painter().rect_filled(chip, web::SQUARE, web::ROW);
            s::galley(ui.painter(), chip.left_center() + vec2(10.0, 0.0), Align::Min, text, web::LINK);
            let at = pos2(chip.right() - 16.0, chip.center().y);
            ui.painter().circle_filled(at, 6.0, w::mix(hex(0x56606b), Color32::WHITE, web::over(ui, &resp)));
            glyphs::paint(ui, Rect::from_center_size(at, Vec2::splat(8.0)), glyphs::CLOSE, web::ROW);
            if resp.clicked() {
                gone = Some(i);
            }
            x += chip.width() + 6.0;
        }
        gone
    }

    /// The results at the left and the filters at the right.
    fn columns(&mut self, ui: &mut Ui, main: impl FnOnce(&mut Self, &mut Ui), side: impl FnOnce(&mut Self, &mut Ui)) {
        w::centered(ui, WIDE, 26.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let all = ui.available_rect_before_wrap();
            let build = |rect: Rect| egui::UiBuilder::new().max_rect(rect).layout(Layout::top_down(Align::Min));
            let mut right = ui.new_child(build(all.with_min_x(all.right() - SIDE)));
            side(self, &mut right);
            let mut left = ui.new_child(build(all.with_max_x(all.right() - SIDE - GAP)));
            main(self, &mut left);
            let bottom = right.min_rect().bottom().max(left.min_rect().bottom());
            ui.allocate_rect(all.with_max_y(bottom), Sense::hover());
        });
    }

    /// The field and the order over the results. Returns another order.
    fn form(&mut self, ui: &mut Ui, orders: &[&'static str], current: usize) -> Option<usize> {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
        let row = row.with_max_y(row.bottom() - 4.0);
        ui.painter().rect_filled(row, web::SQUARE, hex(0x101822));
        let key = view_key(&self.view);
        if self.steam.lists.term.1 != key {
            let term = if let View::Search(q) = &self.view { q.clone() } else { String::new() };
            self.steam.lists.term = (term, key);
            // The tags of the last search may not stand on any game of this one.
            self.steam.lists.narrow.tags.clear();
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(row.min + vec2(6.0, 6.0), vec2(312.0, 27.0))));
        let resp = web::field(&mut child, Id::unique("steam-store-term"), &mut self.steam.lists.term.0, t!("enter search term or tag"), vec2(312.0, 27.0));
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let label = t!("Search|store");
        let wide = ui.painter().layout_no_wrap(label.to_owned(), w::font(12.0), web::LINK).size().x + 32.0;
        let button = Rect::from_min_size(row.min + vec2(326.0, 8.0), vec2(wide.round(), 25.0));
        let go = web::spot(ui, "go", button, label);
        let k = web::over(ui, &go);
        ui.painter().rect_filled(button, web::SQUARE, w::mix(web::TINT, web::LINK, k));
        s::line(ui.painter(), button.center(), Align::Center, label, w::font(12.0), w::mix(web::LINK, Color32::WHITE, k));
        let term = self.steam.lists.term.0.trim().to_owned();
        if (enter || go.clicked()) && !term.is_empty() {
            self.start_search(term);
        }

        let shown = i18n::tr_dyn(orders[current]);
        let text = web::cut(ui.painter(), &shown, w::font(12.0), web::LINK, 180.0);
        let drop = Rect::from_min_max(pos2((row.right() - 29.0 - text.size().x - 40.0).round(), row.top() + 10.0), pos2(row.right() - 29.0, row.top() + 31.0));
        let resp = web::spot(ui, "order", drop, &shown);
        ui.painter().rect_filled(drop, web::SQUARE, w::mix(hex(0x192a38), web::TINT, web::over(ui, &resp)));
        s::galley(ui.painter(), drop.left_center() + vec2(8.0, 0.0), Align::Min, text, web::LINK);
        let at = pos2(drop.right() - 14.0, drop.center().y);
        ui.painter().add(egui::Shape::convex_polygon(vec![at + vec2(-5.0, -2.0), at + vec2(5.0, -2.0), at + vec2(0.0, 3.0)], Color32::WHITE, Stroke::NONE));
        s::line(ui.painter(), pos2(drop.left() - 7.0, drop.center().y), Align::Max, t!("Sort by"), w::font(12.0), hex(0x4b6b8a));
        let mut picked = None;
        let list = s::List { fill: hex(0x2b4a5f), pad: [0, 0], row: 24.0, indent: 8.0, text: 12.0 };
        s::drop_list(&resp, list, |ui| {
            for (i, order) in orders.iter().enumerate() {
                if s::drop_row(ui, list, &i18n::tr_dyn(order), i == current).clicked() {
                    picked = Some(i);
                    ui.close();
                }
            }
        });
        picked
    }

    /// The rows of results. A click opens the game.
    fn rows(&mut self, ui: &mut Ui, items: &[QueryItem]) {
        for item in items {
            let (space, _) = ui.allocate_exact_size(vec2(ui.available_width(), STEP), Sense::hover());
            if !ui.is_rect_visible(space) {
                continue;
            }
            let row = space.with_max_y(space.top() + ROW);
            let mark = self.steam_mark(item.app_id);
            if result(ui, row, item, mark).clicked() {
                self.open(View::App(item.app_id));
            }
        }
    }

    /// The currency Steam names its prices in for this account, "" before it has said it.
    fn currency(&self) -> String {
        let Some(Ok(front)) = self.front_data() else { return String::new() };
        front.0.iter().chain(front.1.iter().flat_map(|s| &s.items)).map(|i| &i.price.currency).find(|c| !c.is_empty()).cloned().unwrap_or_default()
    }

    // ---------- a whole list of the front page ----------

    pub(super) fn steam_section(&mut self, ui: &mut Ui, t: &Theme, id: &str) {
        web::glow(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 300.0)), true);
        w::centered(ui, FRONT, 50.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(12.0);
            self.section(ui, t, id);
        });
    }

    /// What `section` shows once it has its games: the title, rows of four and the pages.
    pub(in super::super) fn steam_list(&mut self, ui: &mut Ui, id: &str, title: &str, items: &[Item], rest: Option<Rest>) {
        web::heading(ui, title, None);
        self.steam_grid(ui, id, items, 4);
        if let Some(rest) = rest {
            let page = self.section_page.get(id).copied().unwrap_or(0);
            let to = pages(ui, page, rest);
            self.section_page.insert(id.to_owned(), to);
        }
    }

    // ---------- wishlist ----------

    pub(super) fn steam_wishlist(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        web::glow(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 300.0)), true);
        w::centered(ui, WIDE, 26.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(28.0);
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::hover());
            let me = ctx.state.persona(ctx.state.steam_id);
            let name = if ctx.state.persona_name.is_empty() { &me.name } else { &ctx.state.persona_name };
            let picture = Rect::from_min_size(head.min, Vec2::splat(40.0));
            s::avatar_in(ui, picture, &model::art::avatar(me.avatar_hash.as_deref()), None);
            let title = web::cut(ui.painter(), &t!("{name}'s wishlist", name = name), w::font(26.0), Color32::WHITE, head.width() - 60.0);
            s::galley(ui.painter(), pos2(picture.right() + 14.0, picture.center().y), Align::Min, title, Color32::WHITE);
            self.wishlist_page(ui, t, ctx);
        });
    }

    /// The bar and the rows of the wishlist, once `wishlist_page` has its games. `order`: Steam's ranks.
    pub(in super::super) fn steam_wishes(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, items: &[QueryItem], order: &[AppId]) {
        let rank: HashMap<AppId, usize> = order.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        self.wish_bar(ui, items.len());
        let query = self.wish.query.trim().to_lowercase();
        let mut shown: Vec<&QueryItem> = items.iter().filter(|i| model::contains_ignore_case(&i.name, &query) && !(self.wish.on_sale && i.price.discount == 0)).collect();
        shown.sort_by_key(|i| rank.get(&i.app_id).copied().unwrap_or(usize::MAX));
        match self.wish.sort {
            WishSort::Rank => {}
            WishSort::Discount => shown.sort_by_key(|i| Reverse(i.price.discount)),
            WishSort::PriceLow => shown.sort_by_key(|i| i.price.final_.unwrap_or(u64::MAX)),
            WishSort::PriceHigh => shown.sort_by_key(|i| Reverse(i.price.final_.unwrap_or(0))),
            WishSort::Name => shown.sort_by(|a, b| model::cmp_ignore_case(&a.name, &b.name)),
            WishSort::Released => shown.sort_by_key(|i| Reverse(i.released)),
            WishSort::Reviews => shown.sort_by_key(|i| Reverse((i.review_percent, i.review_count))),
        }
        if shown.is_empty() {
            return note(ui, t!("No results"), t!("Try changing or clearing your filters."));
        }
        let movable = self.wish.sort == WishSort::Rank && query.is_empty() && !self.wish.on_sale;
        self.wish.start_rows(movable);
        for item in &shown {
            let place = if movable { rank.get(&item.app_id).map(|at| (*at, order.len())) } else { None };
            self.wish_row(ui, t, ctx, item, place);
            ui.add_space(8.0);
        }
        self.wish_drag(ui, t, ctx, order, &shown);
    }

    fn wish_bar(&mut self, ui: &mut Ui, count: usize) {
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::hover());
        let bar = bar.with_max_y(bar.bottom() - 12.0);
        ui.painter().rect_filled(bar, CornerRadius::same(2), hex(0x101822));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(bar.min + vec2(10.0, 9.0), vec2(300.0, 30.0))));
        web::field(&mut child, Id::unique("steam-wishlist-search"), &mut self.wish.query, t!("Search by name"), vec2(300.0, 30.0));
        let y = bar.center().y;
        s::line(ui.painter(), pos2(bar.left() + 326.0, y), Align::Min, &t!("{n} games", n = count), w::font(12.0), web::GREY);

        let shown = i18n::tr_dyn(self.wish.sort.label());
        let text = web::cut(ui.painter(), &shown, w::font(12.0), web::LINK, 200.0);
        let drop = Rect::from_min_max(pos2((bar.right() - 10.0 - text.size().x - 34.0).round(), y - 12.0), pos2(bar.right() - 10.0, y + 12.0));
        let resp = web::spot(ui, "wish-order", drop, &shown);
        ui.painter().rect_filled(drop, web::SQUARE, w::mix(hex(0x192a38), web::TINT, web::over(ui, &resp)));
        s::galley(ui.painter(), drop.left_center() + vec2(8.0, 0.0), Align::Min, text, web::LINK);
        s::arrow_down(ui.painter(), pos2(drop.right() - 13.0, y), Color32::WHITE);
        let by = s::line(ui.painter(), pos2(drop.left() - 7.0, y), Align::Max, t!("Sort by"), w::font(12.0), hex(0x4b6b8a));
        let list = s::List { fill: hex(0x2b4a5f), pad: [0, 0], row: 24.0, indent: 8.0, text: 12.0 };
        s::drop_list(&resp, list, |ui| {
            for order in WishSort::ALL {
                if s::drop_row(ui, list, &i18n::tr_dyn(order.label()), order == self.wish.sort).clicked() {
                    self.wish.sort = order;
                    ui.close();
                }
            }
        });
        let label = t!("Special offers");
        let wide = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), web::LABEL).size().x + 96.0;
        let place = Rect::from_min_size(pos2(by.left() - 16.0 - wide, y - 15.0), vec2(wide, 30.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        flip(&mut child, label, None, &mut self.wish.on_sale);
    }

    /// A game of the wishlist: its place, the picture, what is known of it and the price.
    fn wish_row(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, item: &QueryItem, place: Option<(usize, usize)>) {
        let sense = if place.is_some() { Sense::click_and_drag() } else { Sense::click() };
        let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 152.0), sense);
        if let Some((at, _)) = place {
            self.wish.track(item.app_id, at, row, resp.drag_started());
        }
        if !ui.is_rect_visible(row) {
            return;
        }
        let k = web::over(ui, &resp);
        ui.painter().rect_filled(row, CornerRadius::same(2), w::mix(web::ROW, hex(0x1f3346), k));
        let mut x = row.left() + 8.0;
        if let Some((at, total)) = place {
            let column = Rect::from_min_size(row.min, vec2(48.0, row.height()));
            self.rank_column(ui, t, ctx, item.app_id, at, total, column);
            x = column.right();
        }
        let picture = Rect::from_min_size(pos2(x, row.top() + 8.0), vec2(292.0, 136.0));
        if !w::paint_cover(ui, picture, &item.header, web::SQUARE) {
            ui.painter().rect_filled(picture, web::SQUARE, hex(0x0f1a26));
        }
        let left = picture.right() + 16.0;
        let right = row.right() - 16.0;
        let p = ui.painter().clone();
        s::galley(&p, pos2(left, row.top() + 24.0), Align::Min, web::cut(&p, &item.name, w::font(18.0), Color32::WHITE, right - left - 40.0), Color32::WHITE);
        let fact = |y: f32, label: &str, value: &str, color: Color32| {
            let end = s::line(&p, pos2(left, row.top() + y), Align::Min, &format!("{} ", label.to_uppercase()), w::font(11.0), hex(0x56707f)).right();
            s::line(&p, pos2(end + 4.0, row.top() + y), Align::Min, value, w::font(12.0), color);
        };
        if item.review_count > 0 {
            let words = item.review_label.clone().map(|l| i18n::tr_dyn(&l)).unwrap_or_else(|| format!("{} %", item.review_percent));
            fact(52.0, t!("Overall reviews:"), &format!("{words} ({})", web::count(item.review_count)), if item.review_percent >= 70 { web::LINK } else { hex(0xb9a074) });
        }
        let date = if item.coming_soon { i18n::tr_dyn(&item.release_text) } else if item.released > 0 { ui::date(item.released) } else { String::new() };
        if !date.is_empty() {
            fact(72.0, t!("Release date:"), &date, web::GREY);
        }
        web::platforms(ui, pos2(left, row.top() + 94.0), item.platforms, 14.0, hex(0x5c636c));
        let names: Vec<(u32, String)> = item.tags.iter().take(6).filter_map(|tag| Some((*tag, self.tag_name(*tag)?))).collect();
        let area = Rect::from_min_max(pos2(left, row.bottom() - 32.0), pos2(right - 330.0, row.bottom() - 10.0));
        let mut tags = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::left_to_right(Align::Min)));
        tags.spacing_mut().item_spacing.x = 3.0;
        let mut picked = None;
        for (tag, name) in names {
            let wide = tags.painter().layout_no_wrap(name.clone(), w::font(11.0), web::LINK).size().x + 14.0;
            if wide > tags.available_width() {
                break;
            }
            if web::tag(&mut tags, &name, 11.0, 7.0, 19.0).clicked() {
                picked = Some(tag);
            }
        }
        // The cross at the right takes the game off the list.
        let cross = Rect::from_center_size(pos2(right - 6.0, row.top() + 24.0), Vec2::splat(20.0));
        let gone = web::spot(ui, ("unwish", item.app_id), cross, t!("Remove from wishlist"));
        glyphs::paint(ui, cross.shrink(3.0), glyphs::CLOSE, w::mix(web::GREY, Color32::WHITE, web::over(ui, &gone)));
        let gone = gone.on_hover_text(t!("Remove from wishlist"));
        let corner = pos2(right, row.bottom() - 10.0);
        let owned = self.owned.contains(&item.app_id);
        let mut buy = false;
        if owned {
            s::line(&p, pos2(right, corner.y - 18.0), Align::Max, t!("In library"), w::font(14.0), web::LINK);
        } else if item.coming_soon || item.package_id.is_none() {
            let words = if item.is_free { t!("Free") } else if item.coming_soon { t!("Coming soon") } else { "" };
            s::line(&p, pos2(right, corner.y - 18.0), Align::Max, words, w::font(14.0), web::TEXT);
        } else {
            if let Some(ends) = more::discount_ends_text(item.discount_ends) {
                s::line(&p, pos2(right, corner.y - 50.0), Align::Max, &ends, w::font(11.0), web::GREY);
            }
            buy = web::purchase(ui, ("wish-buy", item.app_id), corner, Some(&item.price), t!("Add to cart|steam"), Look::Buy).clicked();
        }
        if gone.clicked() {
            self.toggle_wishlist(ctx, item.app_id, true);
        } else if let (true, Some(package)) = (buy, item.package_id) {
            let price = item.formatted_price.clone().map(|p| (p, item.formatted_original.clone(), item.price.discount));
            self.add_to_cart(ctx, item.app_id, package, &item.name, price, owned);
        } else if let Some(tag) = picked {
            self.open_tag(tag);
        } else if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.open(View::App(item.app_id));
        }
    }
}

/// One game in a list of results.
fn result(ui: &Ui, row: Rect, item: &QueryItem, mark: Mark) -> Response {
    let resp = web::spot(ui, ("result", item.app_id), row, &item.name);
    let k = web::over(ui, &resp);
    let p = ui.painter();
    if k > 0.0 {
        w::gradient(p, row, w::mix(web::ROW, hex(0x2f5d7c), k), w::mix(web::ROW, hex(0x1f3a50), k), true);
    } else {
        p.rect_filled(row, web::SQUARE, web::ROW);
    }
    let picture = Rect::from_min_size(row.min + vec2(1.0, 1.0), vec2(186.0, 70.0));
    if !w::paint_cover(ui, picture, &item.header, web::SQUARE) {
        p.rect_filled(picture, web::SQUARE, hex(0x0f1a26));
    }
    // A game of the account stands back.
    let owned = mark == Mark::Owned;
    if owned {
        p.rect_filled(picture, web::SQUARE, web::ROW.gamma_multiply(0.6));
    }
    web::mark_square(ui, picture, mark);
    let x = row.left() + 197.0;
    let prices = web::price_stack(p, pos2(row.right() - 9.0, row.center().y), &item.price);
    let color = w::mix(if owned { hex(0x707b86) } else { hex(0xc7d5e0) }, Color32::WHITE, k);
    let name = web::cut(p, &item.name, s::font_light(16.0), color, prices.min(row.right() - 120.0) - x - 16.0);
    s::galley(p, pos2(x, row.top() + 24.0), Align::Min, name, color);
    web::platforms(ui, pos2(x, row.top() + 54.0), item.platforms, 16.0, hex(0x5c636c));
    let y = row.top() + 53.5;
    if item.review_count > 0 {
        web::verdict(ui, Rect::from_min_size(pos2(row.right() - 201.0, row.top() + 45.0), Vec2::splat(16.0)), item.review_percent);
    }
    let date = if item.coming_soon { i18n::tr_dyn(&item.release_text) } else if item.released > 0 { ui::date(item.released) } else { String::new() };
    s::line(p, pos2(row.right() - 209.0, y), Align::Max, &date, w::font(12.0), hex(0x4c6c8c));
    if item.review_count > 0 {
        let words = item.review_label.clone().map(|l| i18n::tr_dyn(&l)).unwrap_or_default();
        return resp.on_hover_text(t!("{words}: {percent}% of the {count} user reviews are positive.", words = words, percent = item.review_percent, count = web::count(item.review_count)));
    }
    resp
}

/// The line that says how many results there are, 38 high.
fn count_line(ui: &mut Ui, text: &str) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 39.0), Sense::hover());
    let row = row.with_max_y(row.bottom() - 5.0);
    ui.painter().rect_filled(row, web::SQUARE, web::ROW);
    let text = web::cut(ui.painter(), text, w::font(12.0), hex(0xd1d3b4), row.width() - 20.0);
    s::galley(ui.painter(), row.left_center() + vec2(10.0, 0.0), Align::Min, text, hex(0xd1d3b4));
}

/// A box of the filters that turns `on`. True when it changed.
fn flip(ui: &mut Ui, label: &str, count: Option<usize>, on: &mut bool) -> bool {
    let clicked = web::filter_row(ui, label, count, *on).clicked();
    *on ^= clicked;
    clicked
}

fn tag_rows(ui: &mut Ui, on: &mut Vec<u32>, tags: &[(u32, usize, String)]) {
    for (tag, count, name) in tags {
        let mut ticked = on.contains(tag);
        if flip(ui, name, (*count > 0).then_some(*count), &mut ticked) {
            if ticked { on.push(*tag) } else { on.retain(|t| t != tag) }
        }
    }
}

/// The slider for the highest price: free, some amounts, any price at the right end.
fn price_slider(ui: &mut Ui, max: &mut Option<u32>, currency: &str) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), Sense::click_and_drag());
    let steps = LIMITS.len();
    let mut at = max.map_or(steps, |m| LIMITS.iter().position(|l| *l >= m).unwrap_or(steps));
    let track = Rect::from_min_max(pos2(rect.left() + 17.0, rect.top() + 9.0), pos2(rect.right() - 20.0, rect.top() + 12.0));
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
        at = (((p.x - track.left()) / track.width()).clamp(0.0, 1.0) * steps as f32).round() as usize;
    }
    if resp.has_focus() {
        // The arrows move the knob, not the focus.
        let keep = egui::EventFilter { horizontal_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, keep));
        let (left, right) = ui.input(|i| (i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight)));
        at = (at + usize::from(right)).saturating_sub(usize::from(left)).min(steps);
    }
    *max = LIMITS.get(at).copied();
    let words = match *max {
        None => t!("Any price").to_owned(),
        Some(0) => t!("Free").to_owned(),
        Some(limit) => t!("Under {price}", price = store::Price::format(limit.into(), currency)),
    };
    resp.widget_info(|| egui::WidgetInfo::slider(true, at as f64, &words));
    let p = ui.painter();
    let x = track.left() + track.width() * at as f32 / steps as f32;
    p.rect_filled(track, CornerRadius::same(1), hex(0x2b3a4a));
    p.rect_filled(track.with_max_x(x), CornerRadius::same(1), web::LINK);
    p.circle_filled(pos2(x, track.center().y), 6.5, Color32::WHITE);
    s::line(p, pos2(rect.center().x, rect.top() + 31.0), Align::Center, &words, w::font(13.0), web::LABEL);
    p.hline(rect.shrink(12.0).x_range(), rect.top() + 53.0, Stroke::new(1.0, hex(0x2a3a4a)));
    s::focus(ui, &resp, Rect::from_center_size(pos2(x, track.center().y), Vec2::splat(14.0)), CornerRadius::same(7));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
}

/// The pages under a list. Steam loads more on its own at the end of a list. Returns the page to show.
fn pages(ui: &mut Ui, page: u32, rest: Rest) -> u32 {
    let (words, more) = match rest {
        Rest::Total(total) => {
            let all = total.div_ceil(48).max(1) as u32;
            (t!("Page {page} of {pages}", page = page + 1, pages = all), page + 1 < all)
        }
        Rest::Next(next) => (t!("Page {page}", page = page + 1), next.is_some()),
    };
    let mut to = page;
    ui.add_space(12.0);
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 14.0;
        ui.add_enabled_ui(page > 0, |ui| to -= u32::from(web::button(ui, "<", Look::Tint).clicked()));
        ui.label(w::text(words, 13.0, web::GREY));
        ui.add_enabled_ui(more, |ui| to += u32::from(web::button(ui, ">", Look::Tint).clicked()));
    });
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: AppId, cents: u64, discount: u8, tags: &[u32]) -> QueryItem {
        let price = store::Price { final_: Some(cents), discount, ..Default::default() };
        QueryItem { app_id: id, name: format!("Game {id}"), price, tags: tags.to_vec(), platforms: (true, false, id == 3), ..Default::default() }
    }

    #[test]
    fn filters_keep_what_they_say() {
        let items = [game(1, 0, 0, &[19]), game(2, 900, 50, &[19, 21]), game(3, 2500, 0, &[21])];
        let kept = |n: Narrow| items.iter().filter(|i| n.keeps(i, if i.app_id == 2 { Mark::Owned } else { Mark::None })).map(|i| i.app_id).collect::<Vec<_>>();
        assert_eq!(kept(Narrow::default()), [1, 2, 3]);
        assert_eq!(kept(Narrow { max: Some(1000), ..Default::default() }), [1, 2]);
        assert_eq!(kept(Narrow { on_sale: true, ..Default::default() }), [2]);
        assert_eq!(kept(Narrow { no_free: true, no_owned: true, ..Default::default() }), [3]);
        assert_eq!(kept(Narrow { tags: vec![19, 21], ..Default::default() }), [2]);
        assert_eq!(kept(Narrow { systems: [false, false, true], ..Default::default() }), [3]);
    }

    #[test]
    fn the_most_frequent_tag_comes_first() {
        let items = [game(1, 0, 0, &[19]), game(2, 0, 0, &[21, 19]), game(3, 0, 0, &[492])];
        assert_eq!(count_tags(&items), [(19, 2), (21, 1), (492, 1)]);
    }

    #[test]
    fn results_sort_by_price_in_both_directions() {
        let mut items = vec![game(1, 900, 0, &[]), game(2, 100, 0, &[]), game(3, 2000, 0, &[])];
        Narrow { order: By::PriceLow, ..Default::default() }.sort(&mut items);
        assert_eq!(items.iter().map(|i| i.app_id).collect::<Vec<_>>(), [2, 1, 3]);
        Narrow { order: By::PriceHigh, ..Default::default() }.sort(&mut items);
        assert_eq!(items.iter().map(|i| i.app_id).collect::<Vec<_>>(), [3, 1, 2]);
    }
}
