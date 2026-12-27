//! The long texts on the page of a game: descriptions, editions, awards, the
//! answers about early access. They are read by `hub::rich` and laid out here
//! with the measures of Steam's store. Short films in them play without sound
//! as long as they are in sight.

use super::*;
use crate::builtin::hub::rich::{self, Block, Doc, Film, Span};
use egui::text::{LayoutJob, TextFormat};

/// Stands in an empty line: `rich` drops those around pictures.
const EMPTY: &str = "\u{2060}";
/// Stands at the start of a paragraph, which Steam sets apart from what is over it.
const APART: char = '\u{2063}';
/// A list and the room of its marks.
const INDENT: f32 = 16.0;
/// Films that play at once; the next ones keep their first picture.
const PLAYING: usize = 3;

/// The size and height of the lines, and their color.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub size: f32,
    pub line: f32,
    pub color: Color32,
    pub italic: bool,
}

impl Look {
    pub const BODY: Look = Look { size: 14.0, line: 21.0, color: hex(0xacb2b8), italic: false };
}

/// Steam's HTML, or its BBCode, to draw with [`show`].
pub(super) fn read(src: &str) -> Doc {
    let src = src.replace("<br />", "<br>").replace("<br/>", "<br>");
    let lines: Vec<&str> = src.split("<br>").collect();
    let last = lines.len() - 1;
    let lines: Vec<&str> = lines.into_iter().enumerate().map(|(i, line)| if i > 0 && i < last && line.trim().is_empty() { EMPTY } else { line }).collect();
    let mut marked = String::new();
    for (i, part) in lines.join("<br>").split("<p").enumerate() {
        match part.split_once('>') {
            // Not another tag that begins like this one.
            Some((tag, rest)) if i > 0 && (tag.is_empty() || tag.starts_with(' ')) => marked.extend(["<p", tag, ">", APART.encode_utf8(&mut [0; 4]), rest]),
            _ if i > 0 => marked.extend(["<p", part]),
            _ => marked.push_str(part),
        }
    }
    rich::parse(&marked)
}

/// The films in sight.
#[derive(Default)]
pub(super) struct Films {
    playing: Vec<Playing>,
    /// Those that can't be played stay a picture.
    failed: HashSet<String>,
}

struct Playing {
    url: String,
    player: video::Player,
    seen: bool,
}

impl Films {
    /// Paint `film` over `rect`: its first picture until it plays. False when there is nothing to show.
    fn paint(&mut self, ui: &Ui, rt: &tokio::runtime::Handle, rect: Rect, film: &Film) -> bool {
        let still = !film.poster.is_empty() && w::image_state(ui, &film.poster) != w::ImageState::Missing;
        let source = film.files.iter().find_map(|url| source(url, film.size)).filter(|s| video::supported() && !self.failed.contains(s.url()));
        if !ui.is_rect_visible(rect) {
            return still || source.is_some();
        }
        let mut drawn = false;
        if let Some(source) = source {
            let url = source.url().to_owned();
            let at = self.playing.iter().position(|p| p.url == url).or_else(|| {
                (self.playing.len() < PLAYING).then(|| {
                    let options = video::Options { autoplay: true, muted: true, volume: 0.0, looping: true, width: rect.width() as u32 };
                    self.playing.push(Playing { url, player: video::Player::new(rt, ui.ctx(), source, options), seen: true });
                    self.playing.len() - 1
                })
            });
            if let Some(at) = at {
                let playing = &mut self.playing[at];
                playing.seen = true;
                playing.player.poll(ui.ctx());
                if playing.player.status() == video::Status::Failed {
                    self.failed.insert(self.playing.remove(at).url);
                } else if let Some((texture, _)) = playing.player.texture() {
                    let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
                    ui.painter().add(egui::epaint::RectShape::filled(rect, web::SQUARE, Color32::WHITE).with_texture(texture, whole));
                    drawn = true;
                }
            }
        }
        if !drawn && still {
            w::paint_cover(ui, rect, &film.poster, web::SQUARE);
        }
        drawn || still
    }

    /// The page is drawn: a film that was not on it ends.
    pub fn end_frame(&mut self) {
        self.playing.retain(|p| p.seen);
        self.playing.iter_mut().for_each(|p| p.seen = false);
    }

    pub fn stop(&mut self) {
        self.playing.clear();
    }
}

/// How to play a file: H.264 as everywhere, WebM where ffmpeg does it.
fn source(url: &str, size: [f32; 2]) -> Option<video::Source> {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    if path.ends_with(".mp4") {
        return Some(video::Source::Mp4(url.to_owned()));
    }
    let small = (1280.0 / size[0].max(1.0)).min(1.0);
    (path.ends_with(".webm") && !cfg!(windows) && size[0] >= 2.0).then(|| video::Source::WebM(url.to_owned(), ((size[0] * small) as u32, (size[1] * small) as u32)))
}

/// One line of the source, which can take several on the page.
#[derive(Default)]
struct Line {
    parts: Vec<(String, rich::Style)>,
    /// A new paragraph begins, or one has ended.
    apart: bool,
    over: bool,
}

fn lines(spans: &[Span]) -> Vec<Line> {
    let mut out = vec![Line::default()];
    for span in spans {
        for (i, text) in span.text.split('\n').enumerate() {
            if i > 0 {
                out.push(Line::default());
            }
            let line = out.last_mut().unwrap();
            line.apart |= text.contains(APART);
            // `rich` marks the end of a paragraph too, in a line of its own.
            line.over |= text.contains('\u{2029}');
            let text = text.replace([APART, '\u{2029}'], "");
            if !text.is_empty() {
                line.parts.push((text, span.style));
            }
        }
    }
    out.retain(|line| !(line.parts.is_empty() && (line.over || line.apart)));
    out
}

/// Draw a text over the whole width. Returns the address of a link that was clicked.
pub(super) fn show(ui: &mut Ui, t: &Theme, rt: &tokio::runtime::Handle, films: &mut Films, doc: &Doc, look: Look) -> Option<String> {
    ui.spacing_mut().item_spacing = Vec2::ZERO;
    let mut clicked = None;
    let mut first = true;
    for block in &doc.blocks {
        match block {
            Block::Para(spans) => {
                for line in lines(spans) {
                    clicked = paint_line(ui, doc, &line, look, first).or(clicked);
                    first = false;
                }
            }
            Block::Image(url) => {
                if w::image_state(ui, url) != w::ImageState::Missing {
                    let size = doc.sizes.iter().find(|s| s.0 == *url).map(|s| s.1);
                    picture(ui, size, |ui, rect| _ = w::paint_cover(ui, rect, url, web::SQUARE), url);
                }
            }
            Block::Film(film) => {
                // The place is kept free from the start, as the text tells its size.
                let wide = film.size[0].min(ui.available_width());
                let place = Rect::from_min_size(ui.cursor().min + vec2(0.0, 7.0), vec2(wide, (wide * film.size[1] / film.size[0].max(1.0)).round()));
                if wide > 0.0 && films.paint(ui, rt, place, film) {
                    ui.add_space(place.height() + 12.0);
                }
            }
            // What the texts of the store seldom have looks as in the community.
            other => {
                ui.add_space(7.0);
                let rest = Doc { blocks: vec![other.clone()], links: doc.links.clone(), sizes: Vec::new() };
                let theme = Theme { text: look.color, accent: Color32::WHITE, ..t.clone() };
                if let Some(rich::Click::Link(url)) = rich::show(ui, &theme, &rest, look.size) {
                    clicked = Some(url);
                }
            }
        }
        first = false;
    }
    clicked
}

/// A picture as wide as the text gives it, at most as wide as the column.
fn picture(ui: &mut Ui, size: Option<[f32; 2]>, paint: impl FnOnce(&Ui, Rect), url: &str) {
    ui.add_space(7.0);
    match size {
        Some([w0, h0]) => {
            let wide = w0.min(ui.available_width());
            let (rect, _) = ui.allocate_exact_size(vec2(wide, (wide * h0 / w0).round()), Sense::hover());
            if ui.is_rect_visible(rect) {
                paint(ui, rect);
            }
        }
        None => {
            let wide = ui.available_width();
            let sized = crate::sized_images::inline_url(url, wide, 1200.0, ui.ctx().pixels_per_point());
            ui.add(egui::Image::new(sized).max_width(wide));
        }
    }
    ui.add_space(5.0);
}

fn paint_line(ui: &mut Ui, doc: &Doc, line: &Line, look: Look, first: bool) -> Option<String> {
    let text: String = line.parts.iter().map(|p| p.0.as_str()).collect();
    let shown = text.trim_matches(['\u{2060}', ' ']);
    if shown.is_empty() {
        ui.add_space(look.line);
        return None;
    }
    let title = line.parts.iter().any(|p| p.1.heading > 0);
    let mark = [("•  ", true)].into_iter().find(|m| text.starts_with(m.0)).map(|m| m.0.len()).or_else(|| {
        let digits = text.bytes().take_while(u8::is_ascii_digit).count();
        (digits > 0 && text[digits..].starts_with(". ")).then_some(digits + 2)
    });
    let numbered = mark.is_some() && !text.starts_with('•');
    ui.add_space(match () {
        _ if title && first => 10.0,
        _ if title => 20.0,
        _ if mark.is_some() => 4.0,
        _ if line.apart => 7.0,
        _ => 0.0,
    });
    let indent = if mark.is_some() { INDENT } else { 0.0 };
    let mut job = LayoutJob::default();
    job.wrap.max_width = ui.available_width() - indent;
    // Where the text of each link stands, in letters.
    let mut links = Vec::new();
    let (mut skip, mut letters) = (mark.unwrap_or(0), 0);
    for (text, style) in &line.parts {
        let text = if skip >= text.len() { "" } else { &text[skip..] };
        skip = skip.saturating_sub(line.parts[0].0.len().max(1));
        if text.is_empty() {
            continue;
        }
        let size = if title { 15.0 } else { look.size };
        let color = match () {
            _ if style.link.is_some() => Color32::WHITE,
            _ if title => web::TITLE,
            _ => style.color.unwrap_or(look.color),
        };
        let mut format = TextFormat { italics: style.italic || look.italic, line_height: Some(if title { 26.0 } else { look.line }), ..TextFormat::simple(if style.bold { w::font_bold(size) } else { w::font(size) }, color) };
        if style.underline {
            format.underline = Stroke::new(1.0, color);
        }
        if style.strike {
            format.strikethrough = Stroke::new(1.0, color);
        }
        job.append(text, 0.0, format);
        let end = letters + text.chars().count();
        if let Some(url) = style.link.and_then(|link| doc.links.get(link)).filter(|url| !url.is_empty()) {
            links.push((letters..end, url));
        }
        letters = end;
    }
    let galley = ui.painter().layout_job(job);
    let (row, resp) = ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), if links.is_empty() { Sense::hover() } else { Sense::click() });
    if !ui.is_rect_visible(row) {
        return None;
    }
    let at = row.min + vec2(indent, 0.0);
    if let Some(mark) = mark {
        let middle = row.top() + look.line / 2.0;
        if numbered {
            s::line(ui.painter(), pos2(at.x - 3.0, middle), Align::Max, text[..mark].trim_end(), w::font(look.size), look.color);
        } else {
            ui.painter().circle_filled(pos2(row.left() + 5.0, middle + 1.0), 2.5, look.color);
        }
        ui.add_space(4.0);
    }
    ui.painter().galley(at, galley.clone(), look.color);
    let place = resp.hover_pos()?;
    let letter = galley.cursor_from_pos(place - at).index.0;
    let url = links.into_iter().find(|(range, _)| range.contains(&letter)).map(|l| l.1)?;
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(url).clicked().then(|| url.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of `src` and where they begin, on a page that is 600 wide; then how high it is.
    fn drawn(src: &str) -> (Vec<(f32, f32, String)>, f32) {
        let doc = read(src);
        let mut bench = Bench::new();
        let mut high = 0.0;
        let draw = |store: &mut Store, ui: &mut Ui, t: &Theme, _: &mut Ctx| {
            let mut column = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 1000.0))).layout(Layout::top_down(Align::Min)));
            show(&mut column, t, &store.rt, &mut Films::default(), &doc, Look::BODY);
            high = column.min_rect().bottom();
        };
        let texts = bench.frame(draw).1;
        (texts.into_iter().map(|(rect, text)| (rect.left().round(), rect.center().y.round(), text)).collect(), high)
    }

    #[test]
    fn a_description_has_the_distances_of_steams_page() {
        let (texts, high) = drawn(r#"<p class="bb_paragraph">One <i>two</i>, <b>three</b></p><h2 class="bb_tag">Title</h2><p class="bb_paragraph">Four<br><br>Five</p>"#);
        let words: Vec<&str> = texts.iter().map(|t| t.2.as_str()).collect();
        assert_eq!(words, ["One two, three", "Title", "Four", "Five"]);
        let y: Vec<f32> = texts.iter().map(|t| t.1).collect();
        // From a line to the title under it 43 to 44, from there to the text 30 to 31, and an empty line between two others.
        assert!((43.0..=45.0).contains(&(y[1] - y[0])) && (30.0..=32.0).contains(&(y[2] - y[1])), "{y:?}");
        assert_eq!(y[3] - y[2], 42.0);
        assert!(high >= y[3] + 9.0, "{high}");
    }

    #[test]
    fn lists_and_pictures_keep_their_place() {
        let (texts, _) = drawn(r#"Text<ul class="bb_ul"><li>One<br></li><li>Two</li></ul><ol><li>First</li></ol>"#);
        let at: Vec<(f32, &str)> = texts.iter().map(|t| (t.0, t.2.as_str())).collect();
        assert_eq!((at[0], at[1], at[2]), ((0.0, "Text"), (16.0, "One"), (16.0, "Two")));
        assert!(at.iter().any(|t| t.1 == "First" && (t.0 - 16.0).abs() < 2.0) && at.iter().any(|t| t.1 == "1."), "{at:?}");
        assert!((texts[2].1 - texts[1].1 - 29.0).abs() < 1.5, "{texts:?}");

        // Nothing is known of the picture yet: its place is free all the same.
        let (texts, _) = drawn(r#"Over<br><img src="https://a.example/a.avif" width=300 height=100 /><br><br>Under"#);
        assert!((texts[1].1 - texts[0].1 - (100.0 + 21.0 + 21.0 + 12.0)).abs() < 2.0, "{texts:?}");
        // A film whose picture and files are of no use takes none.
        let (texts, _) = drawn(r#"Over<br><video width=300 height=100><source src="https://a.example/a.ogv"></video>Under"#);
        assert_eq!(texts[1].1 - texts[0].1, 21.0, "{texts:?}");
    }

    #[test]
    fn a_film_is_played_from_the_file_that_can_be() {
        let doc = read(r#"<video poster="https://a.example/a.avif" width=1560 height=878 ><source src="https://a.example/a.webm?t=1" type="video/webm; codecs=vp9"><source src="https://a.example/a.mp4?t=1" type="video/mp4"></video>"#);
        let Block::Film(film) = &doc.blocks[0] else { panic!("{doc:?}") };
        assert_eq!((film.size, film.files.len()), ([1560.0, 878.0], 2));
        assert_eq!(source(&film.files[1], film.size), Some(video::Source::Mp4("https://a.example/a.mp4?t=1".into())));
        if !cfg!(windows) {
            assert_eq!(source(&film.files[0], film.size), Some(video::Source::WebM("https://a.example/a.webm?t=1".into(), (1280, 720))));
        }
        assert_eq!(source("https://a.example/a.ogv", film.size), None);
    }
}
