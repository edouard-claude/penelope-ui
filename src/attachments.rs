//! Sélecteurs de fichiers natifs et transport de la pièce jointe.
use super::*;
use penelope_companion::actions::AvailableServer;
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
use penelope_companion::actions::connected_servers;
pub use penelope_companion::attachments::{Draft, display};
use penelope_companion::attachments::{Transfer, file_filter, filename};
#[component]
pub fn Chip() -> Element {
    let mut s = store();
    let a = s.read();
    let Some(f) = a
        .attachment
        .as_ref()
        .filter(|f| f.belongs_to(&a.threads[a.ti].session))
    else {
        return rsx! {};
    };
    let name = f.name();
    let size = f.size().div_ceil(1000);
    rsx! {
        div{class:"attachmentChip",
            Icon{name:"paperclip"}
            span{class:"cut","{name}"}
            if let Some(n)=f.progress(){small{"{n} %"}}else{
                small{"{size} ko · Mac"}
                Btn{icon:"x",tip:"Retirer la pièce jointe",onclick:move |_|s.write().attachment=None}
            }
        }
    }
}

pub fn submit(mut s: Store) {
    let mut transfer = {
        let mut a = s.write();
        let state = &mut *a;
        match Draft::begin(&mut state.attachment, &state.workspace) {
            Ok(Some(tx)) => tx,
            Ok(None) => {
                state.send(false);
                return;
            }
            Err(e) => {
                state.error = e.into();
                return;
            }
        }
    };
    spawn(async move {
        let result = upload(s, &mut transfer).await;
        #[cfg(feature = "apple-shell")]
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        let mut a = s.write();
        let state = &mut *a;
        transfer.finish(&mut state.attachment, &mut state.workspace, result);
    });
}
#[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
async fn upload(_: Store, _: &mut Transfer) -> Result<(), &'static str> {
    Err("Dépôt disponible dans les applications Mac et iPhone.")
}
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
async fn upload(mut s: Store, tx: &mut Transfer) -> Result<(), &'static str> {
    loop {
        let packet = tx.packet(&s.peek().attachment)?;
        let ack = settings::rpc::call("ui.deposit", packet).await?;
        if tx.acknowledge(&mut s.write().attachment, &ack)? {
            return Ok(());
        }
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
    let filter = file_filter(cfg!(feature = "apple-shell"));
    let files = if cfg!(feature = "apple-shell") {
        vec![
            ("scan", "Prendre une photo", "image/*", Some("environment")),
            ("files", "Photos et vidéos", "image/*,video/*", None),
            ("folder-open", "Fichiers et PDF", filter.as_str(), None),
        ]
    } else {
        vec![
            ("files", "Photos et vidéos", "image/*,video/*", None),
            ("folder-open", "Fichiers et PDF", filter.as_str(), None),
        ]
    };
    rsx! {
        button{aria_label:"Ajouter au message",title:"Ajouter au message",aria_expanded:"{open}",disabled:loading(), onclick:move |_|{open.toggle();},Icon{name:"plus"}}
        if open(){
            div{class:"attachDismiss",onclick:move |_|open.set(false)}
            div{class:"attachMenu",role:"group",aria_label:"Ajouter au message",onkeydown:move|e|if e.key()==Key::Escape{open.set(false)},
                if let Some(d)=&a.attachment{small{if !d.belongs_to(&thread){"Une pièce jointe attend dans un autre fil."}else{"Retire d’abord le fichier déjà joint."}}}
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
                                    Ok(bytes)=>{
                                        let active=a.threads[a.ti].session.clone();
                                        if let Err(e)=Draft::attach(&mut a.attachment,&active,current,"Photo.jpg",bytes){a.error=e.into()}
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
                                open.set(false);
                                let name=match filename(&file.name(),file.size()){Ok(name)=>name,Err(e)=>{s.write().error=e.into();return}};
                                let thread=thread.clone();
                                loading.set(true);
                                spawn(async move{
                                    let result=file.read_bytes().await;
                                    loading.set(false);
                                    let mut a=s.write();
                                    match result{
                                        Ok(b)=>{
                                            let active=a.threads[a.ti].session.clone();
                                            match Draft::attach(&mut a.attachment,&active,thread,&name,b.to_vec()){Ok(())=>a.error.clear(),Err(e)=>a.error=e.into()}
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

async fn servers() -> Result<Vec<AvailableServer>, &'static str> {
    #[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
    {
        let (method, packet) = connected_servers();
        let response = settings::rpc::call(method, packet).await;
        #[cfg(feature = "apple-shell")]
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        penelope_companion::actions::decode_servers(response?)
    }
    #[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
    Err("Disponible sur Mac et iPhone.")
}

#[component]
pub fn Connections() -> Element {
    let mut s = store();
    let mut opened = use_signal(|| false);
    let mut data = use_signal(|| None::<Result<Vec<AvailableServer>, &'static str>>);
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
        button{class:"mcpBadge",title:"Serveurs MCP disponibles",aria_label:"Serveurs MCP disponibles",aria_expanded:"{opened}",disabled:busy(),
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
                            if list.is_empty(){small{"Aucun serveur MCP disponible."}}
                            for server in list{
                                div{class:"mcpName",class:if server.sleeping{"sleeping"},i{}
                                    span{"{server.name}" if server.sleeping{small{" · En veille"}}}
                                }
                            }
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
