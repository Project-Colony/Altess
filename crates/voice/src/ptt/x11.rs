//! The key in windows of X11, where most games run, also on a Wayland desktop.
//!
//! The server tells of every key and button here, not only of ours. The others
//! are dropped where they come in.

use super::{KeyState, Seen};
use std::os::fd::AsRawFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xinput::{ConnectionExt, Device, EventMask, XIEventMask};

/// How soon the thread notices that it is no longer wanted.
const LOOK_MS: i32 = 100;

pub struct Watch(Arc<AtomicBool>);

impl Drop for Watch {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Watch {
    /// `codes` are numbers of Linux, `button` one of X11.
    pub fn start(codes: &'static [u8], button: Option<u8>, state: KeyState) -> Option<Self> {
        std::env::var_os("DISPLAY")?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let body = move || {
            if let Err(e) = run(codes, button, &state, &flag) {
                tracing::info!("voice: no keys from X11 ({e})");
            }
            state.set(Seen::X11, false);
        };
        std::thread::Builder::new().name("voice-key-x11".into()).spawn(body).ok()?;
        Some(Self(stop))
    }
}

fn run(codes: &[u8], button: Option<u8>, state: &KeyState, stop: &AtomicBool) -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen) = x11rb::connect(None)?;
    // Since 2.1 the raw events also come while a game has grabbed the keyboard.
    conn.xinput_xi_query_version(2, 2)?.reply()?;
    let mask = if button.is_some() { XIEventMask::RAW_BUTTON_PRESS | XIEventMask::RAW_BUTTON_RELEASE } else { XIEventMask::RAW_KEY_PRESS | XIEventMask::RAW_KEY_RELEASE };
    let root = conn.setup().roots[screen].root;
    conn.xinput_xi_select_events(root, &[EventMask { deviceid: Device::ALL_MASTER.into(), mask: vec![mask] }])?.check()?;
    // The key numbers of X11 are those of Linux, 8 higher.
    let key = |detail: u32| codes.iter().any(|c| u32::from(*c) + 8 == detail);
    let mut fd = libc::pollfd { fd: conn.stream().as_raw_fd(), events: libc::POLLIN, revents: 0 };
    while !stop.load(Ordering::Relaxed) {
        while let Some(event) = conn.poll_for_event()? {
            match event {
                Event::XinputRawKeyPress(e) if key(e.detail) => state.set(Seen::X11, true),
                Event::XinputRawKeyRelease(e) if key(e.detail) => state.set(Seen::X11, false),
                Event::XinputRawButtonPress(e) if button.map(u32::from) == Some(e.detail) => state.set(Seen::X11, true),
                Event::XinputRawButtonRelease(e) if button.map(u32::from) == Some(e.detail) => state.set(Seen::X11, false),
                _ => {}
            }
        }
        unsafe { libc::poll(&mut fd, 1, LOOK_MS) };
    }
    Ok(())
}
