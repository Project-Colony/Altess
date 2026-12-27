//! Voice chat in the demo: it acts out calls and the microphone test, without
//! a network, a microphone or a sound.

use client::Event;
use model::SteamId;
use model::voice::{AudioDevice, Call, CallEnd, CallPhase, CallTarget, MicTest, MicTestOp, Participant, VoiceEvent, VoiceOp, VoiceSettings, VoiceState};

pub struct Voice {
    me: SteamId,
    /// Who is in the voice channels.
    others: Vec<SteamId>,
    state: VoiceState,
    settings: VoiceSettings,
}

impl Voice {
    pub fn new(me: SteamId, others: Vec<SteamId>) -> Self {
        Self { me, others, state: Default::default(), settings: Default::default() }
    }

    fn begin(&mut self, target: CallTarget, others: Vec<SteamId>) {
        let old = self.state.call.take();
        // The first of the others talks, and the second is muted.
        let person = |(i, steam_id)| Participant { steam_id, talking: i == 1, muted: i == 2, ..Default::default() };
        self.state.call = Some(Call {
            target,
            phase: CallPhase::InCall,
            people: std::iter::once(self.me).chain(others).enumerate().map(person).collect(),
            muted: old.as_ref().is_some_and(|c| c.muted),
            deaf: old.is_some_and(|c| c.deaf),
            mic_problem: None,
            speaker_problem: None,
        });
    }

    pub fn answer(&mut self, op: VoiceOp) -> Vec<Event> {
        let mut out = Vec::new();
        match op {
            VoiceOp::CallFriend(f) | VoiceOp::Accept(f) => {
                self.state.incoming.retain(|x| *x != f);
                self.begin(CallTarget::Friend(f), vec![f]);
            }
            VoiceOp::JoinRoom { group, room } => self.begin(CallTarget::Room { group, room }, self.others.clone()),
            VoiceOp::Decline(f) => self.state.incoming.retain(|x| *x != f),
            VoiceOp::Leave => {
                self.state.call = None;
                out.push(VoiceEvent::Ended(CallEnd::Finished));
            }
            VoiceOp::SetMuted(on) => self.state.call.iter_mut().for_each(|c| c.muted = on),
            VoiceOp::SetDeaf(on) => self.state.call.iter_mut().for_each(|c| c.deaf = on),
            VoiceOp::SetPersonVolume(who, volume) => {
                self.settings.set_volume(who, volume);
                out.push(VoiceEvent::Settings(self.settings.clone()));
            }
            VoiceOp::SetSettings(s) => {
                self.settings = s;
                out.push(VoiceEvent::Settings(self.settings.clone()));
            }
            VoiceOp::ListDevices => {
                let d = |id: &str, name: &str| AudioDevice { id: id.into(), name: name.into() };
                out.push(VoiceEvent::Devices { inputs: vec![d("mic1", "Headset Microphone"), d("mic2", "Webcam Microphone")], outputs: vec![d("out1", "Headphones"), d("out2", "Speakers")] });
            }
            VoiceOp::MicTest(op) => {
                let (state, level) = match op {
                    MicTestOp::Record => (MicTest::Recording, 0.21),
                    MicTestOp::StopRecording | MicTestOp::StopPlaying => (MicTest::Recorded, 0.0),
                    MicTestOp::Play => (MicTest::Playing, 0.0),
                    MicTestOp::Cancel => (MicTest::Off, 0.0),
                };
                out.push(VoiceEvent::MicTest { state, level });
            }
        }
        out.push(VoiceEvent::State(self.state.clone()));
        out.into_iter().map(Event::Voice).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_acts_out_a_call() {
        let mut voice = Voice::new(1, vec![2, 3]);
        let mut call = |op| match voice.answer(op).pop() {
            Some(Event::Voice(VoiceEvent::State(s))) => s.call,
            other => panic!("{other:?}"),
        };
        let c = call(VoiceOp::JoinRoom { group: 1, room: 2 }).unwrap();
        assert_eq!((c.phase, c.people.len(), c.people[1].talking), (CallPhase::InCall, 3, true));
        assert!(call(VoiceOp::SetMuted(true)).unwrap().muted);
        assert!(call(VoiceOp::CallFriend(2)).unwrap().muted, "it stays so in the next call");
        assert_eq!(call(VoiceOp::Leave), None);
    }
}
