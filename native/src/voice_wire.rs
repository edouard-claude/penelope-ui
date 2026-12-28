//! Adaptation des événements du moteur au lecteur natif iOS et macOS.
use penelope_companion::voice_wire::{Decoder, Event};
use std::sync::{Arc, Mutex};

#[derive(uniffi::Enum)]
pub enum VoiceEvent {
    Denied,
    Unavailable,
    Ready,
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

    pub fn finished(&self) -> Option<Vec<u8>> {
        self.decoder.lock().ok()?.finished()
    }
}
