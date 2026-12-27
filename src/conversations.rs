//! Gestion locale des fils. Le journal partagé reste immuable.
use super::*;

impl State {
    pub(super) fn rename(&mut self, session: &str, title: &str) {
        let Some(t) = self.threads.iter_mut().find(|t| t.session == session) else {
            return;
        };
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 60 || title.chars().any(char::is_control) {
            self.error = "Choisis un titre sur une ligne, de 1 à 60 caractères.".into();
            return;
        }
        t.name = title.into();
        self.link.titles.insert(session.into(), title.into());
        self.save_metadata();
        if self.link.routing {
            // Métadonnée du compagnon, jamais une consigne de chat ni un ordre au Mac.
            self.link.queue.push(serde_json::json!({"op":"note","id":live::id(),"session":"ui-titles-v1","name":session,"value":title}));
            self.link.status = "Envoi…".into();
        }
    }
    fn idle(&self, i: usize) -> bool {
        let d = &self.threads[i];
        d.posts.is_empty()
            && d.draft.trim().is_empty()
            && ["Nouveau fil", "Conversation", ""].contains(&d.name.as_str())
            && !self.link.models.contains_key(&d.session)
            && !self
                .link
                .notes
                .iter()
                .chain(&self.link.queue)
                .any(|e| e["session"] == d.session)
    }
    pub(super) fn fresh(&mut self) {
        if let Some(i) = std::iter::once(self.ti)
            .chain((0..self.threads.len()).rev())
            .find(|&i| self.idle(i))
        {
            self.thread(i);
            return;
        }
        self.threads.push(Thread {
            session: live::id(),
            name: "Nouveau fil".into(),
            draft: String::new(),
            posts: vec![],
        });
        self.thread(self.threads.len() - 1)
    }
    fn pending_send(&self, i: usize) -> bool {
        self.link
            .queue
            .iter()
            .any(|v| v["session"] == self.threads[i].session)
    }
    fn remove_thread(&mut self, i: usize) {
        if i >= self.threads.len() || self.pending_send(i) {
            return;
        }
        let d = self.threads.remove(i);
        self.link.titles.remove(&d.session);
        if !d.posts.is_empty() || d.session == "ui-main" {
            self.link.removed.insert(d.session);
        }
        self.save_metadata();
        let remap = |j: usize| {
            if j == i {
                None
            } else {
                Some(j - usize::from(j > i))
            }
        };
        self.tabs = self.tabs.iter().copied().filter_map(remap).collect();
        for f in self
            .flows
            .iter_mut()
            .chain(&mut self.undo)
            .chain(&mut self.redo)
            .chain(self.runs.iter_mut().map(|r| &mut r.flow))
        {
            f.thread = f.thread.and_then(remap);
        }
        self.modal = None;
        if self.threads.is_empty() {
            self.threads.push(Thread {
                session: live::id(),
                name: "Nouveau fil".into(),
                draft: String::new(),
                posts: vec![],
            });
        }
        self.ti = remap(self.ti).unwrap_or_else(|| self.threads.len() - 1);
        if !self.tabs.contains(&self.ti) {
            self.tabs.push(self.ti)
        }
    }
    #[cfg(feature = "apple-shell")]
    pub(super) fn cleanup_empty(&mut self) {
        let mut keep = if self.idle(self.ti) {
            Some(self.ti)
        } else {
            None
        };
        for i in (0..self.threads.len()).rev() {
            if self.idle(i) {
                if keep.is_none() {
                    keep = Some(i)
                } else if keep != Some(i) && self.threads[i].session != "ui-main" {
                    self.remove_thread(i)
                }
            }
        }
    }
}

#[component]
pub(super) fn ThreadMenu(session: String) -> Element {
    let mut s = store();
    let a = s.read();
    let Some(i) = a.threads.iter().position(|t| t.session == session) else {
        return rsx! {};
    };
    let mut confirm = use_signal(|| false);
    let mut rename = use_signal(|| false);
    let mut title = use_signal(|| a.threads[i].name.clone());
    rsx! {
        h2{class:"cut","{a.threads[i].name}"}
        if confirm(){
            p{"Supprimer ce fil de cet appareil ? Les messages du journal partagé restent sur les autres appareils."}
            div{class:"row",button{onclick:move |_|confirm.set(false),"Annuler"}span{class:"grow"}
                button{class:"danger",disabled:a.pending_send(i),onclick:move |_|s.write().remove_thread(i),"Confirmer la suppression"}}
        }else if rename(){
            input{class:"field",aria_label:"Titre du fil",maxlength:"60",value:"{title}",oninput:move |e|title.set(e.value())}
            button{class:"primary",disabled:title().trim().is_empty(),onclick:move |_|{
                let mut x=s.write();x.thread(i);actions::select(&mut x,"title",title().trim());
            },"Enregistrer"}
        }else{
            button{class:"wide",onclick:move |_|s.write().thread(i),Icon{name:"message-square"}"Ouvrir le fil"}
            button{class:"wide",onclick:move |_|rename.set(true),Icon{name:"pencil"}"Renommer"}
            if !a.threads[i].posts.is_empty(){
                button{class:"wide",onclick:move |_|{
                    let mut x=s.write();x.thread(i);x.modal=Some("tool/context".into());
                },Icon{name:"layers"}"Contexte et actions du fil"}
            }
            button{class:"wide danger",disabled:a.pending_send(i),onclick:move |_|confirm.set(true),Icon{name:"trash-2"}"Supprimer de cet appareil"}
            if a.pending_send(i){small{"Envoi en cours"}}
        }
    }
}
#[test]
fn empty_threads_and_local_removal() {
    let mut s = State::new();
    for _ in 0..10 {
        s.fresh()
    }
    assert_eq!(s.threads.len(), 1);
    s.threads[0].draft = "brouillon".into();
    s.fresh();
    assert_eq!(s.threads.len(), 2);
    s.flows[0].thread = Some(1);
    s.remove_thread(0);
    assert_eq!(s.flows[0].thread, Some(0));
    assert_eq!(s.ti, 0);
    s.receive(
        serde_json::json!({"seq":2,"turns":[{"session":"ui-main","question":"invisible"}]}),
        false,
    );
    assert_eq!(s.threads.len(), 1);
    s.enqueue("test".into());
    s.fresh();
    assert_eq!(s.threads.len(), 2);
}

#[cfg(feature = "desktop")]
fn metadata_path() -> Option<std::path::PathBuf> {
    let home = std::path::PathBuf::from(std::env::var_os("HOME")?);
    Some(
        home.join(if cfg!(target_os = "macos") {
            "Library/Application Support"
        } else {
            ".local/share"
        })
        .join("PenelopeUI/threads.json"),
    )
}
pub(super) fn initial() -> State {
    #[allow(unused_mut)]
    let mut state = State::new();
    #[cfg(feature = "desktop")]
    if let Some(path) = metadata_path()
        && let Ok(bytes) = std::fs::read(path)
        && let Ok((removed, titles)) = serde_json::from_slice(&bytes)
    {
        state.link.removed = removed;
        state.link.titles = titles;
        if state.link.removed.contains("ui-main") {
            state.threads[0].session = live::id();
        }
        if let Some(name) = state.link.titles.get(&state.threads[0].session) {
            state.threads[0].name = name.clone();
        }
    }
    state
}
impl State {
    pub(super) fn save_metadata(&mut self) {
        #[cfg(feature = "desktop")]
        if !cfg!(test) && self.write_metadata().is_err() {
            self.error = "Modification temporaire · stockage local indisponible".into()
        }
    }
    #[cfg(feature = "desktop")]
    fn write_metadata(&self) -> std::io::Result<()> {
        use std::{fs, io::Write};
        let path = metadata_path().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(live::id());
        let mut opts = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.create_new(true).write(true).open(&tmp)?;
        let bytes = serde_json::to_vec(&(&self.link.removed, &self.link.titles))?;
        let result = f.write_all(&bytes).and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}
