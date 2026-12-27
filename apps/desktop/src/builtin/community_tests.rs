//! The community pages of the Steam interface, drawn and clicked on without a
//! window: hubs, the Workshop, the Market and Steam Support.

use super::*;
use client::web_pages::{Found, Front, Good, HubHead, Page, Query, Request, Response};
use client::{Command, Event};
use egui::{Pos2, Rect, Shape, vec2};
use extensions::{Action, Ctx, Extension};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use ui::Theme;

struct Bench<E: Extension> {
    egui: egui::Context,
    theme: Theme,
    page: E,
    name: &'static str,
    state: client::State,
    local: local::LocalState,
    client: client::Client,
    sent: UnboundedReceiver<Command>,
    time: f64,
    high: f32,
    actions: Vec<Action>,
}

impl<E: Extension> Bench<E> {
    /// `page` at `arg`, on a window so high that all of it is drawn.
    fn new(mut page: E, name: &'static str, arg: Option<&str>) -> Self {
        let theme = Theme { widget_style: ui::WidgetStyle::Steam, ..Theme::nevko() };
        let egui = egui::Context::default();
        ui::install_fonts(&egui);
        theme.apply(&egui);
        let (tx, sent) = unbounded_channel();
        page.on_navigate(name, arg);
        let state = client::State { steam_id: 1, ..Default::default() };
        Self { egui, theme, page, name, state, local: Default::default(), client: client::Client::from_sender(tx), sent, time: 0.0, high: 6000.0, actions: Vec::new() }
    }

    /// The texts of one frame and where they stand.
    fn draw(&mut self, events: Vec<egui::Event>) -> Vec<(String, Rect)> {
        self.time += 0.2;
        let (mut registry, mut actions) = (Registry::default(), Vec::new());
        let ctx = &mut Ctx::new(&self.state, &self.local, &self.theme, 1.0, &self.client, &mut registry, &mut actions);
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1252.0, self.high))), events, time: Some(self.time), ..Default::default() };
        let (page, name) = (&mut self.page, self.name);
        let mut out = self.egui.run_ui(input, |ui| {
            page.page(name, ui, ctx);
        });
        out.textures_delta.clear();
        self.actions.extend(actions);
        fn walk(shape: &Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(t) => out.push((t.galley.text().to_owned(), t.visual_bounding_rect())),
                Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut found = vec![];
        out.shapes.iter().for_each(|s| walk(&s.shape, &mut found));
        found
    }

    fn settle(&mut self) -> Vec<(String, Rect)> {
        (0..3).for_each(|_| drop(self.draw(vec![])));
        self.draw(vec![])
    }

    fn has(&mut self, text: &str) -> bool {
        self.settle().iter().any(|t| t.0.contains(text))
    }

    fn press(&mut self, label: &str) {
        let all = self.settle();
        let at = all.iter().rfind(|t| t.0 == label).unwrap_or_else(|| panic!("no {label} in {:?}", all.iter().map(|t| &t.0).collect::<Vec<_>>())).1.center();
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for event in [egui::Event::PointerMoved(at), button(true), button(false)] {
            self.draw(vec![event]);
        }
    }

    fn commands(&mut self) -> Vec<Command> {
        std::iter::from_fn(|| self.sent.try_recv().ok()).collect()
    }

    fn asked(&mut self) -> Vec<Request> {
        self.settle();
        self.commands().into_iter().filter_map(|c| if let Command::WebPage(r) = c { Some(r) } else { None }).collect()
    }

    /// Follow the last navigation as the app does.
    fn follow(&mut self) -> (String, Option<String>) {
        let last = self.actions.drain(..).filter_map(|a| if let Action::Navigate { page, arg } = a { Some((page, arg)) } else { None }).last().expect("a navigation");
        self.page.on_navigate(&last.0, last.1.as_deref());
        last
    }

    fn answer(&mut self, req: &Request, page: Page) {
        self.state.apply(&Event::WebPage(Response { key: req.key(), result: Ok(page) }));
    }
}

fn news(app_id: u32) -> client::feed::Post {
    let html = "<p>Words of the update, with no link in them.</p>";
    client::feed::Post { kind: client::feed::PostKind::Announcement, app_id, title: "Big update".into(), html: html.into(), url: format!("https://steamcommunity.com/ogg/{app_id}/announcements/detail/1"), ..Default::default() }
}

#[test]
fn a_news_opens_from_its_text_and_closes_with_its_tab() {
    let mut b = Bench::new(hub::Hub::default(), "hub", Some("255710/news"));
    b.settle();
    let queries: Vec<_> = b.commands().into_iter().filter_map(|c| if let Command::Hub(client::hub::Request::Explore(q)) = c { Some(q) } else { None }).collect();
    b.state.apply(&Event::Hub(client::hub::Response::Explore { key: queries[0].key(), result: Ok(client::feed::Feed { posts: vec![news(255710)], ..Default::default() }) }));
    b.press("Words of the update, with no link in them.");
    assert!(b.has("Read the comments"), "a click on the text opens it");
    b.press("Reviews");
    assert_eq!(b.follow().1.as_deref(), Some("255710/reviews"));
    assert!(!b.has("Read the comments"));
}

#[test]
fn a_news_on_the_front_of_a_hub_opens() {
    let mut b = Bench::new(hub::Hub::default(), "hub", Some("620010"));
    let asked = b.asked();
    b.answer(&asked[0], Page::HubHead(HubHead { name: "City".into(), posts: vec![news(620010)], ..Default::default() }));
    b.press("Big update");
    assert!(b.has("Read the comments"));
    b.press("News");
    assert!(!b.has("Read the comments"));
}

#[test]
fn a_whole_collection_is_one_question_and_one_command() {
    let mut b = Bench::new(hub::Hub::default(), "workshop_item", Some("99998"));
    let entry = |id: u64| client::hub::FileEntry { id, app_id: 620, title: format!("Item {id}"), ..Default::default() };
    let item = client::hub::Item { entry: entry(99_998), app_name: "Portal 2".into(), file_type: client::hub::COLLECTION, required: (1..=40).map(entry).collect(), ..Default::default() };
    b.state.hub.items.insert(99_998, Ok(item));
    b.settle();
    let marks = b.commands().into_iter().filter_map(|c| if let Command::Hub(client::hub::Request::Marks { file_ids, .. }) = c { Some(file_ids.len()) } else { None }).collect::<Vec<_>>();
    assert_eq!(marks, [40], "asked for once, all together");
    b.state.hub.subscribe(&[3, 4], true);
    let changes = |b: &mut Bench<hub::Hub>| b.commands().into_iter().filter_map(|c| if let Command::WorkshopChange { add, remove, only, .. } = c { Some((add.len(), remove, only)) } else { None }).collect::<Vec<_>>();
    b.press("Subscribe to all");
    assert!(changes(&mut b).is_empty(), "it asks first");
    b.press("Add Only");
    assert_eq!(changes(&mut b), [(38, vec![], false)]);
    b.press("Unsubscribe from all");
    assert_eq!(changes(&mut b), [(0, vec![3, 4], false)]);
    b.press("Subscribe to all");
    b.press("Overwrite My Subscriptions");
    assert!(changes(&mut b).is_empty(), "it asks twice before others go");
    b.press("Yes, Overwrite My Subscriptions");
    assert_eq!(changes(&mut b), [(40, vec![], true)]);
}

#[test]
fn words_in_a_workshop_are_found_by_how_well_they_fit() {
    let mut b = Bench::new(workshop::Workshop::default(), "workshop", Some("294100/browse"));
    b.asked();
    let field = b.settle().iter().find(|t| t.0.starts_with("Search ")).expect("the field").1.center();
    let click = |pressed| egui::Event::PointerButton { pos: field, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    let enter = |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
    for event in [egui::Event::PointerMoved(field), click(true), click(false), egui::Event::Text("harmony".into()), enter(true), enter(false)] {
        b.draw(vec![event]);
    }
    let asked = b.asked();
    let Some(Request::WorkshopItems(q)) = asked.last() else { panic!("{asked:?}") };
    assert_eq!((q.search.as_str(), q.sort.as_str(), q.page), ("harmony", "textsearch", 1));
}

#[test]
fn a_card_of_a_workshop_has_its_own_button() {
    let mut b = Bench::new(workshop::Workshop::default(), "workshop", Some("431961/browse"));
    let asked = b.asked();
    let about = client::web_pages::About { name: "Walls".into(), from_lists: true, ..Default::default() };
    let item = |id: u64| client::web_pages::Shared { entry: client::hub::FileEntry { id, app_id: 431961, title: format!("Item {id}"), ..Default::default() }, ..Default::default() };
    b.answer(&asked[0], Page::WorkshopItems(client::web_pages::Items { about, items: vec![item(70_007), item(70_008)], total: 2, pages: 1 }));
    b.state.hub.subscribe(&[70_008], true);
    let mut click = |title: &str| {
        // The button is in the corner at the right bottom of a card 212 wide.
        let title = b.settle().into_iter().find(|t| t.0 == title).expect("the card").1;
        let at = Pos2::new(title.left() + 187.0, title.center().y + 24.0);
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        for event in [egui::Event::PointerMoved(at), egui::Event::PointerMoved(at), button(true), button(false)] {
            b.draw(vec![event]);
        }
        let sent = b.commands().into_iter().filter(|c| matches!(c, Command::WorkshopSubscribe { .. } | Command::WorkshopChange { .. })).map(|c| format!("{c:?}")).collect::<Vec<_>>();
        assert!(b.actions.is_empty(), "the card itself stays closed");
        sent
    };
    assert_eq!(click("Item 70007"), ["WorkshopSubscribe { app_id: 431961, file_id: 70007 }"]);
    assert_eq!(click("Item 70008"), ["WorkshopChange { app_id: 431961, add: [], remove: [70008], only: false }"]);
}

fn good(i: u32, app_id: u32) -> Good {
    Good { app_id, hash_name: format!("{app_id}-{i}"), name: format!("Thing {i}"), price: "0,09 €".into(), for_sale: 7, ..Default::default() }
}

#[test]
fn a_kind_of_community_things_is_searched_for_with_its_tag() {
    let mut b = Bench::new(crate::steam::market::Market::default(), "market", None);
    // Another test may have asked for the same page a moment ago.
    b.answer(&Request::MarketFront { language: "english".into() }, Page::MarketFront(Front { community: (0..12).map(|i| good(i, 753)).collect(), shelves: vec![vec![good(1, 730)]], ..Default::default() }));
    b.press("Trading cards and booster packs");
    b.commands();
    b.follow();
    let asked = b.asked();
    let Some(Request::MarketSearch(q)) = asked.first() else { panic!("{asked:?}") };
    assert_eq!((q.app_id, q.tags.values().flatten().map(String::as_str).collect::<Vec<_>>()), (753, vec!["item_class_2"]));
}

#[test]
fn a_long_list_of_the_market_outlives_the_memory_of_the_session() {
    let mut b = Bench::new(crate::steam::market::Market::default(), "market", Some("search/570/"));
    b.high = 1384.0;
    let mut starts = Vec::new();
    let wheel = || egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -4000.0), phase: egui::TouchPhase::Move, modifiers: Default::default(), source: egui::MouseWheelSource::Wheel };
    b.draw(vec![egui::Event::PointerMoved(Pos2::new(800.0, 700.0))]);
    for _ in 0..400 {
        b.draw(vec![wheel()]);
        for request in b.commands().into_iter().filter_map(|c| if let Command::WebPage(r) = c { Some(r) } else { None }) {
            let Request::MarketSearch(Query { start, .. }) = request else { continue };
            starts.push(start);
            b.answer(&request, Page::MarketSearch(Found { goods: (start..start + 30).map(|i| good(i, 570)).collect(), total: 30_000, ..Default::default() }));
        }
    }
    // The memory holds 48 pages.
    assert!(starts.len() > 55, "{} pages", starts.len());
    assert!(starts.iter().enumerate().all(|(i, start)| *start == 30 * i as u32), "each page once: {starts:?}");
    assert!(b.has("Thing"));
}

#[test]
fn each_account_has_its_own_offers_and_orders() {
    let mut b = Bench::new(crate::steam::market::Market::default(), "market", None);
    let mine = |b: &mut Bench<_>| {
        Bench::<crate::steam::market::Market>::settle(b);
        b.commands().iter().filter(|c| matches!(c, Command::LoadMyListings)).count()
    };
    assert_eq!((mine(&mut b), mine(&mut b)), (1, 0));
    b.state = client::State { steam_id: 2, ..Default::default() };
    assert_eq!(mine(&mut b), 1);
    b.state.my_listings = Some(Err("Steam answered 500".into()));
    b.press("Try again");
    assert_eq!(b.commands().iter().filter(|c| matches!(c, Command::LoadMyListings)).count(), 1);
}

#[test]
fn support_shows_what_was_played_last() {
    let mut b = Bench::new(support::Support::default(), "support", None);
    let game = |app_id: u32| (app_id, model::OwnedApp { app_id, name: format!("Game {app_id}"), kind: "game".into(), ..Default::default() });
    b.state.apps = Some((1..=9).map(game).collect());
    let played = |app_id: u32| model::PlayerGame { app_id, name: String::new(), playtime_minutes: 1, playtime_2weeks: (app_id == 9) as u64, last_played: Some(if app_id == 4 { 900 } else { app_id as u64 }), icon: None };
    b.state.player_games.insert(1, Ok((1..=9).map(played).collect()));
    let shown: Vec<String> = b.settle().into_iter().map(|t| t.0).filter(|t| t.starts_with("Game ")).collect();
    assert_eq!(shown, ["Game 4", "Game 9", "Game 8", "Game 7"]);
}
