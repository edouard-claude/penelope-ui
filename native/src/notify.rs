//! Projection typée de la réponse de synchronisation, sans historique du chat.
use penelope_companion::notify::{self, Turn, Watch};

#[derive(uniffi::Record)]
pub struct ChatAction {
    pub op: String,
    pub id: String,
    pub thread: String,
}

#[derive(uniffi::Record)]
pub struct ChatResult {
    pub id: String,
    pub thread: String,
    pub state: String,
    pub host: Option<String>,
    pub has_approval: bool,
    pub text: String,
}

#[derive(uniffi::Record)]
pub struct ChatNotice {
    pub id: String,
    pub thread: String,
    pub status: String,
    pub immediate: bool,
    pub alert: bool,
    pub sound: bool,
}

#[derive(uniffi::Record)]
pub struct ChatStep {
    pub snapshot: Vec<u8>,
    pub pending: Vec<String>,
    pub started: Option<ChatAction>,
    pub notices: Vec<ChatNotice>,
}

#[uniffi::export]
pub fn valid_chat_thread(value: String) -> bool {
    notify::valid_thread(&value)
}

#[uniffi::export]
pub fn advance_chat(
    snapshot: Vec<u8>,
    now: f64,
    action: Option<ChatAction>,
    turns: Vec<ChatResult>,
    visible: Option<String>,
    alerts: bool,
) -> ChatStep {
    let mut watch = Watch::restore(&snapshot, now);
    let started = action.filter(|a| watch.start(&a.op, &a.id, &a.thread, now));
    let notices = turns
        .iter()
        .filter_map(|t| {
            let notice = watch.finish(
                Turn {
                    id: &t.id,
                    thread: &t.thread,
                    state: &t.state,
                    host: t.host.as_deref(),
                    has_approval: t.has_approval,
                    text: &t.text,
                },
                visible.as_deref(),
                alerts,
            )?;
            Some(ChatNotice {
                id: notice.id,
                thread: notice.thread,
                status: notice.status.into(),
                immediate: notice.immediate,
                alert: notice.alert,
                sound: notice.sound,
            })
        })
        .collect();
    let pending: Vec<_> = watch.pending().cloned().collect();
    ChatStep {
        snapshot: serde_json::to_vec(&watch).unwrap_or(snapshot),
        started: started.filter(|a| pending.contains(&a.id)),
        pending,
        notices,
    }
}
