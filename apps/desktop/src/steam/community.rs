//! The home of the community in the Steam interface: a child module of
//! `builtin::community_home`. What players share stands on a wall of large and
//! small cards. The activity of friends, a page of its own in Steam, keeps the
//! posts in Aurora's form.

use super::{State as ClientState, *};
use crate::steam::glyphs;
use crate::steam::web_style as web;
use egui::{Id, Response, Vec2};
use ui::steam_style::{self as s, hex};

/// The widest the page gets, and what stands between two cards.
const WIDE: f32 = 948.0;
const GAP: f32 = 10.0;
/// A small card. A large one is as high as two of them.
const SMALL: Vec2 = Vec2::new(309.0, 356.0);
/// The card over the whole width.
const BROAD: f32 = 498.0;
/// What a card has under its picture.
const FOOT: f32 = 90.0;
/// The black of the cards and their quiet text.
const CARD: Color32 = hex(0x0d131b);
const QUIET: Color32 = hex(0x7a7f85);
/// Blue that stands back, for the line under a name.
const UNDER: Color32 = hex(0x2f89bc);

#[derive(Default)]
pub(super) struct State {
    /// The page shows what friends do, not the wall.
    pub(super) activity: bool,
    people: String,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Shared(Section),
    News,
}

impl CommunityHome {
    /// The whole page inside its scroll area. `false`: another theme.
    pub(super) fn steam_page(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) -> bool {
        if !ui::steam(t) {
            return false;
        }
        web::ground(ui);
        if self.view == View::Discussions {
            self.discussions(ui, t, ctx);
            return true;
        }
        let top = ui.cursor().top();
        w::centered(ui, WIDE, 20.0, |ui| {
            if self.steam.activity {
                title(ui, t!("Friend Activity"), t!("What your friends have been doing"));
                ui.spacing_mut().item_spacing.y = 16.0;
                self.friends(ui, t, ctx);
            } else {
                self.wall(ui, t, ctx);
            }
            // A page that fits the window has no scroll bar, and its middle would lie elsewhere.
            let short = ui.clip_rect().height() + 1.0 - (ui.cursor().top() - top);
            ui.add_space(short.max(40.0));
        });
        self.to_top |= to_top(ui, top);
        true
    }

    fn wall(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        title(ui, t!("Community Activity"), t!("Community and official content for all games and software on Steam"));
        self.boxes(ui, t, ctx);
        ui.add_space(29.0);
        // Aurora's news from developers stand where Steam has its tab for news.
        let mut tabs: Vec<(Tab, String)> = Section::ALL.iter().map(|s| (Tab::Shared(*s), match s {
            Section::Artwork => t!("Artwork|steam").to_owned(),
            Section::Workshop => t!("Workshop|steam").to_owned(),
            other => section_label(*other),
        })).collect();
        tabs.insert(6, (Tab::News, t!("News").to_owned()));
        let current = if self.part == Part::Developers { Tab::News } else { Tab::Shared(self.explore_section) };
        match web::word_tabs(ui, current, &tabs) {
            Some(Tab::News) => self.part = Part::Developers,
            Some(Tab::Shared(section)) => {
                self.part = Part::Explore;
                self.explore_section = section;
                self.explore_pages = 1;
            }
            None => {}
        }
        ui.add_space(22.0);
        if self.part == Part::Developers {
            ui.spacing_mut().item_spacing.y = 16.0;
            return self.developers(ui, t, ctx);
        }
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let mut right = row.right();
        for (recent, label) in [(true, t!("Most Recent")), (false, t!("Most Popular"))] {
            let text = web::cut(ui.painter(), &label.to_uppercase(), w::font(12.0), Color32::PLACEHOLDER, 300.0);
            let rect = Rect::from_min_max(pos2((right - text.size().x - 32.0).round(), row.top()), pos2(right, row.top() + 22.0));
            let resp = web::spot(ui, ("order", recent), rect, label);
            let on = self.explore_recent == recent;
            let (from, to, ink) = if on { (hex(0x21658a), hex(0x17455f), hex(0x9fd3f1)) } else { (hex(0x2d2d2d), hex(0x232323), hex(0xe2e2e2)) };
            ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::BLACK);
            w::gradient(ui.painter(), rect.shrink(if on { 0.0 } else { 1.0 }), from, to, false);
            s::galley(ui.painter(), rect.center(), Align::Center, text, w::mix(ink, Color32::WHITE, web::over(ui, &resp)));
            if resp.clicked() && !on {
                self.explore_recent = recent;
                self.explore_pages = 1;
            }
            right = rect.left() - 4.0;
        }
        s::line(ui.painter(), pos2(right - 9.0, row.top() + 10.0), Align::Max, t!("Viewing"), w::font(14.0), hex(0x969696));
        self.explore(ui, t, ctx);
    }

    /// Games to go on from, and the two fields to look for a hub or a person.
    fn boxes(&mut self, ui: &mut Ui, t: &Theme, ctx: &mut Ctx) {
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 220.0), Sense::hover());
        let k = row.width() / WIDE;
        let left = row.with_max_x(row.left() + (626.0 * k).round());
        let right = row.with_min_x(row.right() - (313.0 * k).round());
        for rect in [left, right] {
            ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_black_alpha(102));
        }
        let caption = |ui: &Ui, x: f32, y: f32, text: &str| s::line(ui.painter(), pos2(x, row.top() + y), Align::Min, &text.to_uppercase(), w::font(11.0), web::GREY);
        let state = ctx.state;
        if state.steam_id != 0 && !state.player_games.contains_key(&state.steam_id) {
            let (me, language) = (state.steam_id, i18n::language().steam_name().to_owned());
            self.send(ctx, "player-games".into(), || Command::LoadPlayerGames { steam_id: me, language });
        }
        let played: Vec<(AppId, String, String)> = my_games(state)
            .into_iter()
            .take(4)
            .map(|(id, name)| {
                let hours = state.player_games.get(&state.steam_id).and_then(|r| r.as_ref().ok()).and_then(|l| l.iter().find(|g| g.app_id == id)).map_or(0, |g| g.playtime_2weeks);
                (id, name.to_owned(), if hours > 0 { t!("{time} past 2 weeks", time = ui::playtime(hours.into())) } else { t!("Community Hub|store").to_owned() })
            })
            .collect();
        let seen: Vec<(AppId, String, String)> = hub::seen().into_iter().filter_map(|id| Some((id, state.app_name(id)?.to_owned(), t!("Community Hub|store").to_owned()))).take(4).collect();
        let mut go = None;
        for (x, name, games) in [(10.0, t!("Your recently played games"), &played), (313.0, t!("Recently viewed hubs"), &seen)] {
            if games.is_empty() {
                continue;
            }
            let x = left.left() + x * k;
            caption(ui, x, 17.5, name);
            for (i, (id, name, under)) in games.iter().enumerate() {
                let slot = Rect::from_min_size(pos2(x, row.top() + 36.0 + 46.0 * i as f32), vec2(292.0 * k, 28.0));
                let resp = web::spot(ui, ("game", x as i32, i), slot, name);
                let icon = slot.with_max_x(slot.left() + 28.0);
                let own = state.apps.as_ref().and_then(|a| a.get(id)).and_then(|a| a.icon.as_ref()).map(|hash| art::icon(*id, hash));
                let header = art::header(*id);
                if !w::paint_cover_first(ui, icon, &[own.as_deref().unwrap_or(&header), &header], CornerRadius::ZERO) {
                    ui.painter().rect_filled(icon, CornerRadius::ZERO, t.raised);
                }
                let k = web::over(ui, &resp);
                let p = ui.painter();
                let room = slot.width() - 36.0;
                let color = w::mix(hex(0xdadada), Color32::WHITE, k);
                s::galley(p, slot.min + vec2(33.0, 7.0), Align::Min, web::cut(p, name, w::font(13.0), color, room), color);
                let color = w::mix(UNDER, web::LINK, k);
                s::galley(p, slot.min + vec2(33.0, 22.5), Align::Min, web::cut(p, under, w::font(12.0), color, room), color);
                if resp.clicked() {
                    go = Some(*id);
                }
            }
        }
        if let Some(id) = go {
            ctx.navigate("hub", Some(id.to_string()));
        }

        let x = right.left() + 10.0;
        caption(ui, x, 17.5, t!("Find hubs"));
        let resp = field(ui, "steam-community-hubs", pos2(x, row.top() + 36.0), right.width() - 20.0, &mut self.search, t!("Search for products"));
        if !self.search.trim().is_empty() {
            let matches = game_matches(ctx.state, &self.search, 8);
            if resp.lost_focus()
                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                && let Some((app, _)) = matches.first()
            {
                ctx.navigate("hub", Some(app.to_string()));
                self.search.clear();
            }
            egui::Area::new(Id::unique("steam-community-found")).order(egui::Order::Foreground).fixed_pos(resp.rect.left_bottom() + vec2(-6.0, 4.0)).show(ui.ctx(), |ui| {
                search_menu(ui, t, ctx, &mut self.search, right.width() - 20.0, &matches);
            });
        }
        ui.painter().hline(x..=right.right() - 10.0, row.top() + 100.5, Stroke::new(1.0, Color32::BLACK));
        caption(ui, x, 145.0, t!("Search for people"));
        let resp = field(ui, "steam-community-people", pos2(x, row.top() + 163.0), right.width() - 20.0, &mut self.steam.people, t!("Search for community members"));
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.steam.people.trim().is_empty() {
            // Steam looks for people on its page only.
            crate::links::open_http(&crate::links::with_query("https://steamcommunity.com/search/users/", &[("text", self.steam.people.trim())]).replace('?', "#"));
        }
    }
}

/// The title of a community page with a line under it, 97 high.
fn title(ui: &mut Ui, text: &str, under: &str) {
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 97.0), Sense::hover());
    let p = ui.painter();
    s::galley(p, head.min + vec2(0.0, 38.0), Align::Min, web::cut(p, text, w::font(26.0), Color32::WHITE, head.width()), Color32::WHITE);
    s::galley(p, head.min + vec2(0.0, 71.0), Align::Min, web::cut(p, under, w::font(16.0), web::GREY, head.width()), web::GREY);
}

/// A field of 30 with a magnifier at its right end.
fn field(ui: &mut Ui, id: &str, min: egui::Pos2, width: f32, value: &mut String, hint: &str) -> Response {
    let rect = Rect::from_min_size(min, vec2(width, 30.0));
    ui.painter().rect_filled(rect, CornerRadius::same(2), hex(0x0f1c2b));
    ui.painter().rect_filled(rect.shrink(1.0), CornerRadius::same(2), hex(0x2a3f5a));
    glyphs::paint(ui, Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), Vec2::splat(16.0)), glyphs::SEARCH, hex(0xd6d7d8));
    web::entry(ui, Id::unique(id), rect.shrink2(vec2(6.0, 1.0)).with_max_x(rect.right() - 34.0), value, (hint, web::HINT))
}

/// The button at the lower right corner that leads back to the top. `top`: where the page begins.
fn to_top(ui: &Ui, top: f32) -> bool {
    let window = ui.clip_rect();
    if window.top() - top < 400.0 {
        return false;
    }
    let label = t!("Back to top");
    let text = web::cut(ui.painter(), label, w::font(14.0), Color32::PLACEHOLDER, 300.0);
    let size = vec2((text.size().x + 43.0).round(), 33.0);
    let rect = Rect::from_min_size(window.max - size - vec2(24.0, 0.0), size);
    let resp = web::spot(ui, "top", rect, label);
    let k = web::over(ui, &resp);
    ui.painter().rect_filled(rect, CornerRadius::ZERO, hex(0x57749e));
    w::gradient(ui.painter(), rect.shrink2(vec2(1.0, 0.0)).with_min_y(rect.top() + 1.0), w::mix(hex(0x445b7c), web::LINK, 0.3 * k), w::mix(hex(0x374963), web::LINK, 0.3 * k), false);
    s::galley(ui.painter(), rect.center(), Align::Center, text, w::mix(hex(0xdce0e4), Color32::WHITE, k));
    resp.clicked()
}

/// Where the cards of a wall `wide` points wide go: a large one with two
/// small ones at its right, one over the whole width, then a large one with
/// the small ones at its left, and again. Returns their places and the height.
fn places(count: usize, wide: f32) -> (Vec<Rect>, f32) {
    let small = vec2((SMALL.x * wide / WIDE).floor(), SMALL.y);
    let large = vec2(wide - small.x - GAP, 2.0 * SMALL.y + GAP);
    let mut out = Vec::with_capacity(count);
    let mut y = 0.0;
    let mut turned = false;
    while out.len() < count {
        let left = count - out.len();
        // Fewer than three would leave a hole beside the large card.
        if left >= 3 {
            let (at, beside) = if turned { (small.x + GAP, 0.0) } else { (0.0, large.x + GAP) };
            out.push(Rect::from_min_size(pos2(at, y), large));
            out.push(Rect::from_min_size(pos2(beside, y), small));
            out.push(Rect::from_min_size(pos2(beside, y + small.y + GAP), small));
            y += large.y + GAP;
            turned = !turned;
        }
        if out.len() < count {
            out.push(Rect::from_min_size(pos2(0.0, y), vec2(wide, BROAD)));
            y += BROAD + GAP;
        }
    }
    (out, y)
}

/// What players share, on the wall. Returns what was clicked.
pub(super) fn wall(ui: &mut Ui, t: &Theme, state: &ClientState, posts: &[&Post]) -> Option<post::Click> {
    // A wide picture for the cards that need one: the others are for posts without.
    let posts: Vec<&&Post> = posts.iter().filter(|p| post::showable(p)).collect();
    let (rects, height) = places(posts.len(), ui.available_width());
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let near = ui.clip_rect().expand2(vec2(0.0, 600.0));
    let mut click = None;
    for (i, (rect, post)) in rects.into_iter().zip(posts).enumerate() {
        let rect = rect.translate(area.min.to_vec2());
        if near.intersects(rect)
            && let Some(clicked) = card(ui, t, state, i, rect, post)
        {
            click = Some(clicked);
        }
    }
    click
}

fn card(ui: &mut Ui, t: &Theme, state: &ClientState, i: usize, rect: Rect, post: &Post) -> Option<post::Click> {
    let game = if post.game.is_empty() { state.app_name(post.app_id).unwrap_or_default() } else { &post.game };
    let name = if post.title.is_empty() { game } else { &post.title };
    let resp = web::spot(ui, ("card", i), rect, name);
    let k = web::over(ui, &resp);
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::ZERO, CARD);
    let picture = Rect::from_min_max(rect.min + vec2(6.0, 6.0), pos2(rect.right() - 6.0, rect.bottom() - FOOT));
    let wants_text = matches!(post.kind, PostKind::Review | PostKind::Status | PostKind::Discussion | PostKind::Other);
    match post.images.first().filter(|_| !wants_text) {
        Some(url) => {
            if !w::paint_cover(ui, picture, url, CornerRadius::ZERO) {
                w::skeleton(ui, t, picture, CornerRadius::ZERO);
            }
            p.rect_filled(picture, CornerRadius::ZERO, Color32::from_white_alpha((14.0 * k) as u8));
        }
        None => words(ui, picture, post),
    }
    if matches!(post.kind, PostKind::Video | PostKind::Broadcast) {
        p.circle_filled(picture.center(), 28.0, Color32::from_black_alpha(160));
        s::play_glyph(&p, Rect::from_center_size(picture.center() + vec2(2.0, 0.0), Vec2::splat(24.0)), Color32::WHITE);
    }
    if post.live {
        let badge = Rect::from_min_size(picture.min + vec2(8.0, 8.0), vec2(58.0, 20.0));
        p.rect_filled(badge, CornerRadius::ZERO, Color32::from_black_alpha(220));
        p.circle_filled(badge.left_center() + vec2(10.0, 0.0), 4.0, hex(0xc94a4a));
        s::line(&p, badge.left_center() + vec2(20.0, 0.0), Align::Min, t!("LIVE"), w::font(12.0), Color32::WHITE);
    }
    // The counts at the right, the caption gets what they leave.
    let y = rect.bottom() - 74.0;
    let mut right = rect.right() - 6.0;
    for (n, glyph, color) in [(post.comments, glyphs::BUBBLE, hex(0x9a9ea3)), (post.votes_up, glyphs::THUMB, hex(0x8fc8ec))] {
        if n > 0 {
            let left = s::line(&p, pos2(right, y), Align::Max, &web::count(n.into()), w::font(14.0), color).left();
            glyphs::paint(ui, Rect::from_center_size(pos2(left - 11.0, y), Vec2::splat(14.0)), glyph, color);
            right = left - 26.0;
        }
    }
    let caption = web::cut(&p, &post.title, w::font(12.0), w::mix(QUIET, hex(0xc4c9ce), k), right - rect.left() - 16.0);
    s::galley(&p, pos2(rect.left() + 6.0, y), Align::Min, caption, QUIET);
    p.hline(rect.x_range(), rect.bottom() - 43.5, Stroke::new(1.0, hex(0x272f38)));
    let mut click = None;
    if post.app_id != 0 && !game.is_empty() {
        let text = web::cut(&p, game, w::font(13.0), QUIET, rect.width() - 12.0).text().to_owned();
        if web::link_at(ui, ("card-game", i), pos2(rect.left() + 6.0, rect.bottom() - 21.0), &text, w::font(13.0), QUIET).clicked() {
            click = Some(post::Click::Hub(post.app_id));
        }
    }
    let who = if post.author_name.is_empty() { state.personas.get(&post.author).map_or("", |p| &p.name) } else { &post.author_name };
    let resp = if who.is_empty() { resp } else { resp.on_hover_text(t!("by {name}", name = who)) };
    click.or_else(|| resp.clicked().then(|| post::open_target(post)).flatten())
}

/// A post that is text: the verdict of a review, a title, and as much of the text as fits.
fn words(ui: &mut Ui, area: Rect, post: &Post) {
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink(10.0)).layout(Layout::top_down(Align::Min)));
    ui.set_clip_rect(area.intersect(ui.clip_rect()));
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    if post.kind == PostKind::Review {
        let good = post.recommended.unwrap_or(true);
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(head, CornerRadius::ZERO, hex(0x111a24));
        let thumb = head.with_max_x(head.left() + 40.0);
        p.rect_filled(thumb, CornerRadius::ZERO, if good { hex(0x174766) } else { hex(0x4a2a24) });
        glyphs::paint(&ui, thumb.shrink(8.0), if good { glyphs::THUMB } else { glyphs::THUMB_DOWN }, if good { hex(0x66c0f4) } else { hex(0xc35c2c) });
        s::line(p, head.min + vec2(48.0, 13.0), Align::Min, if good { t!("Recommended|review") } else { t!("Not Recommended") }, w::font(15.0), hex(0xd6d7d8));
        s::galley(p, head.min + vec2(48.0, 30.0), Align::Min, web::cut(p, &post.hours, w::font(11.0), web::GREY, head.width() - 54.0), web::GREY);
        ui.add_space(12.0);
    } else if !post.title.is_empty() {
        web::paragraph(&mut ui, &post.title, w::font(16.0), 22.0, Color32::WHITE, 2);
        ui.add_space(8.0);
    }
    let rows = (ui.available_height() / 18.0).floor().max(1.0) as usize;
    web::paragraph(&mut ui, &post.text, w::font(13.0), 18.0, hex(0xacb2b8), rows);
}

#[cfg(test)]
mod layout {
    use super::*;

    #[test]
    fn the_wall_has_no_hole_and_no_overlap() {
        let (rects, _) = places(3, WIDE);
        assert_eq!(rects[0], Rect::from_min_size(pos2(0.0, 0.0), vec2(629.0, 722.0)));
        assert_eq!(rects[1], Rect::from_min_size(pos2(639.0, 0.0), SMALL));
        assert_eq!(rects[2].top(), 366.0);
        for count in 0..20 {
            let (rects, height) = places(count, WIDE);
            assert_eq!(rects.len(), count);
            for (i, a) in rects.iter().enumerate() {
                assert!(a.bottom() <= height && a.right() <= WIDE);
                assert!(rects[i + 1..].iter().all(|b| !a.intersects(*b)), "{count}: {a:?}");
            }
        }
    }
}
