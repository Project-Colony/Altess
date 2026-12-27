//! Demo data for what only some games have: a product key.

use model::{CdKey, OwnedApp};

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
