//! Runs a call's audio: microphone to the server, the server to the speakers.

use crate::audio::{Backend, Stream};
use crate::mic::{Blip, Mic};
use crate::codec::{Encoder, FRAME};
use crate::mix::Mixer;
use crate::transport::{Transport, TransportEvent};
use model::voice::{TalkMode, Threshold};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Gives up if the connection doesn't come up in this long.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
/// How long the server may stay silent before the call counts as dropped.
const LOST_TIMEOUT: Duration = Duration::from_secs(15);
/// During silence, still send a tiny packet this often (every 400 ms), the
/// way Steam's client does, so the server knows we're here.
const SILENCE_KEEPALIVE: u32 = 20;
/// Louder than this counts as you talking.
const TALKING_LEVEL: f32 = 0.012;
const TALKING_HOLD: u32 = 15;
/// Stands for "you" in the list of who's talking.
pub const ME: u32 = 0;

/// What a call and the microphone test go by.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineConfig {
    /// `None` is the system default.
    pub input: Option<String>,
    pub output: Option<String>,
    pub input_gain: f32,
    pub output_gain: f32,
    pub muted: bool,
    pub deaf: bool,
    pub mode: TalkMode,
    /// See [`crate::ptt::known`].
    pub key: Option<String>,
    /// A sound when the key opens or closes the microphone.
    pub toggle_sound: bool,
    pub threshold: Threshold,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            input: None,
            output: None,
            input_gain: 1.0,
            output_gain: 1.0,
            muted: false,
            deaf: false,
            mode: TalkMode::default(),
            key: None,
            toggle_sound: true,
            threshold: Threshold::default(),
        }
    }
}

/// What the engine tells the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineEvent {
    /// The audio connection is up.
    Connected,
    /// There's no usable microphone: you can listen but not talk.
    NoMic(String),
    /// There's no usable output device.
    NoSpeakers(String),
    /// Who's talking changed (stream numbers, [`ME`] for you).
    Talking(Vec<u32>),
    /// The key muted the microphone or opened it again.
    Muted(bool),
    /// The connection is gone for good.
    Failed(String),
}

pub type OnEvent = Box<dyn Fn(EngineEvent) + Send>;

enum Control {
    Speakers(Vec<u32>),
    Mute(bool),
    Tune(Box<EngineConfig>),
}

struct Shared {
    stop: AtomicBool,
    /// Off until the call is really joined, so nothing is sent while ringing.
    transmit: AtomicBool,
    mixer: Mutex<Mixer>,
}

/// A running call's audio. Dropping it stops everything.
pub struct Engine {
    shared: Arc<Shared>,
    control: mpsc::Sender<Control>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    /// `link` already has the server's answer. Nobody is heard before
    /// [`Engine::set_speakers`] has named them.
    pub fn start(link: Box<dyn Transport>, config: EngineConfig, backend: Box<dyn Backend>, on_event: OnEvent) -> Self {
        let mut mixer = Mixer::new(config.output_gain);
        mixer.set_deaf(config.deaf);
        let shared = Arc::new(Shared { stop: AtomicBool::new(false), transmit: AtomicBool::new(false), mixer: Mutex::new(mixer) });
        let (control, controls) = mpsc::channel();
        let state = shared.clone();
        let thread = std::thread::Builder::new().name("voice".into()).spawn(move || run(link, config, backend, state, controls, on_event)).expect("starting the voice thread");
        Self { shared, control, thread: Some(thread) }
    }

    /// Start or stop sending the microphone (only once really in the call).
    pub fn set_transmit(&self, on: bool) {
        self.shared.transmit.store(on, Ordering::Relaxed);
    }

    pub fn set_muted(&self, muted: bool) {
        let _ = self.control.send(Control::Mute(muted));
    }

    pub fn set_deaf(&self, deaf: bool) {
        self.shared.mixer.lock().unwrap().set_deaf(deaf);
    }

    /// Takes over changed settings. Mute and deafen have calls of their own.
    pub fn tune(&self, config: EngineConfig) {
        let _ = self.control.send(Control::Tune(Box::new(config)));
    }

    /// One person's volume, by their stream number.
    pub fn set_person_gain(&self, ssrc: u32, gain: f32) {
        self.shared.mixer.lock().unwrap().set_gain(ssrc, gain);
    }

    /// Who's in the call now, by stream number.
    pub fn set_speakers(&self, ssrcs: Vec<u32>) {
        let _ = self.control.send(Control::Speakers(ssrcs));
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

pub(crate) fn open_mic(backend: &dyn Backend, device: Option<&str>, tx: SyncSender<Vec<f32>>) -> Result<Box<dyn Stream>, String> {
    backend.open_input(
        device,
        Box::new(move |frame| {
            // If the network side is stuck, drop audio rather than pile it up.
            if let Err(TrySendError::Disconnected(_)) = tx.try_send(frame.to_vec()) {
                tracing::debug!("voice: microphone has nowhere to go");
            }
        }),
    )
}

fn open_speakers(backend: &dyn Backend, device: Option<&str>, shared: &Arc<Shared>, blip: &Blip) -> Result<Box<dyn Stream>, String> {
    let (shared, blip) = (shared.clone(), blip.clone());
    let pull = move |out: &mut [f32]| {
        shared.mixer.lock().unwrap().pull(out);
        blip.mix_into(out);
    };
    backend.open_output(device, Box::new(pull))
}

/// Turns microphone frames into packets.
struct Sender {
    encoder: Encoder,
    seq: u64,
    time: u32,
    silent_run: u32,
    talking: u32,
}

impl Sender {
    fn new(ssrc: u32) -> Result<Self, String> {
        // A start that isn't predictable, as RTP asks for.
        let seq = (ssrc as u64 ^ std::process::id() as u64) & 0x3fff;
        Ok(Self { encoder: Encoder::new()?, seq, time: ssrc.rotate_left(13), silent_run: 0, talking: 0 })
    }

    fn frame(&mut self, pcm: &[f32], link: &mut dyn Transport) {
        let power = pcm.iter().map(|s| s * s).sum::<f32>();
        if (power / FRAME as f32).sqrt() > TALKING_LEVEL {
            self.talking = TALKING_HOLD;
        } else {
            self.talking = self.talking.saturating_sub(1);
        }
        let mut packet = [0u8; 500];
        let n = match self.encoder.encode(pcm, &mut packet) {
            Ok(n) => n,
            Err(e) => {
                tracing::debug!("voice: {e}");
                return;
            }
        };
        let time = self.time;
        self.time = self.time.wrapping_add(FRAME as u32);
        // A packet of 1 or 2 bytes means "still silent".
        if n <= 2 {
            self.silent_run += 1;
            if self.silent_run % SILENCE_KEEPALIVE != 1 {
                return;
            }
        } else {
            self.silent_run = 0;
        }
        link.send_audio(self.seq, time, &packet[..n]);
        self.seq += 1;
    }
}

fn run(mut link: Box<dyn Transport>, mut config: EngineConfig, backend: Box<dyn Backend>, shared: Arc<Shared>, controls: Receiver<Control>, on_event: OnEvent) {
    let mut sender = match Sender::new(link.ssrc()) {
        Ok(s) => s,
        Err(e) => {
            on_event(EngineEvent::Failed(e));
            return;
        }
    };
    let blip = Blip::default();
    let mut mic = Mic::new(&config, backend.as_ref(), blip.clone());
    let (mic_tx, mic_rx) = mpsc::sync_channel::<Vec<f32>>(10);
    let mut recording = match open_mic(backend.as_ref(), config.input.as_deref(), mic_tx.clone()) {
        Ok(s) => Some(s),
        Err(e) => {
            on_event(EngineEvent::NoMic(e));
            None
        }
    };
    let mut speakers = match open_speakers(backend.as_ref(), config.output.as_deref(), &shared, &blip) {
        Ok(s) => Some(s),
        Err(e) => {
            on_event(EngineEvent::NoSpeakers(e));
            None
        }
    };

    let started = Instant::now();
    let mut connected = false;
    let mut lost_at: Option<Instant> = None;
    let mut talking: Vec<u32> = Vec::new();
    let mut checked = Instant::now();
    let mut events = Vec::new();
    while !shared.stop.load(Ordering::Relaxed) {
        while let Ok(c) = controls.try_recv() {
            match c {
                Control::Speakers(list) => {
                    link.expect_speakers(&list);
                    shared.mixer.lock().unwrap().expect(&list);
                }
                Control::Mute(muted) => mic.muted = muted,
                Control::Tune(new) => {
                    let old = std::mem::replace(&mut config, *new);
                    mic.tune(&config, backend.as_ref());
                    shared.mixer.lock().unwrap().set_master(config.output_gain);
                    if config.input != old.input {
                        recording = None; // close the old one first
                        while mic_rx.try_recv().is_ok() {}
                        match open_mic(backend.as_ref(), config.input.as_deref(), mic_tx.clone()) {
                            Ok(s) => recording = Some(s),
                            Err(e) => on_event(EngineEvent::NoMic(e)),
                        }
                    }
                    if config.output != old.output {
                        speakers = None;
                        match open_speakers(backend.as_ref(), config.output.as_deref(), &shared, &blip) {
                            Ok(s) => speakers = Some(s),
                            Err(e) => on_event(EngineEvent::NoSpeakers(e)),
                        }
                    }
                }
            }
        }

        if mic.keys(Instant::now()) {
            on_event(EngineEvent::Muted(mic.muted));
        }
        let transmit = connected && shared.transmit.load(Ordering::Relaxed);
        while let Ok(frame) = mic_rx.try_recv() {
            if transmit {
                sender.frame(&mic.frame(&frame, Instant::now()), link.as_mut());
            }
        }
        if !transmit {
            sender.talking = 0;
        }

        if let Err(e) = link.step(Duration::from_millis(4), &mut events) {
            on_event(EngineEvent::Failed(e));
            break;
        }
        for e in events.drain(..) {
            match e {
                TransportEvent::Connected => {
                    connected = true;
                    on_event(EngineEvent::Connected);
                }
                TransportEvent::Audio { ssrc, seq, payload } => shared.mixer.lock().unwrap().push(ssrc, seq, &payload),
                TransportEvent::Lost => lost_at = lost_at.or(Some(Instant::now())),
                TransportEvent::Back => lost_at = None,
            }
        }
        if !connected && started.elapsed() > CONNECT_TIMEOUT {
            on_event(EngineEvent::Failed(link.how_far()));
            break;
        }
        if lost_at.is_some_and(|t| t.elapsed() > LOST_TIMEOUT) {
            on_event(EngineEvent::Failed("the connection to the voice server was lost".into()));
            break;
        }
        if checked.elapsed() >= Duration::from_millis(100) {
            checked = Instant::now();
            let mut now = shared.mixer.lock().unwrap().talking();
            if sender.talking > 0 {
                now.insert(0, ME);
            }
            if now != talking {
                talking = now.clone();
                on_event(EngineEvent::Talking(now));
            }
        }
    }
    drop(recording);
    drop(speakers);
}

/// Maps people to their stream numbers (Steam tells us who is who).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Roster(HashMap<u32, u32>);

impl Roster {
    /// Replace the list: (stream number, account id).
    pub fn set(&mut self, pairs: impl IntoIterator<Item = (u32, u32)>) {
        self.0 = pairs.into_iter().collect();
    }

    pub fn ssrcs(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.0.keys().copied().collect();
        v.sort_unstable();
        v
    }

    pub fn account(&self, ssrc: u32) -> Option<u32> {
        self.0.get(&ssrc).copied()
    }

    pub fn ssrc_of(&self, account: u32) -> Option<u32> {
        self.0.iter().find(|(_, a)| **a == account).map(|(s, _)| *s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ptt::window_key;
    use crate::sdp::Description;
    use crate::testing::{Exchange, FakeSound};

    const ECHO_SSRC: u32 = 5001;

    struct Call {
        engine: Engine,
        events: Receiver<EngineEvent>,
        sound: FakeSound,
        server: Exchange,
        ssrc: u32,
    }

    /// A call with a server that sends everything back as another person.
    fn start(config: EngineConfig, sound: FakeSound) -> Call {
        let server = Exchange::default();
        let mut link = server.connect();
        let (answer, ssrc) = server.answer(&link.offer(), &[ECHO_SSRC]);
        server.echo(ssrc, ECHO_SSRC);
        link.apply_answer(&Description::from_json(&answer).unwrap()).unwrap();
        let (tx, events) = mpsc::channel();
        let engine = Engine::start(link, config, Box::new(sound.clone()), Box::new(move |e| _ = tx.send(e)));
        engine.set_speakers(vec![ECHO_SSRC]);
        Call { engine, events, sound, server, ssrc }
    }

    impl Call {
        fn wait_for(&self, what: impl Fn(&EngineEvent) -> bool) -> bool {
            let deadline = Instant::now() + Duration::from_secs(8);
            while let Ok(e) = self.events.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                if what(&e) {
                    return true;
                }
            }
            false
        }

        fn join(&self) {
            assert!(self.wait_for(|e| *e == EngineEvent::Connected));
            self.engine.set_transmit(true);
        }

        /// How many packets arrived in all.
        fn finish(self) -> usize {
            drop(self.engine);
            self.server.arrived(self.ssrc)
        }
    }

    #[test]
    fn your_voice_goes_out_and_comes_back_as_another_person() {
        let call = start(EngineConfig::default(), FakeSound::new(440.0));
        call.join();
        assert!(call.wait_for(|e| matches!(e, EngineEvent::Talking(t) if t.contains(&ME) && t.contains(&ECHO_SSRC))), "you and the echo both show as talking");
        assert!(call.sound.plays(440.0));
        assert!(call.finish() > 20);
    }

    #[test]
    fn nothing_is_sent_until_the_call_is_joined() {
        let call = start(EngineConfig::default(), FakeSound::new(440.0));
        assert!(call.wait_for(|e| *e == EngineEvent::Connected));
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(call.finish(), 0, "the microphone stays private while ringing");
    }

    #[test]
    fn muted_sends_no_voice() {
        let call = start(EngineConfig { muted: true, ..Default::default() }, FakeSound::new(440.0));
        call.join();
        assert!(call.sound.stays_silent(Duration::from_millis(800)));
        call.engine.set_muted(false);
        assert!(call.sound.plays(440.0));
        call.finish();
    }

    #[test]
    fn push_to_talk_sends_only_while_the_key_is_held() {
        let quiet = EngineConfig { toggle_sound: false, mode: TalkMode::PushToTalk, key: Some("F20".into()), ..Default::default() };
        let call = start(quiet, FakeSound::new(440.0));
        call.join();
        assert!(call.sound.stays_silent(Duration::from_millis(600)));
        let _alone = crate::testing::KEYBOARD.lock();
        window_key("F20", true);
        assert!(call.sound.plays(440.0));
        window_key("F20", false);
        std::thread::sleep(Duration::from_millis(400)); // what is on its way still plays
        assert!(call.sound.stays_silent(Duration::from_millis(400)));
        call.finish();
    }

    #[test]
    fn with_an_open_microphone_the_key_mutes_and_tells() {
        let call = start(EngineConfig { key: Some("F19".into()), ..Default::default() }, FakeSound::new(440.0));
        call.join();
        assert!(call.sound.plays(440.0));
        window_key("F19", true);
        window_key("F19", false);
        assert!(call.wait_for(|e| *e == EngineEvent::Muted(true)));
        std::thread::sleep(Duration::from_millis(500));
        assert!(call.sound.stays_silent(Duration::from_millis(400)));
        window_key("F19", true);
        assert!(call.wait_for(|e| *e == EngineEvent::Muted(false)));
        assert!(call.sound.plays(440.0));
        call.finish();
    }

    #[test]
    fn another_device_takes_over_during_the_call() {
        let sound = FakeSound::new(440.0);
        sound.add_microphone(Some("headset"), 1000.0);
        let call = start(EngineConfig::default(), sound);
        call.join();
        assert!(call.sound.plays(440.0));
        call.engine.tune(EngineConfig { input: Some("headset".into()), output: Some("headset".into()), ..Default::default() });
        assert!(call.sound.plays(1000.0));
        assert_eq!(call.sound.output().as_deref(), Some("headset"));
        call.engine.tune(EngineConfig { input: Some("gone".into()), ..Default::default() });
        assert!(call.wait_for(|e| *e == EngineEvent::NoMic("no microphone".into())));
        call.finish();
    }

    #[test]
    fn no_microphone_still_joins_to_listen() {
        let call = start(EngineConfig::default(), FakeSound::default());
        assert!(call.wait_for(|e| matches!(e, EngineEvent::NoMic(_))));
        assert!(call.wait_for(|e| *e == EngineEvent::Connected));
        call.finish();
    }

    #[test]
    fn roster_finds_people_both_ways() {
        let mut r = Roster::default();
        r.set([(10, 111), (20, 222)]);
        assert_eq!(r.ssrcs(), [10, 20]);
        assert_eq!(r.account(20), Some(222));
        assert_eq!(r.ssrc_of(111), Some(10));
        r.set([(30, 333)]);
        assert_eq!(r.account(10), None);
    }
}
