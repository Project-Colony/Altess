//! The front page of the store: three tall pictures, then the lists of the
//! store and the picks for the account, some in a panel with arrows.

use super::*;

/// The tall pictures: 373 x 447 at a width of 1152, 16 apart.
const TALL: f32 = 447.0;

struct List {
    id: String,
    title: String,
    items: Vec<Item>,
}

impl Store {
    pub(super) fn steam_home(&mut self, ui: &mut Ui) {
        let front = match self.front_data() {
            Some(Ok(front)) => front,
            Some(Err(e)) => {
                note(ui, t!("The store didn't load"), &e);
                w::centered(ui, 120.0, 0.0, |ui| {
                    if web::button(ui, t!("Try again"), Look::Tint).clicked() {
                        self.front = None;
                    }
                });
                return;
            }
            None => return waiting(ui),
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

        web::glow(ui.painter(), Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 300.0)), true);
        w::centered(ui, FRONT, 50.0, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.add_space(12.0);
            web::heading(ui, &title, None);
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
            w::gradient_rounded(ui.painter(), panel, hex(0x163b54), hex(0x233a5c), true, CornerRadius::same(3));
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

/// The page while the first answer is on its way.
fn waiting(ui: &mut Ui) {
    w::centered(ui, FRONT, 50.0, |ui| {
        ui.add_space(60.0);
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
