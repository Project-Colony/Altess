//! The right column of a game's page: one box per subject, in Steam's order.
//! A box without anything to show is left out.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {
    /// Games whose achievements and review were asked for.
    asked: BTreeSet<AppId>,
    /// The game whose note is being written.
    writing: Option<AppId>,
}

/// Achievements unlocked, and how many there are.
pub(super) fn progress_of(state: &client::State, id: AppId) -> Option<(u32, u32)> {
    let counted = || match state.achievement_list.get(&id) {
        Some(Ok(list)) => Some((list.iter().filter(|a| a.unlocked).count() as u32, list.len() as u32)),
        _ => None,
    };
    state.achievements.get(&id).copied().or_else(counted).filter(|(_, all)| *all > 0)
}

/// What stands at the bottom of a box: a link at the left and one at the right.
#[derive(Default)]
struct Links<'a> {
    left: &'a str,
    right: &'a str,
}

/// The link that was clicked.
#[derive(PartialEq)]
enum Clicked {
    Left,
    Right,
}

/// A box with its title over it and 36 points under it.
fn boxed(ui: &mut Ui, name: &str, links: Links, add: impl FnOnce(&mut Ui)) -> Option<Clicked> {
    title(ui, name);
    let ground = ui.painter().add(egui::Shape::Noop);
    let mut clicked = None;
    let inner = egui::Frame::new().inner_margin(10).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
        if !(links.left.is_empty() && links.right.is_empty()) {
            ui.add_space(8.0);
            // One over the other when they do not fit side by side.
            let wide = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), w::font(13.0), LINK).size().x + 24.0;
            let stacked = !links.left.is_empty() && !links.right.is_empty() && wide(links.left) + wide(links.right) > ui.available_width();
            let (mut row, _) = ui.allocate_exact_size(vec2(ui.available_width(), if stacked { 54.0 } else { 27.0 }), Sense::hover());
            let upper = row.with_max_y(row.top() + 27.0);
            if !links.left.is_empty() && link(ui, (name, "left"), upper.left_center(), false, links.left, LINK).clicked() {
                clicked = Some(Clicked::Left);
            }
            row.min.y = row.bottom() - 27.0;
            if !links.right.is_empty() && link(ui, (name, "right"), row.right_center(), true, links.right, LINK).clicked() {
                clicked = Some(Clicked::Right);
            }
        }
    });
    let rect = inner.response.rect;
    let shadow = egui::Shadow { offset: [0, 0], blur: 12, spread: 0, color: Color32::from_black_alpha(0x25) };
    ui.painter().set(ground, egui::Shape::Vec(vec![shadow.as_shape(rect, SQUARE).into(), glass(rect, BOX)]));
    ui.add_space(36.0);
    clicked
}

/// A line of 13 points that wraps.
fn words(ui: &mut Ui, text: &str, color: Color32) {
    let at = ui.cursor().min;
    let width = ui.available_width();
    let end = paragraph(ui.painter(), at, width, text, w::font(13.0), 19.0, color, usize::MAX);
    ui.allocate_space(vec2(width, end - at.y));
}

/// The part of a box that is filled up to its edges, painted under what comes next.
fn highlight(ui: &Ui, height: f32) {
    let top = ui.cursor().min - Vec2::splat(10.0);
    let rect = Rect::from_min_size(top, vec2(ui.available_width() + 20.0, height));
    let color = |c: Color32| c.gamma_multiply(0.95);
    w::gradient(ui.painter(), rect, color(hex(0x3b414a)), color(hex(0x2c3138)), true);
}

impl Library {
    pub(super) fn steam_side(&mut self, ui: &mut Ui, game: &Shown, t: &Theme, ctx: &mut Ctx) {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        if game.custom.is_none() {
            if ctx.state.online() && self.steam.game.side.asked.insert(game.id) {
                if game.category(&[22]) && !ctx.state.achievement_list.contains_key(&game.id) {
                    ctx.send(Command::LoadAchievements { app_id: game.id, language: i18n::language().steam_name().into() });
                }
                if !ctx.state.my_reviews.contains_key(&game.id) {
                    ctx.send(Command::LoadMyReview { app_id: game.id });
                }
            }
            // Steam lists the friends who played before and those who want the
            // game under the ones who play now.
            self.steam_friends(ui, game, t, ctx);
            self.steam_achievements(ui, game, ctx);
        }
        self.steam_notes(ui, game);
        if game.custom.is_none() {
            // The trading cards stand here.
            self.steam_dlc(ui, game, ctx);
            self.steam_workshop(ui, game, ctx);
        }
        // Recordings and screenshots stand here, for non-Steam games too.
        if game.custom.is_none() {
            self.steam_review(ui, game, ctx);
        }
    }

    fn steam_friends(&mut self, ui: &mut Ui, game: &Shown, t: &Theme, ctx: &mut Ctx) {
        let friends: Vec<model::Persona> = ctx.state.friends_playing(game.id).into_iter().cloned().collect();
        if friends.is_empty() {
            return;
        }
        let n = friends.len();
        let mut open = None;
        boxed(ui, t!("Friends who play"), Links::default(), |ui| {
            words(ui, &if n == 1 { t!("{n} friend is playing right now", n = n) } else { t!("{n} friends are playing right now", n = n) }, hex(0xcacbcd));
            ui.add_space(3.0);
            for p in &friends {
                let about = p.rich_status.clone().unwrap_or_else(|| game.name.clone());
                if person(ui, p, crate::shell::status_color(t, p), &about).clicked() {
                    open = Some(p.steam_id);
                }
            }
        });
        if let Some(id) = open {
            ctx.navigate("profile", Some(id.to_string()));
        }
    }

    fn steam_achievements(&mut self, ui: &mut Ui, game: &Shown, ctx: &mut Ctx) {
        let Some((got, all)) = progress_of(ctx.state, game.id) else { return };
        let mut list = match ctx.state.achievement_list.get(&game.id) {
            Some(Ok(list)) => list.clone(),
            _ => Vec::new(),
        };
        // Yours, newest first; then the others, most common first, hidden ones last.
        list.sort_by(|a, b| {
            let common = b.global_percent.total_cmp(&a.global_percent);
            b.unlocked.cmp(&a.unlocked).then(b.unlock_time.cmp(&a.unlock_time)).then(a.hidden.cmp(&b.hidden)).then(common)
        });
        let (mine, others) = list.split_at(list.iter().filter(|a| a.unlocked).count());
        let done = got == all;
        let clicked = boxed(ui, t!("Achievements|steam"), Links { right: t!("View My Achievements"), ..Default::default() }, |ui| {
            let head = if done { t!("You've unlocked all achievements! {n}/{all}", n = got, all = all) } else { t!("You've unlocked {n}/{all}", n = got, all = all) };
            let format = |color| egui::TextFormat { line_height: Some(19.0), ..egui::TextFormat::simple(w::font(13.0), color) };
            let mut job = egui::text::LayoutJob::single_section(head, format(hex(0xcccccc)));
            job.append(&format!("({}\u{a0}%)", (100.0 * got as f32 / all as f32).round()), 4.0, format(hex(0x888888)));
            job.wrap.max_width = ui.available_width();
            let text = ui.painter().layout_job(job);
            let high = text.size().y;
            highlight(ui, high + 62.0);
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), high + 52.0), Sense::hover());
            ui.painter().galley(rect.min, text, hex(0xcccccc));
            let mut bar = Rect::from_min_size(rect.min + vec2(0.0, high + 18.0), vec2(rect.width(), 10.0));
            if done {
                glyphs::paint(ui, Rect::from_center_size(bar.left_center() + vec2(10.0, 0.0), Vec2::splat(20.0)), glyphs::BURST, s::BLUE);
                bar.min.x += 29.0;
            }
            let round = CornerRadius::same(5);
            ui.painter().rect_filled(bar, round, hex(0x151619));
            ui.painter().rect_filled(bar.with_max_x(bar.left() + bar.width() * got as f32 / all as f32), round, s::BLUE);

            if let Some(last) = mine.first() {
                ui.add_space(18.0);
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
                medal(ui, Rect::from_min_size(row.min, Vec2::splat(48.0)), last);
                let at = row.min + vec2(57.0, 0.0);
                let width = row.right() - at.x;
                let end = paragraph(ui.painter(), at, width, &last.name, s::font_light(14.0), 16.0, white(0xe0), 1);
                paragraph(ui.painter(), pos2(at.x, end), width, &last.description, s::font_light(13.0), 16.0, white(0x80), 2);
                medals(ui, &mine[1..], 8.0);
            }
            if !others.is_empty() {
                ui.add_space(14.0);
                let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(line, SQUARE, Color32::from_rgba_unmultiplied(0x8c, 0x8d, 0x8d, 0x33));
                ui.add_space(8.0);
                words(ui, t!("Locked Achievements"), hex(0x8c8d8d));
                medals(ui, others, 5.0);
            }
        });
        if clicked.is_some() {
            ctx.navigate("achievements", Some(game.id.to_string()));
        }
    }

    /// The player's own note, written in place.
    fn steam_notes(&mut self, ui: &mut Ui, game: &Shown) {
        let state = &mut self.steam.game.side.writing;
        let note = self.games.get(&game.id).map_or("", |s| s.notes.as_str());
        // A note that is emptied keeps its field until the keyboard leaves it.
        if note.is_empty() && *state != Some(game.id) {
            if boxed(ui, t!("Notes|steam"), Links { right: t!("New Note"), ..Default::default() }, |_| {}).is_some() {
                *state = Some(game.id);
                ui.memory_mut(|m| m.request_focus(note_id(game.id)));
            }
            return;
        }
        let note = &mut self.games.entry(game.id).or_default().notes;
        boxed(ui, t!("Notes|steam"), Links::default(), |ui| {
            let edit = egui::TextEdit::multiline(note)
                .id(note_id(game.id))
                .font(w::font(13.0))
                .text_color(hex(0xcacbcd))
                .hint_text(t!("Write a note for yourself…"))
                .frame(egui::Frame::NONE)
                .margin(Margin::ZERO)
                .desired_rows(1)
                .desired_width(f32::INFINITY);
            let resp = ui.add(edit).with_edit_menu();
            if resp.has_focus() {
                *state = Some(game.id);
            } else if resp.lost_focus() {
                *state = None;
            }
        });
    }

    fn steam_dlc(&mut self, ui: &mut Ui, game: &Shown, ctx: &mut Ctx) {
        // Only what has a store page, as in Steam.
        let list: Vec<(AppId, String)> = ctx
            .state
            .apps
            .as_ref()
            .map(|a| a.values().filter(|d| d.is_dlc() && d.parent == Some(game.id) && d.store_assets).map(|d| (d.app_id, d.name.clone())).collect())
            .unwrap_or_default();
        if list.is_empty() {
            return;
        }
        let off = self.games.get(&game.id).map(|s| s.disabled_dlc.clone()).unwrap_or_default();
        let mut open = None;
        let manage = t!("Manage My {n} DLC", n = list.len());
        let clicked = boxed(ui, t!("DLC|steam"), Links { left: t!("View DLC In Store"), right: &manage }, |ui| {
            // The pictures reach further to the right than the text of a box.
            let cell = vec2(((ui.available_width() + 8.0 - 8.0) / 2.0).floor(), 0.0);
            let cell = vec2(cell.x, (cell.x * 215.0 / 460.0).round());
            for pair in list.chunks(2) {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), cell.y), Sense::hover());
                for (i, (id, name)) in pair.iter().enumerate() {
                    let rect = Rect::from_min_size(row.min + vec2(i as f32 * (cell.x + 8.0), 0.0), cell);
                    let resp = spot(ui, ("dlc", *id), rect, name);
                    if !w::paint_cover_first(ui, rect, &[&art::header(*id), &art::header(game.id)], SQUARE) {
                        ui.painter().rect_filled(rect, SQUARE, s::MENU);
                    }
                    if off.contains(id) {
                        ui.painter().rect_filled(rect, SQUARE, Color32::from_black_alpha(150));
                    } else if game.installed.is_some() {
                        // The corner of what is installed.
                        let corner = [rect.min, rect.min + vec2(34.0, 0.0), rect.min + vec2(0.0, 34.0)];
                        ui.painter().add(egui::Shape::convex_polygon(corner.to_vec(), hex(0xa94fb0), Stroke::NONE));
                        glyphs::paint(ui, Rect::from_min_size(rect.min + vec2(5.0, 4.0), Vec2::splat(11.0)), glyphs::INSTALL, white(0xd0));
                    }
                    s::focus(ui, &resp, rect, 0);
                    if resp.on_hover_text(name).clicked() {
                        open = Some(*id);
                    }
                }
                ui.add_space(8.0);
            }
        });
        match (open, clicked) {
            (Some(id), _) => ctx.navigate("store", Some(format!("app:{id}"))),
            (_, Some(Clicked::Left)) => {
                crate::links::open_http(&format!("https://store.steampowered.com/dlc/{}/", game.id));
            }
            (_, Some(Clicked::Right)) => self.props = Some(props::Props { app: game.id, tab: props::PropTab::Dlc, ..Default::default() }),
            _ => {}
        }
    }

    fn steam_workshop(&mut self, ui: &mut Ui, game: &Shown, ctx: &mut Ctx) {
        let items = game.installed.as_ref().map(|g| local::manage::workshop_items(g).len()).unwrap_or(0);
        if items == 0 && !game.category(&[30]) {
            return;
        }
        let text = match items {
            0 => t!("You have no Workshop subscriptions.").to_owned(),
            1 => t!("You have {n} Workshop subscription.", n = 1),
            n => t!("You have {n} Workshop subscriptions.", n = n),
        };
        let mine = if game.installed.is_some() { t!("View My Subscriptions") } else { "" };
        match boxed(ui, t!("Steam Workshop|steam"), Links { left: mine, right: t!("Visit this Workshop") }, |ui| words(ui, &text, LINK)) {
            Some(Clicked::Left) => self.props = Some(props::Props { app: game.id, tab: props::PropTab::Workshop, ..Default::default() }),
            Some(Clicked::Right) => ctx.navigate("workshop", Some(game.id.to_string())),
            None => {}
        }
    }

    fn steam_review(&mut self, ui: &mut Ui, game: &Shown, ctx: &mut Ctx) {
        let Some(Ok(mine)) = ctx.state.my_reviews.get(&game.id) else { return };
        let minutes = game.installed.as_ref().and_then(|g| g.playtime_minutes).unwrap_or(0);
        let write = t!("Write a review for {name}", name = game.name.clone());
        let clicked = match mine {
            Some(r) => boxed(ui, t!("My Review"), Links { right: t!("Edit My Review"), ..Default::default() }, |ui| {
                words(ui, if r.recommended { t!("Recommended|steam") } else { t!("Not Recommended|steam") }, if r.recommended { s::BLUE } else { hex(0xd75a5a) });
                if !r.hours.is_empty() {
                    words(ui, &r.hours, hex(0x888888));
                }
                ui.add_space(6.0);
                let at = ui.cursor().min;
                let end = paragraph(ui.painter(), at, ui.available_width(), &r.text, w::font(13.0), 18.0, hex(0xcccccc), 6);
                ui.allocate_space(vec2(ui.available_width(), end - at.y));
            }),
            // As in Steam, only once it was played.
            None if minutes > 0 => boxed(ui, t!("My Review"), Links { right: &write, ..Default::default() }, |ui| {
                words(ui, &t!("You've played for {time}", time = played(minutes)), hex(0xcccccc));
            }),
            None => return,
        };
        if clicked.is_some() {
            self.reviews = Some(crate::builtin::reviews::ReviewWindow::new(game.id, &game.name, true, true));
        }
    }
}

/// The field of a note. The link "New Note" gives it the keyboard.
fn note_id(game: AppId) -> egui::Id {
    egui::Id::unique(("steam-note", game))
}

/// A person with a line under the name, 36 points high.
pub(super) fn person(ui: &mut Ui, p: &model::Persona, status: Color32, about: &str) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
    let name = p.display_name();
    let resp = spot(ui, ("person", p.steam_id), rect.with_max_x(rect.right() - 4.0), &name);
    let k = over(ui, &resp, 0.12);
    let painter = ui.painter();
    painter.rect_filled(resp.rect, SQUARE, Color32::from_rgba_unmultiplied(0x67, 0x89, 0xa1, (0x33 as f32 * k) as u8));
    s::avatar_in(ui, Rect::from_min_size(rect.min + vec2(3.0, 2.0), Vec2::splat(31.0)), &art::avatar(p.avatar_hash.as_deref()), Some(status));
    let (color, soft) = if p.in_game() { (hex(0xe3ffc2), hex(0x91c257)) } else { (hex(0x6dcff6), hex(0x4c91ac)) };
    let room = painter.with_clip_rect(painter.clip_rect().intersect(rect));
    s::line(&room, pos2(rect.left() + 42.0, rect.top() + 10.0), Align::Min, &name, w::font(14.0), color);
    s::line(&room, pos2(rect.left() + 42.0, rect.top() + 25.0), Align::Min, about, w::font(12.0), soft);
    resp
}

/// The picture of an achievement, with its name in a tooltip.
fn medal(ui: &Ui, rect: Rect, a: &model::Achievement) {
    let url = if a.unlocked { &a.icon } else { &a.icon_gray };
    if !w::paint_cover(ui, rect, url, SQUARE) {
        ui.painter().rect_filled(rect, SQUARE, hex(0x15181d));
        glyphs::paint(ui, rect.shrink(12.0), glyphs::TROPHY, white(if a.unlocked { 0xa0 } else { 0x40 }));
    }
    let resp = ui.interact(rect, ui.scope_id().with(("medal", &a.name)), Sense::hover());
    resp.on_hover_ui(|ui| {
        ui.label(w::text_bold(&a.name, 13.0, Color32::WHITE));
        let about = if a.hidden && !a.unlocked { t!("Hidden until you unlock it") } else { a.description.as_str() };
        if !about.is_empty() {
            ui.label(w::text(about, 13.0, hex(0xe0e1e6)));
        }
    });
}

/// A row of achievements, and how many more there are.
fn medals(ui: &mut Ui, list: &[model::Achievement], space: f32) {
    if list.is_empty() {
        return;
    }
    ui.add_space(space);
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
    let fit = (((row.width() + 4.0) / 52.0) as usize).max(1);
    let place = |i: usize| Rect::from_min_size(row.min + vec2(52.0 * i as f32, 0.0), Vec2::splat(48.0));
    let shown = if list.len() > fit { fit - 1 } else { list.len() };
    for (i, a) in list[..shown].iter().enumerate() {
        medal(ui, place(i), a);
    }
    if shown < list.len() {
        let rect = place(shown);
        ui.painter().rect(rect, SQUARE, Color32::from_black_alpha(60), Stroke::new(1.0, white(0x30)), egui::StrokeKind::Inside);
        s::line(ui.painter(), rect.center(), Align::Center, &format!("+{}", list.len() - shown), w::font_bold(14.0), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builtin::library::steam::game::tests::{Bench, button, key, painted, texts};

    #[test]
    fn a_note_keeps_its_field_while_it_is_written() {
        let mut bench = Bench::new(true);
        bench.frame(vec![]);
        let words = texts(&bench.frame(vec![]).1);
        let at = words.iter().find(|t| t.0 == "New Note").expect("the link").1 + vec2(5.0, 5.0);
        bench.frame(vec![egui::Event::PointerMoved(at)]);
        bench.frame(vec![button(at, true)]);
        bench.frame(vec![button(at, false)]);
        let write = |bench: &mut Bench, text: &str| bench.frame(vec![egui::Event::Text(text.into())]);
        bench.frame(vec![]);
        write(&mut bench, "a");
        assert_eq!(bench.library.games[&620].notes, "a");
        bench.frame(vec![key(egui::Key::Backspace)]);
        assert_eq!(bench.library.games[&620].notes, "");
        for letter in ["n", "e", "w"] {
            write(&mut bench, letter);
        }
        assert_eq!(bench.library.games[&620].notes, "new", "written after it was empty");
        // Emptied and left: the box with the link is back.
        for _ in 0..3 {
            bench.frame(vec![key(egui::Key::Backspace)]);
        }
        bench.frame(vec![key(egui::Key::Escape)]);
        bench.frame(vec![]);
        assert!(texts(&bench.frame(vec![]).1).iter().any(|t| t.0 == "New Note"));
    }

    #[test]
    fn progress_comes_from_the_count_or_from_the_list() {
        let mut state = client::State::default();
        assert_eq!(progress_of(&state, 620), None);
        let a = |unlocked| model::Achievement { unlocked, ..Default::default() };
        state.achievement_list.insert(620, Ok(vec![a(true), a(false), a(false)]));
        assert_eq!(progress_of(&state, 620), Some((1, 3)));
        state.achievements.insert(620, (2, 3));
        assert_eq!(progress_of(&state, 620), Some((2, 3)));
        state.achievements.insert(570, (0, 0));
        assert_eq!(progress_of(&state, 570), None, "a game without achievements");
    }

    #[test]
    fn a_box_without_content_is_as_high_as_steams_and_long_links_are_stacked() {
        let mut heights = Vec::new();
        let shapes = painted(|ui| {
            ui.set_max_width(302.0);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            heights.clear();
            for left in ["", "A link that needs more than a half of the box"] {
                let top = ui.cursor().top();
                boxed(ui, "Notes", Links { left, right: "Another long link" }, |_| {});
                heights.push(ui.cursor().top() - top - 26.0 - 36.0);
            }
        });
        assert_eq!(heights, [55.0, 82.0]);
        // The title is #94a1a6.
        let title = shapes.iter().find_map(|s| match s {
            egui::Shape::Text(t) if t.galley.text() == "NOTES" => Some(t.fallback_color),
            _ => None,
        });
        assert_eq!(title, Some(TITLE));
        let right = &texts(&shapes)[1];
        assert!(right.0 == "Another long link" && right.1.x > 150.0, "{right:?}");
    }
}
