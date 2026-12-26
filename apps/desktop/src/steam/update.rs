//! The notice that a new version is ready, and the updates of Aurora in the
//! settings. A child module of `updater`.

use super::*;

/// In place of `updater::window`.
pub(super) fn window(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}

/// What stands under "About" in the settings, in place of `updater::settings_ui`.
pub(crate) fn settings(ui: &mut Ui) {
    use ui::steam_style as s;
    let (status, mut auto) = {
        let g = STATE.lock().unwrap();
        (g.status.clone(), g.settings.auto)
    };
    let line = match &status {
        Status::Idle => String::new(),
        Status::Checking => t!("Checking for updates…").to_string(),
        Status::UpToDate => t!("You're up to date ({v})", v = env!("CARGO_PKG_VERSION")),
        Status::Available(r) => t!("Version {v} is available", v = r.version),
        Status::Downloading(r, f) => t!("Downloading {v}… {pct}%", v = r.version, pct = (f * 100.0) as u32),
        Status::Ready(r, _, _) => t!("Version {v} is ready to install", v = r.version),
        Status::Failed(e) => t!("Couldn't check for updates: {error}", error = e),
    };
    s::setting(ui, t!("Updates"), &line, |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let busy = matches!(status, Status::Checking | Status::Downloading(..));
        if ui.add_enabled_ui(!busy, |ui| s::card_button(ui, t!("Check for updates"))).inner.clicked() {
            check(ui.ctx().clone(), true);
        }
        if matches!(status, Status::Available(_) | Status::Ready(..)) && s::card_button(ui, t!("Show")).clicked() {
            STATE.lock().unwrap().open = true;
        }
    });
    let help = if is_installed() { "" } else { t!("This copy wasn't installed with the setup, so updates are only announced, not installed.") };
    if s::setting_switch(ui, t!("Download updates automatically and install them on restart"), help, &mut auto) {
        let mut g = STATE.lock().unwrap();
        g.settings.auto = auto;
        save(&g.settings);
    }
}
