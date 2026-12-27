//! Makes a video file of a part of a recording, with the system's `ffmpeg`.
//!
//! Without another size the pictures are copied as they are. A file can only
//! begin with a picture that stands for itself, so what lies between that one
//! and the beginning of the part is in the file too. It is marked as not to be
//! shown, which most players go by.
//!
//! The pieces are given to ffmpeg one by one instead of the manifest: it goes
//! by the manifest's numbers and loses the place when the oldest pieces are gone.

use local::recordings::{Piece, Pieces, Recording, Video};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Pieces that fit into one call. A longer part is made in several steps.
const MOST_PIECES: usize = if cfg!(windows) { 1000 } else { 4000 };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    H264,
    H265,
}

/// What the pictures are made into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Encode {
    pub size: (u32, u32),
    /// 0 to leave it.
    pub fps: u32,
    pub kbps: u32,
    pub codec: Codec,
}

/// A stretch of one video, in seconds on the clock of its pieces.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub video: Video,
    pub from: f64,
    pub to: f64,
}

/// The parts of the videos that lie between two times of the whole time line.
pub fn parts(r: &Recording, start: u64, end: u64) -> Vec<Part> {
    let mut out = Vec::new();
    for (n, s) in r.sessions.iter().enumerate() {
        let begin = r.begin(n);
        let time = |at: u64| at.clamp(begin, begin + s.length) - begin + s.skip;
        let (a, b) = (time(start), time(end));
        for v in &s.videos {
            let (from, to) = (a.max(v.from), b.min(v.to));
            if from < to {
                out.push(Part { video: v.clone(), from: v.second(from), to: v.second(to) });
            }
        }
    }
    out
}

/// Whether the parts can follow each other in one file without being encoded anew.
pub fn alike(parts: &[Part]) -> bool {
    parts.windows(2).all(|p| (p[0].video.size, &p[0].video.codec) == (p[1].video.size, &p[1].video.codec))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// ffmpeg isn't installed.
    NoProgram,
    /// There is a file of that name.
    Exists,
    /// A part of the recording is gone.
    Missing,
    /// None of the encoders that ffmpeg has works here.
    NoEncoder(Codec),
    DiskFull,
    Cancelled,
    Other(String),
}

/// A file on its way. Dropping it cancels it.
pub struct Export {
    pub to: PathBuf,
    state: Arc<Mutex<(f32, Option<Result<(), Failure>>)>>,
    cancel: Arc<AtomicBool>,
}

impl Export {
    pub fn start(parts: Vec<Part>, encode: Option<Encode>, to: PathBuf, ctx: &egui::Context) -> Self {
        let state = Arc::new(Mutex::new((0.0, None)));
        let cancel = Arc::new(AtomicBool::new(false));
        let (st, stop, egui, file) = (state.clone(), cancel.clone(), ctx.clone(), to.clone());
        let run = move || {
            let result = make(&parts, encode, &file, &stop, &|k| {
                st.lock().unwrap().0 = k;
                egui.request_repaint();
            });
            if let Err(e) = &result {
                tracing::warn!("export to {}: {e:?}", file.display());
            }
            st.lock().unwrap().1 = Some(result);
            egui.request_repaint();
        };
        if let Err(e) = std::thread::Builder::new().name("recording-export".into()).spawn(run) {
            state.lock().unwrap().1 = Some(Err(Failure::Other(e.to_string())));
        }
        Self { to, state, cancel }
    }

    /// From 0 to 1.
    pub fn progress(&self) -> f32 {
        self.state.lock().unwrap().0
    }

    pub fn result(&self) -> Option<Result<(), Failure>> {
        self.state.lock().unwrap().1.clone()
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Export {
    fn drop(&mut self) {
        self.cancel();
    }
}

fn name() -> Option<&'static str> {
    static FOUND: OnceLock<Option<String>> = OnceLock::new();
    #[cfg(not(windows))]
    let find = || crate::ffdec::ffmpeg().map(|f| f.0.clone());
    #[cfg(windows)]
    let find = || {
        let bin = std::env::var("STEAMINRUST_FFMPEG").unwrap_or_else(|_| "ffmpeg".into());
        quiet(&bin).arg("-version").output().ok().map(|_| bin)
    };
    FOUND.get_or_init(find).as_deref()
}

/// A program without a window of its own.
fn quiet(bin: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(bin);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// ffmpeg, ready for its inputs. None when it isn't installed.
pub(crate) fn program() -> Option<Command> {
    let mut c = quiet(name()?);
    c.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    Some(c)
}

/// Whether files can be made here.
pub fn available() -> bool {
    name().is_some()
}

/// The address under which ffmpeg reads some pieces as one file. The names count
/// from the folder of the recording; `local::recordings` lets no other ones through.
pub(crate) fn concat(pieces: &Pieces, some: &[Piece]) -> Option<String> {
    let name = |p: &Path| p.file_name()?.to_str().map(String::from);
    let mut out = format!("concat:{}", name(&pieces.init)?);
    for p in some {
        out.push('|');
        out.push_str(&name(&p.path)?);
    }
    Some(out)
}

/// The encoders to try, the one that works everywhere first.
fn encoders(codec: Codec) -> Vec<&'static str> {
    static ALL: OnceLock<String> = OnceLock::new();
    let all = ALL.get_or_init(|| program().and_then(|mut p| p.arg("-encoders").output().ok()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default());
    let known: &[&str] = match codec {
        Codec::H264 => &["libx264", "h264_nvenc", "h264_amf", "h264_qsv", "h264_mf", "libopenh264"],
        Codec::H265 => &["libx265", "hevc_nvenc", "hevc_amf", "hevc_qsv", "hevc_mf"],
    };
    known.iter().copied().filter(|e| all.split_whitespace().any(|w| w == *e)).collect()
}

/// One call of ffmpeg: some pieces of the picture and the sound to them.
struct Step {
    dir: PathBuf,
    picture: String,
    sound: Option<String>,
    from: f64,
    length: f64,
    fps: u32,
}

/// The steps of a part, cut at pieces when there are too many.
fn steps(part: &Part) -> Result<Vec<Step>, Failure> {
    let (picture, sound) = part.video.pieces().map_err(|_| Failure::Missing)?;
    let all = picture.between(part.from, part.to);
    if all.is_empty() {
        return Err(Failure::Missing);
    }
    let count = all.chunks(MOST_PIECES).len();
    let mut out = Vec::with_capacity(count);
    for (n, some) in all.chunks(MOST_PIECES).enumerate() {
        let from = if n == 0 { part.from } else { some[0].start };
        let to = if n + 1 == count { part.to } else { some[some.len() - 1].end };
        let heard = sound.as_ref().and_then(|s| concat(s, Some(s.between(from, to)).filter(|p| !p.is_empty())?));
        out.push(Step { dir: part.video.dir.clone(), picture: concat(&picture, some).ok_or(Failure::Missing)?, sound: heard, from, length: to - from, fps: part.video.fps });
    }
    Ok(out)
}

fn arguments(s: &Step, encode: Option<(Encode, &str)>, to: &Path) -> Vec<String> {
    let mut a: Vec<String> = ["-y", "-progress", "pipe:1", "-nostats"].map(String::from).into();
    for input in std::iter::once(&s.picture).chain(&s.sound) {
        // The times of both are those of the recording, so they stay together.
        a.extend(["-seek_timestamp".into(), "1".into(), "-ss".into(), format!("{:.3}", s.from), "-t".into(), format!("{:.3}", s.length), "-i".into(), input.clone()]);
    }
    a.extend(["-map".into(), "0:v:0".into()]);
    if s.sound.is_some() {
        a.extend(["-map".into(), "1:a:0".into()]);
    }
    a.extend(["-c".into(), "copy".into()]);
    if let Some((e, encoder)) = encode {
        let (w, h) = e.size;
        let mut filter = format!("scale={}:{}:flags=bicubic", w & !1, h & !1);
        if e.fps > 0 && s.fps > e.fps {
            filter += &format!(",fps={}", e.fps);
        }
        a.extend(["-vf".into(), filter, "-c:v".into(), encoder.into(), "-pix_fmt".into(), "yuv420p".into()]);
        a.extend(["-b:v".into(), format!("{}k", e.kbps), "-maxrate".into(), format!("{}k", e.kbps * 5 / 4), "-bufsize".into(), format!("{}k", e.kbps * 2)]);
        if e.codec == Codec::H265 {
            // The name that Apple's players look for.
            a.extend(["-tag:v".into(), "hvc1".into()]);
        }
    }
    a.extend(["-movflags".into(), "+faststart".into(), "-f".into(), "mp4".into(), format!("file:{}", to.display())]);
    a
}

/// Runs ffmpeg and tells how many seconds are done.
fn run(mut command: Command, cancel: &AtomicBool, done: &dyn Fn(f64)) -> Result<(), Failure> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| Failure::Other(e.to_string()))?;
    let mut stderr = child.stderr.take();
    let said = std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(e) = &mut stderr {
            // All of it is read, or ffmpeg would wait. The beginning is enough to know.
            let _ = e.take(64 << 10).read_to_end(&mut text);
            let _ = std::io::copy(e, &mut std::io::sink());
        }
        String::from_utf8_lossy(&text).into_owned()
    });
    for line in child.stdout.take().into_iter().flat_map(|o| BufReader::new(o).lines()).map_while(Result::ok) {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            break;
        }
        // Both are millionths of a second; ffmpeg 4 has only the second one.
        if let Some(n) = line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms=")).and_then(|n| n.parse::<f64>().ok()) {
            done(n / 1e6);
        }
    }
    let status = child.wait().map_err(|e| Failure::Other(e.to_string()))?;
    let said = said.join().unwrap_or_default();
    match () {
        _ if cancel.load(Ordering::Relaxed) => Err(Failure::Cancelled),
        _ if status.success() => Ok(()),
        _ if said.contains("No space left") => Err(Failure::DiskFull),
        _ => Err(Failure::Other(said.lines().last().unwrap_or("ffmpeg failed").chars().take(300).collect())),
    }
}

/// Files that go away when the work is done or has failed.
struct Scrap(Vec<PathBuf>);

impl Drop for Scrap {
    fn drop(&mut self) {
        for f in &self.0 {
            let _ = std::fs::remove_file(f);
        }
    }
}

fn make(parts: &[Part], encode: Option<Encode>, to: &Path, cancel: &AtomicBool, progress: &dyn Fn(f32)) -> Result<(), Failure> {
    if program().is_none() {
        return Err(Failure::NoProgram);
    }
    if to.exists() {
        return Err(Failure::Exists);
    }
    let steps: Vec<Step> = parts.iter().map(steps).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
    if steps.is_empty() {
        return Err(Failure::Missing);
    }
    // Beside the file, so that the last step is only a new name.
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let base = format!(".aurora-export-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let beside = |more: String| to.with_file_name(format!("{base}{more}"));
    let mut scrap = Scrap(Vec::new());
    let total: f64 = steps.iter().map(|s| s.length).sum();
    let mut before = 0.0;
    let mut encoders = encode.map(|e| (e, encoders(e.codec)));
    for (n, step) in steps.iter().enumerate() {
        let file = beside(format!("-{n}.mp4"));
        scrap.0.push(file.clone());
        loop {
            let with = match &encoders {
                None => None,
                Some((e, list)) => Some((*e, *list.first().ok_or(Failure::NoEncoder(e.codec))?)),
            };
            let mut command = program().ok_or(Failure::NoProgram)?;
            command.args(arguments(step, with, &file)).current_dir(&step.dir);
            match run(command, cancel, &|s| progress(((before + s.clamp(0.0, step.length)) / total) as f32)) {
                Ok(()) => break,
                // One for a graphics card that isn't there fails at once. The next one may work.
                Err(Failure::Other(e)) if with.is_some() && n == 0 => {
                    tracing::info!("export with {}: {e}", with.map_or("", |w| w.1));
                    encoders.iter_mut().for_each(|(_, list)| _ = list.remove(0));
                }
                Err(e) => return Err(e),
            }
        }
        before += step.length;
    }
    let mut whole = scrap.0[0].clone();
    if steps.len() > 1 {
        let list = beside(".txt".into());
        whole = beside(".mp4".into());
        let text: String = scrap.0.iter().filter_map(|f| Some(format!("file '{}'\n", f.file_name()?.to_str()?))).collect();
        scrap.0.extend([list.clone(), whole.clone()]);
        std::fs::write(&list, text).map_err(|e| Failure::Other(e.to_string()))?;
        let mut command = program().ok_or(Failure::NoProgram)?;
        // The names are hidden ones, which ffmpeg only takes when it is told to.
        command.args(["-y", "-f", "concat", "-safe", "0", "-i"]).arg(format!("file:{}", list.display())).args(["-c", "copy", "-movflags", "+faststart", "-f", "mp4"]).arg(format!("file:{}", whole.display()));
        run(command, cancel, &|_| {})?;
    }
    put(&whole, to)
}

/// Gives a finished file its name, unless there is one of that name by now.
fn put(from: &Path, to: &Path) -> Result<(), Failure> {
    match std::fs::hard_link(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(Failure::Exists),
        // A disk without links, like most USB sticks.
        Err(_) if to.exists() => Err(Failure::Exists),
        Err(_) => std::fs::rename(from, to).map_err(|e| Failure::Other(e.to_string())),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A folder with a recording of `seconds` seconds in pieces of 3 s, without
    /// its first `gone` pieces. None without an ffmpeg that can make it.
    pub(crate) fn recording(test: &str, seconds: u32, gone: u32) -> Option<PathBuf> {
        let root = std::env::temp_dir().join(format!("aurora-video-{test}-{}", std::process::id()));
        add(&root, "bg_620_20261227_200000", seconds, gone, "1280x720").then_some(root)
    }

    fn add(root: &Path, id: &str, seconds: u32, gone: u32, size: &str) -> bool {
        let dir = root.join("video").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let made = program().is_some_and(|mut p| {
            p.args(["-f", "lavfi", "-i", &format!("testsrc2=size={size}:rate=60"), "-f", "lavfi", "-i", "sine=frequency=440:sample_rate=48000", "-t", &seconds.to_string()])
                .args(["-c:v", "libx264", "-preset", "ultrafast", "-g", "180", "-keyint_min", "180", "-sc_threshold", "0", "-c:a", "aac", "-f", "dash", "-seg_duration", "3", "session.mpd"])
                .current_dir(&dir)
                .status()
                .is_ok_and(|s| s.success())
        });
        if !made {
            eprintln!("no ffmpeg with libx264: skipped");
            let _ = std::fs::remove_dir_all(root);
            return false;
        }
        for n in 1..=gone {
            for stream in 0..2 {
                std::fs::remove_file(dir.join(format!("chunk-stream{stream}-{n:05}.m4s"))).unwrap();
            }
        }
        true
    }

    fn probe(file: &Path) -> String {
        let out = Command::new("ffprobe").args(["-v", "error", "-show_entries", "stream=codec_name,width,height,r_frame_rate,start_time:format=duration", "-of", "default=nk=1:nw=1"]).arg(file).output().unwrap();
        String::from_utf8_lossy(&out.stdout).lines().collect::<Vec<_>>().join(" ")
    }

    /// The number that testsrc2 paints can't be read here, so the first picture
    /// is compared with the one of the recording at that second.
    fn first_picture(file: &str, dir: &Path, more: &[&str]) -> Vec<u8> {
        program().unwrap().args(more).args(["-i", file, "-frames:v", "1", "-vf", "scale=320:180", "-pix_fmt", "gray", "-f", "rawvideo", "pipe:1"]).current_dir(dir).output().unwrap().stdout
    }

    fn distance(a: &[u8], b: &[u8]) -> f64 {
        assert_eq!((a.len(), b.len()), (320 * 180, 320 * 180));
        a.iter().zip(b).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / a.len() as f64
    }

    #[test]
    fn a_part_becomes_a_file() {
        let Some(root) = recording("export", 11, 1) else { return };
        let r = local::recordings::list(&root).remove(0);
        assert_eq!((r.length(), r.recorded()), (11_000, 8000));
        let go = AtomicBool::new(false);
        let told = Mutex::new(Vec::new());
        let make = |start, end, encode, to: &Path| make(&parts(&r, start, end), encode, to, &go, &|k| told.lock().unwrap().push(k));
        let dir = r.sessions[0].videos[0].dir.clone();
        let picture = |frame: u32| first_picture("concat:init-stream0.m4s|chunk-stream0-00002.m4s", &dir, &["-seek_timestamp", "1", "-ss", &format!("{:.4}", f64::from(frame) / 60.0)]);

        // As it is: from 4 s to 7.5 s, in the middle of two pieces.
        let copy = root.join("a copy, it's: one.mp4");
        make(4000, 7500, None, &copy).unwrap();
        let said = probe(&copy);
        assert!(said.starts_with("h264 1280 720 60/1 0.000000 aac"), "{said}");
        let long: f64 = said.rsplit(' ').next().unwrap().parse().unwrap();
        assert!((3.45..3.7).contains(&long), "{long}");
        let shown = first_picture(copy.to_str().unwrap(), &root, &[]);
        assert!(distance(&shown, &picture(240)) < 1.0, "it shows what was there at 4 s");
        assert!(distance(&shown, &picture(200)) > 1.0, "the measure tells pictures apart");
        assert!(told.lock().unwrap().iter().all(|k| (0.0..=1.0).contains(k)) && !told.lock().unwrap().is_empty());

        // Never over another file, and nothing is left of what failed.
        assert_eq!(make(4000, 7500, None, &copy), Err(Failure::Exists));
        let small = root.join("small.mp4");
        let encode = Encode { size: (853, 480), fps: 30, kbps: 1500, codec: Codec::H264 };
        make(4000, 7500, Some(encode), &small).unwrap();
        assert!(probe(&small).starts_with("h264 852 480 30/1 0.000000 aac"), "{}", probe(&small));
        assert!(distance(&first_picture(small.to_str().unwrap(), &root, &[]), &picture(240)) < 6.0);
        let h265 = root.join("h265.mp4");
        // Not every FFmpeg has an encoder for it. That is said then.
        match make(4000, 5000, Some(Encode { codec: Codec::H265, ..encode }), &h265) {
            Ok(()) => assert!(probe(&h265).starts_with("hevc 852 480 30/1"), "{}", probe(&h265)),
            Err(e) => assert_eq!(e, Failure::NoEncoder(Codec::H265)),
        }
        let _ = std::fs::remove_file(&h265);
        assert_eq!(make(0, 2900, None, &root.join("none.mp4")), Err(Failure::Missing), "these pieces are gone");
        go.store(true, Ordering::Relaxed);
        assert_eq!(make(3000, 11_000, Some(encode), &root.join("none.mp4")), Err(Failure::Cancelled));
        go.store(false, Ordering::Relaxed);
        let left: Vec<_> = std::fs::read_dir(&root).unwrap().flatten().map(|e| e.file_name()).filter(|n| n != "video").collect();
        assert_eq!(left.len(), 2, "{left:?}");

        // What was missing while it ran.
        for n in 2..5 {
            std::fs::remove_file(dir.join(format!("chunk-stream0-{n:05}.m4s"))).unwrap();
        }
        assert_eq!(make(4000, 7500, None, &root.join("none.mp4")), Err(Failure::Missing));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn two_evenings_become_one_file() {
        let Some(root) = recording("evenings", 5, 0) else { return };
        if !add(&root, "bg_620_20261228_200000", 5, 0, "640x360") {
            return;
        }
        let r = local::recordings::list(&root).remove(0);
        let both = parts(&r, 3000, 8000);
        assert_eq!(both.iter().map(|p| (p.from, p.to)).collect::<Vec<_>>(), [(3.0, 5.0), (0.0, 3.0)]);
        assert!(!alike(&both) && alike(&both[..1]));
        let to = root.join("both.mp4");
        make(&both, Some(Encode { size: (640, 360), fps: 60, kbps: 1000, codec: Codec::H264 }), &to, &AtomicBool::new(false), &|_| {}).unwrap();
        let said = probe(&to);
        assert!(said.starts_with("h264 640 360"), "{said}");
        let long: f64 = said.rsplit(' ').next().unwrap().parse().unwrap();
        assert!((4.9..5.2).contains(&long), "{long}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
