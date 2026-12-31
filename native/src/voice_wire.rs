//! Adaptation des événements du moteur au lecteur natif iOS et macOS.
use penelope_companion::voice_wire::{Decoder, Event};
use std::sync::{Arc, Mutex};

#[derive(uniffi::Enum)]
pub enum VoiceEvent {
    Denied,
    Unavailable,
    Ready,
    Select,
    Session { text: String },
    Rate { percent: u16 },
    Generation { id: u64 },
    Partial { text: String },
    Transcript { text: String },
    Answer { text: String },
    Generating,
    Token,
    Fallback,
    Speech,
    Thinking,
    Play { wav: Vec<u8> },
    Done,
    Failed,
    TooLong,
}

impl From<Event> for VoiceEvent {
    fn from(event: Event) -> Self {
        match event {
            Event::Denied => Self::Denied,
            Event::Unavailable => Self::Unavailable,
            Event::Ready => Self::Ready,
            Event::Select => Self::Select,
            Event::Session(text) => Self::Session { text },
            Event::Rate(percent) => Self::Rate { percent },
            Event::Generation(id) => Self::Generation { id },
            Event::Partial(text) => Self::Partial { text },
            Event::Final(text) => Self::Transcript { text },
            Event::Answer(text) => Self::Answer { text },
            Event::Generating => Self::Generating,
            Event::Token => Self::Token,
            Event::Fallback => Self::Fallback,
            Event::Speech => Self::Speech,
            Event::Thinking => Self::Thinking,
            Event::Play(wav) => Self::Play { wav },
            Event::Done => Self::Done,
            Event::Failed => Self::Failed,
            Event::TooLong => Self::TooLong,
        }
    }
}

#[derive(uniffi::Object)]
pub struct VoicePackets {
    decoder: Mutex<Decoder>,
}

#[uniffi::export]
impl VoicePackets {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            decoder: Mutex::default(),
        })
    }

    /// Un résultat absent impose de fermer la session et de jeter le décodeur.
    pub fn feed(&self, chunk: Vec<u8>) -> Option<Vec<VoiceEvent>> {
        let batch = self.decoder.lock().ok()?.feed(&chunk).ok()?;
        Some(batch.into_iter().map(VoiceEvent::from).collect())
    }

    pub fn cut(&self) {
        if let Ok(mut decoder) = self.decoder.lock() {
            decoder.cut()
        }
    }

    pub fn finished(&self) -> Option<Vec<u8>> {
        self.decoder.lock().ok()?.finished()
    }
}
