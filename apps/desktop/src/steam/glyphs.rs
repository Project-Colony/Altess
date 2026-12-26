//! Filled glyphs of the Steam interface, drawn for Aurora: the Phosphor font
//! has outlines only. All are white on a square of 16 units and take the color
//! they are painted with.

use egui::{Color32, Rect, Ui};

/// The name of a glyph and its SVG.
pub type Glyph = (&'static str, &'static str);

macro_rules! glyph {
    ($name:ident, $body:literal) => {
        pub const $name: Glyph = (
            concat!("bytes://steam-", stringify!($name), ".svg"),
            concat!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><g fill="#fff" fill-rule="evenodd">"##, $body, "</g></svg>"),
        );
    };
}

glyph!(BACK, r##"<path d="M14.4 8H2.2M8 1.8 1.8 8 8 14.2" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"##);
glyph!(FORWARD, r##"<path d="M1.6 8h12.2M8 1.8 14.2 8 8 14.2" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>"##);
glyph!(NEWS, r##"<path d="M1 6.1C1 4.7 1.9 3.9 3.3 3.9H6L12 1v12L6 10.1H3.3C1.9 10.1 1 9.3 1 7.9z"/><path d="M4 9.6h3.2V14H6c-1.3 0-2-.7-2-2z"/><path d="M13 4.6c1.9.6 1.9 4.2 0 4.8z"/>"##);
glyph!(BELL, r##"<path d="M8 1.6c-3 0-4.4 2.1-4.4 4.8v3L1.7 11.6v.9h12.6v-.9l-1.9-2.2v-3C12.4 3.7 11 1.6 8 1.6z"/><path d="M5.9 13.4h4.2c0 1-.9 1.5-2.1 1.5s-2.1-.5-2.1-1.5z"/>"##);
glyph!(SCREEN, r##"<path d="M1 2h14v9.6H1zM2.9 3.9v5.8h10.2V3.9z"/><path d="M4.4 11.4h7.2v1.4h-1V14H5.4v-1.2h-1z"/>"##);
glyph!(ADD, r##"<path d="M1 0h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H1a1 1 0 0 1-1-1V1a1 1 0 0 1 1-1zM6.8 4.2v2.6H4.2v2.4h2.6v2.6h2.4V9.2h2.6V6.8H9.2V4.2z"/>"##);
glyph!(DOWNLOAD, r##"<path d="M1 0h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H1a1 1 0 0 1-1-1V1a1 1 0 0 1 1-1zM7 2.4v3.4H4.4L8 9.2l3.6-3.4H9V2.4zM2.2 9.6v4h11.6v-4H12v2.2H4V9.6z"/>"##);
glyph!(FRIENDS, r##"<path d="M1 0h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H1a1 1 0 0 1-1-1V1a1 1 0 0 1 1-1zM3.7 5.5a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM8.9 5.5a1.7 1.7 0 1 0 3.4 0 1.7 1.7 0 1 0-3.4 0zM3 12V9.9C3 8.7 3.8 8 5 8h.8c1.2 0 1.8.7 1.8 1.9V12zM8.4 12V9.9C8.4 8.7 9 8 10.2 8h.8c1.2 0 2 .7 2 1.9V12z"/>"##);
glyph!(LOCK, r##"<path d="M3.6 7.2h8.8c1 0 1.6.6 1.6 1.6v1.6c0 2.8-1.6 4.4-4.4 4.4H6.4C3.6 14.8 2 13.2 2 10.4V8.8c0-1 .6-1.6 1.6-1.6zM7.1 9.9v2.6h1.8V9.9z"/><path d="M5 7.6V5.4C5 3.7 6.2 2.6 8 2.6s3 1.1 3 2.8v2.2" fill="none" stroke="#fff" stroke-width="1.8"/>"##);
glyph!(MINIMISE, r##"<path d="M1.5 8.4h13v1.1h-13z"/>"##);
glyph!(MAXIMISE, r##"<path d="M1 2h14v12H1zM2 4.7V13h12V4.7z"/>"##);
glyph!(RESTORE, r##"<path d="M1 5.4h9.8V14H1zM2 8v5h7.8V8z"/><path d="M4.4 2H15v8.6h-3.2v-1H14v-5H5.4v-.2h-1z"/>"##);
glyph!(COG, r##"<path d="M6.4 2.9L6.6 1.1L9.4 1.1L9.6 2.9L10.5 3.3L11.9 2.2L13.8 4.1L12.7 5.5L13.1 6.4L14.9 6.6L14.9 9.4L13.1 9.6L12.7 10.5L13.8 11.9L11.9 13.8L10.5 12.7L9.6 13.1L9.4 14.9L6.6 14.9L6.4 13.1L5.5 12.7L4.1 13.8L2.2 11.9L3.3 10.5L2.9 9.6L1.1 9.4L1.1 6.6L2.9 6.4L3.3 5.5L2.2 4.1L4.1 2.2L5.5 3.3zM8 5.8a2.2 2.2 0 1 0 0 4.4a2.2 2.2 0 1 0 0-4.4z"/>"##);
glyph!(ADD_ROUND, r##"<path d="M8 .4a7.6 7.6 0 1 0 0 15.2A7.6 7.6 0 1 0 8 .4zm0 .9a6.7 6.7 0 1 1 0 13.4A6.7 6.7 0 1 1 8 1.3z"/><path d="M7.5 3.8h1v3.7h3.7v1H8.5v3.7h-1V8.5H3.8v-1h3.7z"/>"##);
glyph!(READY, r##"<path d="M8 1.2a6.8 6.8 0 1 0 0 13.6A6.8 6.8 0 1 0 8 1.2zm0 1.7a5.1 5.1 0 1 1 0 10.2A5.1 5.1 0 1 1 8 2.9z"/><path d="M6.4 5v6l4.8-3z"/>"##);
glyph!(GRIP, r##"<path d="M0 3h16v2H0zM0 7h16v2H0zM0 11h16v2H0z"/>"##);
glyph!(UNFOLD, r##"<path d="m2.6 1.8 5.4 5 5.4-5M2.6 8.4l5.4 5 5.4-5" fill="none" stroke="#fff" stroke-width="1.6"/>"##);
glyph!(FOLD, r##"<path d="m2.6 7.6 5.4-5 5.4 5M2.6 14.2l5.4-5 5.4 5" fill="none" stroke="#fff" stroke-width="1.6"/>"##);
glyph!(PENCIL, r##"<path d="m10.9 1.6 3.5 3.5-8.8 8.8L1.2 15l1-4.5zM12 .7l.7-.6c.5-.4 1-.3 1.4.1l1.7 1.7c.4.4.5 1 .1 1.4l-.6.7z"/>"##);
glyph!(INSTALL, r##"<path d="M7 1h2v5.6h3L8 10.8 4 6.6h3z"/><path d="M.6 8.8h2.2v4h10.4v-4h2.2V15H.6z"/>"##);
glyph!(CLOSE, r##"<path d="m2.75 2.75 10.5 10.5m0-10.5-10.5 10.5" fill="none" stroke="#fff" stroke-width="1.5"/>"##);
glyph!(INFO, r##"<path d="M8 0a8 8 0 1 1 0 16A8 8 0 0 1 8 0zM6.6 2.9v2.4h2.8V2.9zM6 6.6v1.7h.7v3.1H5.8v1.7h4.4v-1.7h-.8V6.6z"/>"##);
glyph!(HEART, r##"<path d="M8 15 1.5 8.6C-.3 6.8-.2 4 1.4 2.4 3.1.8 5.8.9 7.4 2.6l.6.7.6-.7c1.6-1.7 4.3-1.8 6-.2 1.6 1.6 1.7 4.4-.1 6.2z"/>"##);
glyph!(TO_TOP, r##"<path d="M8 15V1.6M4.2 5.4 8 1.5l3.8 3.9" fill="none" stroke="#fff" stroke-width="1.6"/>"##);
glyph!(CLOUD, r##"<path d="M4 13.6a4 4 0 0 1-.7-7.9A5 5 0 0 1 12.8 6a3.8 3.8 0 0 1-.6 7.6z"/>"##);
glyph!(CLOUD_DONE, r##"<path d="M4 13.6a4 4 0 0 1-.7-7.9A5 5 0 0 1 12.8 6a3.8 3.8 0 0 1-.6 7.6zM11.4 6.6l-1.2-1.2-3 3.1-1.4-1.4-1.2 1.2 2.6 2.6z"/>"##);
glyph!(CLOUD_WRONG, r##"<path d="M4 13.6a4 4 0 0 1-.7-7.9A5 5 0 0 1 12.8 6a3.8 3.8 0 0 1-.6 7.6zM7.2 4.8v4.1h1.6V4.8zM7.2 9.8v1.6h1.6V9.8z"/>"##);
glyph!(CLOCK, r##"<path d="M8 .6a7.4 7.4 0 1 1 0 14.8A7.4 7.4 0 0 1 8 .6zM7 3.6v5.1l3.4 2.4 1-1.4-2.6-1.9V3.6z"/>"##);
glyph!(TROPHY, r##"<path d="M4 1h8v1.4h2.6v1.9c0 2-1.2 3.3-3.1 3.5-.5 1.2-1.4 2-2.6 2.3v1.9h2.4V15H4.7v-3h2.4v-1.9C5.9 9.8 5 9 4.5 7.8 2.6 7.6 1.4 6.3 1.4 4.3V2.4H4zM2.8 3.8v.5c0 1.1.5 1.8 1.3 2V3.8zM11.9 3.8v2.5c.8-.2 1.3-.9 1.3-2v-.5z"/>"##);
glyph!(TOOLS, r##"<path d="M5.6.6A4 4 0 0 1 6 5l8.7 8.3a1.3 1.3 0 0 1-1.9 1.9L4.6 6.5A4 4 0 0 1 .4 3.3L3 5l1.9-.8.3-1.9z"/><path d="M12.9.7 15.3 3.1 13.6 4.9 12.3 5 9.6 7.7 8.3 6.4 11 3.7 11.1 2.4zM6.9 7.8 8.2 9.1 4.3 14c-1.3 1.5-3.7-.9-2.3-2.3z"/>"##);
glyph!(PERSON, r##"<path d="M8 1a3 3 0 1 1 0 6.2A3 3 0 0 1 8 1zM2.6 15c0-3.9 1.9-6.3 5.4-6.3s5.4 2.4 5.4 6.3z"/>"##);
glyph!(PEOPLE, r##"<path d="M5 2.6a2.4 2.4 0 1 1 0 4.8 2.4 2.4 0 0 1 0-4.8zM11.6 4a2 2 0 1 1 0 4 2 2 0 0 1 0-4zM.6 14c0-3.5 1.5-5.6 4.4-5.6S9.4 10.5 9.4 14zM10.6 14c0-2-.4-3.6-1.2-4.7.6-.4 1.3-.6 2.2-.6 2.5 0 3.8 1.9 3.8 5.3z"/>"##);
glyph!(BURST, r##"<path d="m8 .4 1.5 2.9 3-1.5-.4 3.3 3.3.5L13.2 8l2.2 2.4-3.3.5.4 3.3-3-1.5L8 15.6l-1.5-2.9-3 1.5.4-3.3-3.3-.5L2.8 8 .6 5.6l3.3-.5-.4-3.3 3 1.5z"/>"##);
glyph!(PAD, r##"<path d="M4.3 3.2h7.4c1.5 0 2.3.9 2.7 2.5l1.2 4.9c.4 1.7-.3 2.7-1.5 2.7-.9 0-1.5-.5-2-1.3l-.9-1.4H4.8l-.9 1.4c-.5.8-1.1 1.3-2 1.3C.7 13.3 0 12.3.4 10.6l1.2-4.9C2 4.1 2.8 3.2 4.3 3.2zM4.5 5v1.2H3.3v1.2h1.2v1.2h1.2V7.4h1.2V6.2H5.7V5zM11.2 5a.9.9 0 1 0 0 1.8.9.9 0 0 0 0-1.8zM11.2 7.5a.9.9 0 1 0 0 1.8.9.9 0 0 0 0-1.8z"/>"##);
glyph!(HIDDEN, r##"<path d="M1 8c1.7-2.9 4-4.3 7-4.3S13.3 5.1 15 8c-1.7 2.9-4 4.3-7 4.3S2.7 10.9 1 8zM8 5.6a2.4 2.4 0 1 0 0 4.8 2.4 2.4 0 0 0 0-4.8z"/><path d="M2.6 13.4 13.4 2.6" stroke="#fff" stroke-width="1.8"/>"##);
glyph!(MORE, r##"<path d="M2.2 6.4a1.6 1.6 0 1 1 0 3.2 1.6 1.6 0 0 1 0-3.2zM8 6.4a1.6 1.6 0 1 1 0 3.2 1.6 1.6 0 0 1 0-3.2zM13.8 6.4a1.6 1.6 0 1 1 0 3.2 1.6 1.6 0 0 1 0-3.2z"/>"##);
glyph!(PENGUIN, r##"<path d="M8 0C5.6 0 4.6 1.8 4.6 4.2c0 2-3 4.4-3 7.6C1.6 14.6 4.2 16 8 16s6.4-1.4 6.4-4.2c0-3.2-3-5.6-3-7.6C11.4 1.8 10.4 0 8 0zM8 5.4c1.6 0 4.6 3 4.6 6.2 0 2-1.8 2.9-4.6 2.9s-4.6-.9-4.6-2.9C3.4 8.4 6.4 5.4 8 5.4z"/><path d="M3.4 7.4 1 11l1.6 1zM12.6 7.4 15 11l-1.6 1z"/>"##);
glyph!(PLAYER, r##"<path d="M4.7 4.3a3.3 3.3 0 1 0 6.6 0 3.3 3.3 0 1 0-6.6 0z"/><path d="M8 8.4c3.2 0 5.2 1.8 5.2 4.4 0 2-1.6 3-5.2 3s-5.2-1-5.2-3c0-2.6 2-4.4 5.2-4.4z"/>"##);
glyph!(TOOL, r##"<path d="M10.8 1.2a4 4 0 0 0-4.9 5l-4.5 4.5a2.2 2.2 0 1 0 3.1 3.1L9 9.3a4 4 0 0 0 5-4.9l-2.4 2.3-2.2-.6-.6-2.2z"/>"##);
glyph!(ALERT, r##"<path d="M8 1l7.5 13.5H.5zM7.1 6v4.4h1.8V6zM7.1 11.5v1.7h1.8v-1.7z"/>"##);

glyph!(STAR, r##"<path d="m8 .6 2.2 5 5.4.5-4.1 3.6 1.2 5.3L8 12.2 3.3 15l1.2-5.3L.4 6.1l5.4-.5z"/>"##);
glyph!(LINES, r##"<path d="M1 2h14v2.6H1zM1 6.7h14v2.6H1zM1 11.4h14V14H1z"/>"##);
glyph!(TILES, r##"<path d="M1 1h6v6H1zM9 1h6v6H9zM1 9h6v6H1zM9 9h6v6H9z"/>"##);
glyph!(THUMB, r##"<path d="M.8 6.8h3v7.6h-3zM4.9 7l2.9-3.6L8.3.8c1.6-.4 2.6.7 2.4 2.4L10.2 6h3.6c1.1 0 1.6.9 1.3 1.8l-1.8 5.3c-.3.9-.9 1.3-1.8 1.3H7.1l-2.2-1z"/>"##);
glyph!(THUMB_DOWN, r##"<path d="M15.2 9.2h-3V1.6h3zM11.1 9l-2.9 3.6-.5 2.6c-1.6.4-2.6-.7-2.4-2.4L5.8 10H2.2C1.1 10 .6 9.1.9 8.2l1.8-5.3c.3-.9.9-1.3 1.8-1.3h4.4l2.2 1z"/>"##);
glyph!(BUBBLE, r##"<path d="M2.4 1.6h11.2c1 0 1.6.6 1.6 1.6v6.2c0 1-.6 1.6-1.6 1.6H8.6L4.4 14.8V11h-2C1.4 11 .8 10.4.8 9.4V3.2c0-1 .6-1.6 1.6-1.6z"/>"##);
glyph!(CART, r##"<path d="M.6 1.6h2.6l.7 2.2h11.5l-1.7 6H5.6l.3 1.2h8v1.4H4.7L2.2 3H.6z"/><path d="M4.8 14.2a1.2 1.2 0 1 0 2.4 0 1.2 1.2 0 1 0-2.4 0zM10.8 14.2a1.2 1.2 0 1 0 2.4 0 1.2 1.2 0 1 0-2.4 0z"/>"##);
glyph!(SEARCH, r##"<path d="M6.6 1.4a5.2 5.2 0 1 1 0 10.4 5.2 5.2 0 0 1 0-10.4z" fill="none" stroke="#fff" stroke-width="2.4"/><path d="m10.4 10.4 4.4 4.4" fill="none" stroke="#fff" stroke-width="2.8"/>"##);
glyph!(CALENDAR, r##"<path d="M3.4.8h1.8v1.6h5.6V.8h1.8v1.6h2.2v12.8H1.2V2.4h2.2zM2.7 6v7.7h10.6V6z"/><path d="M4 7.2h1.8v1.6H4zM7.1 7.2h1.8v1.6H7.1zM10.2 7.2H12v1.6h-1.8zM4 10.6h1.8v1.6H4zM7.1 10.6h1.8v1.6H7.1z"/>"##);
glyph!(HANDHELD, r##"<path d="M1.6 4h12.8c.9 0 1.4.5 1.4 1.4v5.2c0 .9-.5 1.4-1.4 1.4H1.6C.7 12 .2 11.5.2 10.6V5.4C.2 4.5.7 4 1.6 4zM3.9 5.2v5.6h8.2V5.2zM1.4 6.2v1.4h1.4V6.2zM13.2 6.2v1.4h1.4V6.2z"/>"##);
glyph!(CARDS, r##"<path d="M1.4 2.6h8.4v10.8H1.4zM3 4.2v7.6h5.2V4.2z"/><path d="M10.8 3.4l3.8 1-2.5 9.4-1.3-.3z"/>"##);
glyph!(CAST, r##"<path d="M1 2.4h14v11.2H9.4v-2h3.6V4.4H3v2.2H1z"/><path d="M1 11.6a2 2 0 0 1 2 2H1zM1 8.2a5.4 5.4 0 0 1 5.4 5.4H5A4 4 0 0 0 1 9.6z"/>"##);
glyph!(HEADSET, r##"<path d="M3.2 3.8h9.6c1 0 1.6.5 1.7 1.4h.7c.4 0 .6.3.6.6v2.6c0 .4-.2.6-.6.6h-.7c-.3 2-1.3 3.2-3 3.2-1.4 0-2-1.6-3.5-1.6s-2.1 1.6-3.5 1.6c-1.7 0-2.7-1.2-3-3.2H.8c-.4 0-.6-.2-.6-.6V5.8c0-.3.2-.6.6-.6h.7c.1-.9.7-1.4 1.7-1.4z"/>"##);

/// Paint `glyph` over `rect`.
pub fn paint(ui: &Ui, rect: Rect, glyph: Glyph, color: Color32) {
    egui::Image::from_bytes(glyph.0, glyph.1.as_bytes()).tint(color).paint_at(ui, rect);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_an_svg_that_loads() {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        for (uri, svg) in [BACK, FORWARD, NEWS, BELL, SCREEN, ADD, DOWNLOAD, FRIENDS, LOCK, MINIMISE, MAXIMISE, RESTORE, COG, ADD_ROUND, READY, GRIP, UNFOLD, FOLD, PENCIL, INSTALL, CLOSE, PENGUIN, PLAYER, TOOL, ALERT, INFO, HEART, TO_TOP, CLOUD, CLOUD_DONE, CLOUD_WRONG, CLOCK, TROPHY, TOOLS, PERSON, PEOPLE, BURST, PAD, HIDDEN, MORE, STAR, LINES, TILES, THUMB, THUMB_DOWN, BUBBLE, CART, SEARCH, CALENDAR, HANDHELD, CARDS, CAST, HEADSET] {
            ctx.include_bytes(uri, svg.as_bytes());
            let image = ctx.try_load_image(uri, egui::load::SizeHint::Size { width: 16, height: 16, maintain_aspect_ratio: true });
            match image {
                Ok(egui::load::ImagePoll::Ready { image }) => assert!(image.pixels.iter().any(|p| p.a() > 100), "{uri} is empty"),
                Ok(_) => panic!("{uri} is still loading"),
                Err(e) => panic!("{uri}: {e}"),
            }
        }
    }
}
