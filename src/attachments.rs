//! Les octets restent en mémoire jusqu’à l’envoi. Seule la référence rejoint le journal.
use super::*;
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
use {
    base64::{Engine as _, engine::general_purpose::STANDARD},
    serde_json::json,
};
pub const MAX: u64 = 25_000_000;
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
pub const BLOCK: usize = 180_000;
pub fn supported(ext: &str) -> bool {
    matches!(
        ext,
        "pdf"
            | "txt"
            | "md"
            | "csv"
            | "json"
            | "rtf"
            | "docx"
            | "jpg"
            | "jpeg"
            | "heic"
            | "heif"
            | "png"
            | "webp"
            | "gif"
            | "mov"
            | "mp4"
            | "m4v"
    )
}
pub struct Draft {
    thread: String,
    name: String,
    bytes: Vec<u8>,
    progress: Option<usize>,
}
impl Draft {
    fn marker(&self, id: &str) -> String {
        let ext = self
            .name
            .rsplit('.')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        format!("\n\n📎 {} [file:{id}.{ext}]", self.name)
    }
}
pub fn display(text: &str) -> &str {
    if let Some((label, key)) = text.rsplit_once(" [file:")
        && label.contains("\n\n📎 ")
        && key.ends_with(']')
        && key
            .split_once('.')
            .is_some_and(|(id, _)| uuid::Uuid::parse_str(id).is_ok())
    {
        return label;
    }
    text
}
#[component]
pub fn Chip() -> Element {
    let mut s = store();
    let a = s.read();
    let Some(f) = a
        .attachment
        .as_ref()
        .filter(|f| f.thread == a.threads[a.ti].session)
    else {
        return rsx! {};
    };
    let size = f.bytes.len().div_ceil(1000);
    rsx! {
        div{class:"attachmentChip",
            Icon{name:"paperclip"}
            span{class:"cut","{f.name}"}
            if let Some(n)=f.progress{small{"{n} %"}}else{
                small{"{size} ko · Mac"}
                Btn{icon:"x",tip:"Retirer la pièce jointe",onclick:move |_|s.write().attachment=None}
            }
        }
    }
}
pub fn submit(mut s: Store) {
    let (thread, question, marker) = {
        let a = s.peek();
        let t = &a.threads[a.ti];
        let Some(f) = a.attachment.as_ref().filter(|f| f.thread == t.session) else {
            drop(a);
            s.write().send(false);
            return;
        };
        if f.progress.is_some() {
            return;
        }
        let q = t.draft.trim();
        if q.starts_with('/') || q.len() > 31400 || a.link.presence["state"] != "mac" {
            drop(a);
            s.write().error =
                "Pièce jointe · envoie un message court sans commande quand le Mac est actif."
                    .into();
            return;
        }
        (
            t.session.clone(),
            t.draft.clone(),
            f.marker(&uuid::Uuid::new_v4().to_string()),
        )
    };
    s.write().attachment.as_mut().unwrap().progress = Some(0);
    spawn(async move {
        let result = upload(s, &thread, &marker).await;
        #[cfg(feature = "apple-shell")]
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        let mut a = s.write();
        if let Some(f) = a.attachment.as_mut() {
            f.progress = None
        }
        if let Err(e) = result {
            a.error = e.into();
            return;
        }
        let i = a.ti;
        if a.threads[i].session != thread
            || a.threads[i].draft != question
            || a.link.presence["state"] != "mac"
        {
            a.error = "Le fil ou le Mac a changé. Aucun message envoyé.".into();
            return;
        }
        let q = if question.trim().is_empty() {
            "Analyse cette pièce jointe."
        } else {
            question.trim()
        };
        let before = a.link.queue.len();
        a.enqueue(format!("{q}{marker}"));
        if a.link.queue.len() > before {
            a.attachment = None;
            a.threads[i].draft.clear();
            a.error.clear();
        } else {
            a.threads[i].draft = question
        }
    });
}
#[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
async fn upload(_: Store, _: &str, _: &str) -> Result<(), &'static str> {
    Err("Dépôt disponible dans les applications Mac et iPhone.")
}
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
async fn upload(mut s: Store, thread: &str, marker: &str) -> Result<(), &'static str> {
    let fail = "Transfert interrompu. Pièce jointe conservée dans le brouillon.";
    let (id, ext) = marker
        .strip_suffix(']')
        .and_then(|m| m.rsplit_once("[file:"))
        .and_then(|(_, k)| k.split_once('.'))
        .ok_or(fail)?;
    let mut offset = 0;
    loop {
        let (size, end, packet) = {
            let a = s.peek();
            let f = a.attachment.as_ref().ok_or(fail)?;
            let size = f.bytes.len();
            let end = size.min(offset + BLOCK);
            (
                size,
                end,
                json!({"id":id,"thread":thread,"ext":ext,"offset":offset,"size":size,"data":STANDARD.encode(&f.bytes[offset..end])}),
            )
        };
        let ack = settings::rpc::call("ui.deposit", packet).await?;
        if ack["next"] != end {
            return Err(fail);
        }
        offset = end;
        if offset == size {
            return Ok(());
        }
        s.write().attachment.as_mut().ok_or(fail)?.progress = Some(100 * offset / size);
    }
}
#[component]
pub fn Add() -> Element {
    let mut s = store();
    let mut open = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let a = s.read();
    let thread = a.threads[a.ti].session.clone();
    let camera = thread.clone();
    let files = if cfg!(feature = "apple-shell") {
        vec![
            ("scan", "Prendre une photo", "image/*", Some("environment")),
            ("files", "Photos et vidéos", "image/*,video/*", None),
            (
                "folder-open",
                "Fichiers et PDF",
                ".pdf,.txt,.md,.csv,.json,.rtf,.docx,.jpg,.jpeg,.png,.heic,.heif,.webp,.gif,.mp4,.mov,.m4v",
                None,
            ),
        ]
    } else {
        vec![
            ("files", "Photos et vidéos", "image/*,video/*", None),
            (
                "folder-open",
                "Fichiers et PDF",
                ".pdf,.txt,.md,.csv,.json,.rtf,.docx",
                None,
            ),
        ]
    };
    rsx! {
        button{aria_label:"Ajouter au message",title:"Ajouter au message",aria_expanded:"{open}",disabled:loading(), onclick:move |_|{open.toggle();},Icon{name:"plus"}}
        if open(){
            div{class:"attachDismiss",onclick:move |_|open.set(false)}
            div{class:"attachMenu",role:"group",aria_label:"Ajouter au message",onkeydown:move|e|if e.key()==Key::Escape{open.set(false)},
                if let Some(d)=&a.attachment{small{if d.thread!=thread{"Une pièce jointe attend dans un autre fil."}else{"Retire d’abord le fichier déjà joint."}}}
                else{
                    if cfg!(all(feature="desktop",target_os="macos")) {
                        button{onclick:move |_|{
                            let current=camera.clone();
                            open.set(false);loading.set(true);
                            spawn(async move{
                                let photo=take_photo().await;
                                loading.set(false);
                                let mut a=s.write();
                                match photo{
                                    Ok(bytes) if bytes.is_empty()=>{},
                                    Ok(bytes) if a.attachment.is_none()&&a.threads[a.ti].session==current && bytes.len()<=MAX as usize=>{
                                        a.attachment=Some(Draft{thread:current,name:"Photo.jpg".into(),bytes,progress:None});
                                    }
                                    _=>a.error="Photo indisponible. Vérifie l’autorisation de la caméra sur le Mac.".into(),
                                }
                            });
                        },Icon{name:"scan"}"Prendre une photo"}
                    }
                    for (icon,title,accept,capture) in files{
                        label{key:"{title}",Icon{name:icon}"{title}"
                            input{r#type:"file",accept:accept,capture:capture,aria_label:title,disabled:loading(),onchange:{let thread=thread.clone();move|e|{
                                let Some(file)=e.files().into_iter().next() else{return};
                                let name:String=file.name().chars().filter(|c|!c.is_control()&& !matches!(c,'/'|'\\'|'['|']')).collect();
                                open.set(false);
                                if file.size()==0 || file.size()>MAX || name.len()>255 || !name.rsplit_once('.').is_some_and(|(_,ext)|supported(&ext.to_ascii_lowercase())){
                                    s.write().error="Fichier vide, format non pris en charge ou taille supérieure à 25 Mo.".into();return
                                }
                                let thread=thread.clone();
                                loading.set(true);
                                spawn(async move{
                                    let result=file.read_bytes().await;
                                    loading.set(false);
                                    let mut a=s.write();
                                    match result{
                                        Ok(b) if !b.is_empty()&&b.len()<=MAX as usize&&a.attachment.is_none()&&a.threads[a.ti].session==thread=>{
                                            a.attachment=Some(Draft{thread,name,bytes:b.to_vec(),progress:None});a.error.clear();
                                        }
                                        _=>a.error="Impossible de joindre ce fichier au fil.".into()
                                    }
                                });
                            }}}
                        }
                    }
                }
                button{onclick:move |_|{open.set(false);s.write().modal=Some("ref".into())},Icon{name:"file-text"}"Insérer une note"}
                small{"25 Mo max. Transfert au Mac à l’envoi. Le nom du fichier sera synchronisé."}
            }
        }
    }
}

async fn servers() -> Result<Vec<String>, &'static str> {
    #[cfg(all(feature = "desktop", unix))]
    {
        let data = settings::rpc::call("mcp.list", json!({})).await?;
        Ok(data["servers"]
            .as_array()
            .ok_or("Liste indisponible")?
            .iter()
            .filter(|r| r["state"] == "ready")
            .filter_map(|r| r["name"].as_str().map(str::to_owned))
            .collect())
    }
    #[cfg(feature = "apple-shell")]
    {
        let response =
            settings::rpc::call("ui.read", json!({"name":"mcp.connected","input":""})).await;
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        serde_json::from_value(response?).map_err(|_| "Liste indisponible")
    }
    #[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
    Err("Disponible sur Mac et iPhone.")
}

#[component]
pub fn Connections() -> Element {
    let mut s = store();
    let mut opened = use_signal(|| false);
    let mut data = use_signal(|| None::<Result<Vec<String>, &'static str>>);
    let mut busy = use_signal(|| false);
    #[cfg(all(feature = "desktop", unix))]
    use_future(move || async move {
        loop {
            data.set(Some(servers().await));
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
        }
    });
    let a = s.read();
    let offline = cfg!(feature = "apple-shell") && a.link.presence["state"] != "mac";
    let count = data
        .read()
        .as_ref()
        .and_then(|r| r.as_ref().ok())
        .map(Vec::len);
    let manage = actions::controls(&a);
    rsx! {
        button{class:"mcpBadge",title:"Serveurs MCP connectés",aria_label:"Serveurs MCP connectés",aria_expanded:"{opened}",disabled:busy(),
            onclick:move |_|{
                opened.set(true);
                if !offline&&!busy(){
                    busy.set(true);
                    spawn(async move{data.set(Some(servers().await));busy.set(false);});
                }
            },
            if !offline&&count.is_some_and(|n|n>0){i{}}
            Icon{name:"plug"}
        }
        if opened(){
            div{class:"attachDismiss",onclick:move |_|opened.set(false)}
            div{class:"attachMenu",onkeydown:move|e|if e.key()==Key::Escape{opened.set(false)},
                div{class:"mcpHead",strong{"Serveurs MCP · Mac"}
                    button{title:"Ajouter un serveur MCP",aria_label:"Ajouter un serveur MCP",disabled:offline||busy(),onclick:move |_|{
                        opened.set(false);
                        if manage{actions::select(&mut s.write(),"mcp","+")}else{s.write().modal=Some("mcp-url".into())}
                    },Icon{name:"plus"}}
                }

                if offline{small{"Mac indisponible."}}
                else if busy(){small{"Vérification…"}}
                else if let Some(response)=&*data.read(){
                    match response{
                        Ok(list)=>rsx!{
                            if list.is_empty(){small{"Aucun serveur MCP connecté."}}
                            for name in list{div{class:"mcpName",i{}"{name}"}}
                        },
                        Err(e)=>rsx!{small{"{e}"}}
                    }
                }
                if manage{button{onclick:move |_|{opened.set(false);actions::select(&mut s.write(),"mcp","")},Icon{name:"plug"}"Gérer les serveurs"}}
                button{onclick:move |_|opened.set(false),"Fermer"}
            }
        }
    }
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
async fn take_photo() -> Result<Vec<u8>, ()> {
    tokio::task::spawn_blocking(|| {
        let exe = std::env::current_exe().map_err(|_| ())?;
        let path = exe.parent().ok_or(())?.join("Camera");
        let out = std::process::Command::new(path).output().map_err(|_| ())?;
        if !out.status.success() {
            return Err(());
        }
        Ok(out.stdout)
    })
    .await
    .map_err(|_| ())?
}
#[cfg(not(all(feature = "desktop", target_os = "macos")))]
async fn take_photo() -> Result<Vec<u8>, ()> {
    Err(())
}
