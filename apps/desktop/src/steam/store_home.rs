//! The front page of the store: three tall pictures, then the lists of the
//! store and the picks for the account, some in a panel with arrows. While
//! Steam has a sale, its picture and its pattern are behind them.

use super::*;
use store::sale::SaleArt;

/// The tall pictures: 373 x 447 at a width of 1152, 16 apart.
const TALL: f32 = 447.0;

#[derive(Default)]
pub(in super::super) struct State {
    /// The artwork of a sale. It is asked for once with each country and
    /// language, because the page that names it is large.
    sale: Option<Shared<Option<SaleArt>>>,
}

const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

struct List {
    id: String,
    title: String,
    items: Vec<Item>,
}

impl Store {
    /// The artwork of a sale on the front page, once Steam has named it.
    pub(super) fn sale(&mut self) -> Option<SaleArt> {
        if self.view != View::Home {
            return None;
        }
        if self.steam.home.sale.is_none() {
            let api = self.api.clone();
            self.steam.home.sale = Some(self.fetch(async move { api.sale_art().await }));
        }
        match &*self.steam.home.sale.as_ref()?.lock().unwrap() {
            Load::Ready(art) => art.clone(),
            _ => None,
        }
    }

    /// Its picture cannot be loaded: the page stays as on any other day.
    pub(super) fn steam_no_sale(&mut self) {
        self.steam.home.sale = Some(Arc::new(Mutex::new(Load::Ready(None))));
    }

    pub(super) fn steam_home(&mut self, ui: &mut Ui) {
        let sale = self.sale().is_some();
        if sale {
            // What shows of the picture before the first games.
            ui.add_space((ui.available_width() / 2.0).min(450.0) + 15.0);
        }
        let front = match self.front_data() {
            Some(Ok(front)) => front,
            Some(Err(e)) => {
                note(ui, t!("The store didn't load"), &e);
                w::centered(ui, 120.0, 0.0, |ui| {
                    if web::button(ui, t!("Try again"), Look::Tint).clicked() {
                        self.front = None;
                        self.steam.home = Default::default();
                    }
                });
                return;
            }
            None => return waiting(ui, sale),
        };
        // The same choice as on Aurora's own front page: without the games of the
        // account and without what the content filter hides; the picks first.
        let personal = self.personal_sections();
        let mut lists: Vec<List> = Vec::new();
        for section in personal.as_deref().unwrap_or_default().iter().chain(&front.1) {
            let own = section.id.starts_with("you-");
            let items: Vec<Item> = section.items.iter().filter(|i| !self.owned.contains(&i.app_id) && self.safe(i.app_id) != Some(false)).cloned().collect();
            if items.len() >= if own { 3 } else { 1 } {
                lists.push(List { id: section.id.clone(), title: i18n::tr_dyn(&section.title), items });
            }
        }
        let picks = lists.first().is_some_and(|l| l.id.starts_with("you-")).then(|| lists.remove(0));
        let (title, tall) = match picks {
            Some(list) => (list.title, list.items),
            None => (t!("Featured & Recommended").to_owned(), front.0.iter().filter(|i| self.safe(i.app_id) == Some(true)).cloned().collect()),
        };

        if !sale {
            web::glow(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 300.0)), true);
        }
        w::centered(ui, FRONT, 50.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            if !sale {
                ui.add_space(12.0);
                web::heading(ui, &title, None);
            }
            self.tall(ui, &tall);
            for (i, list) in lists.iter().enumerate() {
                // Panels and plain rows in turn, as on Steam's page.
                match i % 4 {
                    0 => self.panel(ui, list, 3),
                    2 => self.panel(ui, list, 5),
                    _ => self.plain(ui, list),
                }
            }
        });
    }

    fn tall(&mut self, ui: &mut Ui, items: &[Item]) {
        let shown = 3.min(items.len().max(1));
        let wide = ((ui.available_width() - 32.0) / 3.0).floor();
        let height = (wide * TALL / 373.0).round();
        let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let pages = items.len().div_ceil(shown).max(1);
        let now = ui.input(|i| i.time);
        self.hero %= pages;
        // It moves on by itself, but not under the pointer.
        if pages > 1 && !resp.contains_pointer() {
            if now - self.hero_changed >= 8.0 {
                self.hero = (self.hero + 1) % pages;
                self.hero_changed = now;
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((8.0 - (now - self.hero_changed)).max(0.1)));
        }
        for i in 0..3 {
            let rect = Rect::from_min_size(row.min + vec2(i as f32 * (wide + 16.0), 0.0), vec2(wide, height));
            let Some(item) = items.get(self.hero * shown + i).cloned() else {
                if items.is_empty() {
                    ui.painter().rect_filled(rect, web::SQUARE, hex(0x16283a));
                }
                continue;
            };
            let id = item.app_id;
            let resp = web::spot(ui, ("tall", i), rect, &item.name);
            // Steam names the address of the tall picture. Older games have it at a fixed one.
            let own = format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{id}/hero_capsule.jpg");
            let pictures = [item.tall.as_deref().unwrap_or(&own), &model::art::capsule(id), item.large.as_deref().unwrap_or(&item.header), &item.header];
            web::pictured(ui, &resp, rect, &item.name, &pictures, self.steam_mark(id));
            // The price stands inside the picture.
            web::price_bar(ui.painter(), rect.right_bottom() - vec2(0.0, 28.0), &item.price);
            if resp.clicked() {
                self.open(View::App(id));
            }
        }
        let (under, _) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::hover());
        if let Some(page) = turn(ui, "tall", row, under.top() + 16.0, pages, self.hero) {
            self.hero = page;
            self.hero_changed = now;
        }
    }

    /// A list in a panel, `columns` cards of it at a time.
    fn panel(&mut self, ui: &mut Ui, list: &List, columns: usize) {
        ui.add_space(20.0);
        let size = card_size(ui.available_width() - 32.0, columns);
        let (panel, _) = ui.allocate_exact_size(vec2(ui.available_width(), 79.0 + size.y + 52.0), Sense::hover());
        if ui.is_rect_visible(panel) {
            // The pattern of a sale shows through.
            let (left, right) = match (self.sale().is_some(), columns) {
                (false, _) => (hex(0x163b54), hex(0x233a5c)),
                (true, 3) => (rgba(43, 64, 101, 205), rgba(43, 64, 101, 205)),
                (true, _) => (rgba(28, 76, 101, 166), rgba(40, 77, 131, 128)),
            };
            w::gradient_rounded(ui.painter(), panel, left, right, true, CornerRadius::same(3));
            let mut head = ui.new_child(egui::UiBuilder::new().max_rect(panel.shrink2(vec2(16.0, 0.0)).translate(vec2(0.0, 15.0))));
            if web::heading(&mut head, &list.title, Some(t!("See all|store"))) {
                self.open(View::Section(list.id.clone()));
            }
            let pages = list.items.len().div_ceil(columns);
            let page = self.shelf_page.get(&list.id).copied().unwrap_or(0).min(pages.saturating_sub(1));
            let row = Rect::from_min_size(panel.min + vec2(16.0, 79.0), vec2(panel.width() - 32.0, size.y));
            for (i, item) in list.items.iter().skip(page * columns).take(columns).enumerate() {
                let rect = Rect::from_min_size(row.min + vec2(i as f32 * (size.x + 12.0), 0.0), size);
                self.steam_card(ui, (&list.id, i), rect, item);
            }
            let beside = Rect::from_min_max(pos2(panel.left(), row.top()), pos2(panel.right(), row.bottom() - 28.0));
            if let Some(page) = turn(ui, &list.id, beside, row.bottom() + 16.0, pages, page) {
                self.shelf_page.insert(list.id.clone(), page);
            }
        }
        ui.add_space(20.0);
    }

    /// A list as two rows of four.
    fn plain(&mut self, ui: &mut Ui, list: &List) {
        if web::heading(ui, &list.title, Some(t!("See all|store"))) {
            self.open(View::Section(list.id.clone()));
        }
        self.steam_grid(ui, &list.id, &list.items[..list.items.len().min(8)], 4);
        ui.add_space(12.0);
    }
}

/// The arrows beside `row` and the dots at the height `y`. Returns the page to show.
fn turn(ui: &Ui, id: &str, row: Rect, y: f32, pages: usize, page: usize) -> Option<usize> {
    if pages < 2 {
        return None;
    }
    let mut to = web::dots(ui, ("dots", id), pos2(row.center().x, y), pages, page);
    for forward in [false, true] {
        let x = if forward { row.right() + 27.5 } else { row.left() - 27.5 };
        if web::arrow(ui, ("arrow", id), pos2(x, row.center().y), forward) {
            to = Some(if forward { (page + 1) % pages } else { (page + pages - 1) % pages });
        }
    }
    to
}

/// The pattern of a sale under the whole page and its picture under the bar.
/// They are loaded while Aurora runs: none of them is part of it.
pub(super) fn sale_ground(ui: &Ui, art: &SaleArt) {
    let page = ui.available_rect_before_wrap().with_max_y(ui.clip_rect().bottom());
    if let Some(pattern) = &art.pattern {
        w::tiled(ui, page, pattern, true);
    }
    // At its own size and cut after 600 points; in a narrow window it shrinks.
    let top = pos2(page.left(), page.top() + bar::HEIGHT);
    if page.width() > 1200.0 {
        w::tiled(ui, Rect::from_min_size(top, vec2(page.width(), 600.0)), &art.banner, false);
    } else {
        w::paint_cover(ui, Rect::from_min_size(top, vec2(page.width(), page.width() / 2.0)), &art.banner, web::SQUARE);
    }
}

/// The ground of the bar during a sale: dark glass over the picture below it,
/// turned upside down and out of focus. Its lower middle is the clearest part.
pub(super) fn sale_bar(ui: &Ui, bar: Rect, art: &SaleArt) {
    let p = ui.painter();
    if let Some(size) = w::own_size(ui, &art.banner).map(|t| t.size)
        && let Some(soft) = w::blurred_texture(ui, &art.banner, size / 2.0)
    {
        let u = |x: f32| (x - bar.center().x) / size.x + 0.5;
        p.add(egui::Shape::image(soft.id, bar, Rect::from_min_max(pos2(u(bar.left()), bar.height() / size.y), pos2(u(bar.right()), 0.0)), Color32::WHITE));
    }
    let reach = vec2(1.09 * bar.width(), 66.0);
    p.add(s::shaded(bar, 32, 46, 0.0, |at| glass(((at - bar.center_bottom()) / reach).length())));
    for (y, alpha) in [48, 35, 16, 3].into_iter().enumerate() {
        p.hline(bar.x_range(), bar.bottom() + y as f32 + 0.5, Stroke::new(1.0, Color32::from_black_alpha(alpha)));
    }
}

/// The color of that glass, 0 at its clearest point and 1 where it ends.
fn glass(at: f32) -> Color32 {
    let stops = [(0.0, 51), (0.05, 133), (0.2, 217), (0.6, 255)].map(|(at, alpha)| (at, rgba(24, 37, 53, alpha)));
    let end = (1.0, hex(0x192330));
    let next = stops.iter().position(|s| s.0 > at).unwrap_or(stops.len());
    let (from, to) = (stops[next.max(1) - 1], stops.get(next).copied().unwrap_or(end));
    w::mix(from.1, to.1, ((at - from.0) / (to.0 - from.0)).clamp(0.0, 1.0))
}

/// The page while the first answer is on its way.
fn waiting(ui: &mut Ui, sale: bool) {
    w::centered(ui, FRONT, 50.0, |ui| {
        ui.add_space(if sale { 0.0 } else { 60.0 });
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), TALL), Sense::hover());
        let wide = ((row.width() - 32.0) / 3.0).floor();
        for i in 0..3 {
            let rect = Rect::from_min_size(row.min + vec2(i as f32 * (wide + 16.0), 0.0), vec2(wide, row.height()));
            ui.painter().rect_filled(rect, web::SQUARE, hex(0x16283a));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The front page with three games on sale, all fine to show.
    fn page(sale: Option<SaleArt>) -> Bench {
        fn ready<T>(value: T) -> Option<Shared<T>> {
            Some(Arc::new(Mutex::new(Load::Ready(value))))
        }
        let mut bench = Bench::new();
        let game = |id: AppId| Item { app_id: id, name: format!("Game {id}"), header: String::new(), large: None, small: None, tall: None, price: Default::default(), windows: true };
        let games: Vec<Item> = (1..=3).map(game).collect();
        bench.store.ratings.lock().unwrap().extend((1..=3).map(|id| (id, Vec::new())));
        bench.store.front = ready(Arc::new((games.clone(), vec![Section { id: "specials".into(), title: "Specials".into(), items: games }])));
        bench.store.steam.home.sale = ready(sale);
        bench
    }

    /// Where the first tall picture stands, and every text of the page.
    fn drawn(sale: Option<SaleArt>) -> (Rect, Vec<String>) {
        let mut bench = page(sale);
        bench.frame(|store, ui, t, ctx| _ = store.steam_page(ui, t, ctx));
        let (rects, texts) = bench.frame(|store, ui, t, ctx| _ = store.steam_page(ui, t, ctx));
        let tall = rects.iter().find(|r| r.0.size() == vec2(373.0, TALL)).expect("a tall picture").0;
        (tall, texts.into_iter().map(|t| t.1).collect())
    }

    #[test]
    fn the_games_begin_lower_and_without_a_heading_during_a_sale() {
        let heading = t!("Featured & Recommended");
        let (tall, texts) = drawn(None);
        // The bar, 12 and the heading.
        assert_eq!(tall.min, pos2(50.0, 106.0));
        assert!(texts.iter().any(|t| t == heading), "{texts:?}");
        let art = SaleArt { banner: "https://a.steamstatic.com/banner.webp".into(), pattern: None };
        let (tall, texts) = drawn(Some(art));
        // The bar, 450 of the picture and 15: at 603 in the client, whose page begins at 92.
        assert_eq!(tall.min, pos2(50.0, 511.0));
        assert!(!texts.iter().any(|t| t == heading), "{texts:?}");
    }

    #[test]
    fn a_sale_whose_picture_is_gone_leaves_no_hole() {
        // Nothing is loaded in a test: after a few attempts the picture counts as missing.
        let mut bench = page(Some(SaleArt { banner: "https://a.steamstatic.com/gone.webp".into(), pattern: None }));
        for _ in 0..60 {
            bench.frame(|store, ui, t, ctx| _ = store.steam_page(ui, t, ctx));
        }
        assert!(bench.store.sale().is_none());
    }

    #[test]
    fn the_artwork_is_asked_for_once_and_on_the_front_page_only() {
        let mut bench = Bench::new();
        bench.store.view = View::Cart;
        assert!(bench.store.sale().is_none() && bench.store.steam.home.sale.is_none());
        bench.store.view = View::Home;
        assert!(bench.store.sale().is_none());
        let asked = bench.store.steam.home.sale.clone().expect("a question");
        bench.store.sale();
        assert!(Arc::ptr_eq(&asked, bench.store.steam.home.sale.as_ref().unwrap()));
        // Again for another country.
        bench.store.sync_locale_to("fr".into());
        assert!(bench.store.steam.home.sale.is_none());
    }

    #[test]
    fn the_glass_of_the_bar_gets_darker_from_its_lower_middle() {
        assert_eq!([0.0, 0.05, 0.2, 0.6, 1.0, 3.0].map(|at| glass(at).a()), [51, 133, 217, 255, 255, 255]);
        assert_eq!(glass(1.0), hex(0x192330));
    }

    #[test]
    fn a_list_of_one_page_has_no_arrows_and_no_dots() {
        let row = Rect::from_min_size(pos2(50.0, 100.0), vec2(FRONT, 209.0));
        let one = web::painted(|ui| assert_eq!(turn(ui, "one", row, 340.0, 1, 0), None));
        assert!(one.iter().all(|f| f.1 == Color32::TRANSPARENT));
        let dots = web::painted(|ui| assert_eq!(turn(ui, "three", row, 340.0, 3, 1), None));
        let dots: Vec<Rect> = dots.iter().filter(|f| f.0.size() == vec2(15.0, 8.0)).map(|f| f.0).collect();
        assert_eq!(dots.len(), 3);
        // Whole points: at most a half beside the middle.
        assert!((dots[1].center() - pos2(row.center().x, 340.0)).length() <= 0.5);
    }
}
