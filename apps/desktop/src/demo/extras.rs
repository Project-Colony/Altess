//! Demo data for what only some games have: a product key, a license agreement.

use client::{Command, Event};
use model::{Agreement, CdKey, OwnedApp};

/// Portal 2 comes with a product key, and one of its DLC has another one.
pub fn traits(apps: &mut [OwnedApp]) {
    for app in apps.iter_mut().filter(|a| a.app_id == 620 || a.parent == Some(620)).take(2) {
        app.cd_key = Some(CdKey { menu: app.app_id == 620, copy: true, ..Default::default() });
    }
}

/// An invented product key.
pub fn cd_key(app: model::AppId) -> model::Secret {
    model::Secret(format!("DEMO-{:04}-KEY0-{:04}", app % 10_000, app * 7 % 10_000))
}

/// Stardew Valley asks to accept an invented agreement before it is installed.
pub fn agreement(req: &client::download::InstallRequest, agreed: &[String]) -> Option<Event> {
    let id = format!("{}_eula_0", req.app_id);
    if req.app_id != 413150 || agreed.contains(&id) {
        return None;
    }
    let agreement = Agreement { url: format!("https://store.steampowered.com/eula/{id}"), id, version: 1, countries: Vec::new() };
    Some(Event::AgreementsWait { app_id: req.app_id, agreements: vec![agreement], then: Box::new(Command::Install(req.clone())) })
}

pub fn agreement_text(language: &str) -> client::agreements::Text {
    let mut content = "[b]End user license agreement[/b]\n\nThis agreement exists only in the demo of Aurora. It has the length and the markup of a real one.\n\n".to_owned();
    for i in 1..=24 {
        content += &format!("[b]{i}. Terms[/b]\n\nYou may plant, water and harvest. You may not sell the cat. Whoever leaves the farm for more than a season finds the fences in the state in which the storms left them. See [url=https://example.com/{i}]article {i}[/url].\n\n");
    }
    client::agreements::Text { content, eula_lang: language.into(), rg_languages: ["english", "french", "german", "spanish"].map(String::from).into() }
}
