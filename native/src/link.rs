//! Passage des événements vérifiés vers la machine du compagnon.
use penelope_companion::link::{Action, Link, Signal};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(uniffi::Record)]
pub struct LinkSignal {
    pub phase: Option<String>,
    pub initial: bool,
    pub same_challenge: bool,
    pub same_call: bool,
    pub has_call: bool,
    pub has_sdp: bool,
    pub paired: bool,
    pub pending: bool,
    pub has_peer: bool,
    pub valid_receipt: bool,
}

#[derive(uniffi::Enum)]
pub enum LinkAction {
    Ignore,
    Compare,
    Offer,
    Request,
    Challenge,
    Display,
    Accepted,
    Answer,
}

#[derive(uniffi::Object)]
pub struct LinkDriver(Mutex<Link>);

impl LinkDriver {
    fn state(&self) -> MutexGuard<'_, Link> {
        self.0.lock().unwrap_or_else(|error| error.into_inner())
    }
}

#[uniffi::export]
impl LinkDriver {
    #[uniffi::constructor]
    pub fn new(host: bool, legacy: bool) -> Arc<Self> {
        Arc::new(Self(Mutex::new(Link::new(host, legacy))))
    }
    pub fn start(&self) {
        self.state().start()
    }
    pub fn stop(&self) {
        self.state().stop()
    }
    pub fn active(&self) -> bool {
        self.state().active()
    }
    pub fn connected(&self) -> bool {
        self.state().connected()
    }
    pub fn ready(&self) {
        self.state().ready()
    }
    pub fn reset_peer(&self) -> bool {
        self.state().reset_peer()
    }
    pub fn timed_out(&self) -> bool {
        self.state().timed_out()
    }
    pub fn handover(&self, route: String, satisfied: bool) -> bool {
        self.state().handover(route, satisfied)
    }
    pub fn renew_lease(&self, allowed: bool, paired: bool) -> bool {
        self.state().renew_lease(allowed, paired)
    }
    pub fn credentials_received(&self) {
        self.state().credentials_received()
    }
    pub fn retry_seconds(&self) -> Option<u32> {
        self.state().retry_seconds()
    }
    pub fn read_delay_ms(&self, valid: bool) -> u32 {
        self.state().read_delay_ms(valid)
    }
    pub fn requested(&self) {
        self.state().requested()
    }
    pub fn compared(&self) {
        self.state().compared()
    }
    pub fn accepted(&self) {
        self.state().accepted()
    }
    pub fn heartbeat_seconds(&self) -> u32 {
        Link::HEARTBEAT_SECS
    }
    pub fn negotiation_seconds(&self) -> u32 {
        Link::NEGOTIATION_SECS
    }
    pub fn incoming(&self, msg: LinkSignal) -> LinkAction {
        match self.state().incoming(Signal {
            phase: msg.phase.as_deref(),
            initial: msg.initial,
            same_challenge: msg.same_challenge,
            same_call: msg.same_call,
            has_call: msg.has_call,
            has_sdp: msg.has_sdp,
            paired: msg.paired,
            pending: msg.pending,
            has_peer: msg.has_peer,
            valid_receipt: msg.valid_receipt,
        }) {
            Action::Ignore => LinkAction::Ignore,
            Action::Compare => LinkAction::Compare,
            Action::Offer => LinkAction::Offer,
            Action::Request => LinkAction::Request,
            Action::Challenge => LinkAction::Challenge,
            Action::Display => LinkAction::Display,
            Action::Accepted => LinkAction::Accepted,
            Action::Answer => LinkAction::Answer,
        }
    }
}
