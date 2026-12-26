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
glyph!(PENGUIN, r##"<path d="M8 0C5.6 0 4.6 1.8 4.6 4.2c0 2-3 4.4-3 7.6C1.6 14.6 4.2 16 8 16s6.4-1.4 6.4-4.2c0-3.2-3-5.6-3-7.6C11.4 1.8 10.4 0 8 0zM8 5.4c1.6 0 4.6 3 4.6 6.2 0 2-1.8 2.9-4.6 2.9s-4.6-.9-4.6-2.9C3.4 8.4 6.4 5.4 8 5.4z"/><path d="M3.4 7.4 1 11l1.6 1zM12.6 7.4 15 11l-1.6 1z"/>"##);
glyph!(PLAYER, r##"<path d="M4.7 4.3a3.3 3.3 0 1 0 6.6 0 3.3 3.3 0 1 0-6.6 0z"/><path d="M8 8.4c3.2 0 5.2 1.8 5.2 4.4 0 2-1.6 3-5.2 3s-5.2-1-5.2-3c0-2.6 2-4.4 5.2-4.4z"/>"##);
glyph!(TOOL, r##"<path d="M10.8 1.2a4 4 0 0 0-4.9 5l-4.5 4.5a2.2 2.2 0 1 0 3.1 3.1L9 9.3a4 4 0 0 0 5-4.9l-2.4 2.3-2.2-.6-.6-2.2z"/>"##);
glyph!(ALERT, r##"<path d="M8 1l7.5 13.5H.5zM7.1 6v4.4h1.8V6zM7.1 11.5v1.7h1.8v-1.7z"/>"##);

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
        for (uri, svg) in [BACK, FORWARD, NEWS, BELL, SCREEN, ADD, DOWNLOAD, FRIENDS, LOCK, MINIMISE, MAXIMISE, RESTORE, COG, ADD_ROUND, READY, GRIP, UNFOLD, FOLD, PENCIL, INSTALL, CLOSE, PENGUIN, PLAYER, TOOL, ALERT] {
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
