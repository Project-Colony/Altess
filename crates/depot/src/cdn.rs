//! Content servers (Steam's CDN). Servers are ranked by the download speed
//! measured on real chunks, and a failing server is skipped automatically.
//!
//! [`Cdn::rank`] only gives a starting order (quickest to answer). While
//! downloading, every chunk's speed updates its server's average, the
//! fastest server takes the requests, and one in eight goes to one of the
//! next ones so a server that got faster (or the first one, slower) is noticed.
//!
//! A cache server on the home network (lancache) goes first for chunks, and for
//! nothing else. It speaks plain HTTP, see [`Cdn::find_cache`].

use crate::{Error, Result};
use reqwest::header::HOST;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Server {
    pub host: String,
    pub https: bool,
    /// Steam's reported load (lower is better).
    pub load: f32,
}

pub struct Cdn {
    http: reqwest::Client,
    /// "https". Only the servers of the tests speak plain HTTP.
    scheme: &'static str,
    /// Servers best-first, with their average download speed in bytes/s
    /// (0 until measured, [`FAILED`] after a failure); reordered as we learn
    /// which are fast.
    servers: Mutex<Vec<(Server, f64)>>,
    requests: AtomicUsize,
    /// The server the player picked. It takes every request, whatever the speed
    /// of the others. Once it has failed it takes none until `picked_again`.
    picked: Option<String>,
    /// When the picked server gets a request again after it has failed.
    picked_again: Mutex<Instant>,
    cache: Option<Cache>,
}

/// A server on the home network that keeps the chunks which another computer
/// there has downloaded.
struct Cache {
    /// Knows no other address than those of the cache.
    http: reqwest::Client,
    /// Failures so far. A good chunk makes up for one of them, and at
    /// [`CACHE_FAILURES`] the cache is given up for good.
    failures: AtomicU32,
    /// It has given a good chunk.
    works: AtomicBool,
}

/// Servers that share the requests while being measured.
const POOL: usize = 4;
/// Maximum number of servers to probe when the initial pool's fastest server is slow.
const MAX_POOL: usize = 12;
/// Speed threshold (2 MB/s) below which we expand probing beyond [`POOL`].
const SLOW_LEADER_BPS: f64 = 2.0 * 1_048_576.0;
/// A picked server that has failed is tried again this often: the player's
/// connection may have been the reason.
const PICKED_RETRY: Duration = Duration::from_secs(30);
/// The speed of a server that has failed: behind those not measured yet.
const FAILED: f64 = -1.0;
/// Downloads smaller than this say more about latency than speed.
const MIN_SAMPLE: usize = 64 << 10;
/// The name that Steam looks up to find a cache. A home network that has one
/// answers with its address. Elsewhere it leads to servers of Valve.
const CACHE_NAME: &str = "lancache.steamcontent.com";
/// A name that no cache keeps anything of.
const STORE_NAME: &str = "store.steampowered.com";
const CACHE_FAILURES: u32 = 4;
/// How long a server may send nothing.
const SILENCE: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 15 });

pub fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
}

/// An address of the home network or of this computer. The range that providers
/// share among their customers (100.64.0.0/10) doesn't count.
fn is_private(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback(),
        IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local() || ip.is_loopback(),
    }
}

fn client() -> reqwest::ClientBuilder {
    reqwest::Client::builder()
        // A cache knows Steam's downloads by this name.
        .user_agent("Valve/Steam HTTP Client 1.0")
        .connect_timeout(Duration::from_secs(5))
        .read_timeout(SILENCE)
        .timeout(Duration::from_secs(60))
        .pool_max_idle_per_host(32)
        // Downloads spread over many connections; HTTP/2 would put them
        // all on one.
        .http1_only()
}

async fn look_up(name: &str) -> Vec<SocketAddr> {
    let answers = tokio::time::timeout(Duration::from_secs(3), tokio::net::lookup_host((name, 80))).await;
    answers.ok().and_then(|a| a.ok()).map(Iterator::collect).unwrap_or_default()
}

/// The addresses of the cache among `answers`, which is what [`CACHE_NAME`] leads
/// to. It is asked over plain HTTP, so all of them have to be private.
///
/// The IPv6 ones count only when there is no other: dnsmasq gives the address
/// that was set for IPv4 and passes the question for IPv6 on, whose answer is
/// Valve's. `store` is what [`STORE_NAME`] leads to. A router that answers every
/// name with its own address is no cache.
fn cache_among(answers: &[SocketAddr], store: &[SocketAddr]) -> Vec<SocketAddr> {
    let (v4, v6): (Vec<SocketAddr>, Vec<_>) = answers.iter().partition(|a| a.ip().to_canonical().is_ipv4());
    let found = if v4.is_empty() { v6 } else { v4 };
    if found.iter().all(|a| is_private(a.ip())) && !found.iter().any(|a| store.contains(a)) {
        return found;
    }
    if answers.iter().any(|a| is_private(a.ip())) {
        tracing::warn!("no cache server is used: {CACHE_NAME} leads to {answers:?}, {STORE_NAME} to {store:?}");
    }
    Vec::new()
}

fn chunk_path(depot: u32, sha: &[u8]) -> String {
    format!("/depot/{depot}/chunk/{}", crate::chunk::hex(sha))
}

/// The body of an answer, if it has no more than `max_bytes`.
async fn body(mut r: reqwest::Response, max_bytes: usize) -> Result<Vec<u8>> {
    let too_long = || Error::Format(format!("CDN response exceeds {max_bytes} byte limit"));
    if r.content_length().is_some_and(|n| n > max_bytes as u64) {
        return Err(too_long());
    }
    let mut buf = Vec::with_capacity(r.content_length().unwrap_or(0) as usize);
    while let Some(chunk) = r.chunk().await? {
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(too_long());
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf)
}

impl Cdn {
    pub fn new(servers: Vec<Server>) -> Self {
        let http = client().https_only(true).build().expect("http client");
        let mut s: Vec<(Server, f64)> = servers
            .into_iter()
            .filter(|s| s.https && valid_host(&s.host))
            .map(|s| (s, 0.0))
            .collect();
        s.sort_by(|a, b| a.0.load.total_cmp(&b.0.load));
        Self { http, scheme: "https", servers: Mutex::new(s), requests: AtomicUsize::new(0), picked: None, picked_again: Mutex::new(Instant::now()), cache: None }
    }

    /// Use `host`, the server the player picked, before the others (they stay
    /// as fallbacks).
    pub fn prefer(mut self, host: &str) -> Self {
        if valid_host(host) {
            let servers = self.servers.get_mut().unwrap();
            servers.retain(|s| s.0.host != host);
            servers.insert(0, (Server { host: host.to_string(), https: true, load: 0.0 }, 0.0));
            self.picked = Some(host.to_string());
        }
        self
    }

    /// Use the cache server of the home network, if it has one, as Steam's
    /// client does.
    pub async fn find_cache(self) -> Self {
        let (answers, store) = tokio::join!(look_up(CACHE_NAME), look_up(STORE_NAME));
        self.with_cache(&cache_among(&answers, &store))
    }

    /// `addrs` comes from [`cache_among`]. The name isn't looked up again, so
    /// later answers can't lead anywhere else.
    pub(crate) fn with_cache(mut self, addrs: &[SocketAddr]) -> Self {
        if !addrs.is_empty() {
            tracing::info!("cache server on the home network: {addrs:?}");
            // Neither a proxy nor a redirect may lead out of the network.
            let http = client().no_proxy().redirect(reqwest::redirect::Policy::none()).resolve_to_addrs(CACHE_NAME, addrs).build().expect("http client");
            self.cache = Some(Cache { http, failures: AtomicU32::new(0), works: AtomicBool::new(false) });
        }
        self
    }

    /// Asks the servers of the tests, which have no certificate.
    #[cfg(test)]
    pub(crate) fn plain(hosts: &[&str]) -> Self {
        let http = client().no_proxy().build().unwrap();
        let servers = hosts.iter().map(|h| Server { host: h.to_string(), https: true, load: 0.0 }).collect();
        Self { http, scheme: "http", ..Self::new(servers) }
    }

    fn is_picked(&self, server: &Server) -> bool {
        self.picked.as_ref() == Some(&server.host)
    }

    pub fn server_count(&self) -> usize {
        self.servers.lock().unwrap().len()
    }

    /// Starting order: the one the player picked, then the servers that answer
    /// a tiny request quickest (Steam just takes the directory's order).
    /// Download speed takes over once chunks arrive (see [`Cdn::record`]).
    pub async fn rank(&self) {
        let list: Vec<Server> = self.servers.lock().unwrap().iter().take(8).map(|s| s.0.clone()).collect();
        let mut timed: Vec<(Server, f64)> = futures_util::future::join_all(list.into_iter().map(|s| {
            let http = self.http.clone();
            async move {
                let url = format!("{}://{}/", self.scheme, s.host);
                let start = Instant::now();
                let answered = matches!(tokio::time::timeout(Duration::from_secs(3), http.head(&url).send()).await, Ok(Ok(_)));
                let ms = if answered { start.elapsed().as_secs_f64() * 1000.0 } else { f64::INFINITY };
                (s, ms)
            }
        }))
        .await;
        if !timed.is_empty() {
            let first = |t: &(Server, f64)| self.is_picked(&t.0) && t.1.is_finite();
            timed.sort_by(|a, b| first(b).cmp(&first(a)).then(a.1.total_cmp(&b.1)));
            let silent = timed.iter().find(|t| self.is_picked(&t.0) && t.1.is_infinite()).map(|t| t.0.host.clone());
            tracing::info!("first content server: {} ({:.0} ms)", timed[0].0.host, timed[0].1);
            let mut servers = self.servers.lock().unwrap();
            let rest: Vec<(Server, f64)> = servers.drain(..).filter(|s| !timed.iter().any(|t| t.0.host == s.0.host)).collect();
            // Only an order: speeds start unmeasured.
            servers.extend(timed.into_iter().map(|(s, _)| (s, 0.0)));
            servers.extend(rest);
            drop(servers);
            if let Some(host) = silent {
                self.demote(&host);
            }
        }
    }

    fn pick(&self, attempt: usize) -> Result<Server> {
        let n = self.requests.fetch_add(1, Ordering::Relaxed);
        let servers = self.servers.lock().unwrap();
        if servers.is_empty() {
            return Err(Error::NoServers);
        }
        let (picked, others): (Vec<_>, Vec<_>) = servers.iter().partition(|s| self.is_picked(&s.0));
        if let Some((server, speed)) = picked.first().filter(|_| attempt == 0) {
            let mut again = self.picked_again.lock().unwrap();
            if *speed != FAILED || Instant::now() >= *again {
                *again = Instant::now() + PICKED_RETRY;
                return Ok(server.clone());
            }
        }
        // Its failure costs 15 seconds, so it isn't asked for its speed either.
        let servers = if others.is_empty() { picked } else { others };
        if attempt > 0 {
            return Ok(servers[attempt % servers.len()].0.clone());
        }
        let base_pool = servers.len().min(POOL);
        let pool = if servers[..base_pool].iter().all(|s| s.1 != 0.0) && servers[0].1 < SLOW_LEADER_BPS {
            servers.len().min(MAX_POOL)
        } else {
            base_pool
        };
        // Spread requests over unmeasured servers in the active pool so already-measured
        // slow servers aren't re-hit while unmeasured candidates remain.
        let unmeasured: Vec<usize> =
            servers[..pool].iter().enumerate().filter_map(|(i, s)| (s.1 == 0.0).then_some(i)).collect();
        if !unmeasured.is_empty() {
            return Ok(servers[unmeasured[n % unmeasured.len()]].0.clone());
        }
        // All servers in the active pool are measured: send 1 in 8 requests to a
        // non-leader server so speed changes are noticed.
        if pool > 1 && n % 8 == 0 {
            return Ok(servers[1 + ((n / 8) % (pool - 1))].0.clone());
        }
        Ok(servers[0].0.clone())
    }

    /// A download of `bytes` from `host` took `took`: update its average
    /// speed and keep the list fastest first.
    fn record(&self, host: &str, bytes: usize, took: Duration) {
        let mut servers = self.servers.lock().unwrap();
        let Some(s) = servers.iter_mut().find(|s| s.0.host == host) else { return };
        // The picked server takes the requests again as soon as it works.
        if s.1 == FAILED && self.is_picked(&s.0) {
            s.1 = 0.0;
        }
        if bytes < MIN_SAMPLE {
            return;
        }
        let speed = bytes as f64 / took.as_secs_f64().max(0.001);
        s.1 = if s.1 == 0.0 { speed } else { s.1 * 0.8 + speed * 0.2 };
        let leader = servers[0].0.host.clone();
        // Stable: unmeasured servers keep their place after the measured ones.
        servers.sort_by(|a, b| b.1.total_cmp(&a.1));
        if servers[0].0.host != leader {
            tracing::info!("fastest content server now {} ({:.1} MB/s)", servers[0].0.host, servers[0].1 / 1_048_576.0);
        }
    }

    fn demote(&self, host: &str) {
        let mut servers = self.servers.lock().unwrap();
        if let Some(i) = servers.iter().position(|s| s.0.host == host) {
            let mut s = servers.remove(i);
            if self.is_picked(&s.0) {
                *self.picked_again.lock().unwrap() = Instant::now() + PICKED_RETRY;
            }
            // Speed sorting keeps it last.
            s.1 = FAILED;
            servers.push(s);
        }
    }

const MAX_MANIFEST_BYTES: usize = 64 * 1024 * 1024;
const MAX_CHUNK_BYTES: usize = 32 * 1024 * 1024;

    async fn get(&self, path: &str, max_bytes: usize) -> Result<Vec<u8>> {
        let mut last = None;
        for attempt in 0..5 {
            let s = self.pick(attempt)?;
            let url = format!("{}://{}{}", self.scheme, s.host, path);
            let start = Instant::now();
            let answer = async { body(self.http.get(&url).send().await?.error_for_status()?, max_bytes).await };
            match answer.await {
                Ok(buf) => {
                    self.record(&s.host, buf.len(), start.elapsed());
                    return Ok(buf);
                }
                Err(Error::Http(e)) => {
                    // Some servers only have some games, so a refusal by the
                    // picked one is not the last word.
                    if matches!(e.status().map(|s| s.as_u16()), Some(401 | 403)) && !self.is_picked(&s) {
                        return Err(Error::Http(e));
                    }
                    last = Some(e);
                }
                Err(e) => return Err(e),
            }
            self.demote(&s.host);
            tokio::time::sleep(Duration::from_millis(250 * (attempt as u64 + 1))).await;
        }
        Err(last.map(Error::Http).unwrap_or(Error::NoServers))
    }

    pub async fn manifest(&self, depot: u32, gid: u64, request_code: u64) -> Result<Vec<u8>> {
        let path = if request_code > 0 {
            format!("/depot/{depot}/manifest/{gid}/5/{request_code}")
        } else {
            format!("/depot/{depot}/manifest/{gid}/5")
        };
        self.get(&path, Self::MAX_MANIFEST_BYTES).await
    }

    pub async fn chunk(&self, depot: u32, sha: &[u8]) -> Result<Vec<u8>> {
        self.get(&chunk_path(depot, sha), Self::MAX_CHUNK_BYTES).await
    }

    /// A chunk from the cache on the home network. `None` without one, once it
    /// is given up, or when it doesn't give the chunk. Whatever machine that is
    /// may send anything: the caller checks the chunk and tells
    /// [`Cdn::judge_cache`].
    pub(crate) async fn cached_chunk(&self, depot: u32, sha: &[u8]) -> Option<Vec<u8>> {
        let cache = self.cache.as_ref().filter(|c| c.failures.load(Ordering::Relaxed) < CACHE_FAILURES)?;
        // Where the cache gets a chunk that it doesn't have.
        let host = self.pick(0).ok()?.host;
        let request = cache.http.get(format!("http://{CACHE_NAME}{}", chunk_path(depot, sha))).header(HOST, host);
        let answer = async { body(request.send().await?.error_for_status()?, Self::MAX_CHUNK_BYTES).await };
        match answer.await {
            Ok(raw) => Some(raw),
            Err(e) => {
                tracing::debug!("no chunk from the cache server: {e}");
                self.judge_cache(false);
                None
            }
        }
    }

    /// The cache gave a chunk that was right, or it failed.
    pub(crate) fn judge_cache(&self, good: bool) {
        let Some(cache) = &self.cache else { return };
        let count = |n: u32| (n < CACHE_FAILURES).then(|| if good { n.saturating_sub(1) } else { n + 1 });
        let before = cache.failures.try_update(Ordering::Relaxed, Ordering::Relaxed, count);
        if good {
            cache.works.store(true, Ordering::Relaxed);
        } else if before == Ok(CACHE_FAILURES - 1) {
            tracing::warn!("the cache server on the home network failed too often, going on without it");
        }
    }

    /// Whether chunks come from the cache on the home network.
    pub(crate) fn uses_cache(&self) -> bool {
        self.cache.as_ref().is_some_and(|c| c.works.load(Ordering::Relaxed) && c.failures.load(Ordering::Relaxed) < CACHE_FAILURES)
    }
}

/// A content server on this computer for the tests.
#[cfg(test)]
pub(crate) mod local {
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[derive(Clone, Copy)]
    pub enum Answer {
        Chunk,
        Slow,
        /// The connection ends without an answer, as when the network is cut.
        HangUp,
        /// The connection stays open and nothing comes.
        Silent,
        /// It ends in the middle of the chunk.
        Half,
        Status(u16),
        /// A 403 that takes 100 ms.
        LateRefusal,
        WrongData,
        /// Says that more follows than any chunk has.
        TooLong,
        /// Doesn't say it, and goes on sending.
        Endless,
        /// To this port of the same computer.
        Redirect(u16),
    }

    #[derive(Clone)]
    pub struct Local {
        pub host: String,
        answer: Arc<Mutex<Answer>>,
        chunks: Arc<Mutex<HashMap<String, Vec<u8>>>>,
        /// The requests as they came.
        asked: Arc<Mutex<Vec<String>>>,
    }

    impl Local {
        pub fn start() -> Local {
            Local::with(Default::default())
        }

        /// Another server that has the same chunks.
        pub fn twin(&self) -> Local {
            Local::with(self.chunks.clone())
        }

        fn with(chunks: Arc<Mutex<HashMap<String, Vec<u8>>>>) -> Local {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let local = Local {
                host: listener.local_addr().unwrap().to_string(),
                answer: Arc::new(Mutex::new(Answer::Chunk)),
                chunks,
                asked: Default::default(),
            };
            let server = local.clone();
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let server = server.clone();
                    std::thread::spawn(move || server.reply(stream));
                }
            });
            local
        }

        pub fn serve(&self, sha: &[u8], body: Vec<u8>) {
            self.chunks.lock().unwrap().insert(crate::chunk::hex(sha), body);
        }

        pub fn set(&self, answer: Answer) {
            *self.answer.lock().unwrap() = answer;
        }

        /// How many chunks it was asked for, those it didn't give included.
        pub fn asked(&self) -> usize {
            self.asked.lock().unwrap().len()
        }

        pub fn asked_for(&self, sha: &[u8]) -> usize {
            let end = format!("/{} HTTP/1.1", crate::chunk::hex(sha));
            self.asked.lock().unwrap().iter().filter(|r| r.lines().next().is_some_and(|l| l.ends_with(&end))).count()
        }

        pub fn requests(&self) -> Vec<String> {
            self.asked.lock().unwrap().clone()
        }

        pub fn addr(&self) -> std::net::SocketAddr {
            self.host.parse().unwrap()
        }

        fn reply(&self, mut stream: TcpStream) -> Option<()> {
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).ok()?;
                request.push(byte[0]);
            }
            let request = String::from_utf8(request).ok()?;
            let sha = request.split_whitespace().nth(1)?.rsplit('/').next()?.to_string();
            let answer = *self.answer.lock().unwrap();
            let mut body = Vec::new();
            let mut left = 0;
            let mut status = 200;
            if request.starts_with("GET ") {
                self.asked.lock().unwrap().push(request.clone());
                match answer {
                    Answer::HangUp | Answer::Silent => {}
                    Answer::Status(code) => status = code,
                    Answer::LateRefusal => status = 403,
                    Answer::WrongData => body = b"not this chunk".to_vec(),
                    Answer::TooLong => left = 33 << 20,
                    Answer::Endless => {}
                    Answer::Redirect(_) => status = 302,
                    Answer::Slow | Answer::Chunk | Answer::Half => match self.chunks.lock().unwrap().get(&sha) {
                        Some(chunk) => body = chunk.clone(),
                        None => status = 404,
                    },
                }
                if matches!(answer, Answer::Half) {
                    left = body.len() / 2;
                    body.truncate(body.len() - left);
                }
            }
            match answer {
                Answer::HangUp if request.starts_with("GET ") => return None,
                Answer::Silent => std::thread::sleep(Duration::from_secs(60)),
                Answer::Slow => std::thread::sleep(Duration::from_millis(50)),
                Answer::LateRefusal => std::thread::sleep(Duration::from_millis(100)),
                Answer::Endless => {
                    write!(stream, "HTTP/1.1 200 X\r\nConnection: close\r\n\r\n").ok()?;
                    while stream.write_all(&[0; 64 << 10]).is_ok() {}
                    return None;
                }
                Answer::Redirect(port) => write!(stream, "HTTP/1.1 302 X\r\nLocation: http://127.0.0.1:{port}/{sha}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").ok()?,
                _ => {}
            }
            write!(stream, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len() + left).ok()?;
            stream.write_all(&body).ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::local::{Answer, Local};
    use super::*;

    fn cdn(hosts: &[&str]) -> Cdn {
        Cdn::new(hosts.iter().map(|h| Server { host: h.to_string(), https: true, load: 0.0 }).collect())
    }

    #[test]
    fn fastest_measured_server_takes_the_requests() {
        let c = cdn(&["a", "b", "c"]);
        // Until all are measured, requests spread over the pool.
        let first: Vec<String> = (0..3).map(|_| c.pick(0).unwrap().host).collect();
        assert_eq!(first, ["a", "b", "c"]);
        c.record("a", 1 << 20, Duration::from_millis(500)); // 2 MB/s
        c.record("b", 1 << 20, Duration::from_millis(50)); // 20 MB/s
        c.record("c", 1 << 20, Duration::from_millis(200)); // 5 MB/s
        let picks: Vec<String> = (0..16).map(|_| c.pick(0).unwrap().host).collect();
        assert!(picks.iter().filter(|h| *h == "b").count() >= 13, "{picks:?}");
        // Too small to say anything about speed.
        c.record("a", 1000, Duration::from_micros(1));
        assert_eq!(c.servers.lock().unwrap()[0].0.host, "b");
        // A failing server goes last even though it was fast.
        c.demote("b");
        assert_eq!(c.servers.lock().unwrap().last().unwrap().0.host, "b");
        c.record("c", 1 << 20, Duration::from_millis(200));
        assert_ne!(c.servers.lock().unwrap()[0].0.host, "b");
    }

    #[test]
    fn filters_out_plaintext_http_servers() {
        let c = Cdn::new(vec![
            Server { host: "plain.example.com".into(), https: false, load: 0.0 },
            Server { host: "tls.example.com".into(), https: true, load: 50.0 },
        ]);
        assert_eq!(c.server_count(), 1);
        assert_eq!(c.pick(0).unwrap().host, "tls.example.com");

        let only_http = Cdn::new(vec![Server { host: "plain.example.com".into(), https: false, load: 0.0 }]);
        assert_eq!(only_http.server_count(), 0);
        assert!(matches!(only_http.pick(0), Err(Error::NoServers)));
    }

    #[test]
    fn a_faster_server_doesnt_replace_the_picked_one_but_a_failure_does() {
        let c = cdn(&["a", "b", "c"]).prefer("c");
        assert_eq!(c.server_count(), 3);
        c.record("c", 1 << 20, Duration::from_secs(1));
        c.record("a", 50 << 20, Duration::from_secs(1));
        assert!((0..16).all(|_| c.pick(0).unwrap().host == "c"));
        c.demote("c");
        assert!((0..16).all(|_| c.pick(0).unwrap().host != "c"));
        c.record("b", 1 << 20, Duration::from_secs(1));
        assert_eq!(c.servers.lock().unwrap()[0].0.host, "a");
        // After a while one request tries it again, and it stays if it works.
        *c.picked_again.lock().unwrap() = Instant::now();
        assert_eq!([0; 3].map(|_| c.pick(0).unwrap().host), ["c", "a", "a"]);
        c.record("c", 1 << 20, Duration::from_secs(1));
        assert!((0..16).all(|_| c.pick(0).unwrap().host == "c"));
        // Also with a chunk too small to say anything about its speed.
        c.demote("c");
        *c.picked_again.lock().unwrap() = Instant::now();
        assert_eq!(c.pick(0).unwrap().host, "c");
        c.record("c", 1000, Duration::from_millis(1));
        assert!((0..16).all(|_| c.pick(0).unwrap().host == "c"));
        // An address that isn't one is no choice.
        assert_eq!(cdn(&["a"]).prefer("evil.com/x").pick(0).unwrap().host, "a");
    }

    #[test]
    fn a_picked_server_that_failed_waits_for_its_turn() {
        let c = cdn(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"]).prefer("dead");
        c.demote("dead");
        for request in 0..2400 {
            let host = c.pick(0).unwrap().host;
            assert_ne!(host, "dead", "request {request}");
            c.record(&host, 1 << 20, Duration::from_millis(100));
        }
        // Nor when the others fail as well, or for a second attempt.
        let c = cdn(&["a", "b"]).prefer("dead");
        c.demote("dead");
        c.record("a", 1 << 20, Duration::from_millis(100));
        c.demote("a");
        c.demote("b");
        assert!((0..16).all(|n| c.pick(n % 5).unwrap().host != "dead"));
        // Unless there is no other.
        let c = cdn(&[]).prefer("dead");
        c.demote("dead");
        assert_eq!(c.pick(0).unwrap().host, "dead");
    }

    #[tokio::test]
    async fn a_picked_server_that_never_answers_holds_up_one_request() {
        let (near, picked) = (Local::start(), Local::start());
        near.serve(&[9; 20], vec![7; MIN_SAMPLE]);
        picked.set(Answer::Silent);
        let new = || Cdn::plain(&[&near.host]).prefer(&picked.host);
        let c = new();
        for _ in 0..10 {
            c.chunk(1, &[9; 20]).await.unwrap();
        }
        assert_eq!((near.asked(), picked.asked()), (10, 1));
        // Asked for its speed first, it doesn't even get that one.
        let c = new();
        c.rank().await;
        for _ in 0..10 {
            c.chunk(1, &[9; 20]).await.unwrap();
        }
        assert_eq!((near.asked(), picked.asked()), (20, 1));
    }

    #[tokio::test]
    async fn the_picked_server_gets_the_requests_until_it_fails() {
        let chunk = vec![7u8; MIN_SAMPLE];
        let (near, far, picked) = (Local::start(), Local::start(), Local::start());
        for s in [&near, &far, &picked] {
            s.serve(&[9; 20], chunk.clone());
        }
        picked.set(Answer::Slow);
        let c = Cdn::plain(&[&near.host, &far.host]).prefer(&picked.host);
        c.rank().await;
        for _ in 0..10 {
            assert_eq!(c.chunk(1, &[9; 20]).await.unwrap(), chunk);
        }
        assert_eq!((near.asked() + far.asked(), picked.asked()), (0, 10));
        // The others take over.
        picked.set(Answer::HangUp);
        for _ in 0..10 {
            assert_eq!(c.chunk(1, &[9; 20]).await.unwrap(), chunk);
        }
        assert_eq!((near.asked() + far.asked(), picked.asked()), (10, 11));
    }

    #[tokio::test]
    async fn a_refusal_counts_unless_only_the_picked_server_refuses() {
        let (near, picked) = (Local::start(), Local::start());
        near.serve(&[9; 20], b"chunk".to_vec());
        picked.set(Answer::Status(403));
        let c = Cdn::plain(&[&near.host]).prefer(&picked.host);
        assert_eq!(c.chunk(1, &[9; 20]).await.unwrap(), b"chunk");
        near.set(Answer::Status(403));
        assert!(c.chunk(1, &[9; 20]).await.is_err());
        assert_eq!((near.asked(), picked.asked()), (2, 1), "the second refusal is the last request");
    }

    #[test]
    fn a_cache_counts_only_when_its_addresses_are_private() {
        let addrs = |ips: &[&str]| -> Vec<SocketAddr> { ips.iter().map(|ip| SocketAddr::new(ip.parse().unwrap(), 80)).collect() };
        let found = |answers: &[&str]| cache_among(&addrs(answers), &addrs(&["23.1.2.3"]));
        for ip in ["10.0.0.1", "172.16.0.1", "172.31.255.255", "192.168.1.30", "127.0.0.1", "::ffff:10.0.0.1"] {
            assert_eq!(found(&[ip]), addrs(&[ip]));
            assert_eq!(found(&["192.168.1.20", ip]), addrs(&["192.168.1.20", ip]));
        }
        for ip in ["::1", "fd12:3456::1", "fe80::1"] {
            assert_eq!(found(&[ip, "fd12::2"]), addrs(&[ip, "fd12::2"]));
        }
        for ip in ["1.1.1.1", "172.15.0.1", "172.32.0.1", "192.169.0.1", "100.64.0.1", "169.254.1.1", "198.18.0.1", "0.0.0.0", "::ffff:1.1.1.1"] {
            assert_eq!(found(&[ip]), []);
            assert_eq!(found(&["10.0.0.1", ip]), []);
            assert_eq!(found(&[ip, "10.0.0.1"]), []);
        }
        for ip in ["::", "2606:4700::1", "64:ff9b::a00:1"] {
            assert_eq!(found(&[ip]), []);
            assert_eq!(found(&["fd12::2", ip]), []);
            // dnsmasq passes the question for IPv6 on. That address is not asked.
            assert_eq!(found(&[ip, "192.168.1.20"]), addrs(&["192.168.1.20"]));
        }
        assert_eq!(found(&["1.1.1.1", "fd12::2"]), []);
        assert_eq!(found(&[]), []);
        // A router that answers every name with its own address.
        assert_eq!(cache_among(&addrs(&["10.0.0.1"]), &addrs(&["10.0.0.1"])), []);
        // The store's name leads nowhere, for example without a connection.
        assert_eq!(cache_among(&addrs(&["10.0.0.1"]), &[]), addrs(&["10.0.0.1"]));
    }

    #[tokio::test]
    async fn the_cache_is_told_which_server_has_the_chunk() {
        let cache = Local::start();
        cache.serve(&[9; 20], b"chunk".to_vec());
        // This server has no address, so it can't be asked itself.
        let c = cdn(&["cache1.invalid"]).with_cache(&[cache.addr()]);
        assert_eq!(c.cached_chunk(7, &[9; 20]).await.unwrap(), b"chunk");
        let request = cache.requests()[0].to_lowercase();
        assert!(request.starts_with(&format!("get /depot/7/chunk/{} http/1.1\r\n", "09".repeat(20))), "{request}");
        assert!(request.contains("\r\nhost: cache1.invalid\r\n") && request.matches("host:").count() == 1, "{request}");
        assert!(request.contains("\r\nuser-agent: valve/steam http client 1.0\r\n"), "{request}");
        // The one that the player picked, if there is one.
        let c = cdn(&["cache1.invalid"]).prefer("cache2.invalid").with_cache(&[cache.addr()]);
        c.cached_chunk(7, &[9; 20]).await.unwrap();
        assert!(cache.requests()[1].to_lowercase().contains("\r\nhost: cache2.invalid\r\n"));
    }

    #[tokio::test]
    async fn only_chunks_are_asked_from_the_cache() {
        let server = Local::start();
        server.serve(&[0x33], b"manifest".to_vec());
        let cache = server.twin();
        let c = Cdn::plain(&[&server.host]).with_cache(&[cache.addr()]);
        c.rank().await;
        assert_eq!(c.manifest(1, 2, 33).await.unwrap(), b"manifest");
        assert_eq!((server.asked(), cache.asked()), (1, 0));
    }

    #[tokio::test]
    async fn a_cache_that_fails_is_given_up() {
        for answer in [Answer::TooLong, Answer::Endless, Answer::HangUp, Answer::Half, Answer::Status(404), Answer::Status(502)] {
            let cache = Local::start();
            cache.serve(&[9; 20], b"chunk".to_vec());
            cache.set(answer);
            let c = cdn(&["cache1.invalid"]).with_cache(&[cache.addr()]);
            for _ in 0..10 {
                assert!(c.cached_chunk(1, &[9; 20]).await.is_none());
            }
            assert_eq!(cache.asked(), CACHE_FAILURES as usize);
            // For good, also when it is well again.
            cache.set(Answer::Chunk);
            assert!(c.cached_chunk(1, &[9; 20]).await.is_none());
        }
        // Nobody listens there any more.
        let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let c = cdn(&["cache1.invalid"]).with_cache(&[gone]);
        assert!(c.cached_chunk(1, &[9; 20]).await.is_none());
    }

    #[tokio::test]
    async fn a_cache_leads_nowhere_else() {
        let (cache, other) = (Local::start(), Local::start());
        other.serve(&[9; 20], b"chunk".to_vec());
        cache.set(Answer::Redirect(other.addr().port()));
        let c = cdn(&["cache1.invalid"]).with_cache(&[cache.addr()]);
        assert_eq!(c.cached_chunk(1, &[9; 20]).await.unwrap_or_default(), b"");
        assert_eq!((cache.asked(), other.asked()), (1, 0));
    }

    #[test]
    fn good_chunks_make_up_for_failures_of_the_cache() {
        let c = cdn(&["a"]).with_cache(&["10.0.0.1:80".parse().unwrap()]);
        assert!(!c.uses_cache(), "it hasn't given anything yet");
        for _ in 0..100 {
            c.judge_cache(false);
            c.judge_cache(true);
        }
        assert!(c.uses_cache());
        for _ in 0..CACHE_FAILURES {
            assert!(c.uses_cache());
            c.judge_cache(false);
        }
        assert!(!c.uses_cache());
        c.judge_cache(true);
        assert!(!c.uses_cache());
    }

    #[test]
    fn unmeasured_only_probing_skips_already_measured_server() {
        let c = cdn(&["a", "b", "c", "d"]);
        c.record("a", 1 << 20, Duration::from_secs(2)); // 0.5 MB/s
        let picks: Vec<String> = (0..6).map(|_| c.pick(0).unwrap().host).collect();
        assert!(!picks.iter().any(|h| h == "a"), "{picks:?}");
        assert_eq!(picks, ["b", "c", "d", "b", "c", "d"]);
    }

    #[test]
    fn reprobe_hits_non_leader_servers() {
        let c = cdn(&["a", "b", "c", "d"]);
        c.record("a", 10 << 20, Duration::from_secs(1));
        c.record("b", 5 << 20, Duration::from_secs(1));
        c.record("c", 4 << 20, Duration::from_secs(1));
        c.record("d", 3 << 20, Duration::from_secs(1));
        let picks: Vec<String> = (0..24).map(|_| c.pick(0).unwrap().host).collect();
        assert_eq!(picks[0], "b");
        assert_eq!(picks[8], "c");
        assert_eq!(picks[16], "d");
        assert_eq!(picks.iter().filter(|h| *h == "a").count(), 21);
    }

    #[test]
    fn slow_leader_expands_pool_beyond_initial_four() {
        let c = cdn(&["a", "b", "c", "d", "e", "f"]);
        c.record("a", 1 << 20, Duration::from_secs(1));
        c.record("b", 800 << 10, Duration::from_secs(1));
        c.record("c", 600 << 10, Duration::from_secs(1));
        c.record("d", 400 << 10, Duration::from_secs(1));
        let picks: Vec<String> = (0..4).map(|_| c.pick(0).unwrap().host).collect();
        assert_eq!(picks, ["e", "f", "e", "f"]);

        // Once a fast server is found, pool collapses back to the initial 4.
        c.record("e", 10 << 20, Duration::from_secs(1));
        let after: Vec<String> = (0..16).map(|_| c.pick(0).unwrap().host).collect();
        assert!(!after.iter().any(|h| h == "f"), "{after:?}");
        assert!(after.iter().filter(|h| *h == "e").count() >= 13, "{after:?}");
    }

    #[test]
    fn fast_leader_stays_within_initial_pool() {
        let c = cdn(&["a", "b", "c", "d", "e", "f"]);
        c.record("a", 4 << 20, Duration::from_secs(1));
        c.record("b", 1 << 20, Duration::from_secs(1));
        c.record("c", 1 << 20, Duration::from_secs(1));
        c.record("d", 1 << 20, Duration::from_secs(1));
        let picks: Vec<String> = (0..32).map(|_| c.pick(0).unwrap().host).collect();
        assert!(!picks.iter().any(|h| h == "e" || h == "f"), "{picks:?}");
        assert_eq!(picks.iter().filter(|h| *h == "a").count(), 28);
    }

    #[test]
    fn retry_attempts_reach_beyond_initial_pool() {
        let c = cdn(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(c.pick(1).unwrap().host, "b");
        assert_eq!(c.pick(4).unwrap().host, "e");
        assert_eq!(c.pick(5).unwrap().host, "f");
        assert_eq!(c.pick(6).unwrap().host, "a");
    }
}
