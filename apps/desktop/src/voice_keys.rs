//! The key for the microphone in Aurora's own windows. On Wayland nobody else
//! sees it there. Other programs are the business of `voice::ptt`.

use client::voice::ptt;
use egui::{Context, Event, PointerButton, RawInput};

/// The name that voice chat has for a mouse button. The left one is none that
/// can be chosen.
pub fn button_name(button: PointerButton) -> Option<&'static str> {
    Some(match button {
        PointerButton::Primary => return None,
        PointerButton::Secondary => "MouseRight",
        PointerButton::Middle => "MouseMiddle",
        PointerButton::Extra1 => "Mouse4",
        PointerButton::Extra2 => "Mouse5",
    })
}

/// eframe tells `App::raw_input_hook` only about the main window.
pub struct VoiceKeys;

impl egui::Plugin for VoiceKeys {
    fn debug_name(&self) -> &'static str {
        "voice-keys"
    }

    fn input_hook(&mut self, _: &Context, input: &mut RawInput) {
        for event in &input.events {
            match event {
                Event::Key { key, physical_key, pressed, .. } => ptt::window_key(physical_key.unwrap_or(*key).name(), *pressed),
                Event::PointerButton { button, pressed, .. } => {
                    if let Some(name) = button_name(*button) {
                        ptt::window_key(name, *pressed);
                    }
                }
                Event::WindowFocused(false) => ptt::window_left(),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Voice chat has its own list of keys, without egui. Whatever it knows has
    /// to be a key of egui, or it could never be chosen.
    #[test]
    fn voice_chat_and_egui_have_the_same_names() {
        let missing: Vec<_> = ptt::names().filter(|name| !name.starts_with("Mouse") && egui::Key::from_name(name).is_none_or(|k| k.name() != *name)).collect();
        assert!(missing.is_empty(), "{missing:?}");
        assert!([PointerButton::Secondary, PointerButton::Middle, PointerButton::Extra1, PointerButton::Extra2].into_iter().all(|b| ptt::known(button_name(b).unwrap())));
    }
}
