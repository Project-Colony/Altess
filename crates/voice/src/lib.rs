//! Steam voice chat.
//!
//! Nobody connects to anybody else directly: every person, on any client,
//! has one encrypted audio connection to a Valve voice server, and that
//! server passes the audio around.
//!
//! - [`sdp`]: the text the two sides swap to set the connection up (through
//!   the normal Steam connection).
//! - [`transport`]: what the rest needs of that connection. There is no real
//!   one yet, only the one in memory of [`exchange`], for tests.
//! - [`codec`]: Opus, the voice format Steam uses.
//! - [`mix`]: evens out each person's packets and mixes them together.
//! - [`audio`]: microphones and speakers.
//! - [`engine`]: runs all of it during a call.
//! - [`ring`]: the sound while a call waits to be picked up.

pub mod audio;
pub mod codec;
pub mod engine;
#[doc(hidden)]
pub mod exchange;
pub mod mix;
pub mod ring;
pub mod sdp;
pub mod transport;

pub use engine::{Engine, EngineConfig, EngineEvent};
pub use sdp::Description;
pub use transport::{Transport, TransportEvent};
