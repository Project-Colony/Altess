//! A voice server in memory, for tests: what one person sends reaches the
//! others of the call, without a network.

use crate::sdp::{Description, LocalOffer};
use crate::transport::{Transport, TransportEvent};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Lose = Box<dyn FnMut(u32, u64) -> bool + Send>;

#[derive(Default)]
struct Inner {
    /// How many connections there have been.
    count: u32,
    links: HashMap<u32, Sender<TransportEvent>>,
    /// Who gets the packets of a stream, and under which number.
    routes: HashMap<u32, Vec<(u32, u32)>>,
    /// How many packets came in for each stream.
    arrived: HashMap<u32, usize>,
    /// Decides by stream and packet number which ones get lost.
    lose: Option<Lose>,
}

/// The server. A clone is the same one.
#[derive(Clone, Default)]
pub struct Exchange(Arc<Mutex<Inner>>);

impl Exchange {
    /// A new connection to it.
    pub fn connect(&self) -> Box<dyn Transport> {
        let mut inner = self.0.lock().unwrap();
        inner.count += 1;
        let ssrc = 1000 + inner.count;
        let (tx, rx) = mpsc::channel();
        inner.links.insert(ssrc, tx);
        Box::new(MemoryTransport { ssrc, rx, exchange: self.clone(), speakers: Vec::new() })
    }

    /// The answer to an offer, and the stream number that the offer names.
    /// `speakers` are the streams that the server has already.
    pub fn answer(&self, offer: &str, speakers: &[u32]) -> (String, u32) {
        let offer = Description::from_json(offer).expect("an offer that can be read");
        let mut text = String::from("a=ice-lite\r\na=ice-ufrag:u\r\na=ice-pwd:p\r\na=fingerprint:sha-256 00\r\na=setup:passive\r\na=rtpmap:111 opus/48000/2\r\n");
        for ssrc in speakers {
            text += &format!("a=ssrc:{ssrc} cname:x\r\n");
        }
        (crate::sdp::wrap("answer", &text), offer.ssrcs[0])
    }

    /// These hear each other, and nobody else from now on.
    pub fn group(&self, ssrcs: &[u32]) {
        let mut inner = self.0.lock().unwrap();
        for from in ssrcs {
            inner.routes.insert(*from, ssrcs.iter().filter(|to| *to != from).map(|to| (*to, *from)).collect());
        }
    }

    /// Sends the packets of a stream back to it, as those of stream `under`.
    pub fn echo(&self, ssrc: u32, under: u32) {
        self.0.lock().unwrap().routes.insert(ssrc, vec![(ssrc, under)]);
    }

    /// Loses the packets for which `lose` is true.
    pub fn lose(&self, lose: impl FnMut(u32, u64) -> bool + Send + 'static) {
        self.0.lock().unwrap().lose = Some(Box::new(lose));
    }

    /// Cuts one connection for good.
    pub fn cut(&self, ssrc: u32) {
        self.0.lock().unwrap().links.remove(&ssrc);
    }

    /// How many packets of a stream arrived.
    pub fn arrived(&self, ssrc: u32) -> usize {
        self.0.lock().unwrap().arrived.get(&ssrc).copied().unwrap_or(0)
    }
}

struct MemoryTransport {
    ssrc: u32,
    rx: Receiver<TransportEvent>,
    exchange: Exchange,
    speakers: Vec<u32>,
}

impl Transport for MemoryTransport {
    fn ssrc(&self) -> u32 {
        self.ssrc
    }

    fn offer(&mut self) -> String {
        LocalOffer { session_id: 1, ufrag: "u".into(), pwd: "p".into(), fingerprint: "sha-256 00".into(), opus_pt: 111, ssrc: self.ssrc }.to_json()
    }

    fn apply_answer(&mut self, answer: &Description) -> Result<(), String> {
        if answer.kind != "answer" {
            return Err(format!("expected an answer, got {}", answer.kind));
        }
        self.expect_speakers(&answer.ssrcs);
        if let Some(tx) = self.exchange.0.lock().unwrap().links.get(&self.ssrc) {
            let _ = tx.send(TransportEvent::Connected);
        }
        Ok(())
    }

    fn expect_speakers(&mut self, ssrcs: &[u32]) {
        self.speakers = ssrcs.to_vec();
    }

    fn send_audio(&mut self, seq: u64, _time: u32, payload: &[u8]) {
        let mut inner = self.exchange.0.lock().unwrap();
        let Inner { links, routes, arrived, lose, .. } = &mut *inner;
        if lose.as_mut().is_some_and(|lose| lose(self.ssrc, seq)) {
            return;
        }
        *arrived.entry(self.ssrc).or_default() += 1;
        for (to, under) in routes.get(&self.ssrc).into_iter().flatten() {
            if let Some(tx) = links.get(to) {
                let _ = tx.send(TransportEvent::Audio { ssrc: *under, seq, payload: payload.to_vec() });
            }
        }
    }

    fn step(&mut self, max_wait: Duration, events: &mut Vec<TransportEvent>) -> Result<(), String> {
        let mut wait = max_wait;
        loop {
            match self.rx.recv_timeout(wait) {
                // A stream that nobody told us about is dropped, as over a network.
                Ok(TransportEvent::Audio { ssrc, .. }) if !self.speakers.contains(&ssrc) => {}
                Ok(e) => events.push(e),
                Err(RecvTimeoutError::Timeout) => return Ok(()),
                Err(RecvTimeoutError::Disconnected) => return Err("the connection was cut".into()),
            }
            wait = Duration::ZERO;
        }
    }
}

impl Drop for MemoryTransport {
    fn drop(&mut self) {
        self.exchange.cut(self.ssrc);
    }
}
