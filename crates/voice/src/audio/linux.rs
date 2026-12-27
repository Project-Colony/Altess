//! Microphones and speakers through PulseAudio, which PipeWire serves too. Its
//! libraries are loaded at run time: without them there is no sound, and the
//! rest of Aurora runs.

use super::{Devices, OnFrame, Pull, Stream};
use crate::codec::{FRAME, SAMPLE_RATE};
use libloading::Library;
use model::voice::AudioDevice;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock, mpsc};
use std::time::{Duration, Instant};

const PLAYBACK: c_int = 1;
const RECORD: c_int = 2;
const FLOAT32LE: c_int = 5;
const FRAME_BYTES: u32 = FRAME as u32 * 4;
/// Between two attempts to get sound back after the server went away.
const RETRY: Duration = Duration::from_millis(500);
/// For the list of devices.
const ANSWER: Duration = Duration::from_secs(2);

#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct BufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

/// `pa_channel_map` and `pa_cvolume`: a number and 32 values of 4 bytes.
#[repr(C)]
struct PerChannel(u8, [u32; 32]);

/// The beginning of `pa_source_info`. That of `pa_sink_info` is the same, with
/// the number of its monitor in the last field.
#[repr(C)]
struct DeviceInfo {
    name: *const c_char,
    index: u32,
    description: *const c_char,
    sample_spec: SampleSpec,
    channel_map: PerChannel,
    owner_module: u32,
    volume: PerChannel,
    mute: c_int,
    monitor_of_sink: u32,
}

type OnDevice = unsafe extern "C" fn(*mut c_void, *const DeviceInfo, c_int, *mut c_void);
type List = unsafe extern "C" fn(*mut c_void, OnDevice, *mut c_void) -> *mut c_void;

/// libpulse-simple: one stream, with calls that wait.
struct Simple {
    #[allow(clippy::type_complexity)]
    new: unsafe extern "C" fn(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const SampleSpec, *const c_void, *const BufferAttr, *mut c_int) -> *mut c_void,
    read: unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int,
    write: unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int,
    free: unsafe extern "C" fn(*mut c_void),
    _lib: Library,
}

/// libpulse, for the list of devices.
struct Pulse {
    mainloop_new: unsafe extern "C" fn() -> *mut c_void,
    mainloop_api: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    mainloop_iterate: unsafe extern "C" fn(*mut c_void, c_int, *mut c_int) -> c_int,
    mainloop_free: unsafe extern "C" fn(*mut c_void),
    context_new: unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void,
    context_connect: unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *const c_void) -> c_int,
    context_state: unsafe extern "C" fn(*mut c_void) -> c_int,
    context_disconnect: unsafe extern "C" fn(*mut c_void),
    context_unref: unsafe extern "C" fn(*mut c_void),
    sources: List,
    sinks: List,
    operation_unref: unsafe extern "C" fn(*mut c_void),
    _lib: Library,
}

const MISSING: &str = "Voice chat needs PulseAudio or PipeWire, which isn't installed.";

fn loaded<T>(load: impl FnOnce() -> Result<T, libloading::Error>) -> Option<T> {
    load().inspect_err(|e| tracing::warn!("voice: {e}")).ok()
}

fn simple() -> Result<&'static Simple, String> {
    static API: OnceLock<Option<Simple>> = OnceLock::new();
    let load = || unsafe {
        let lib = Library::new("libpulse-simple.so.0")?;
        Ok(Simple { new: *lib.get(b"pa_simple_new\0")?, read: *lib.get(b"pa_simple_read\0")?, write: *lib.get(b"pa_simple_write\0")?, free: *lib.get(b"pa_simple_free\0")?, _lib: lib })
    };
    API.get_or_init(|| loaded(load)).as_ref().ok_or_else(|| MISSING.into())
}

fn pulse() -> Result<&'static Pulse, String> {
    static API: OnceLock<Option<Pulse>> = OnceLock::new();
    let load = || unsafe {
        let lib = Library::new("libpulse.so.0")?;
        Ok(Pulse {
            mainloop_new: *lib.get(b"pa_mainloop_new\0")?,
            mainloop_api: *lib.get(b"pa_mainloop_get_api\0")?,
            mainloop_iterate: *lib.get(b"pa_mainloop_iterate\0")?,
            mainloop_free: *lib.get(b"pa_mainloop_free\0")?,
            context_new: *lib.get(b"pa_context_new\0")?,
            context_connect: *lib.get(b"pa_context_connect\0")?,
            context_state: *lib.get(b"pa_context_get_state\0")?,
            context_disconnect: *lib.get(b"pa_context_disconnect\0")?,
            context_unref: *lib.get(b"pa_context_unref\0")?,
            sources: *lib.get(b"pa_context_get_source_info_list\0")?,
            sinks: *lib.get(b"pa_context_get_sink_info_list\0")?,
            operation_unref: *lib.get(b"pa_operation_unref\0")?,
            _lib: lib,
        })
    };
    API.get_or_init(|| loaded(load)).as_ref().ok_or_else(|| MISSING.into())
}

// ---------- the list of devices ----------

#[derive(Default)]
struct Found {
    devices: Vec<AudioDevice>,
    done: bool,
    /// Leave out what records the output of a speaker.
    microphones: bool,
}

unsafe extern "C" fn found(_: *mut c_void, info: *const DeviceInfo, end: c_int, found: *mut c_void) {
    let (found, info) = unsafe { (&mut *found.cast::<Found>(), info.as_ref()) };
    match info.filter(|_| end == 0) {
        None => found.done = true,
        Some(info) if found.microphones && info.monitor_of_sink != u32::MAX => {}
        Some(info) => {
            let text = |p: *const c_char| if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() };
            let (id, name) = (text(info.name), text(info.description));
            found.devices.push(AudioDevice { name: if name.is_empty() { id.clone() } else { name }, id });
        }
    }
}

/// A connection to the sound server while the devices are listed.
struct Context {
    api: &'static Pulse,
    main: *mut c_void,
    context: *mut c_void,
}

impl Context {
    fn new() -> Result<Self, String> {
        let api = pulse()?;
        unsafe {
            let main = (api.mainloop_new)();
            let context = (api.context_new)((api.mainloop_api)(main), c"Aurora".as_ptr());
            let c = Self { api, main, context };
            if (api.context_connect)(context, null(), 0, null()) < 0 {
                return Err("The sound server doesn't answer".into());
            }
            const READY: c_int = 4;
            c.until(|| (api.context_state)(context) == READY)?;
            Ok(c)
        }
    }

    fn until(&self, done: impl Fn() -> bool) -> Result<(), String> {
        let start = Instant::now();
        while !done() {
            const FAILED: c_int = 5;
            if start.elapsed() > ANSWER || unsafe { (self.api.context_state)(self.context) } >= FAILED {
                return Err("The sound server doesn't answer".into());
            }
            if unsafe { (self.api.mainloop_iterate)(self.main, 0, null_mut()) } == 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        Ok(())
    }

    fn list(&self, list: List, microphones: bool) -> Result<Vec<AudioDevice>, String> {
        // It lives until the answer is complete, or else until the connection has ended.
        let into = Box::into_raw(Box::new(Found { microphones, ..Default::default() }));
        let operation = unsafe { list(self.context, found, into.cast()) };
        let r = if operation.is_null() { Err("The sound server doesn't answer".into()) } else { self.until(|| unsafe { (*into).done }) };
        unsafe {
            if !operation.is_null() {
                (self.api.operation_unref)(operation);
            }
            if r.is_err() {
                // Nothing calls back after this.
                (self.api.context_disconnect)(self.context);
            }
            let found = Box::from_raw(into);
            r.map(|()| found.devices)
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        unsafe {
            (self.api.context_disconnect)(self.context);
            (self.api.context_unref)(self.context);
            (self.api.mainloop_free)(self.main);
        }
    }
}

pub fn devices() -> Result<Devices, String> {
    let c = Context::new()?;
    Ok(Devices { inputs: c.list(c.api.sources, true)?, outputs: c.list(c.api.sinks, false)? })
}

// ---------- streams ----------

struct Sound {
    api: &'static Simple,
    stream: *mut c_void,
}

impl Sound {
    /// The chosen device, or the system's default one if it's gone.
    fn open(direction: c_int, device: Option<&str>) -> Result<Self, String> {
        let chosen = device.map(|d| Self::open_one(direction, Some(d)));
        chosen.and_then(Result::ok).map_or_else(|| Self::open_one(direction, None), Ok)
    }

    fn open_one(direction: c_int, device: Option<&str>) -> Result<Self, String> {
        let api = simple()?;
        let device = device.map(CString::new).transpose().map_err(|e| e.to_string())?;
        let spec = SampleSpec { format: FLOAT32LE, rate: SAMPLE_RATE, channels: 1 };
        // A frame at a time from the microphone, and three waiting for the speakers.
        let attr = BufferAttr { maxlength: u32::MAX, tlength: 3 * FRAME_BYTES, prebuf: 2 * FRAME_BYTES, minreq: FRAME_BYTES, fragsize: FRAME_BYTES };
        let mut err = 0;
        let stream = unsafe { (api.new)(null(), c"Aurora".as_ptr(), direction, device.as_ref().map_or(null(), |d| d.as_ptr()), c"Voice chat".as_ptr(), &spec, null(), &attr, &mut err) };
        if !stream.is_null() {
            return Ok(Self { api, stream });
        }
        tracing::info!("voice: PulseAudio error {err} for {device:?}");
        Err(if direction == RECORD { "The microphone didn't open." } else { "The speakers didn't open." }.into())
    }

    fn read(&self, frame: &mut [f32]) -> bool {
        unsafe { (self.api.read)(self.stream, frame.as_mut_ptr().cast(), size_of_val(frame), null_mut()) >= 0 }
    }

    fn write(&self, frame: &[f32]) -> bool {
        unsafe { (self.api.write)(self.stream, frame.as_ptr().cast(), size_of_val(frame), null_mut()) >= 0 }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        unsafe { (self.api.free)(self.stream) }
    }
}

struct Running(Arc<AtomicBool>);

impl Stream for Running {}

/// The thread ends with the frame it is at. Nobody waits for it: a read or a
/// write takes until there is a device again when the last one was unplugged.
impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Runs `frame` again and again on a thread of its own, on a stream that is
/// opened again when the device or the sound server went away.
fn spawn(name: &str, direction: c_int, device: Option<&str>, mut frame: impl FnMut(&Sound, &AtomicBool) -> bool + Send + 'static) -> Result<Box<dyn Stream>, String> {
    let (stop, device) = (Arc::new(AtomicBool::new(false)), device.map(str::to_string));
    let (ready, opened) = mpsc::channel();
    let flag = stop.clone();
    let body = move || {
        let mut sound = Sound::open(direction, device.as_deref());
        let _ = ready.send(sound.as_ref().map(|_| ()).map_err(Clone::clone));
        while !flag.load(Ordering::Relaxed) {
            match &sound {
                Ok(s) if frame(s, &flag) => {}
                Ok(_) => sound = Err("lost".into()),
                Err(_) => {
                    sound = Sound::open(direction, device.as_deref());
                    if sound.is_err() {
                        std::thread::sleep(RETRY);
                    }
                }
            }
        }
    };
    std::thread::Builder::new().name(name.into()).spawn(body).map_err(|e| e.to_string())?;
    let running = Running(stop);
    opened.recv().map_err(|_| "the audio device stopped")??;
    Ok(Box::new(running))
}

pub fn open_input(device: Option<&str>, mut on_frame: OnFrame) -> Result<Box<dyn Stream>, String> {
    let mut frame = [0f32; FRAME];
    spawn("voice-mic", RECORD, device, move |sound, stop| {
        let read = sound.read(&mut frame);
        if read && !stop.load(Ordering::Relaxed) {
            on_frame(&frame);
        }
        read
    })
}

pub fn open_output(device: Option<&str>, mut pull: Pull) -> Result<Box<dyn Stream>, String> {
    let mut frame = [0f32; FRAME];
    spawn("voice-speakers", PLAYBACK, device, move |sound, _| {
        pull(&mut frame);
        sound.write(&frame)
    })
}

/// These need a sound server, and must not reach the one of the person who runs
/// the tests: they only run where `AURORA_PRIVATE_SOUND` is set, beside a
/// PipeWire or PulseAudio of their own. They add empty devices to it with
/// `pactl`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{pitch, tone};
    use std::process::Command;
    use std::sync::Mutex;

    /// An empty device: what is played to it is heard by the microphone of the
    /// same name.
    struct Cable {
        name: &'static str,
        modules: Vec<String>,
    }

    fn load(module: &[&str]) -> String {
        assert!(std::env::var_os("AURORA_PRIVATE_SOUND").is_some(), "only with a sound server of its own");
        let out = Command::new("pactl").arg("load-module").args(module).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stdout).unwrap().trim().into()
    }

    impl Cable {
        fn new(name: &'static str) -> Self {
            let sink = load(&["module-null-sink", &format!("sink_name={name}"), &format!("sink_properties=device.description=Speakers-{name}")]);
            let mic = load(&["module-remap-source", &format!("source_name={name}-mic"), &format!("master={name}.monitor"), &format!("source_properties=device.description=Mic-{name}")]);
            let cable = Self { name, modules: vec![mic, sink] };
            let there = || devices().is_ok_and(|d| d.inputs.iter().any(|i| i.id == cable.mic()) && d.outputs.iter().any(|o| o.id == name));
            wait(there, "the device");
            cable
        }

        fn mic(&self) -> String {
            format!("{}-mic", self.name)
        }

        fn make_default(&self) {
            for (what, name) in [("set-default-sink", self.name), ("set-default-source", &self.mic())] {
                assert!(Command::new("pactl").args([what, name]).status().unwrap().success());
            }
        }
    }

    impl Drop for Cable {
        fn drop(&mut self) {
            for m in &self.modules {
                let _ = Command::new("pactl").args(["unload-module", m]).status();
            }
        }
    }

    fn wait(done: impl Fn() -> bool, what: &str) {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(10), "waited for {what}");
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn play(device: Option<&str>, hz: f32) -> Box<dyn Stream> {
        let mut n = 0;
        let pull = move |out: &mut [f32]| {
            out.copy_from_slice(&tone(n, hz));
            n += 1;
        };
        open_output(device, Box::new(pull)).unwrap()
    }

    type Heard = Arc<Mutex<Vec<f32>>>;

    fn record(device: Option<&str>) -> (Box<dyn Stream>, Heard) {
        let heard = Heard::default();
        let into = heard.clone();
        (open_input(device, Box::new(move |f| into.lock().unwrap().extend_from_slice(f))).unwrap(), heard)
    }

    /// Waits until the last fifth of a second is a tone of `hz`.
    fn hears(heard: &Heard, hz: f32) {
        let now = || {
            let h = heard.lock().unwrap();
            h.len() > 10 * FRAME && (pitch(&h[h.len() - 10 * FRAME..]) - hz).abs() < 12.0
        };
        wait(now, &format!("{hz} Hz"));
    }

    #[test]
    #[ignore = "wants a sound server of its own, see AURORA_PRIVATE_SOUND"]
    fn devices_play_and_record_and_another_one_steps_in() {
        let spare = Cable::new("spare");
        spare.make_default();
        let chosen = Cable::new("chosen");
        let all = devices().unwrap();
        let names = |list: &[AudioDevice]| list.iter().map(|d| d.name.clone()).collect::<Vec<_>>();
        assert!(names(&all.inputs).contains(&"Mic-chosen".into()), "{all:?}");
        assert!(names(&all.outputs).contains(&"Speakers-chosen".into()), "{all:?}");
        assert!(!all.inputs.iter().any(|d| d.id.ends_with(".monitor")), "{all:?}");

        let (mic, heard) = record(Some("chosen-mic"));
        let speakers = play(Some("chosen"), 440.0);
        hears(&heard, 440.0);
        let took = heard.lock().unwrap().len();
        assert_eq!(took % FRAME, 0, "whole frames");

        // Unplugged: both go on with the default devices.
        let (spare_mic, on_spare) = record(None);
        drop(chosen);
        hears(&on_spare, 440.0);
        hears(&heard, 440.0);
        drop((mic, speakers, spare_mic));

        // One that isn't there at all.
        let (_mic, heard) = record(Some("gone"));
        let _speakers = play(Some("gone too"), 1000.0);
        hears(&heard, 1000.0);
    }

    #[test]
    #[ignore = "wants a sound server of its own, see AURORA_PRIVATE_SOUND"]
    fn the_microphone_test_records_one_device_and_plays_on_another() {
        use crate::{EngineConfig, MicTester, TestEvent};
        use model::voice::{MicTest, MicTestOp};
        let (from, to) = (Cable::new("test-from"), Cable::new("test-to"));
        let speaking = play(Some(from.name), 440.0);
        let (tx, events) = mpsc::channel();
        let config = EngineConfig { input: Some(from.mic()), output: Some(to.name.into()), ..Default::default() };
        let test = MicTester::start(config, Box::new(crate::audio::System), Box::new(move |e| _ = tx.send(e)));
        test.op(MicTestOp::Record);
        std::thread::sleep(Duration::from_millis(1500));
        test.op(MicTestOp::StopRecording);
        let seen: Vec<TestEvent> = std::iter::from_fn(|| events.recv_timeout(Duration::from_secs(5)).ok().filter(|e| *e != TestEvent::State(MicTest::Recorded))).collect();
        assert!(seen.iter().any(|e| matches!(e, TestEvent::Level(l) if *l > 0.2)), "{seen:?}");
        drop(speaking);
        let (_mic, heard) = record(Some(&to.mic()));
        test.op(MicTestOp::Play);
        hears(&heard, 440.0);
    }
}
