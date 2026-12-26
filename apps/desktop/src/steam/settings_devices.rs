//! The group "Authorized devices" of the page "Security": the computers, phones
//! and browsers that are signed in to the account, and the question before one
//! of them is signed out. Steam has this list on its website only.

use super::*;
use model::{DeviceKind, DeviceUse, SignedInDevice, SteamId};

const WEBSITE: &str = "https://store.steampowered.com/account/authorizeddevices";

/// What this group remembers between frames.
#[derive(Default)]
pub(super) struct State {
    /// The account whose devices were asked for.
    asked: Option<SteamId>,
    /// The device that the open question is about.
    question: Option<SignedInDevice>,
    /// Steam has not answered yet about this one.
    leaving: Option<SignedInDevice>,
    /// The name of the last one that Steam did not sign out, and why.
    refused: Option<(String, String)>,
}

impl State {
    /// Another page is open: the next visit asks for the list again.
    pub(super) fn left(&mut self) {
        (self.asked, self.question, self.refused) = (None, None, None);
    }

    pub(super) fn on_event(&mut self, event: &client::Event, ctx: &mut Ctx) {
        let client::Event::DeviceSignedOut { id, result } = event else { return };
        let Some(device) = self.leaving.take_if(|d| d.id == *id) else { return };
        match result {
            Err(e) => self.refused = Some((name(&device).to_owned(), e.clone())),
            // Steam does not take the saved sign-in of this computer any more.
            Ok(()) if device.this => {
                ctx.send(Command::ForgetAccount { account: ctx.state.account.clone() });
                ctx.send(Command::LogOut);
            }
            Ok(()) => ctx.toast(t!("{name} is signed out", name = name(&device))),
        }
    }
}

fn name(device: &SignedInDevice) -> &str {
    if device.name.is_empty() { t!("Unnamed device") } else { &device.name }
}

/// "Steam client", then a line each for the last and the first use.
fn about(device: &SignedInDevice) -> String {
    let kind = match device.kind {
        DeviceKind::Client => t!("Steam client"),
        DeviceKind::Browser => t!("Web Browser|steam"),
        DeviceKind::Mobile => t!("Steam Mobile app"),
        DeviceKind::Unknown => "",
    };
    let used = |u: &DeviceUse| if u.place.is_empty() { ui::date(u.time) } else { format!("{} · {}", ui::date(u.time), u.place) };
    let last = device.last_seen.as_ref().map(|u| t!("Last used: {when}", when = used(u)));
    let first = device.first_seen.as_ref().map(|u| t!("Signed in: {when}", when = used(u)));
    [Some(kind.to_owned()).filter(|k| !k.is_empty()), last, first].into_iter().flatten().collect::<Vec<_>>().join("\n")
}

pub(super) fn show(ui: &mut Ui, ctx: &mut Ctx, page: &mut State) {
    let online = ctx.state.link == client::Link::Online;
    if online && page.asked != Some(ctx.state.steam_id) {
        page.asked = Some(ctx.state.steam_id);
        ctx.send(Command::LoadDevices);
    }
    s::group_title(ui, t!("Authorized devices"));
    if let Some((name, error)) = &page.refused {
        s::note(ui, &t!("Steam did not sign out {name}: {error}. You can do it on Steam's website.", name = name, error = i18n::tr_dyn(error)));
    }
    match &ctx.state.devices {
        Some(Ok(devices)) => {
            for device in devices {
                let mark = if device.this { t!("This computer") } else { "" };
                let busy = page.leaving.as_ref().is_some_and(|d| d.id == device.id);
                let clicked = s::setting_row(ui, name(device), mark, &about(device), |ui| {
                    ui.add_enabled_ui(online && !busy, |ui| ui.push_id(device.id, |ui| s::card_button(ui, t!("Sign Out")).clicked()).inner).inner
                });
                if clicked {
                    page.question = Some(device.clone());
                }
            }
        }
        Some(Err(e)) => {
            if button(ui, t!("Steam did not send the list of your devices"), &i18n::tr_dyn(e), t!("Retry")) {
                page.asked = None;
            }
        }
        None if online => s::note(ui, t!("Loading…")),
        None => {}
    }
    if button(ui, t!("On Steam's website"), t!("See and remove devices signed in to your account"), t!("Manage devices")) {
        web(WEBSITE);
    }
    let Some(device) = &page.question else { return };
    // Steam names the sign-in that asks. Without that, any of them can be this computer.
    let known = device.this || matches!(&ctx.state.devices, Some(Ok(list)) if list.iter().any(|d| d.this));
    let modal = w::modal(ui.ctx(), egui::Id::unique("steam-device-question")).show(ui.ctx(), |ui| question(ui, device, known));
    match modal.inner {
        Some(true) => {
            page.refused = None;
            page.leaving = page.question.take();
            page.leaving.iter().for_each(|d| ctx.send(Command::SignOutDevice { id: d.id }));
        }
        Some(false) => page.question = None,
        None if modal.should_close() => page.question = None,
        None => {}
    }
}

/// `known`: Steam said which device is this computer. `Some`: answered.
fn question(ui: &mut Ui, device: &SignedInDevice, known: bool) -> Option<bool> {
    ui.set_width(s::dialog_width(ui.ctx(), 480.0));
    ui.spacing_mut().item_spacing.y = 8.0;
    s::dialog_body(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        s::dialog_title(ui, &t!("Sign out {name}?", name = name(device)), true);
        if device.this {
            s::dialog_warning(ui, t!("This is the computer you are using now."));
            s::dialog_text(ui, t!("Aurora will sign out and forget the saved sign-in. You will need your account name, password and Steam Guard to come back."));
            return;
        }
        s::dialog_text(ui, &about(device));
        s::dialog_text(ui, t!("Whoever uses this device will need your account name, password and Steam Guard to sign in again."));
        if !known {
            s::dialog_warning(ui, t!("Steam did not say which of the devices is this computer. If it is this one, Aurora will be signed out too."));
        }
    });
    let buttons = [(t!("Sign Out"), s::Look::Red, true), (t!("Cancel"), s::Look::Grey, true)];
    s::dialog_choice(ui, &buttons, Some(1)).map(|i| i == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::steam::settings_window::{painted, with_ctx};

    fn device(id: u64, this: bool) -> SignedInDevice {
        let last_seen = Some(DeviceUse { time: 1_766_700_000, place: "Lyon, FR".into() });
        SignedInDevice { id, name: "Office".into(), kind: DeviceKind::Client, this, last_seen, ..Default::default() }
    }

    #[test]
    fn a_device_has_its_kind_place_and_date() {
        let text = about(&device(1, false));
        assert_eq!(text, format!("Steam client\nLast used: {} · Lyon, FR", ui::date(1_766_700_000)));
        assert_eq!(about(&SignedInDevice::default()), "");
        assert_eq!(name(&SignedInDevice::default()), "Unnamed device");
    }

    #[test]
    fn the_question_says_when_it_is_this_computer() {
        let asked = |device: &SignedInDevice, known| painted(|ui| _ = question(ui, device, known)).0.join(" | ");
        let now = "This is the computer you are using now.";
        assert!(asked(&device(1, true), true).contains(now));
        let other = asked(&device(1, false), true);
        assert!(!other.contains(now) && !other.contains("did not say") && other.contains("Lyon, FR"), "{other}");
        assert!(asked(&device(1, false), false).contains("did not say which"));
    }

    #[test]
    fn a_refusal_is_named_and_another_answer_ignored() {
        let mut page = State { leaving: Some(device(7, false)), ..Default::default() };
        let answer = |id, result: Result<(), &str>| client::Event::DeviceSignedOut { id, result: result.map_err(String::from) };
        with_ctx(|ctx| page.on_event(&answer(8, Ok(())), ctx));
        assert!(page.leaving.is_some());
        with_ctx(|ctx| page.on_event(&answer(7, Err("Access denied")), ctx));
        assert_eq!((page.leaving.is_none(), page.refused), (true, Some(("Office".into(), "Access denied".into()))));
    }
}
