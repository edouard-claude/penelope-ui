//! Gestion locale des fils. Le journal partagé reste immuable.
use super::*;

impl State {
    pub(super) fn rename(&mut self, session: &str, title: &str) {
        if self.workspace.rename(session, title) {
            self.save_metadata()
        }
    }
    pub(super) fn fresh(&mut self) {
        let i = self.workspace.fresh();
        self.thread(i)
    }
    fn remove_thread(&mut self, i: usize) {
        if self.workspace.remove_thread(i) {
            self.modal = None;
            self.save_metadata()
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
        && let Ok((removed, titles, receipts)) = serde_json::from_slice(&bytes)
            .or_else(|_| serde_json::from_slice(&bytes).map(|(r, t)| (r, t, Default::default())))
    {
        state.link.removed = removed;
        state.link.titles = titles;
        state.link.receipts = receipts;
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
        let bytes =
            serde_json::to_vec(&(&self.link.removed, &self.link.titles, &self.link.receipts))?;
        let result = f.write_all(&bytes).and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}
