//! The Workshop in the Steam interface: a child module of
//! `builtin::workshop`. The front with the Workshops of all games keeps the
//! older look of Steam's community pages, a game's own Workshop has the newer
//! one: grey, over a blurred picture of the game and a fine grid.

use super::*;
use crate::builtin::hub::{HubTab, learn, page_wanted, rich, tabs, target};
use crate::steam::glyphs;
use crate::steam::web_parts as parts;
use crate::steam::web_style as web;
use client::web_pages::{About, Home, ItemQuery, Page, Request, SHOPS, Shared, Shop, ShopSort, Shops};
use egui::{Id, Response, Stroke, Vec2, pos2};
use ui::steam_style::{self as s, hex};

/// The widths of the two kinds of pages.
const FRONT: f32 = 950.0;
const WIDE: f32 = 1204.0;
/// The newer pages: their ground, quiet text, fields and lit things.
const GROUND: Color32 = hex(0x262b34);
const TEXT: Color32 = hex(0xacb2b8);
const FIELD: Color32 = hex(0x3d4450);
const BLUE: Color32 = hex(0x1a9fff);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum View {
    #[default]
    Home,
    Browse,
    About,
}

/// What the pages of the Steam interface remember.
#[derive(Default)]
pub(super) struct State {
    view: View,
    /// The front: order, page and the words to look for.
    sort: ShopSort,
    page: u32,
    typed: String,
    find: String,
    /// The first of the popular items on a game's front, and its list.
    week: usize,
    list: usize,
    query: ItemQuery,
    words: String,
}

impl State {
    /// `rest` is what follows the game in the argument of the page.
    pub(super) fn open(&mut self, app: AppId, rest: &str) {
        if self.query.app_id != app {
            *self = State { sort: self.sort, page: self.page, typed: std::mem::take(&mut self.typed), find: std::mem::take(&mut self.find), ..Default::default() };
            self.query = query(app);
        }
        self.view = match rest {
            "browse" | "collections" => View::Browse,
            "about" => View::About,
            _ => View::Home,
        };
        if self.view == View::Browse {
            let section = if rest == "collections" { "collections" } else { "readytouseitems" };
            if self.query.section != section {
                self.query = ItemQuery { section: section.into(), ..query(app) };
            }
        }
    }
}

fn query(app: AppId) -> ItemQuery {
    ItemQuery { app_id: app, sort: "trend".into(), days: 7, section: "readytouseitems".into(), page: 1, language: i18n::language().steam_name().into(), ..Default::default() }
}

/// The orders of a list: Steam's name, days, ours.
fn orders() -> [(&'static str, u32, String); 11] {
    let popular = |time: &str| format!("{} ({time})", t!("Most Popular|workshop"));
    [
        ("trend", 1, popular(t!("Today"))),
        ("trend", 7, popular(t!("One Week"))),
        ("trend", 30, popular(t!("30 Days"))),
        ("trend", 90, popular(t!("Three Months"))),
        ("trend", 180, popular(t!("Six Months"))),
        ("trend", 365, popular(t!("One Year"))),
        ("toprated", 0, t!("Top Rated of All Time").into()),
        ("mostrecent", 0, t!("Most Recent").into()),
        ("lastupdated", 0, t!("Last Updated").into()),
        ("totaluniquesubscribers", 0, t!("Total Unique Subscribers").into()),
        ("playtime_trend", 0, t!("Most Played|workshop").into()),
    ]
}

impl Workshop {
    /// The page in Steam's form. `false`: another theme, or Steam did not
    /// send its page; then Aurora's own list, which asks the connection, is drawn.
    pub(super) fn steam_page(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) -> bool {
        if !ui::steam(t) {
            return false;
        }
        let Some(app) = self.app else {
            self.shops_page(ui, t, ctx);
            return true;
        };
        let request = match self.steam.view {
            View::Browse => Request::WorkshopItems(self.steam.query.clone()),
            _ => Request::WorkshopHome { app_id: app, language: i18n::language().steam_name().into() },
        };
        let state = ctx.state;
        let page = match state.web_pages.get(&request) {
            Some(Err(_)) => return false,
            Some(Ok(page)) => Some(page),
            None => {
                if page_wanted(&request) {
                    ctx.send(Command::WebPage(request));
                }
                None
            }
        };
        // While a list loads, what is known about the Workshop stays.
        let home = Request::WorkshopHome { app_id: app, language: i18n::language().steam_name().into() };
        let about = match page {
            Some(Page::WorkshopHome(h)) => Some(&h.about),
            Some(Page::WorkshopItems(i)) => Some(&i.about),
            _ => match state.web_pages.get(&home) {
                Some(Ok(Page::WorkshopHome(h))) => Some(&h.about),
                _ => None,
            },
        };
        let salt = ("steam-workshop", app, self.steam.view as u8);
        w::page_scroll(ui, egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false])).show(ui, |ui| {
            let top = ui.cursor().top();
            ground(ui, app);
            w::centered(ui, WIDE, 24.0, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.head(ui, ctx, app, about);
                match (self.steam.view, page) {
                    (View::About, Some(Page::WorkshopHome(h))) => about_page(ui, &h.about),
                    (View::Home, Some(Page::WorkshopHome(h))) => self.home(ui, ctx, app, h),
                    (View::Browse, page) => {
                        let items = match page {
                            Some(Page::WorkshopItems(i)) => Some(i),
                            _ => None,
                        };
                        self.browse(ui, t, ctx, app, about, items);
                    }
                    _ => w::loading(ui, t, t!("Loading…")),
                }
                web::end(ui, top, 40.0);
            });
        });
        true
    }

    fn go(&self, ctx: &mut Ctx, app: AppId, rest: &str) {
        ctx.navigate("workshop", Some(if rest.is_empty() { app.to_string() } else { format!("{app}/{rest}") }));
    }

    /// Name, tabs, the picture of the Workshop and its own bar: 384 high.
    fn head(&mut self, ui: &mut Ui, ctx: &mut Ctx, app: AppId, about: Option<&About>) {
        if let Some(about) = about {
            learn(app, &about.name);
        }
        let name = ctx.state.app_name(app).map(str::to_owned).or_else(|| about.map(|a| a.name.clone())).unwrap_or_default();
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::hover());
        let store = solid(ui, "store", egui::Align2::RIGHT_TOP, pos2(head.right(), head.top() + 40.0), t!("Store Page|store"), BLUE);
        if store.clicked() {
            ctx.navigate("store", Some(format!("app:{app}")));
        }
        s::galley(ui.painter(), head.min + vec2(0.0, 58.0), Align::Min, web::cut(ui.painter(), &name, w::font(24.0), hex(0xf1f2f3), store.rect.left() - head.left() - 24.0), hex(0xf1f2f3));
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
        let mut x = row.left();
        for (tab, label) in tabs() {
            // These newer pages have other words for two of them.
            let label = match tab {
                HubTab::All => t!("All|newer hub"),
                HubTab::Artwork => t!("Artwork|newer hub"),
                _ => label,
            };
            let on = tab == HubTab::Workshop;
            let text = ui.painter().layout_no_wrap(label.to_owned(), w::font_medium(15.0), Color32::PLACEHOLDER);
            let rect = Rect::from_min_size(pos2(x, row.top()), vec2(text.size().x, 26.0));
            let resp = web::spot(ui, ("tab", label), rect, label);
            let color = if on { Color32::WHITE } else { w::mix(hex(0xc5c6c9), Color32::WHITE, web::over(ui, &resp)) };
            s::galley(ui.painter(), pos2(x, row.top() + 12.0), Align::Min, text, color);
            if on {
                ui.painter().rect_filled(rect.with_min_y(rect.bottom() - 3.0), CornerRadius::ZERO, BLUE);
            }
            if resp.clicked() && !on {
                let (page, arg) = target(app, tab).to_page();
                ctx.navigate(&page, arg);
            }
            x = rect.right() + 20.0;
        }
        // The picture with the words of the game's makers.
        let (banner, _) = ui.allocate_exact_size(vec2(ui.available_width(), 203.0), Sense::hover());
        ui.painter().rect_filled(banner, CornerRadius::ZERO, hex(0x26292f).gamma_multiply(0.85));
        let picture = banner.with_max_x(banner.left() + 948.0_f32.min(banner.width()));
        if let Some(url) = about.and_then(|a| a.picture.as_deref()) {
            if w::paint_cover(ui, picture, url, CornerRadius::ZERO) {
                w::gradient(ui.painter(), picture.with_min_x(picture.center().x), hex(0x26292f).gamma_multiply(0.0), hex(0x26292f), true);
            }
        }
        if let Some(about) = about {
            let mut words = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(banner.left() + 600.0, banner.top() + 43.0), banner.max - vec2(10.0, 0.0))));
            words.spacing_mut().item_spacing = Vec2::ZERO;
            words.set_clip_rect(banner.intersect(ui.clip_rect()));
            if !about.title.is_empty() {
                web::paragraph(&mut words, &about.title, w::font_bold(22.0), 28.5, Color32::WHITE, 1);
                words.add_space(4.0);
            }
            web::paragraph(&mut words, &about.text, w::font(15.0), 19.5, TEXT, 4);
            if !about.more.is_empty() {
                words.add_space(20.0);
                let resp = web::link(&mut words, t!("Learn More|workshop"), w::font(16.0), hex(0xe6e8ea));
                words.painter().hline(resp.rect.x_range(), resp.rect.bottom() - 2.0, Stroke::new(1.0, hex(0xe6e8ea)));
                if resp.clicked() {
                    crate::links::open_http(&about.more);
                }
            }
        }
        // The bar of the Workshop.
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 47.0), Sense::hover());
        ui.painter().rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(94));
        let mut x = bar.left() + 20.0;
        let entry = |ui: &Ui, x: &mut f32, label: &str, on: bool, list: bool| {
            let text = ui.painter().layout_no_wrap(label.to_owned(), w::font(15.0), Color32::PLACEHOLDER);
            let rect = Rect::from_min_size(pos2(*x, bar.top()), vec2(text.size().x + if list { 44.0 } else { 20.0 }, 47.0));
            let resp = web::spot(ui, ("bar", label), rect, label);
            if web::over(ui, &resp) > 0.0 {
                ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_white_alpha((14.0 * web::over(ui, &resp)) as u8));
            }
            s::galley(ui.painter(), rect.left_center() + vec2(10.0, 0.0), Align::Min, text, Color32::WHITE);
            if list {
                let c = rect.right_center() - vec2(16.0, 0.0);
                ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-6.5, -4.0), c + vec2(6.5, -4.0), c + vec2(0.0, 4.5)], Color32::WHITE, Stroke::NONE));
            }
            if on {
                ui.painter().rect_filled(rect.with_min_y(rect.bottom() - 2.0), CornerRadius::ZERO, Color32::WHITE);
            }
            *x = rect.right() + 10.0;
            resp
        };
        let view = self.steam.view;
        if entry(ui, &mut x, t!("Home|workshop"), view == View::Home, false).clicked() {
            self.go(ctx, app, "");
        }
        let mine = !self.steam.query.mine.is_empty();
        let browse = entry(ui, &mut x, t!("Browse|workshop"), view == View::Browse && !mine, true);
        let own = entry(ui, &mut x, t!("Your Items"), view == View::Browse && mine, true);
        s::menu_under(&browse, 0, |ui| {
            for (rest, label) in [("browse", t!("Items|workshop")), ("collections", t!("Collections"))] {
                if s::menu_item(ui, label).clicked() {
                    self.steam.query = query(app);
                    self.go(ctx, app, rest);
                }
            }
        });
        s::menu_under(&own, 0, |ui| {
            for (mine, label) in [("mysubscriptions", t!("Subscribed Items")), ("myfavorites", t!("Favorited Items"))] {
                if s::menu_item(ui, label).clicked() {
                    self.steam.query = ItemQuery { mine: mine.into(), sort: "mostrecent".into(), ..query(app) };
                    self.go(ctx, app, "browse");
                }
            }
            if s::menu_item(ui, t!("Posted Items")).clicked() {
                ctx.navigate("user_files", Some(format!("{}/workshop", ctx.state.steam_id)));
            }
        });
        if entry(ui, &mut x, t!("Discussions"), false, false).clicked() {
            ctx.navigate("discussions", Some(app.to_string()));
        }
        if entry(ui, &mut x, t!("About|workshop"), view == View::About, false).clicked() {
            self.go(ctx, app, "about");
        }
        ui.add_space(24.0);
    }

    /// The front of a game's Workshop.
    fn home(&mut self, ui: &mut Ui, ctx: &mut Ctx, app: AppId, home: &Home) {
        if !home.week.is_empty() {
            self.week(ui, ctx, app, &home.week);
            ui.add_space(54.0);
        }
        let all = ui.available_rect_before_wrap();
        let place = |from: f32, to: f32| egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(from, all.top()), pos2(to, f32::INFINITY)));
        let mut side = ui.new_child(place(all.left(), all.left() + 279.0));
        side.spacing_mut().item_spacing = Vec2::ZERO;
        if self.search(&mut side, home.about.name.as_str(), true) {
            self.steam.query = ItemQuery { search: self.steam.words.trim().to_owned(), ..query(app) };
            self.go(ctx, app, "browse");
        }
        side.add_space(4.0);
        if let Some(tag) = tag_counts(&mut side, &home.about) {
            self.steam.query = ItemQuery { with: vec![tag], ..query(app) };
            self.go(ctx, app, "browse");
        }
        let mut main = ui.new_child(place(all.left() + 303.0, all.right()));
        main.spacing_mut().item_spacing = Vec2::ZERO;
        self.lists(&mut main, ctx, app, home);
        if !home.required.is_empty() {
            main.add_space(56.0);
            section(&mut main, t!("Most Required Items"), t!("The most popular items that other items need to work"), false);
            main.add_space(20.0);
            cards(&mut main, ctx, "required", &home.required, 5);
        }
        let bottom = side.min_rect().bottom().max(main.min_rect().bottom());
        ui.allocate_rect(all.with_max_y(bottom), Sense::hover());
    }

    /// Items of the last week: six of them, with arrows to go on.
    fn week(&mut self, ui: &mut Ui, ctx: &mut Ctx, app: AppId, items: &[Shared]) {
        let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), 351.5), Sense::hover());
        ui.painter().rect_filled(all, CornerRadius::same(7), Color32::from_black_alpha(102));
        let mut head = ui.new_child(egui::UiBuilder::new().max_rect(all.shrink2(vec2(16.0, 16.0)).with_max_y(all.top() + 66.0)));
        head.spacing_mut().item_spacing = Vec2::ZERO;
        if section(&mut head, t!("Items|workshop"), t!("Last week"), true) {
            self.steam.query = query(app);
            self.go(ctx, app, "browse");
        }
        const STEP: f32 = 174.5;
        let fit = ((all.width() - 2.0 * 78.0 + 16.0) / STEP).floor().max(1.0) as usize;
        let last = items.len().saturating_sub(fit);
        self.steam.week = self.steam.week.min(last);
        let left = all.center().x - 9.0 - (fit as f32 * STEP - 16.0) / 2.0;
        for (i, item) in items.iter().skip(self.steam.week).take(fit).enumerate() {
            let rect = Rect::from_min_size(pos2((left + STEP * i as f32).round(), all.top() + 87.0), vec2(158.5, 233.5));
            card(ui, ctx, ("week", i), rect, item);
        }
        let y = all.top() + 174.0;
        for (forward, x) in [(false, all.left() + 30.0), (true, all.right() - 32.0)] {
            let on = if forward { self.steam.week < last } else { self.steam.week > 0 };
            let resp = web::spot(ui, ("week-step", forward), Rect::from_center_size(pos2(x, y), vec2(40.0, 60.0)), if forward { t!("Next") } else { t!("Previous") });
            chevron(ui, pos2(x, y), forward, 12.0, if on { Color32::WHITE } else { Color32::from_white_alpha(77) });
            if resp.clicked() && on {
                self.steam.week = if forward { (self.steam.week + fit).min(last) } else { self.steam.week.saturating_sub(fit) };
            }
        }
    }

    /// The four lists of a front as tabs, twelve items in two columns.
    fn lists(&mut self, ui: &mut Ui, ctx: &mut Ctx, app: AppId, home: &Home) {
        let lists = [
            (t!("Most popular|workshop tab"), t!("Top rated items over the last three months"), t!("See Most Popular"), &home.popular, "trend"),
            (t!("Most subscribed|workshop tab"), t!("Items with the most subscribers"), t!("See Most Subscribed"), &home.subscribed, "totaluniquesubscribers"),
            (t!("Last updated|workshop tab"), t!("Items that were updated last"), t!("See Last Updated"), &home.updated, "lastupdated"),
            (t!("New|workshop tab"), t!("Items that were posted last"), t!("See Most Recent"), &home.newest, "mostrecent"),
        ];
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let mut x = row.left();
        for (i, list) in lists.iter().enumerate() {
            let on = self.steam.list == i;
            let text = ui.painter().layout_no_wrap(list.0.to_owned(), w::font_semibold(20.0), Color32::PLACEHOLDER);
            let rect = Rect::from_min_size(pos2(x, row.top()), vec2(text.size().x, 32.0));
            let resp = web::spot(ui, ("list", i), rect, list.0);
            s::galley(ui.painter(), pos2(x, row.top() + 14.5), Align::Min, text, Color32::from_white_alpha(if on { 255 } else { 178 + (77.0 * web::over(ui, &resp)) as u8 }));
            if on {
                ui.painter().rect_filled(rect.with_min_y(rect.bottom() - 3.0), CornerRadius::ZERO, BLUE);
            }
            if resp.clicked() {
                self.steam.list = i;
            }
            x = rect.right() + 24.0;
        }
        let (_, under, more, items, sort) = lists[self.steam.list.min(3)];
        ui.add_space(3.0);
        web::paragraph(ui, under, w::font(15.0), 20.0, TEXT, 1);
        ui.add_space(14.0);
        let wide = (ui.available_width() - 16.0) / 2.0;
        for (r, pair) in items.chunks(2).enumerate() {
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 127.0), Sense::hover());
            for (i, item) in pair.iter().enumerate() {
                row_card(ui, ctx, ("row", r, i), Rect::from_min_size(line.min + vec2((wide + 16.0) * i as f32, 0.0), vec2(wide, 111.0)), item);
            }
        }
        ui.add_space(-4.0);
        if outline(ui, more).clicked() {
            self.steam.query = ItemQuery { sort: sort.into(), days: if sort == "trend" { 90 } else { 0 }, ..query(app) };
            self.go(ctx, app, "browse");
        }
    }

    /// The field over the tags, with the button to go on beside it. True when to search.
    fn search(&mut self, ui: &mut Ui, name: &str, narrow: bool) -> bool {
        let wide = if narrow { 239.0 } else { 260.0 };
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
        let field = row.with_max_x(row.left() + wide);
        ui.painter().rect_filled(field, CornerRadius::same(2), FIELD);
        let dark = field.shrink2(vec2(8.0, 7.5));
        ui.painter().rect_filled(dark, CornerRadius::ZERO, Color32::from_black_alpha(135));
        let hint = web::cut(ui.painter(), &t!("Search {game}", game = name), w::font(13.0), TEXT, dark.width() - 20.0).text().to_owned();
        let edit = web::entry(ui, Id::unique("steam-workshop-search"), dark.shrink2(vec2(10.0, 0.0)), &mut self.steam.words, (&hint, TEXT));
        let glass = Rect::from_min_size(pos2(field.right() + 4.0, row.top()), vec2(36.0, 42.0));
        let resp = web::spot(ui, "search-go", glass, t!("Search"));
        ui.painter().rect_filled(glass, CornerRadius::same(2), w::mix(FIELD, hex(0x67707b), web::over(ui, &resp)));
        glyphs::paint(ui, Rect::from_center_size(glass.center(), Vec2::splat(18.0)), glyphs::SEARCH, hex(0xb8bcbf));
        resp.clicked() || edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
    }

    fn browse(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx, app: AppId, about: Option<&About>, items: Option<&client::web_pages::Items>) {
        let before = self.steam.query.clone();
        let collections = self.steam.query.section == "collections";
        let title = match self.steam.query.mine.as_str() {
            "mysubscriptions" => t!("Subscribed Items"),
            "myfavorites" => t!("Favorited Items"),
            _ if collections => t!("Collections"),
            _ => t!("Items|workshop"),
        };
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
        let end = s::line(ui.painter(), head.min + vec2(0.0, 11.5), Align::Min, &t!("Browsing: {what}", what = title), w::font(18.0), hex(0xf1f2f3)).right();
        if !collections {
            s::line(ui.painter(), pos2(end + 13.0, head.top() + 11.5), Align::Min, t!("(Subscribe to add to your game)"), s::font_light(18.0), hex(0xa0a3a8));
        }
        if let Some(items) = items {
            s::line(ui.painter(), head.min + vec2(0.0, 41.5), Align::Min, &t!("{n} entries matching filters", n = web::count(items.total)), w::font(14.0), TEXT);
        }
        // The search at the left, the order at the right.
        let row = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 42.0));
        let name = about.map_or("", |a| &a.name).to_owned();
        if self.search(ui, &name, false) {
            self.steam.query.search = self.steam.words.trim().to_owned();
        }
        let sort = Rect::from_min_max(pos2(row.right() - 341.0, row.top()), row.max);
        let orders = orders();
        let shown = orders.iter().find(|o| o.0 == self.steam.query.sort && o.1 == self.steam.query.days).map_or("", |o| &o.2);
        let resp = web::spot(ui, "sort", sort, shown);
        ui.painter().rect_filled(sort, CornerRadius::ZERO, Color32::from_black_alpha(94));
        for (i, wide) in [23.0, 16.0, 9.0].into_iter().enumerate() {
            ui.painter().hline(sort.left() + 11.0..=sort.left() + 11.0 + wide * 0.7, sort.center().y - 5.0 + 5.0 * i as f32, Stroke::new(1.5, TEXT));
        }
        let down = pos2(sort.left() + 30.0, sort.center().y);
        ui.painter().vline(down.x, down.y - 6.0..=down.y + 6.0, Stroke::new(1.5, TEXT));
        ui.painter().add(egui::Shape::line(vec![down + vec2(-4.0, 2.5), down + vec2(0.0, 6.5), down + vec2(4.0, 2.5)], Stroke::new(1.5, TEXT)));
        let color = w::mix(hex(0xc4c4c4), Color32::WHITE, web::over(ui, &resp));
        s::galley(ui.painter(), pos2(sort.right() - 47.0, sort.center().y), Align::Max, web::cut(ui.painter(), shown, w::font(15.0), color, 250.0), color);
        let c = sort.right_center() - vec2(19.5, 0.0);
        ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-8.0, -5.0), c + vec2(8.0, -5.0), c + vec2(0.0, 5.5)], color, Stroke::NONE));
        s::menu_under(&resp, 0, |ui| {
            for (sort, days, label) in &orders {
                if s::menu_check(ui, label, *sort == self.steam.query.sort && *days == self.steam.query.days).clicked() {
                    (self.steam.query.sort, self.steam.query.days) = ((*sort).to_owned(), *days);
                }
            }
        });
        ui.add_space(12.0);
        let all = ui.available_rect_before_wrap();
        let place = |from: f32, to: f32| egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(from, all.top()), pos2(to, f32::INFINITY)));
        let mut side = ui.new_child(place(all.left(), all.left() + 283.0));
        side.spacing_mut().item_spacing = Vec2::ZERO;
        if let Some(about) = about {
            self.filters(&mut side, about);
        }
        let mut main = ui.new_child(place(all.left() + 307.0, all.right()));
        main.spacing_mut().item_spacing = Vec2::ZERO;
        match items {
            None => w::loading(&mut main, t, t!("Loading…")),
            Some(items) if items.items.is_empty() => {
                main.add_space(40.0);
                web::paragraph(&mut main, t!("There are no items matching your search or filters."), w::font(16.0), 24.0, TEXT, 0);
            }
            Some(items) => {
                cards(&mut main, ctx, "browse", &items.items, 4);
                let pages = items.pages.max(1);
                if pages > 1 {
                    main.add_space(8.0);
                    let page = self.steam.query.page;
                    let from = (page as u64 - 1) * 30 + 1;
                    let text = t!("Showing {from}-{to} of {total} entries", from = from, to = from + items.items.len() as u64 - 1, total = web::count(items.total));
                    let (bar, _) = main.allocate_exact_size(vec2(main.available_width(), 32.0), Sense::hover());
                    main.painter().rect_filled(bar, CornerRadius::same(2), Color32::from_black_alpha(94));
                    if let Some(to) = parts::pages_at(&main, "workshop-pages", bar.left() + 12.0..=bar.right() - 6.0, bar.center().y, parts::QUIET, &text, page, pages) {
                        self.steam.query.page = to;
                        ui.scroll_to_rect(Rect::from_min_size(head.min, vec2(1.0, 1.0)), Some(Align::TOP));
                    }
                }
            }
        }
        let bottom = side.min_rect().bottom().max(main.min_rect().bottom());
        ui.allocate_rect(all.with_max_y(bottom), Sense::hover());
        // Another choice begins at the first page.
        if (ItemQuery { page: before.page, ..self.steam.query.clone() }) != before {
            self.steam.query.page = 1;
        }
        let _ = app;
    }

    /// The column of a list: the account's own, the tags with + and -.
    fn filters(&mut self, ui: &mut Ui, about: &About) {
        side_panel(ui, |ui| {
            let query = &mut self.steam.query;
            group_title(ui, &t!("Special filters:"));
            let own = [("", t!("None|filter")), ("mysubscriptions", t!("Subscribed Items")), ("myfavorites", t!("Favorited Items"))];
            let shown = own.iter().find(|o| o.0 == query.mine).map_or("", |o| o.1);
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
            let resp = web::spot(ui, "own", rect, shown);
            ui.painter().rect_filled(rect, CornerRadius::same(2), w::mix(FIELD, hex(0x67707b), 0.5 * web::over(ui, &resp)));
            s::line(ui.painter(), rect.left_center() + vec2(8.0, 0.0), Align::Min, shown, w::font_medium(13.0), hex(0xf1f2f3));
            s::arrow_down(ui.painter(), rect.right_center() - vec2(15.0, 0.0), hex(0xf1f2f3));
            s::menu_under(&resp, 0, |ui| {
                for (mine, label) in own {
                    if s::menu_check(ui, label, query.mine == mine).clicked() {
                        query.mine = mine.into();
                    }
                }
            });
            for (g, group) in about.tags.iter().enumerate() {
                ui.add_space(if g == 0 { 21.0 } else { 18.0 });
                group_title(ui, if group.name.is_empty() { t!("Categories|workshop") } else { &group.name });
                // Twelve can be seen, the others are scrolled to.
                ui.add_space(-4.0);
                egui::ScrollArea::vertical().id_salt(("steam-workshop-tags", g)).max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                    for (tag, label, _) in &group.tags {
                        tag_choice(ui, query, group.single.then_some(&group.tags), tag, label);
                    }
                });
            }
            if !(query.with.is_empty() && query.without.is_empty() && query.search.is_empty()) {
                ui.add_space(20.0);
                if web::link(ui, t!("Clear all"), w::font(13.0), BLUE).clicked() {
                    query.with.clear();
                    query.without.clear();
                    query.search.clear();
                    self.steam.words.clear();
                }
            }
        });
    }

    // ---------- the front with every game ----------

    fn shops_page(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        let language = i18n::language().steam_name().to_owned();
        let state = ctx.state;
        let ask = |request: Request| {
            let got = state.web_pages.get(&request);
            if got.is_none() && page_wanted(&request) {
                ctx.send(Command::WebPage(request));
            }
            got
        };
        let list = |page: u32, sort| Request::Workshops { sort, page: page.max(1), language: language.clone() };
        // The news come with the first page of the usual order.
        let first = ask(list(1, ShopSort::MostRecent));
        let shown = ask(list(self.steam.page, self.steam.sort));
        let found = (!self.steam.find.is_empty()).then(|| ask(Request::FindWorkshops { text: self.steam.find.clone(), language: language.clone() }));
        let mut go = None;
        w::page_scroll(ui, egui::ScrollArea::vertical().id_salt("steam-workshops").auto_shrink([false, false])).show(ui, |ui| {
            let top = ui.cursor().top();
            banner(ui);
            w::centered(ui, FRONT, 20.0, |ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                self.front(ui, t, shown, found, &mut go);
                ui.add_space(20.0);
                news(ui, t, ctx, first);
                web::end(ui, top, 40.0);
            });
        });
        if let Some(app) = go {
            ctx.navigate("workshop", Some(app.to_string()));
        }
    }

    /// Title, then the box to browse all Workshops: list, order, pages.
    fn front(&mut self, ui: &mut Ui, t: &Theme, shown: Option<Result<&Page, &String>>, found: Option<Option<Result<&Page, &String>>>, go: &mut Option<AppId>) {
        // The first 102 points lie under the band.
        ui.add_space(102.0);
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 204.0), Sense::hover());
        let end = web::link_at(ui, "home", head.min + vec2(0.0, 83.0), t!("Workshop Home"), w::font(14.0), hex(0xebebeb));
        if end.clicked() {
            (self.steam.sort, self.steam.page) = (ShopSort::MostRecent, 1);
        }
        if web::link_at(ui, "about", pos2(end.rect.right() + 4.0, head.top() + 83.0), t!("About Steam Workshop"), w::font(14.0), hex(0xebebeb)).clicked() {
            crate::links::open_http("https://steamcommunity.com/workshop/workshopsubmitinfo/");
        }
        s::galley(ui.painter(), head.min + vec2(0.0, 124.0), Align::Min, web::cut(ui.painter(), t!("Create, discover, and play content for your game"), w::font(30.0), Color32::WHITE, head.width()), Color32::WHITE);
        let mut under = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(head.min + vec2(0.0, 144.0), head.max)));
        let here = format!("[url=https://steamcommunity.com/workshop/workshopsubmitinfo/]{}[/url]", t!("here|workshop"));
        let words = t!("Browse the pages below to find player created content for your games. Interested in creating content? Click {here} to learn more.", here = here);
        let grey = Theme { text: hex(0x737373), accent: hex(0x99a1a8), ..t.clone() };
        if let Some(rich::Click::Link(url)) = rich::show(&mut under, &grey, &rich::parse(&words), 14.0) {
            crate::links::open_http(&url);
        }

        // The box.
        let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), 491.0), Sense::hover());
        let p = ui.painter().clone();
        // Blue, darker towards all four edges.
        p.add(s::shaded(all, 24, 12, 0.0, |at| {
            let light = |far: f32| 1.0 - 0.5 * (1.0 - far / 200.0).max(0.0).powi(2);
            let k = light(at.x - all.left()) * light(all.right() - at.x) * light(at.y - all.top()) * light(all.bottom() - at.y);
            w::mix(hex(0x1b2838), hex(0x264156), k)
        }));
        let bar = all.with_max_y(all.top() + 50.0);
        p.rect_filled(bar, CornerRadius::ZERO, Color32::from_black_alpha(153));
        let end = s::line(&p, bar.left_center() + vec2(10.0, -1.0), Align::Min, t!("Browse|all workshops"), w::font(21.0), Color32::WHITE).right();
        s::line(&p, pos2(end + 6.0, bar.center().y - 1.0), Align::Min, t!("all Workshops"), w::font(21.0), hex(0x99a1a8));
        let search = Rect::from_min_size(pos2(all.right() - 290.0, all.top() + 9.0), vec2(280.0, 32.0));
        if find_box(ui, search, &mut self.steam.typed) {
            self.steam.find = self.steam.typed.trim().to_owned();
        }
        if self.steam.typed.trim().is_empty() {
            self.steam.find.clear();
        }
        // Two rows of four.
        let empty = Shops::default();
        let (shops, total): (Vec<&Shop>, u64) = match (&found, shown) {
            (Some(Some(Ok(Page::FoundWorkshops(list)))), _) => (list.iter().take(8).collect(), list.len().min(8) as u64),
            (Some(_), _) => (empty.shops.iter().collect(), 0),
            (None, Some(Ok(Page::Workshops(s)))) => (s.shops.iter().collect(), s.total),
            _ => (Vec::new(), 0),
        };
        let waiting = matches!(&found, Some(None)) || found.is_none() && shown.is_none();
        for r in 0..2 {
            let row = Rect::from_min_size(all.min + vec2(10.0, 70.0 + 193.0 * r as f32), vec2(740.0, 183.0));
            w::gradient(&p, row, Color32::from_black_alpha(0), Color32::from_black_alpha(153), false);
            p.hline(row.x_range(), row.bottom() - 0.5, Stroke::new(1.0, hex(0x1b5068)));
            for (i, shop) in shops.iter().skip(r * 4).take(4).enumerate() {
                if stack(ui, (r, i), Rect::from_min_size(row.min + vec2(8.0 + 185.0 * i as f32, 0.0), vec2(168.0, 183.0)), shop) {
                    *go = Some(shop.app_id);
                }
            }
        }
        if shops.is_empty() {
            let middle = pos2(all.left() + 380.0, all.top() + 240.0);
            if waiting {
                let mut wait = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(middle, vec2(300.0, 160.0))));
                w::loading(&mut wait, t, t!("Loading…"));
            } else {
                s::line(&p, middle, Align::Center, t!("No Workshop found"), w::font(16.0), web::GREY);
            }
        }
        // The orders at the right.
        let mut side = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(all.right() - 180.0, all.top() + 68.0), all.max)));
        side.spacing_mut().item_spacing = Vec2::ZERO;
        let (title, _) = side.allocate_exact_size(vec2(180.0, 26.5), Sense::hover());
        s::galley(side.painter(), title.left_top() + vec2(0.0, 9.0), Align::Min, web::cut(side.painter(), &t!("Sort Workshops by").to_uppercase(), w::font(12.0), hex(0x979797), 176.0), hex(0x979797));
        for (i, sort) in ShopSort::ALL.into_iter().enumerate() {
            if i > 0 {
                side.add_space(3.0);
            }
            let label = match sort {
                ShopSort::MostRecent => t!("Most Recent"),
                ShopSort::Alphabetical => t!("Alphabetical|workshop"),
                ShopSort::RecentlyPlayed => t!("Recently Played"),
                ShopSort::Owned => t!("Your Games"),
                ShopSort::RecentlyVisited => t!("Recently Viewed"),
            };
            if parts::option(&mut side, label, None, sort == self.steam.sort && self.steam.find.is_empty(), 14.0).clicked() {
                (self.steam.sort, self.steam.page) = (sort, 1);
                self.steam.typed.clear();
                self.steam.find.clear();
            }
        }
        if found.is_none() && total > 0 {
            let page = self.steam.page.max(1);
            let from = (page as u64 - 1) * SHOPS as u64 + 1;
            let text = t!("Showing {from}-{to} of {total}|workshops", from = from, to = from + shops.len() as u64 - 1, total = web::count(total));
            if let Some(page) = parts::pages_at(ui, "workshops", all.left() + 20.0..=all.left() + 740.0, all.top() + 468.0, (hex(0x969696), Color32::BLACK), &text, page, total.div_ceil(SHOPS as u64) as u32) {
                self.steam.page = page;
            }
        }
    }
}

/// The band at the top of the front: a drawing board with the name on it.
/// Steam has its logo there, which stays out.
fn banner(ui: &mut Ui) {
    let from = ui.cursor().min;
    let wide = ui.available_width();
    let p = ui.painter().clone();
    let band = Rect::from_min_size(pos2(from.x + (wide - 1023.0) / 2.0, from.y), vec2(1023.0, 102.0));
    p.add(s::shaded(band, 24, 1, 0.0, |at| {
        let x = ((at.x - band.center().x).abs() / (band.width() / 2.0)).min(1.0);
        hex(0x34517f).gamma_multiply(1.0 - x.powi(5))
    }));
    let line = |x: f32| Color32::from_white_alpha((12.0 * (1.0 - ((x - band.center().x).abs() / 511.0).powi(4)).max(0.0)) as u8);
    for i in 1..102 {
        let x = band.left() + 10.0 * i as f32;
        p.vline(x, band.y_range(), Stroke::new(1.0, line(x)));
    }
    let inner = band.shrink2(vec2(70.0, 0.0));
    for i in 0..10 {
        p.hline(inner.x_range(), band.top() + 4.5 + 10.0 * i as f32, Stroke::new(1.0, Color32::from_white_alpha(10)));
    }
    let left = from.x + (wide - FRONT) / 2.0 + 2.0;
    let ink = hex(0xc7d5e6);
    // A cog and a ruler instead of the logo.
    glyphs::paint(ui, Rect::from_center_size(pos2(left + 42.0, band.top() + 54.0), Vec2::splat(56.0)), glyphs::COG, ink);
    p.circle_filled(pos2(left + 42.0, band.top() + 54.0), 9.0, hex(0x34517f));
    let text = s::capitals(&p, t!("Workshop|banner"), w::font_bold(32.0), 1.5, ink);
    s::galley(&p, pos2(left + 88.0, band.top() + 58.0), Align::Min, text, ink);
    // The page has no light of its own under the band.
}

/// The field to look for a Workshop, dark with a blue button.
fn find_box(ui: &mut Ui, rect: Rect, value: &mut String) -> bool {
    ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::BLACK);
    w::gradient(ui.painter(), rect.shrink(1.0), hex(0x23211f), hex(0x35322f), false);
    let glass = Rect::from_min_max(pos2(rect.right() - 31.0, rect.top() + 2.0), rect.max - vec2(2.0, 2.0));
    let resp = web::spot(ui, "find-go", glass, t!("Search"));
    let k = web::over(ui, &resp);
    w::gradient(ui.painter(), glass, w::mix(hex(0x5b7bb0), web::LINK, 0.4 * k), w::mix(hex(0x34507e), web::LINK, 0.4 * k), false);
    glyphs::paint(ui, Rect::from_center_size(glass.center(), Vec2::splat(17.0)), glyphs::SEARCH, hex(0xe6e6e6));
    let edit = web::entry(ui, Id::unique("steam-workshops-find"), rect.shrink2(vec2(6.0, 1.0)).with_max_x(glass.left() - 4.0), value, (t!("Search for a Workshop"), hex(0x8a8a88)));
    resp.clicked() || edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

/// A Workshop on the front: a pile of its items, the game's picture over it. True when clicked.
fn stack(ui: &mut Ui, id: (usize, usize), rect: Rect, shop: &Shop) -> bool {
    let resp = web::spot(ui, ("shop", id), rect, &shop.name);
    let k = web::over(ui, &resp);
    let p = ui.painter().clone();
    // The pile: two sheets behind the picture, in a box with its flaps open.
    let picture = Rect::from_min_size(rect.min + vec2(6.0, 15.0), vec2(149.0, 92.0));
    for (left, right, up, color) in [(4.0, 0.0, 9.0, hex(0x53504c)), (9.0, 7.0, 5.0, hex(0x3c3f46))] {
        p.rect_filled(Rect::from_min_max(picture.min + vec2(left, -up), picture.max + vec2(right, 0.0)), CornerRadius::ZERO, color);
    }
    for (out, inside) in [(rect.left(), picture.left()), (rect.right(), picture.right() + 7.0)] {
        p.add(egui::Shape::convex_polygon(vec![pos2(out, picture.bottom()), pos2(inside, picture.bottom()), pos2(inside, picture.bottom() - 5.0)], hex(0x323233), Stroke::NONE));
    }
    p.rect_filled(picture, CornerRadius::ZERO, hex(0x3a3a3a));
    if let Some(url) = &shop.item {
        w::paint_cover(ui, picture, url, CornerRadius::ZERO);
    }
    let front = Rect::from_min_max(pos2(rect.left(), picture.bottom()), rect.max - vec2(0.0, 1.0));
    w::gradient(&p, front, w::mix(hex(0x2c465a), hex(0x35607f), k), w::mix(hex(0x1a1a1a), hex(0x24425a), k), false);
    let logo = Rect::from_min_size(pos2(rect.left() + 25.0, picture.bottom() + 7.0), vec2(120.0, 45.0));
    if let Some(url) = &shop.logo {
        if !w::paint_cover(ui, logo, url, CornerRadius::ZERO) {
            s::galley(&p, logo.center(), Align::Center, web::cut(&p, &shop.name, w::font(12.0), hex(0x99a1a8), 116.0), hex(0x99a1a8));
        }
    }
    let grey = w::mix(hex(0x99a1a8), Color32::WHITE, k);
    let words = if shop.items == 0 && !shop.new { shop.name.clone() } else if k > 0.5 { t!("View {n} items", n = web::count(shop.items)) } else { t!("{n} item(s)", n = web::count(shop.items)) };
    s::galley(&p, pos2(rect.center().x, rect.bottom() - 11.0), Align::Center, web::cut(&p, &words, w::font(14.0), grey, rect.width() - 8.0), grey);
    if shop.new {
        // A ribbon over the corner.
        let (x, y) = (picture.left(), picture.top() - 9.0);
        p.add(egui::Shape::convex_polygon(vec![pos2(x + 27.0, y), pos2(x + 54.0, y), pos2(x, y + 54.0), pos2(x, y + 27.0)], hex(0xe0923a), Stroke::NONE));
        let text = p.layout_no_wrap(t!("NEW!|workshop").to_owned(), w::font_bold(11.0), Color32::WHITE);
        let half = text.size() / 2.0;
        let mut turned = egui::epaint::TextShape::new(pos2(x + 20.5, y + 20.5) - half, text, Color32::WHITE);
        turned = turned.with_angle_and_anchor(-std::f32::consts::FRAC_PI_4, egui::Align2::CENTER_CENTER);
        p.add(turned);
    }
    resp.clicked()
}

/// Steam's news about the Workshop at the left, what the Workshop is at the right.
fn news(ui: &mut Ui, t: &Theme, ctx: &mut Ctx, page: Option<Result<&Page, &String>>) {
    let news = match page {
        Some(Ok(Page::Workshops(s))) => &s.news[..],
        _ => &[],
    };
    parts::columns(
        ui,
        ctx,
        |ui, ctx| {
            ui.set_max_width(637.0);
            let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
            s::line(ui.painter(), head.left_center(), Align::Min, &t!("Latest Workshop news").to_uppercase(), w::font(14.0), hex(0x99a1a8));
            for item in news {
                let top = ui.cursor().top() + 7.0;
                parts::part_light(ui, top);
                ui.add_space(39.0);
                if title_link(ui, &item.title) {
                    crate::links::open_http(&item.url);
                }
                ui.add_space(1.0);
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
                let end = s::line(ui.painter(), line.left_center(), Align::Min, &format!("{} - ", item.when), w::font(14.0), hex(0x737e87)).right();
                s::line(ui.painter(), pos2(end, line.center().y), Align::Min, &item.author, w::font(14.0), hex(0xebebeb));
                ui.add_space(20.0);
                let rest = Theme { text: hex(0xbfc3c7), accent: hex(0xebebeb), ..t.clone() };
                if let Some(rich::Click::Link(url)) = rich::show_as(ui, &rest, &rich::parse(&item.html), (14.0, 19.0, 14.0)) {
                    if let Some(action) = crate::links::web_action(&url) {
                        ctx.act(action);
                    }
                }
                ui.add_space(20.0);
                let label = t!("View the {n} comments", n = item.comments);
                let text = ui.painter().layout_no_wrap(label.clone(), w::font(15.0), Color32::PLACEHOLDER);
                let (rect, _) = ui.allocate_exact_size(vec2(text.size().x + 52.0, 32.0), Sense::hover());
                let resp = web::spot(ui, ("news", &item.url), rect, &label);
                let k = web::over(ui, &resp);
                ui.painter().rect_filled(rect, CornerRadius::ZERO, w::mix(hex(0x111b26), hex(0x35526b), k));
                glyphs::paint(ui, Rect::from_center_size(rect.left_center() + vec2(24.0, 0.0), Vec2::splat(14.0)), glyphs::BUBBLE, hex(0x9a9ea3));
                s::galley(ui.painter(), rect.left_center() + vec2(36.0, 0.0), Align::Min, text, w::mix(web::LINK, Color32::WHITE, k));
                if resp.clicked() {
                    crate::links::open_http(&item.url);
                }
                ui.add_space(26.0);
            }
        },
        |ui, ctx| {
            ui.add_space(25.0);
            yours(ui, ctx);
            ui.add_space(16.0);
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 47.0), Sense::hover());
            w::gradient(ui.painter(), row, Color32::from_black_alpha(51), Color32::from_black_alpha(128), true);
            let c = row.left_center() + vec2(19.0, 1.0);
            ui.painter().rect_filled(Rect::from_center_size(c, Vec2::splat(14.0)), CornerRadius::same(2), hex(0xe8953c));
            for r in [4.0, 8.0] {
                let arc: Vec<_> = (0..=6).map(|i| c + vec2(-5.0, 5.0) + Vec2::angled(-std::f32::consts::FRAC_PI_2 * i as f32 / 6.0) * r).collect();
                ui.painter().add(egui::Shape::line(arc, Stroke::new(1.5, Color32::WHITE)));
            }
            ui.painter().circle_filled(c + vec2(-4.0, 4.0), 1.5, Color32::WHITE);
            if web::link_at(ui, "rss", row.left_center() + vec2(32.0, 0.0), t!("Subscribe to RSS Feed"), w::font(14.0), hex(0xebebeb)).clicked() {
                crate::links::open_in_browser("https://steamcommunity.com/games/SteamWorkshop/rss");
            }
        },
    );
}

/// A large blue title that wraps. True when clicked.
fn title_link(ui: &mut Ui, text: &str) -> bool {
    let format = egui::TextFormat { line_height: Some(22.0), ..egui::TextFormat::simple(w::font(24.0), Color32::PLACEHOLDER) };
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = ui.available_width() - 20.0;
    let galley = ui.painter().layout_job(job);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, text));
    let color = w::mix(parts::HEAD, Color32::WHITE, web::over(ui, &resp));
    ui.painter().galley(rect.min, galley, color);
    s::focus(ui, &resp, rect, CornerRadius::ZERO);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The black panel with the account's own files, 353 high.
fn yours(ui: &mut Ui, ctx: &mut Ctx) {
    let me = ctx.state.steam_id;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 353.0), Sense::hover());
    let p = ui.painter().clone();
    w::gradient(&p, rect, hex(0x223249), hex(0x0b1017), false);
    let inner = rect.shrink(1.0);
    p.rect_filled(inner, CornerRadius::ZERO, hex(0x040508));
    w::gradient(&p, inner.with_max_y(inner.top() + 120.0), hex(0x16202d), hex(0x040508), false);
    let mut y = rect.top() + 14.0;
    if me != 0 {
        let face = Rect::from_min_size(inner.min, Vec2::splat(84.0));
        let hash = ctx.state.personas.get(&me).and_then(|p| p.avatar_hash.clone());
        w::paint_cover(ui, face, &art::avatar(hash.as_deref()), CornerRadius::ZERO);
        let files = |ctx: &mut Ctx, kind: &str| ctx.navigate("user_files", Some(format!("{me}/{kind}")));
        if web::link_at(ui, "yours", rect.min + vec2(85.0, 19.0), t!("Your Workshop Files"), w::font(16.0), parts::HEAD).clicked() {
            files(ctx, "workshop");
        }
        let more = web::link_at(ui, "your-files", rect.min + vec2(85.0, 42.0), t!("Your Files"), w::font(14.0), hex(0xebebeb));
        s::arrow_down(ui.painter(), more.rect.right_center() + vec2(9.0, 0.0), hex(0xebebeb));
        s::menu_under(&more, 0, |ui| {
            for (kind, label) in [("workshop", t!("Workshop items")), ("collections", t!("Collections")), ("guides", t!("Guides")), ("screenshots", t!("Screenshots")), ("artwork", t!("Artwork|steam")), ("videos", t!("Videos"))] {
                if s::menu_item(ui, label).clicked() {
                    files(ctx, kind);
                }
            }
        });
        y = rect.top() + 100.0;
    }
    let mut text = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(pos2(rect.left() + 13.0, y), rect.max - vec2(13.0, 0.0))));
    text.spacing_mut().item_spacing = Vec2::ZERO;
    parts::panel_title(&mut text, t!("About Steam Workshop"));
    text.add_space(6.0);
    for words in [
        t!("The Steam Workshop is a place to post, find, rate and download new content and mods that players have made for your games."),
        t!("Games use the Workshop in different ways, but everything in it is made by members of the Steam community like you."),
    ] {
        web::paragraph(&mut text, words, w::font(13.0), 15.0, hex(0x99a1a8), 0);
        text.add_space(13.0);
    }
}

// ---------- pieces of the newer pages ----------

/// The ground: grey, with the picture of the game blurred at the top and a
/// grid of 16 points, every fifth line stronger.
fn ground(ui: &Ui, app: AppId) {
    let from = ui.cursor().min;
    let screen = ui.clip_rect();
    ui.painter().rect_filled(screen, CornerRadius::ZERO, GROUND);
    let area = Rect::from_min_size(from, vec2(ui.available_width(), 1000.0));
    if let Some(shape) = w::blurred_background_shape(ui, area, area, &art::hero(app)) {
        ui.painter().add(shape);
        // Only a little of it comes through, and nothing at the sides and at the end.
        ui.painter().add(s::shaded(area, 32, 16, 0.0, |at| {
            let side = ((at.x - area.left()).min(area.right() - at.x) - 20.0).max(0.0) / 340.0;
            let end = (area.bottom() - 60.0 - at.y).max(0.0) / 160.0;
            GROUND.gamma_multiply(1.0 - 0.22 * side.min(1.0) * end.min(1.0))
        }));
    }
    let grid = Rect::from_min_size(from, vec2(ui.available_width(), 1500.0)).intersect(screen);
    let fade = |y: f32| (1.0 - ((y - from.y) / 1500.0)).clamp(0.0, 1.0);
    let line = |i: u32, k: f32| Color32::from_white_alpha(((if i % 5 == 0 { 15.0 } else { 7.0 }) * k) as u8);
    for i in 0..94 {
        let y = from.y + 1.5 + 16.0 * i as f32;
        if grid.y_range().contains(y) {
            ui.painter().hline(area.x_range(), y, Stroke::new(1.0, line(i, fade(y))));
        }
    }
    for i in 0..(area.width() / 16.0) as u32 + 1 {
        let x = from.x + 1.5 + 16.0 * i as f32;
        let column = Rect::from_min_max(pos2(x - 0.5, grid.top()), pos2(x + 0.5, grid.bottom()));
        w::gradient(ui.painter(), column, line(i, fade(grid.top())), line(i, fade(grid.bottom())), false);
    }
}

/// A flat button 36 high whose corner is at `at`.
fn solid(ui: &Ui, id: &str, anchor: egui::Align2, at: egui::Pos2, label: &str, fill: Color32) -> Response {
    let text = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), Color32::PLACEHOLDER);
    let rect = anchor.anchor_size(at, vec2((text.size().x + 32.0).round(), 36.0));
    let resp = web::spot(ui, id, rect, label);
    ui.painter().rect_filled(rect, CornerRadius::same(2), w::mix(fill, Color32::WHITE, 0.2 * web::over(ui, &resp)));
    s::galley(ui.painter(), rect.center(), Align::Center, text, Color32::WHITE);
    resp
}

/// A button with a blue edge, 36 high.
fn outline(ui: &mut Ui, label: &str) -> Response {
    let text = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), Color32::PLACEHOLDER);
    let (rect, _) = ui.allocate_exact_size(vec2((text.size().x + 34.0).round(), 36.0), Sense::hover());
    let resp = web::spot(ui, ("outline", label), rect, label);
    let k = web::over(ui, &resp);
    ui.painter().rect_filled(rect, CornerRadius::same(2), BLUE.gamma_multiply(k));
    parts::frame(ui.painter(), rect, BLUE, 2);
    s::galley(ui.painter(), rect.center(), Align::Center, text, w::mix(BLUE, Color32::WHITE, k));
    resp
}

/// Two bands that meet in a point.
fn chevron(ui: &Ui, c: egui::Pos2, forward: bool, size: f32, color: Color32) {
    let x = |v: f32| c.x + if forward { v } else { -v } * size;
    let points = vec![pos2(x(-0.4), c.y - size), pos2(x(0.5), c.y), pos2(x(-0.4), c.y + size)];
    ui.painter().add(egui::Shape::line(points, Stroke::new(size * 0.42, color)));
}

/// A heading with a line under it, and the way to all of it at the right. True when clicked.
fn section(ui: &mut Ui, title: &str, under: &str, all: bool) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 49.0), Sense::hover());
    s::line(ui.painter(), rect.min + vec2(0.0, 14.5), Align::Min, title, w::font_semibold(20.0), Color32::WHITE);
    s::line(ui.painter(), rect.min + vec2(0.0, 39.0), Align::Min, under, w::font(15.0), TEXT);
    all && {
        let label = t!("See all");
        let wide = ui.painter().layout_no_wrap(label.to_owned(), w::font(13.0), BLUE).size().x + 34.0;
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(rect.right() - wide, rect.top() + 12.5), vec2(wide, 36.0))));
        outline(&mut right, label).clicked()
    }
}

/// The ground of a card: lit at the left, a third down.
fn card_ground(p: &egui::Painter, rect: Rect, k: f32) {
    let (from, to) = (w::mix(hex(0x34393f), hex(0x4a515c), k), w::mix(hex(0x1b1d21), hex(0x2a2e35), k));
    p.add(s::shaded(rect, 8, 8, 0.0, |at| {
        let x = (at.x - rect.left()) / rect.width() - 0.17;
        let y = (at.y - rect.top()) / rect.height() - 0.35;
        w::mix(from, to, ((x / 0.62).powi(2) + (y / 0.99).powi(2)).sqrt().min(1.0))
    }));
}

/// Stars of the newer pages: blue ones, and outlines for the rest.
fn stars(ui: &Ui, at: egui::Pos2, item: &Shared) {
    for i in 0..5u8 {
        let rect = Rect::from_min_size(at + vec2(16.0 * i as f32, 0.0), Vec2::splat(14.0));
        match item.stars {
            Some(n) if i < n => glyphs::paint(ui, rect, glyphs::STAR, BLUE),
            stars => glyphs::paint(ui, rect, glyphs::STAR_LINE, if stars.is_some() { hex(0x67707b) } else { hex(0x484c53) }),
        }
    }
}

fn by(author: &str) -> String {
    if author.is_empty() { String::new() } else { t!("By {name}|web", name = author) }
}

/// An item: a square picture, stars, title and author under it.
fn card(ui: &mut Ui, ctx: &mut Ctx, id: impl std::hash::Hash + std::fmt::Debug, rect: Rect, item: &Shared) {
    let e = &item.entry;
    let resp = web::spot(ui, id, rect, &e.title);
    if !ui.is_rect_visible(rect) {
        return;
    }
    let k = web::over(ui, &resp);
    let p = ui.painter().clone();
    card_ground(&p, rect, k);
    let picture = Rect::from_min_size(rect.min, Vec2::splat(rect.width()));
    p.rect_filled(picture, CornerRadius::ZERO, hex(0x070707));
    if let Some(url) = &e.preview {
        w::paint_contain(ui, picture, url, Align2::CENTER_CENTER);
    }
    let left = rect.left() + 10.0;
    let y = picture.bottom();
    stars(ui, pos2(left + 1.0, y + 12.0), item);
    let room = rect.width() - 22.0;
    s::galley(&p, pos2(left, y + 38.0), Align::Min, web::cut(&p, &e.title, w::font(15.0), hex(0xe6e8ea), room), hex(0xe6e8ea));
    s::galley(&p, pos2(left, y + 57.5), Align::Min, web::cut(&p, &by(&item.author), w::font(12.0), TEXT, room), TEXT);
    if resp.on_hover_text(&e.title).clicked() {
        ctx.navigate("workshop_item", Some(e.id.to_string()));
    }
}

/// Cards in rows of `columns`, 16 apart.
fn cards(ui: &mut Ui, ctx: &mut Ctx, id: &str, items: &[Shared], columns: usize) {
    let wide = (ui.available_width() - 16.0 * (columns as f32 - 1.0)) / columns as f32;
    for (r, row) in items.chunks(columns).enumerate() {
        let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), wide + 75.5 + 16.0), Sense::hover());
        for (i, item) in row.iter().enumerate() {
            card(ui, ctx, (id, r, i), Rect::from_min_size(line.min + vec2((wide + 16.0) * i as f32, 0.0), vec2(wide, wide + 75.5)), item);
        }
    }
}

/// An item as a wide card, 111 high: picture, title, author, tags, votes.
fn row_card(ui: &mut Ui, ctx: &mut Ctx, id: impl std::hash::Hash + std::fmt::Debug, rect: Rect, item: &Shared) {
    let e = &item.entry;
    let resp = web::spot(ui, id, rect, &e.title);
    if !ui.is_rect_visible(rect) {
        return;
    }
    let p = ui.painter().clone();
    card_ground(&p, rect, web::over(ui, &resp));
    let picture = rect.with_max_x(rect.left() + 88.5);
    p.rect_filled(picture, CornerRadius::ZERO, GROUND);
    if let Some(url) = &e.preview {
        w::paint_contain(ui, picture, url, Align2::CENTER_CENTER);
    }
    let x = picture.right() + 10.0;
    stars(ui, pos2(rect.right() - 95.0, rect.top() + 9.0), item);
    let room = rect.right() - x - 100.0;
    s::galley(&p, pos2(x, rect.top() + 21.5), Align::Min, web::cut(&p, &e.title, w::font(17.0), Color32::WHITE, room), Color32::WHITE);
    s::galley(&p, pos2(x, rect.top() + 40.0), Align::Min, web::cut(&p, &by(&item.author), w::font(12.0), TEXT, room), TEXT);
    let mut at = x;
    for tag in &e.tags {
        let text = p.layout_no_wrap(tag.clone(), w::font(11.0), hex(0x9ea2a8));
        if at + text.size().x + 10.0 > rect.right() - 8.0 {
            break;
        }
        let chip = Rect::from_min_size(pos2(at, rect.top() + 54.0), vec2(text.size().x + 10.0, 24.0));
        p.rect_filled(chip, CornerRadius::same(2), FIELD.gamma_multiply(0.5));
        s::galley(&p, chip.center(), Align::Center, text, hex(0x9ea2a8));
        at = chip.right() + 4.0;
    }
    if item.votes > 0 {
        s::line(&p, pos2(x, rect.top() + 93.0), Align::Min, &t!("{n} ratings", n = web::count(item.votes.into())), w::font(12.0), TEXT);
    }
    if resp.clicked() {
        ctx.navigate("workshop_item", Some(e.id.to_string()));
    }
}

/// The column at the left, dark, as high as what stands in it.
fn side_panel(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let under = ui.painter().add(egui::Shape::Noop);
    let out = egui::Frame::NONE.inner_margin(egui::Margin { left: 10, right: 10, top: 10, bottom: 16 }).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    ui.painter().set(under, s::shaded(out.response.rect, 1, 1, 0.0, |_| hex(0x1c1e24).gamma_multiply(0.42)));
}

fn group_title(ui: &mut Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 23.0), Sense::hover());
    s::galley(ui.painter(), rect.min + vec2(0.0, 9.5), Align::Min, web::cut(ui.painter(), &title.to_uppercase(), w::font(13.0), Color32::WHITE, rect.width()), Color32::WHITE);
}

/// The tags with their numbers on the front. Returns the one that was clicked.
fn tag_counts(ui: &mut Ui, about: &About) -> Option<String> {
    let mut picked = None;
    side_panel(ui, |ui| {
        let needs: Vec<(String, String, u64)> = about.needs.iter().map(|(_, name, n)| (String::new(), name.strip_prefix(&about.name).unwrap_or(name).trim_start_matches([' ', '-', ':', '–']).to_owned(), *n)).collect();
        let groups = about.tags.iter().map(|g| (if g.name.is_empty() { t!("Categories|workshop") } else { g.name.as_str() }, &g.tags)).chain((!needs.is_empty()).then_some((t!("Required DLC"), &needs)));
        for (g, (name, tags)) in groups.enumerate() {
            if g > 0 {
                ui.add_space(18.0);
            }
            group_title(ui, name);
            // A long group scrolls by itself, as on Steam's page.
            let high = (tags.len() as f32 * 23.0).min(410.0);
            egui::ScrollArea::vertical().id_salt(("steam-workshop-group", g)).max_height(high).auto_shrink([false, true]).show(ui, |ui| {
                for (i, (tag, label, n)) in tags.iter().enumerate() {
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 23.0), if tag.is_empty() { Sense::hover() } else { Sense::click() });
                    let k = if tag.is_empty() { 0.0 } else { web::over(ui, &resp) };
                    let color = w::mix(TEXT, Color32::WHITE, k);
                    let count = if *n > 0 { format!("({})", web::count(*n)) } else { String::new() };
                    let y = rect.top() + 10.0;
                    let left = s::line(ui.painter(), pos2(rect.right(), y), Align::Max, &count, w::font(15.0), hex(0x636b74)).left();
                    s::galley(ui.painter(), pos2(rect.left(), y), Align::Min, web::cut(ui.painter(), label, w::font(15.0), color, left - rect.left() - 8.0), color);
                    if tag.is_empty() {
                        continue;
                    }
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, label));
                    s::focus(ui, &resp, rect, CornerRadius::ZERO);
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        picked = Some(tags[i].0.clone());
                    }
                }
            });
        }
    });
    picked
}

/// A tag with its two buttons: items with it, items without it. 25 high.
fn tag_choice(ui: &mut Ui, query: &mut ItemQuery, single: Option<&Vec<(String, String, u64)>>, tag: &str, label: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::hover());
    let y = rect.center().y;
    for (i, with) in [true, false].into_iter().enumerate() {
        let button = Rect::from_min_size(pos2(rect.left() + 25.0 * i as f32, y - 10.0), Vec2::splat(20.0));
        let on = if with { &query.with } else { &query.without }.iter().any(|t| t == tag);
        let hint = if with { t!("Only items with this tag") } else { t!("No items with this tag") };
        let resp = web::spot(ui, (tag, with), button, &format!("{label}: {hint}"));
        let k = web::over(ui, &resp);
        let fill = if on { if with { BLUE } else { hex(0x9a3130) } } else { w::mix(FIELD, hex(0x67707b), k) };
        ui.painter().rect_filled(button, CornerRadius::same(2), fill);
        let line = Stroke::new(1.5, hex(0xe6e8ea));
        ui.painter().hline(button.center().x - 4.0..=button.center().x + 4.0, y, line);
        if with {
            ui.painter().vline(button.center().x, y - 4.0..=y + 4.0, line);
        }
        if resp.on_hover_text(hint).clicked() {
            query.without.retain(|t| t != tag);
            query.with.retain(|t| t != tag && !(with && single.is_some_and(|s| s.iter().any(|o| &o.0 == t))));
            if !on {
                if with { &mut query.with } else { &mut query.without }.push(tag.to_owned());
            }
        }
    }
    s::galley(ui.painter(), pos2(rect.left() + 50.0, y), Align::Min, web::cut(ui.painter(), label, w::font(13.0), TEXT, rect.width() - 50.0), TEXT);
}

/// What the makers of the game say about their Workshop.
fn about_page(ui: &mut Ui, about: &About) {
    egui::Frame::NONE.fill(Color32::from_black_alpha(102)).corner_radius(7).inner_margin(egui::Margin::same(24)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let title = if about.title.is_empty() { t!("About|workshop") } else { &about.title };
        web::paragraph(ui, title, w::font_semibold(20.0), 28.0, Color32::WHITE, 0);
        ui.add_space(10.0);
        web::paragraph(ui, &about.text, w::font(15.0), 22.0, TEXT, 0);
        if !about.more.is_empty() {
            ui.add_space(18.0);
            if outline(ui, t!("Learn More|workshop")).clicked() {
                crate::links::open_http(&about.more);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_of_the_argument_chooses_the_page() {
        let mut state = State::default();
        state.open(620, "");
        assert_eq!((state.view, state.query.app_id, state.query.section.as_str()), (View::Home, 620, "readytouseitems"));
        state.query.with.push("Co-op".into());
        state.open(620, "browse");
        assert_eq!((state.view, state.query.with.len()), (View::Browse, 1));
        // Collections have tags of their own.
        state.open(620, "collections");
        assert_eq!((state.query.section.as_str(), state.query.with.len()), ("collections", 0));
        state.open(730, "browse");
        assert_eq!((state.query.app_id, state.query.section.as_str()), (730, "readytouseitems"));
    }

    #[test]
    fn a_tag_is_wanted_or_not_but_never_both() {
        let mut query = query(620);
        let group = vec![("Easy".to_owned(), "Easy".to_owned(), 0), ("Hard".to_owned(), "Hard".to_owned(), 0)];
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        Theme { widget_style: ui::WidgetStyle::Steam, ..Theme::nevko() }.apply(&ctx);
        let click = |query: &mut ItemQuery, tag: &str, x: f32| {
            let at = pos2(x, 12.0);
            for pressed in [None, Some(true), Some(false)] {
                let mut events = vec![egui::Event::PointerMoved(at)];
                if let Some(pressed) = pressed {
                    events.push(egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() });
                }
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 100.0))), events, ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| {
                    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| tag_choice(ui, query, Some(&group), tag, tag));
                });
                out.textures_delta.clear();
            }
        };
        click(&mut query, "Easy", 10.0);
        assert_eq!(query.with, ["Easy"]);
        click(&mut query, "Hard", 10.0);
        assert_eq!(query.with, ["Hard"], "one of a group");
        click(&mut query, "Hard", 35.0);
        assert_eq!((query.with.len(), query.without.as_slice()), (0, ["Hard".to_owned()].as_slice()));
        click(&mut query, "Hard", 35.0);
        assert!(query.without.is_empty());
    }
}
