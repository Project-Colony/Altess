//! A page of Steam's website under Aurora's own tabs. WebKitGTK draws it in a
//! program of its own (`client::web_view`). Here its pixels are shown, and
//! everything that a browser draws around a page: drop-down lists, the menu of
//! the right button, the questions of scripts. The argument of the page is its
//! address.
//!
//! When the page cannot be drawn here, it opens in the window for Steam's pages
//! or in the browser, as it does without this file.

use crate::app::SteamApp;
use client::web_view::{Asks, End, FOUND, Input, List, Menu, Question, Seen, View};
use egui::{Color32, CursorIcon, Event, ImeEvent, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, Response, Sense, TextureHandle, Ui, Vec2, ViewportId, pos2, vec2};
use extensions::{Ctx, Extension, Manifest, PageSpec};
use i18n::t;
use ui::icons;
use ui::steam_style as s;
use ui::widgets as w;

pub const PAGE: &str = "web";

/// What the bars of the window show of the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bar {
    pub url: String,
    pub loading: bool,
    pub secure: bool,
    pub back: bool,
    pub forward: bool,
}

#[derive(Default)]
pub struct WebPage {
    /// The address to show, until the session was asked for it.
    wanted: Option<String>,
    /// The last one it was asked for.
    asked: String,
    view: Option<View>,
    picture: Option<TextureHandle>,
    /// Width, height and zoom that the page was told.
    size: Option<(usize, usize, f32)>,
    hands: Hands,
    /// The drop-down list and the row of the keyboard in it.
    list: Option<(List, Option<usize>)>,
    /// The menu of the right button, and whether it was opened already.
    menu: Option<(Menu, bool)>,
    /// The question and the text that is written as an answer.
    question: Option<(Question, String)>,
    find: Option<Find>,
    /// It was drawn since the last tick.
    drawn: bool,
    /// The page has the keyboard from the start.
    greeted: bool,
    /// It fills the whole screen.
    full: bool,
    /// It is over: the shell goes back to the page before it.
    over: bool,
    /// Pages cannot be seen here, as was found out before.
    unfit: bool,
}

/// The bar that looks for a text on the page.
#[derive(Default)]
struct Find {
    text: String,
    /// Which one of those that were found is shown, from 0.
    at: usize,
    /// The keyboard goes to the field: the bar was just called.
    called: bool,
}

/// What the mouse and the keyboard do on the page right now.
#[derive(Default)]
struct Hands {
    /// The buttons that went down on the page, in the bits of GDK.
    buttons: u32,
    /// The pointer is on the page, and where.
    inside: bool,
    at: [f32; 2],
    focus: bool,
}

impl Extension for WebPage {
    fn manifest(&self) -> Manifest {
        Manifest { id: PAGE, name: "Steam's website", author: "Aurora", description: "Pages of Steam's website inside the window", core: true, ..Manifest::DEFAULT }
    }

    fn pages(&self) -> Vec<PageSpec> {
        vec![PageSpec::new(PAGE, "Steam's website", icons::GLOBE).hidden().order(956)]
    }

    fn on_navigate(&mut self, _page: &str, arg: Option<&str>) {
        self.over = arg.is_none();
        self.wanted = arg.filter(|url| *url != self.bar().url).map(String::from);
    }

    fn page(&mut self, _page: &str, ui: &mut Ui, ctx: &mut Ctx) {
        self.drawn = true;
        let area = ui.available_rect_before_wrap();
        if let Some(url) = self.wanted.take() {
            self.open(ui.ctx(), &url, ctx);
        }
        self.hear(ui.ctx());
        let Some(view) = &self.view else { return };
        let seen = view.seen();
        let title = seen.full.then(|| seen.title.clone());
        drop(seen);
        let changed = std::mem::replace(&mut self.full, title.is_some()) != title.is_some();
        // The window that shows the page now gets the keyboard.
        self.greeted &= !changed;
        let Some(title) = title else { return self.show(ui, area) };
        ui.painter().rect_filled(area, 0, Color32::BLACK);
        let builder = egui::ViewportBuilder::default().with_title(title).with_decorations(false).with_taskbar(false).with_fullscreen(true);
        ui.ctx().show_viewport_immediate(ViewportId::from_hash_of("web-fullscreen"), builder, |ui, _| {
            if changed {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            let screen = ui.max_rect();
            ui.painter().rect_filled(screen, 0, Color32::BLACK);
            self.show(ui, screen);
            if ui.input(|i| i.viewport().close_requested()) {
                self.say(Input::Key { down: true, key: ESCAPE, held: 0 });
                self.say(Input::Key { down: false, key: ESCAPE, held: 0 });
            }
        });
    }

    /// The program that draws the page ends when the page is not shown any more.
    /// It takes several hundred megabytes.
    fn tick(&mut self, _ctx: &mut Ctx) {
        if !std::mem::take(&mut self.drawn) && self.view.is_some() {
            let url = Some(self.bar().url).filter(|url| !url.is_empty());
            *self = Self { wanted: url, unfit: self.unfit, ..Self::default() };
        }
    }

    fn as_any(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}

/// The page is on screen, and can go a step in its own history that way. It does.
pub fn step(app: &mut SteamApp, back: bool) -> bool {
    let done = with(app, |page| {
        let can = if back { page.bar().back } else { page.bar().forward };
        if can {
            page.say(if back { Input::Back } else { Input::Forward });
        }
        can
    });
    done.unwrap_or(false)
}

/// The page when it is the one on screen.
pub fn with<R>(app: &mut SteamApp, f: impl FnOnce(&mut WebPage) -> R) -> Option<R> {
    if app.prefs.page != PAGE {
        return None;
    }
    let env = extensions::Env { state: &app.state, local: &app.local, theme: &app.prefs.theme, zoom: app.prefs.zoom, client: &app.client, actions: &mut Vec::new() };
    app.registry.with_ext::<WebPage, _>(PAGE, env, |page, _| f(page))
}

/// Keep the address in the history of Aurora, so that going back to this page
/// leads to where it was left. Call it after the page was drawn.
pub fn follow(app: &mut SteamApp) {
    let Some((url, over)) = with(app, |page| (page.bar().url, std::mem::take(&mut page.over))) else { return };
    if over {
        if app.back.is_empty() {
            app.navigate("store".into(), None);
            app.back.pop();
        } else {
            app.go_back();
            app.forward.pop();
        }
    } else if !url.is_empty() {
        app.current_arg = Some(url);
    }
}

impl WebPage {
    pub fn bar(&self) -> Bar {
        let Some(view) = &self.view else { return Bar::default() };
        let seen = view.seen();
        Bar { url: seen.url.clone(), loading: seen.loading, secure: seen.secure, back: seen.back, forward: seen.forward }
    }

    pub fn say(&self, what: Input) {
        if let Some(view) = &self.view {
            view.say(what);
        }
    }

    fn open(&mut self, ctx: &egui::Context, url: &str, cx: &mut Ctx) {
        let Some(url) = crate::links::validate_http_url(url).filter(client::web_window::is_steam_page) else {
            self.over = true;
            return;
        };
        if self.unfit {
            return self.give_up("it was not seen before", url.as_str());
        }
        if self.view.is_none() {
            let ctx = ctx.clone();
            match View::new(move || ctx.request_repaint_of(ViewportId::ROOT)) {
                Ok(view) => self.view = Some(view),
                Err(e) => return self.give_up(&e.to_string(), url.as_str()),
            }
        }
        self.asked = url.to_string();
        if let Some(view) = &self.view {
            cx.send(client::Command::OpenWebView { door: view.door(), page: crate::links::web_page(url) });
        }
    }

    /// The page goes to the window for Steam's pages, or to the browser.
    fn give_up(&mut self, why: &str, url: &str) {
        tracing::warn!("a page of Steam cannot be drawn in Aurora's window: {why}");
        crate::links::open_http(url);
        self.view = None;
        self.over = true;
    }

    /// Take what the page wants to be done outside of it.
    fn hear(&mut self, ctx: &egui::Context) {
        let Some(view) = &self.view else { return };
        let mut seen = view.seen();
        let (menu, question, copied) = (seen.menu.take(), seen.question.take(), seen.copied.take());
        let (end, url) = (seen.end.take(), Some(seen.url.clone()).filter(|url| !url.is_empty()).unwrap_or(self.asked.clone()));
        if self.list.as_ref().map(|(list, _)| list) != seen.list.as_ref() {
            self.list = seen.list.clone().map(|list| (list, None));
        }
        drop(seen);
        self.menu = menu.map(|menu| (menu, false)).or(self.menu.take());
        if let Some(question) = question {
            let there = question.there.clone();
            self.question = Some((question, there));
        }
        if let Some(text) = copied {
            ctx.copy_text(text);
        }
        match end {
            Some(End::Closed) => (self.view, self.over) = (None, true),
            Some(End::Failed(why)) => self.give_up(&why, &url),
            Some(End::Unseen(why)) => {
                self.unfit = true;
                self.give_up(&why, &url);
            }
            None => {}
        }
    }

    fn show(&mut self, ui: &mut Ui, area: Rect) {
        let scale = ui.pixels_per_point();
        // Whole pixels, or the letters of the page would blur.
        let (min, max) = ((area.min.to_vec2() * scale).round(), (area.max.to_vec2() * scale).round());
        let size = ((max.x - min.x).max(1.0) as usize, (max.y - min.y).max(1.0) as usize, scale);
        let origin = (min / scale).to_pos2();
        if self.size.replace(size) != Some(size) {
            self.say(Input::Size { width: size.0, height: size.1, zoom: scale });
        }
        self.take_pixels(ui.ctx());

        let resp = ui.interact(area, ui.scope_id().with("web-page"), Sense::click_and_drag());
        let title = self.view.as_ref().map(|view| view.seen().title.clone()).unwrap_or_default();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::WebView, true, &title));
        if let Some(picture) = &self.picture {
            let at = Rect::from_min_size(origin, picture.size_vec2() / scale);
            ui.painter().with_clip_rect(area).image(picture.id(), at, Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
        } else {
            s::busy_ring(ui, area.center(), 24.0, 4.0);
        }
        if resp.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F)) {
            self.find.get_or_insert_default().called = true;
        }
        let to_page = |at: Pos2| ((at - origin) * scale).into();
        self.listen(ui, &resp, to_page);
        let seen = self.view.as_ref().map(|view| Seen::clone(&view.seen())).unwrap_or_default();
        let on_screen = |[x, y, width, height]: [i32; 4]| Rect::from_min_size(origin + vec2(x as f32, y as f32) / scale, vec2(width as f32, height as f32) / scale);

        if resp.contains_pointer() {
            ui.ctx().set_cursor_icon(cursor(&seen.cursor));
        }
        if !seen.hint.is_empty() && self.menu.is_none() && self.list.is_none() {
            egui::Tooltip::for_enabled(&resp).at_pointer().show(|ui| ui.label(&seen.hint));
        }
        if let Some(caret) = seen.caret.filter(|_| resp.has_focus()) {
            let caret = on_screen(caret);
            ui.output_mut(|o| o.ime = Some(egui::output::IMEOutput { purpose: Default::default(), rect: area, cursor_rect: caret, should_interrupt_composition: false }));
        }
        if let Some(url) = &seen.lost
            && server_is_lost(ui, area)
        {
            self.wanted = Some(url.clone());
        }
        self.find_bar(ui, &resp, area, seen.found);
        self.drop_down(ui, on_screen);
        self.context_menu(ui, &resp, origin, scale, &seen);
        self.ask(ui.ctx(), &seen.url);
    }

    fn take_pixels(&mut self, ctx: &egui::Context) {
        let Some((frame, pixels)) = self.view.as_ref().and_then(View::frame) else { return };
        let part = egui::ColorImage::from_rgba_premultiplied(frame.size, &pixels);
        let options = egui::TextureOptions::NEAREST;
        let whole = frame.size == frame.page;
        match &mut self.picture {
            Some(picture) if whole => picture.set(part, options),
            Some(picture) if picture.size() == frame.page => picture.set_partial(frame.at, part, options),
            _ => {
                let mut picture = ctx.load_texture("web-page", if whole { part.clone() } else { egui::ColorImage::filled(frame.page, Color32::BLACK) }, options);
                if !whole {
                    picture.set_partial(frame.at, part, options);
                }
                self.picture = Some(picture);
            }
        }
    }

    /// Pass on what the mouse and the keyboard do.
    fn listen(&mut self, ui: &Ui, resp: &Response, to_page: impl Fn(Pos2) -> [f32; 2]) {
        let open = self.list.is_some() || self.menu.is_some() || self.question.is_some();
        if ui.input(|i| i.pointer.any_pressed()) && resp.contains_pointer() || !std::mem::replace(&mut self.greeted, true) {
            resp.request_focus();
        }
        let all = egui::EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, all));
        let (events, held, active) = ui.input(|i| (i.events.clone(), i.modifiers, i.focused));
        let focus = resp.has_focus() && active;
        let Some(view) = &self.view else { return };
        if std::mem::replace(&mut self.hands.focus, focus) != focus {
            view.say(Input::Focus(focus));
        }
        let over = resp.contains_pointer() && !open;
        if let Some(at) = ui.input(|i| i.pointer.latest_pos()) {
            self.hands.at = to_page(at);
        }
        self.hands.pass(&events, held, over, focus && !open, to_page, &mut |what| view.say(what));
    }

    /// Ctrl+F opens it in the corner of the page, as in Steam's client. Escape closes it.
    fn find_bar(&mut self, ui: &mut Ui, page: &Response, area: Rect, found: usize) {
        let Some(find) = &mut self.find else { return };
        let rect = Rect::from_min_size(area.right_top() - vec2(350.0, 0.0), vec2(330.0, 42.0));
        let (mut say, mut open) = (None, true);
        egui::Area::new(page.id.with("find")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(rect.size(), Sense::click());
            ui.painter().rect_filled(rect, 0, s::hex(0x0e141b));
            let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(5.0)).layout(egui::Layout::left_to_right(egui::Align::Center)));
            let ui = &mut ui;
            ui.spacing_mut().item_spacing.x = 5.0;
            let field = s::field_sized(ui, &mut find.text, vec2(144.0, 32.0));
            if std::mem::take(&mut find.called) {
                field.request_focus();
            }
            if field.changed() {
                find.at = 0;
                say = Some(Input::Find(&find.text));
            }
            let shown = if find.text.is_empty() { 0 } else { found };
            let more = if shown == FOUND { "+" } else { "" };
            let (count, _) = ui.allocate_exact_size(vec2(60.0, 32.0), Sense::hover());
            s::line(ui.painter(), count.center(), egui::Align::Center, &format!("{}/{shown}{more}", (find.at + 1).min(shown)), w::font(12.0), Color32::WHITE);
            let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            if s::icon_button(ui, icons::CARET_UP, t!("Previous"), false, 0, 32.0).clicked() && shown > 0 {
                find.at = (find.at + shown - 1) % shown;
                say = Some(Input::FindPrevious);
            }
            if (s::icon_button(ui, icons::CARET_DOWN, t!("Next"), false, 0, 32.0).clicked() || enter) && shown > 0 {
                find.at = (find.at + 1) % shown;
                say = Some(Input::FindNext);
            }
            if enter {
                field.request_focus();
            }
            let escape = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape));
            if s::icon_button(ui, icons::X, t!("Close find bar"), false, 0, 32.0).clicked() || escape {
                (say, open) = (Some(Input::Find("")), false);
            }
        });
        if let (Some(say), Some(view)) = (say, &self.view) {
            view.say(say);
        }
        if !open {
            self.find = None;
            page.request_focus();
        }
    }

    /// The list of a field, under it. The page waits until an entry is picked or it is closed.
    fn drop_down(&mut self, ui: &mut Ui, on_screen: impl Fn([i32; 4]) -> Rect) {
        let Some((list, row)) = &mut self.list else { return };
        let field = ui.interact(on_screen(list.field), ui.scope_id().with("web-field"), Sense::hover());
        let popup = egui::Popup::default_response_id(&field);
        if row.is_none() {
            *row = list.entries.iter().position(|entry| entry.chosen).or(Some(0));
            egui::Popup::open_id(ui.ctx(), popup);
        }
        let can = |at: &usize| list.entries.get(*at).is_some_and(|entry| entry.enabled);
        let at = row.unwrap_or(0);
        let (up, down, enter, tab) = ui.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Enter), i.key_pressed(Key::Tab)));
        let next = if down { (at + 1..list.entries.len()).find(can) } else if up { (0..at).rev().find(can) } else { None };
        *row = next.or(*row);
        let mut picked = (enter || tab).then_some(at).filter(can);

        let sizes = s::List::SHELF;
        let window = ui.ctx().content_rect();
        let room = (field.rect.top() - window.top()).max(window.bottom() - field.rect.bottom());
        let most = (room - 4.0 - 2.0 * sizes.pad[1] as f32).clamp(sizes.row, 20.0 * sizes.row);
        let shown = s::drop_list(&field, sizes, |ui| {
            egui::ScrollArea::vertical().max_height(most).show(ui, |ui| {
                for (n, entry) in list.entries.iter().enumerate() {
                    let sizes = s::List { indent: sizes.indent + if entry.inside { 14.0 } else { 0.0 }, ..sizes };
                    let resp = ui.add_enabled_ui(entry.enabled, |ui| s::drop_row(ui, sizes, &entry.text, *row == Some(n))).inner;
                    if *row == Some(n) && next.is_some() {
                        resp.scroll_to_me(None);
                    }
                    if resp.clicked() {
                        picked = Some(n);
                    }
                }
            });
        });
        if picked.is_some() || shown.is_none() || ui.input(|i| i.key_pressed(Key::Escape)) {
            egui::Popup::close_id(ui.ctx(), popup);
            self.list = None;
            if let Some(view) = &self.view {
                view.seen().list = None;
                view.say(Input::Pick(picked));
            }
        }
    }

    /// The entries of Steam's client, for what is under the pointer.
    fn context_menu(&mut self, ui: &mut Ui, resp: &Response, origin: Pos2, scale: f32, seen: &Seen) {
        let id = resp.id.with("menu");
        let Some((menu, opened)) = &mut self.menu else { return };
        if !std::mem::replace(opened, true) {
            egui::Popup::open_id(ui.ctx(), id);
        }
        let menu = menu.clone();
        let at = origin + Vec2::from(menu.at) / scale;
        let ctx = ui.ctx().clone();
        let mut clicked = false;
        let popup = egui::Popup::new(id, ctx.clone(), at, resp.layer_id).kind(egui::PopupKind::Menu).open_memory(None).frame(egui::Frame::popup(ui.style())).gap(0.0);
        let shown = popup.show(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut entry = |ui: &mut Ui, label: &str, enabled: bool| {
                let hit = ui.add_enabled_ui(enabled, |ui| s::menu_item(ui, label)).inner.clicked();
                clicked |= hit;
                hit
            };
            if menu.selection {
                if entry(ui, t!("Copy|steam"), true) {
                    self.say(Input::Copy);
                }
            } else if let Some(link) = &menu.link {
                if entry(ui, t!("Open link in new tab"), true) {
                    crate::links::open_http(link);
                }
                if entry(ui, t!("Copy link address"), true) {
                    ctx.copy_text(link.clone());
                }
            } else if menu.field {
                if entry(ui, t!("Paste"), true) {
                    // The clipboard comes back as if Ctrl+V was pressed.
                    ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                }
            } else {
                if entry(ui, t!("Back|page"), seen.back) {
                    self.say(Input::Back);
                }
                if entry(ui, t!("Forward|page"), seen.forward) {
                    self.say(Input::Forward);
                }
                if entry(ui, t!("Reload|steam"), true) {
                    self.say(Input::Reload);
                }
                if entry(ui, t!("Copy page URL|steam"), true) {
                    ctx.copy_text(seen.url.clone());
                }
            }
        });
        if clicked || shown.is_none() {
            egui::Popup::close_id(ui.ctx(), id);
            self.menu = None;
            resp.request_focus();
        }
    }

    /// What a script of the page asks. Steam's client has the same dialog.
    fn ask(&mut self, ctx: &egui::Context, url: &str) {
        let Some((question, answer)) = &mut self.question else { return };
        let site = reqwest::Url::parse(url).ok().and_then(|url| url.host_str().map(String::from)).unwrap_or_default();
        let modal = w::modal(ctx, egui::Id::unique("steam-web-question")).show(ctx, |ui| {
            ui.set_width(s::dialog_width(ui.ctx(), 452.0));
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
            s::dialog_body(ui, |ui| {
                s::dialog_title(ui, &t!("{site} says", site = site), false);
                s::dialog_text(ui, &question.text);
            });
            let mut enter = false;
            if question.asks == Asks::Text {
                ui.add_space(12.0);
                let field = s::input(ui, answer, "", ui.available_width(), false);
                w::autofocus(&field, true);
                enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            }
            let buttons = [(t!("OK"), s::Look::Blue, true), (t!("Cancel"), s::Look::Grey, true)];
            let buttons = if question.asks == Asks::Nothing { &buttons[..1] } else { &buttons };
            let picked = s::dialog_choice(ui, buttons, (question.asks != Asks::Text).then_some(0));
            if enter { Some(0) } else { picked }
        });
        if let Some(picked) = modal.inner.or(modal.should_close().then_some(1)) {
            let answer = std::mem::take(answer);
            self.say(Input::Answer(picked == 0, &answer));
            self.question = None;
        }
    }
}

/// Steam's page for an address where no server answers, without its drawings.
/// True when its button was clicked.
fn server_is_lost(ui: &mut Ui, area: Rect) -> bool {
    let reach = area.size().length() / 2.0;
    let light = |p: Pos2| w::mix(s::hex(0x2a3d52), s::hex(0x1b2838), (p.distance(area.center()) / reach).min(1.0));
    ui.painter().add(s::shaded(area, 24, 24, 0.0, light));
    let text = t!("We are unable to reach the server. Please check your internet connection.").to_owned();
    let mut job = egui::text::LayoutJob::simple(text, w::font_medium(26.0), Color32::WHITE, (area.width() - 48.0).min(472.0));
    job.halign = egui::Align::Center;
    let text = ui.painter().layout_job(job);
    let top = area.center().y - (text.size().y + 28.0 + 32.0) / 2.0;
    let button = Rect::from_min_size(pos2(area.center().x - 100.0, top + text.size().y + 28.0), vec2(200.0, 32.0));
    ui.painter().galley(pos2(area.center().x, top), text, Color32::WHITE);
    let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(button).layout(egui::Layout::top_down(egui::Align::Center)));
    s::button_sized(ui, t!("Retry"), s::Look::Blue, 32.0, 14.0, 120.0).clicked()
}

const ESCAPE: u32 = 0xff1b;

/// The keys that are held, in the bits of GDK.
fn held_keys(held: Modifiers) -> u32 {
    u32::from(held.shift) | u32::from(held.ctrl) << 2 | u32::from(held.alt) << 3
}

/// The number that GDK gives to a key. A letter alone comes as text instead.
fn keyval(key: Key, held: Modifiers) -> Option<u32> {
    Some(match key {
        Key::Backspace => 0xff08,
        Key::Tab if held.shift => 0xfe20,
        Key::Tab => 0xff09,
        Key::Enter => 0xff0d,
        Key::Escape => ESCAPE,
        Key::Home => 0xff50,
        Key::ArrowLeft => 0xff51,
        Key::ArrowUp => 0xff52,
        Key::ArrowRight => 0xff53,
        Key::ArrowDown => 0xff54,
        Key::PageUp => 0xff55,
        Key::PageDown => 0xff56,
        Key::End => 0xff57,
        Key::Insert => 0xff63,
        Key::Delete => 0xffff,
        _ if Key::F1 <= key && key <= Key::F12 => 0xffbe + (key as u32 - Key::F1 as u32),
        _ if !held.ctrl && !held.alt => return None,
        Key::Space => 0x20,
        _ => match key.symbol_or_name().as_bytes() {
            [c] if held.shift => u32::from(*c),
            [c] => u32::from(c.to_ascii_lowercase()),
            _ => return None,
        },
    })
}

fn cursor(name: &str) -> CursorIcon {
    match name {
        "pointer" => CursorIcon::PointingHand,
        "text" => CursorIcon::Text,
        "vertical-text" => CursorIcon::VerticalText,
        "wait" => CursorIcon::Wait,
        "progress" => CursorIcon::Progress,
        "help" => CursorIcon::Help,
        "crosshair" => CursorIcon::Crosshair,
        "cell" => CursorIcon::Cell,
        "move" => CursorIcon::Move,
        "all-scroll" => CursorIcon::AllScroll,
        "not-allowed" => CursorIcon::NotAllowed,
        "no-drop" => CursorIcon::NoDrop,
        "grab" => CursorIcon::Grab,
        "grabbing" => CursorIcon::Grabbing,
        "copy" => CursorIcon::Copy,
        "alias" => CursorIcon::Alias,
        "col-resize" => CursorIcon::ResizeColumn,
        "row-resize" => CursorIcon::ResizeRow,
        "ew-resize" => CursorIcon::ResizeHorizontal,
        "ns-resize" => CursorIcon::ResizeVertical,
        "nesw-resize" => CursorIcon::ResizeNeSw,
        "nwse-resize" => CursorIcon::ResizeNwSe,
        "zoom-in" => CursorIcon::ZoomIn,
        "zoom-out" => CursorIcon::ZoomOut,
        "none" => CursorIcon::None,
        _ => CursorIcon::Default,
    }
}

impl Hands {
    /// Say these events to the page. `over`: the pointer is on it and nothing
    /// lies between. The buttons at the side of a mouse belong to the window.
    fn pass(&mut self, events: &[Event], held: Modifiers, over: bool, focus: bool, to_page: impl Fn(Pos2) -> [f32; 2], say: &mut dyn FnMut(Input)) {
        let mut moved = None;
        let keys = held_keys(held);
        for event in events {
            if !matches!(event, Event::PointerMoved(_))
                && let Some(at) = moved.take()
            {
                say(Input::Move { at: to_page(at), held: keys | self.buttons });
            }
            match event {
                Event::PointerMoved(at) if over || self.buttons != 0 => {
                    self.inside = true;
                    moved = Some(*at);
                }
                Event::PointerButton { pos, button, pressed, modifiers } => {
                    let (button, bit) = match button {
                        PointerButton::Primary => (1, 1 << 8),
                        PointerButton::Middle => (2, 1 << 9),
                        PointerButton::Secondary => (3, 1 << 10),
                        _ => continue,
                    };
                    let known = self.buttons & bit != 0;
                    if if *pressed { over && !known } else { known } {
                        say(Input::Button { down: *pressed, button, at: to_page(*pos), held: held_keys(*modifiers) | self.buttons });
                        self.buttons ^= bit;
                    }
                }
                Event::MouseWheel { unit, delta, modifiers, .. } if over => {
                    // GTK has 10 of the desktop's units in a notch.
                    let notches = *delta * match unit {
                        MouseWheelUnit::Point => -0.1,
                        MouseWheelUnit::Line => -1.0,
                        MouseWheelUnit::Page => -10.0,
                    };
                    say(Input::Wheel { at: self.at, by: notches.into(), held: held_keys(*modifiers) | self.buttons });
                }
                Event::Key { key, pressed, modifiers, .. } if focus => {
                    if let Some(key) = keyval(*key, *modifiers) {
                        say(Input::Key { down: *pressed, key, held: held_keys(*modifiers) });
                    }
                }
                Event::Text(text) if focus => say(Input::Text(text)),
                Event::Copy if focus => say(Input::Copy),
                Event::Cut if focus => say(Input::Cut),
                Event::Paste(text) if focus => say(Input::Paste(text)),
                Event::Ime(ImeEvent::Preedit { text, active_range_chars }) if focus => {
                    say(Input::Preedit(active_range_chars.as_ref().map_or(text.chars().count(), |range| range.end), text));
                }
                Event::Ime(ImeEvent::Commit(text)) if focus => say(Input::Commit(text)),
                _ => {}
            }
        }
        if let Some(at) = moved {
            say(Input::Move { at: to_page(at), held: keys | self.buttons });
        }
        if self.inside && !over && self.buttons == 0 {
            self.inside = false;
            say(Input::Out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the page hears of these events, when it begins at 10, 92 on a screen of scale 2.
    fn said(hands: &mut Hands, events: &[Event], over: bool, focus: bool) -> Vec<String> {
        let mut lines = Vec::new();
        hands.pass(events, Modifiers::NONE, over, focus, |at| ((at - pos2(10.0, 92.0)) * 2.0).into(), &mut |what| lines.push(what.to_string()));
        lines
    }

    fn press(at: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE }
    }

    fn key(key: Key, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
    }

    #[test]
    fn the_mouse_reaches_the_page_and_nothing_beside_it() {
        let (a, b) = (pos2(20.0, 100.0), pos2(30.0, 102.0));
        let hands = &mut Hands::default();
        // Of many places in one frame only the last one counts, and it comes before the click.
        let events = [Event::PointerMoved(a), Event::PointerMoved(b), press(b, PointerButton::Primary, true)];
        assert_eq!(said(hands, &events, true, false), ["MOVE 40 20 0", "PRESS 1 40 20 0"]);
        // A pull goes on outside of the page, with the button down. Then the pointer is gone.
        assert_eq!(said(hands, &[Event::PointerMoved(a), press(a, PointerButton::Primary, false)], false, false), ["MOVE 20 16 256", "RELEASE 1 20 16 256", "OUT"]);
        // A click beside the page, or on a list over it, is none for the page.
        assert_eq!(said(hands, &[Event::PointerMoved(a), press(a, PointerButton::Primary, true), press(a, PointerButton::Primary, false)], false, false), [""; 0]);
        // These two go back and forward in the window.
        assert_eq!(said(hands, &[press(a, PointerButton::Extra1, true)], true, false), [""; 0]);
        hands.at = [40.0, 20.0];
        let wheel = |unit, y| Event::MouseWheel { unit, delta: vec2(0.0, y), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: Modifiers::SHIFT };
        assert_eq!(said(hands, &[wheel(MouseWheelUnit::Line, -2.0), wheel(MouseWheelUnit::Point, 15.0)], true, false), ["WHEEL 40 20 -0 2 1", "WHEEL 40 20 -0 -1.5 1"]);
    }

    #[test]
    fn the_keyboard_reaches_the_page_while_it_has_it() {
        let ctrl = Modifiers::CTRL;
        let events = [
            // The letter comes as text, a second time: once is enough.
            key(Key::H, Modifiers::NONE), Event::Text("h".into()), key(Key::Enter, Modifiers::NONE), key(Key::Tab, Modifiers::SHIFT), key(Key::F5, Modifiers::NONE), key(Key::A, ctrl), key(Key::Z, ctrl | Modifiers::SHIFT),
            key(Key::ArrowLeft, Modifiers::ALT), Event::Copy, Event::Paste("one\ntwo".into()), Event::Ime(ImeEvent::Preedit { text: "にほ".into(), active_range_chars: None }), Event::Ime(ImeEvent::Commit("日本".into())),
        ];
        let lines = ["TEXT h", "KEY 1 65293 0", "KEY 1 65056 1", "KEY 1 65474 0", "KEY 1 97 4", "KEY 1 90 5", "KEY 1 65361 8", "COPY", r"PASTE one\ntwo", "PREEDIT 2 にほ", "COMMIT 日本"];
        assert_eq!(said(&mut Hands::default(), &events, false, true), lines);
        assert_eq!(said(&mut Hands::default(), &events, false, false), [""; 0]);
    }

    #[test]
    fn a_page_that_is_not_steams_goes_back_at_once() {
        let mut page = WebPage::default();
        for (arg, wanted, over) in [(None, None, true), (Some("https://store.steampowered.com/"), Some("https://store.steampowered.com/"), false)] {
            page.on_navigate(PAGE, arg);
            assert_eq!((page.wanted.as_deref(), page.over), (wanted, over));
        }
        for refused in ["https://example.com/", "file:///etc/passwd", "https://steamcommunity.com.evil.example/", "javascript:alert(1)", "data:text/html,x"] {
            let url = crate::links::validate_http_url(refused).filter(client::web_window::is_steam_page);
            assert!(url.is_none(), "{refused}");
        }
    }

    #[test]
    fn a_page_that_cannot_be_drawn_opens_in_the_window() {
        let _one = crate::links::WINDOW_IN_TESTS.lock();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        crate::links::use_web_window(Some(&client::Client::from_sender(tx)));
        let ctx = egui::Context::default();
        let mut page = WebPage { view: Some(View::new(|| ()).unwrap()), asked: "https://steamcommunity.com/market/".into(), ..WebPage::default() };
        page.hear(&ctx);
        assert!(page.view.is_some() && !page.over, "it waits");
        page.view.as_ref().unwrap().door().fail("no WebKitGTK".into());
        page.hear(&ctx);
        crate::links::use_web_window(None);
        assert!(page.view.is_none() && page.over && !page.unfit);
        assert!(matches!(rx.try_recv(), Ok(client::Command::OpenWebPage(page)) if page.url == "https://steamcommunity.com/market/"));
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn a_page_lives_as_long_as_it_is_shown() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        let client = client::Client::from_sender(tx);
        let (state, local, theme) = (client::State::default(), local::LocalState::default(), ui::Theme { widget_style: ui::WidgetStyle::Steam, ..ui::Theme::nevko() });
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        theme.apply(&ctx);
        let mut page = WebPage::default();
        let mut frame = |page: &mut WebPage, shown: bool| {
            let (mut registry, mut actions) = (extensions::Registry::default(), Vec::new());
            let cx = &mut Ctx::new(&state, &local, &theme, 1.0, &client, &mut registry, &mut actions);
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(1268.0, 1384.0));
            ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| if shown { page.page(PAGE, ui, cx) }).textures_delta.clear();
            page.tick(cx);
        };
        page.on_navigate(PAGE, Some("http://store.steampowered.com/app/620/"));
        frame(&mut page, true);
        assert!(matches!(rx.try_recv(), Ok(client::Command::OpenWebView { page, .. }) if page.url == "http://store.steampowered.com/app/620/"));
        assert_eq!(page.size, Some((1268, 1384, 1.0)));
        for full in [true, false] {
            page.view.as_ref().unwrap().seen().full = full;
            frame(&mut page, true);
            assert_eq!(page.full, full);
        }
        // Where it was left is where it goes on, with a program of its own.
        page.view.as_ref().unwrap().seen().url = "https://store.steampowered.com/app/620/Portal_2/".into();
        page.on_navigate(PAGE, Some("https://store.steampowered.com/app/620/Portal_2/"));
        frame(&mut page, true);
        assert!(rx.try_recv().is_err(), "the page is there already");
        frame(&mut page, false);
        assert!(page.view.is_none() && page.picture.is_none());
        frame(&mut page, true);
        assert!(matches!(rx.try_recv(), Ok(client::Command::OpenWebView { page, .. }) if page.url == "https://store.steampowered.com/app/620/Portal_2/"));
    }
}
