//! Notifications of the desktop (`org.freedesktop.Notifications`) for what
//! happens while the main window is hidden, and which news of a friend are
//! worth one. Linux only: elsewhere [`Notifier::send`] declines.

use crate::tray::TrayCmd;
use model::{AppId, Persona, PersonaState};

/// A notification, and what a click on it opens.
#[derive(Debug, Clone)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub open: TrayCmd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FriendNews {
    CameOnline,
    /// `None`: a game Steam only gives a name for.
    Plays(Option<AppId>),
}

/// What changed for a friend, of the kinds asked for. A friend who comes online
/// in a game is one piece of news, not two. Nobody known before is news.
pub fn friend_news(old: Option<&Persona>, new: &Persona, online: bool, games: bool) -> Option<FriendNews> {
    let old = old?;
    if games && new.in_game() && (new.game_app_id, new.in_game()) != (old.game_app_id, old.in_game()) {
        return Some(FriendNews::Plays(new.game_app_id));
    }
    (online && old.state == PersonaState::Offline && new.state != PersonaState::Offline).then_some(FriendNews::CameOnline)
}

pub use imp::Notifier;

#[cfg(target_os = "linux")]
mod imp {
    use super::Notice;
    use crate::tray::{TrayCmd, TrayEvent};
    use std::collections::HashMap;
    use std::sync::mpsc;
    use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
    use zbus::export::futures_core::Stream;
    use zbus::zvariant::Value;

    const SERVICE: &str = "org.freedesktop.Notifications";
    const PATH: &str = "/org/freedesktop/Notifications";
    const ICON: u32 = 64;

    /// Sends from a thread of its own, started by the first notification.
    pub struct Notifier {
        clicks: mpsc::Sender<TrayEvent>,
        ctx: egui::Context,
        tx: Option<UnboundedSender<Notice>>,
    }

    impl Notifier {
        /// Clicks arrive as if they came from the tray's menu.
        pub fn new(clicks: mpsc::Sender<TrayEvent>, ctx: egui::Context) -> Self {
            Self { clicks, ctx, tx: None }
        }

        /// False when there is no notification service (the first notice is lost
        /// then: finding out takes an answer from the bus).
        pub fn send(&mut self, notice: Notice) -> bool {
            let tx = self.tx.get_or_insert_with(|| {
                let (tx, rx) = unbounded_channel();
                let (clicks, ctx) = (self.clicks.clone(), self.ctx.clone());
                let spawned = std::thread::Builder::new().name("aurora-notify".into()).spawn(move || {
                    let run = tokio::runtime::Builder::new_current_thread().enable_all().build().map(|rt| rt.block_on(serve(rx, clicks, ctx)));
                    match run {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => tracing::warn!("no desktop notifications: {e}"),
                        Err(e) => tracing::warn!("no desktop notifications: {e}"),
                    }
                });
                if let Err(e) = spawned {
                    tracing::warn!("no desktop notifications: {e}");
                }
                tx
            });
            tx.send(notice).is_ok()
        }
    }

    /// The body is markup for services that say so, and people write the texts.
    pub(super) fn escape(text: &str) -> String {
        text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    type Request = (&'static str, u32, &'static str, String, String, Vec<&'static str>, HashMap<&'static str, Value<'static>>, i32);

    pub(super) fn request(notice: &Notice, markup: bool) -> Request {
        let body = if markup { escape(&notice.body) } else { notice.body.clone() };
        let icon = (ICON as i32, ICON as i32, ICON as i32 * 4, true, 8i32, 4i32, ui::brand::icon_rgba(ICON));
        // "default" is a click on the notification itself; -1: the desktop decides how long it stays.
        (i18n::BRAND, 0, "", notice.title.clone(), body, vec!["default", ""], HashMap::from([("image-data", Value::new(icon))]), -1)
    }

    async fn serve(mut rx: UnboundedReceiver<Notice>, clicks: mpsc::Sender<TrayEvent>, ctx: egui::Context) -> zbus::Result<()> {
        let conn = zbus::Connection::session().await?;
        let proxy = zbus::Proxy::new(&conn, SERVICE, PATH, SERVICE).await?;
        let abilities: Vec<String> = proxy.call("GetCapabilities", &()).await?;
        let markup = abilities.iter().any(|a| a == "body-markup");
        let mut signals = proxy.receive_all_signals().await?;
        let mut shown: HashMap<u32, (TrayCmd, Option<String>)> = HashMap::new();
        loop {
            tokio::select! {
                notice = rx.recv() => {
                    let Some(notice) = notice else { return Ok(()) };
                    let id: u32 = proxy.call("Notify", &request(&notice, markup)).await?;
                    shown.insert(id, (notice.open, None));
                }
                signal = std::future::poll_fn(|cx| std::pin::Pin::new(&mut signals).poll_next(cx)) => {
                    let Some(signal) = signal else { return Ok(()) };
                    match signal.header().member().map(|m| m.as_str()) {
                        // Comes before the click it belongs to: with it, Wayland lets us raise the window.
                        Some("ActivationToken") => {
                            let (id, token): (u32, String) = signal.body().deserialize()?;
                            if let Some(entry) = shown.get_mut(&id) {
                                entry.1 = Some(token);
                            }
                        }
                        Some("ActionInvoked") => {
                            let (id, _): (u32, String) = signal.body().deserialize()?;
                            if let Some((command, activation_token)) = shown.remove(&id) {
                                let _ = clicks.send(TrayEvent { command, activation_token });
                                ctx.request_repaint_of(egui::ViewportId::ROOT);
                            }
                        }
                        Some("NotificationClosed") => {
                            let (id, _): (u32, u32) = signal.body().deserialize()?;
                            shown.remove(&id);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod imp {
    pub struct Notifier;

    impl Notifier {
        pub fn new(_clicks: std::sync::mpsc::Sender<crate::tray::TrayEvent>, _ctx: egui::Context) -> Self {
            Self
        }

        pub fn send(&mut self, _notice: super::Notice) -> bool {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friends_make_news_once_and_only_of_the_kinds_asked_for() {
        use FriendNews::{CameOnline, Plays};
        let friend = |state, app| Persona { steam_id: 8, state, game_app_id: app, ..Default::default() };
        let (off, on, playing) = (friend(PersonaState::Offline, None), friend(PersonaState::Online, None), friend(PersonaState::Online, Some(620)));
        let both = |old: Option<&Persona>, new: &Persona| friend_news(old, new, true, true);

        // First heard of at sign-in: that isn't news.
        assert_eq!(both(None, &playing), None);
        assert_eq!(both(Some(&off), &on), Some(CameOnline));
        assert_eq!(both(Some(&on), &friend(PersonaState::Away, None)), None);
        assert_eq!(both(Some(&on), &off), None);
        assert_eq!(both(Some(&on), &playing), Some(Plays(Some(620))));
        assert_eq!(both(Some(&off), &playing), Some(Plays(Some(620))));
        assert_eq!(friend_news(Some(&off), &playing, true, false), Some(CameOnline));
        assert_eq!(friend_news(Some(&on), &playing, true, false), None);
        assert_eq!(friend_news(Some(&off), &on, false, true), None);
        // Still in the same game (a new status line), then another game, then none.
        let status = Persona { rich_status: Some("In a match".into()), ..playing.clone() };
        assert_eq!(both(Some(&playing), &status), None);
        assert_eq!(both(Some(&playing), &friend(PersonaState::Online, Some(570))), Some(Plays(Some(570))));
        assert_eq!(both(Some(&playing), &on), None);
        // A non-Steam game has a name only.
        assert_eq!(both(Some(&on), &Persona { game_name: Some("Chess".into()), ..on.clone() }), Some(Plays(None)));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn requests_have_the_service_signature_and_no_markup_from_people() {
        let notice = Notice { title: "Ferris <3".into(), body: "a < b & <a href='x'>c</a>".into(), open: TrayCmd::Friends };
        let msg = zbus::message::Message::method_call("/org/freedesktop/Notifications", "Notify").unwrap().build(&imp::request(&notice, true)).unwrap();
        assert_eq!(msg.body().signature().to_string_no_parens(), "susssasa{sv}i");
        let (_, _, _, title, body, ..) = imp::request(&notice, true);
        // The title is plain text for every service.
        assert_eq!(title, "Ferris <3");
        assert_eq!(body, "a &lt; b &amp; &lt;a href='x'&gt;c&lt;/a&gt;");
        assert_eq!(imp::request(&notice, false).4, notice.body);
    }
}
