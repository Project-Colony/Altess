//! The pictures of Steam's emoticons and stickers, which come by name from
//! Steam's public servers. The usual loaders keep the bytes and ask again for a
//! picture that failed.

use client::State;
use egui::load::{BytesPoll, SizedTexture, TexturePoll};
use egui::{Color32, Context, Image, Rect, Response, Sense, Shadow, Ui, Vec2, pos2, vec2};
use model::chat;
use ui::steam_style as s;
use ui::widgets as w;

/// What a name stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Emoticon,
    Sticker,
}

impl Kind {
    /// A name as one types it or reads it.
    pub fn label(self, name: &str) -> String {
        if self == Kind::Emoticon { format!(":{name}:") } else { name.to_owned() }
    }
}

/// The picture, and whether it is still on its way.
pub fn texture(ctx: &Context, kind: Kind, name: &str, size: Vec2, large: bool) -> (Option<SizedTexture>, bool) {
    let urls = if kind == Kind::Emoticon { chat::emoticon_urls(name, large) } else { chat::sticker_urls(name) };
    for url in urls {
        let bytes = match ctx.try_load_bytes(&url) {
            Ok(BytesPoll::Pending { .. }) => return (None, true),
            Ok(BytesPoll::Ready { bytes, .. }) => bytes,
            Err(_) => continue,
        };
        // The addresses have no ending that names the format. Out of the bytes
        // egui sees by itself what moves.
        let moves = egui::has_gif_magic_header(&bytes) || egui::has_webp_header(&bytes);
        let image = if moves || kind == Kind::Sticker { Image::from_bytes(url, bytes) } else { Image::new(url) };
        match image.load_for_size(ctx, size) {
            Ok(TexturePoll::Ready { texture }) => return (Some(texture), false),
            Ok(TexturePoll::Pending { .. }) => return (None, true),
            Err(_) => continue,
        }
    }
    (None, false)
}

/// Paints a picture as large as `rect` allows, with its own shape.
pub fn paint(ui: &Ui, rect: Rect, texture: SizedTexture) {
    let size = texture.size.max(Vec2::splat(1.0));
    let scale = (rect.width() / size.x).min(rect.height() / size.y);
    Image::new(texture).paint_at(ui, Rect::from_center_size(rect.center(), size * scale));
}

/// The picture in a place of fixed size. Without one the name stands there.
pub fn cell(ui: &Ui, rect: Rect, kind: Kind, name: &str, large: bool, color: Color32) {
    let (picture, pending) = texture(ui.ctx(), kind, name, rect.size(), large);
    if let Some(picture) = picture {
        paint(ui, rect, picture);
    } else if !pending {
        let words = s::cut(ui.painter(), &kind.label(name), w::font(10.0), color, rect.width());
        ui.painter().galley(rect.center() - words.size() / 2.0, words, color);
    }
}

/// The card that comes up over an emoticon or sticker: the large picture, its
/// name and the game it came with, if the account has it from there.
pub fn card(resp: Response, state: &State, kind: Kind, name: &str) -> Response {
    let owned = state.emoticons.as_ref().and_then(|e| if kind == Kind::Emoticon { &e.emoticons } else { &e.stickers }.iter().find(|e| e.name == name));
    let game = owned.and_then(|e| state.app_name(e.app_id)).unwrap_or_default().to_owned();
    let size = if kind == Kind::Emoticon { 32.0 } else { 80.0 };
    hint(resp, Vec2::splat(size), &kind.label(name), &game, |ui, rect| cell(ui, rect, kind, name, true, s::TEXT_DIM))
}

/// Steam's dark card with a picture at the left and one or two lines beside it.
pub fn hint(resp: Response, size: Vec2, title: &str, line: &str, picture: impl FnOnce(&Ui, Rect)) -> Response {
    let mut tip = egui::Tooltip::for_enabled(&resp);
    // Its fill keeps it from the look that the other hints get.
    let shadow = Shadow { offset: [0, 5], blur: 15, spread: 0, color: Color32::from_black_alpha(0x66) };
    let frame = egui::Frame::new().fill(s::hex(0x1c1d22)).corner_radius(4).inner_margin(8).shadow(shadow);
    tip.popup = tip.popup.frame(frame).align(egui::RectAlign::TOP).gap(4.0);
    tip.show(|ui| {
        let words = |text: &str, size: f32, color| s::cut(ui.painter(), text, w::font(size), color, 240.0);
        let (first, second) = (words(title, 14.0, s::TEXT), words(line, 12.0, s::TEXT));
        let high = first.size().y + if line.is_empty() { 0.0 } else { 2.0 + second.size().y };
        let wide = (size.x + 8.0 + first.size().x.max(second.size().x)).max(144.0);
        let (rect, _) = ui.allocate_exact_size(vec2(wide, high.max(size.y).max(38.0)), Sense::hover());
        picture(ui, Rect::from_center_size(pos2(rect.left() + size.x / 2.0, rect.center().y), size));
        let at = pos2(rect.left() + size.x + 8.0, rect.center().y - high / 2.0);
        let below = at + vec2(0.0, first.size().y + 2.0);
        ui.painter().galley(at, first, s::TEXT);
        ui.painter().galley(below, second, s::TEXT);
    });
    resp
}

/// A sticker in a message.
pub fn sticker(ui: &mut Ui, state: &State, name: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(150.0), Sense::click());
    cell(ui, rect, Kind::Sticker, name, true, s::TEXT_DIM);
    card(resp, state, Kind::Sticker, name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, Rgba, RgbaImage};

    fn frame(ctx: &Context, time: f64, add: impl FnMut(&mut Ui)) {
        let mut out = ctx.run_ui(egui::RawInput { time: Some(time), ..Default::default() }, add);
        out.textures_delta.clear();
    }

    #[test]
    fn a_missing_large_picture_is_replaced_and_what_moves_goes_on_moving() {
        let ctx = Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut gif = Vec::new();
        let frames = [[255, 0, 0, 255], [0, 0, 255, 255]].map(|color| Frame::from_parts(RgbaImage::from_pixel(2, 2, Rgba(color)), 0, 0, Delay::from_numer_denom_ms(100, 1)));
        GifEncoder::new(&mut gif).encode_frames(frames).unwrap();
        // The large one is not there; the small one has an address without an ending.
        ctx.include_bytes(chat::emoticon_urls("thehorse", false).remove(0), gif);
        let mut seen = Vec::new();
        for time in [0.0, 0.12] {
            frame(&ctx, time, |_| {
                let found = texture(&ctx, Kind::Emoticon, "thehorse", Vec2::splat(24.0), true).0.unwrap();
                assert_eq!(found.size, Vec2::splat(2.0));
                seen.push(found.id);
                for name in ["unknown", "../invalid"] {
                    assert!(texture(&ctx, Kind::Emoticon, name, Vec2::splat(24.0), false) == (None, false));
                }
            });
        }
        assert_ne!(seen[0], seen[1]);
    }

    #[test]
    fn a_sticker_comes_from_the_other_server_when_the_first_has_none() {
        let ctx = Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut png = std::io::Cursor::new(Vec::new());
        RgbaImage::from_pixel(4, 4, Rgba([10, 200, 120, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
        ctx.include_bytes(chat::sticker_urls("cool_sticker").remove(1), png.into_inner());
        let begin = std::time::Instant::now();
        let mut found = None;
        while found.is_none() {
            frame(&ctx, 0.0, |_| {
                let (picture, pending) = texture(&ctx, Kind::Sticker, "cool_sticker", Vec2::splat(120.0), false);
                assert!(picture.is_some() || pending);
                found = picture;
            });
            assert!(begin.elapsed().as_secs() < 5, "the picture does not get decoded");
        }
        assert_eq!(found.unwrap().size, Vec2::splat(4.0));
    }
}
