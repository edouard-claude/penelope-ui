use super::*;
#[component]
pub fn Panel(title: &'static str, children: Element) -> Element {
    let mut s = store();
    rsx! {
        div { class: "tabs",
            b { "{title}" }
            span { class: "grow" }
            Btn {
                icon: "x",
                tip: "Masquer",
                onclick: move |_| {
                    let mut x = s.write();
                    x.drawer = 0;
                    x.right = false;
                },
            }
        }
        div { class: "ins scroll", {children} }
    }
}
#[component]
pub fn Composer() -> Element {
    let mut s = store();
    let a = s.read();
    let i = a.ti;
    rsx! {
        div { class: "wrap composer",
            if let Some(n)=a.link.presence["pending"].as_u64().filter(|n|*n>0) {
                button{class:"approvalAlert",onclick:move |_|actions::select(&mut s.write(),"approvals",""),
                    Icon{name:"circle-check"}
                    if n==1{"1 demande à valider"}else{"{n} demandes à valider"}
                    span{class:"grow"}
                    "Voir"
                }
            }
            if cfg!(all(feature="web",not(feature="apple-shell"))){
                WebVoice{key:"{a.threads[i].session}",thread:a.threads[i].session.clone()}
            }
            attachments::Chip{}
            actions::Suggestions{}
            textarea {
                aria_label: "Message",
                placeholder: "Message ou / pour les commandes…",
                value: "{a.threads[i].draft}",
                oninput: move | e |
                        s.write().threads[i].draft = e.value(),
                onkeydown: move |e| {
                    if e.key() == Key::Enter && !e.modifiers().shift() {
                        e.prevent_default();
                        attachments::submit(s)
                    }
                },
            }
            div { class: "row",
                attachments::Add{key:"{a.threads[i].session}"}
                attachments::Connections{key:routes::host(&a)}
                if cfg!(feature="apple-shell"){
                    button{aria_label:"Conversation vocale",id:"voice",onclick:move |_|{
                        let thread=s.read().threads[i].session.clone();
                        let bridge=document::eval("window.webkit.messageHandlers.penelope.postMessage({voice:await dioxus.recv()})");
                        let _=bridge.send(thread);
                    },Icon{name:"mic"}}
                }else if cfg!(all(feature="desktop",unix)){
                    MacVoice{}
                    routes::MacSettings{}
                }
                span { class: "grow" }
                if !a.threads[i].posts.is_empty(){context_meter::Ring{}}
                routes::StatusButton{}
                Btn {
                    icon: "arrow-up",
                    tip: "Envoyer",
                    class: "primary",
                    onclick: move | _ | attachments::submit(s),
                }
            }
        }
    }
}
#[component]
pub fn ChatView() -> Element {
    let mut s = store();
    let a = s.read();
    let i = a.ti;
    let d = &a.threads[i];
    rsx! {
        button{class:"outline",onclick:move |_|missions::open(s,i),Icon{name:"layers"}"Suivre la mission du fil"}
        if d.posts.is_empty() {
            div{class:"emptyChat",Mark{} h2{"Que veux-tu faire ?"}small{"Tape / pour voir les commandes."}
                if !cfg!(feature="apple-shell"){small{"⌘ K pour rechercher · ⌘ J pour un nouveau fil"}}
            }
        }
        for p in d.posts.iter() {
            div { class: "turn",
                div { class: "who",
                    div { class: "avatar", "V" }
                    "Vous"
                }
                div { class: "message", {attachments::display(&p.question)} }
            }
            div { class: "turn",
                div { class: "who",
                    Mark {}
                    "Pénélope" small { " · {p.via}" }
                }
                div { class: "message",
                    if p.flow.is_some(){
                        small{"Historique V1 · lecture seule"}
                        pre{"{p.answer}"}
                    }else if p.active{
                        ActivityLabel{phase:a.link.presence["activity"].as_str().unwrap_or_default().to_string()}
                    }else if let Some((prefix,id))=p.approval.as_deref().map(|id|("",id)).or_else(||crate::approvals::hint(&p.answer,&p.via)){
                        if !prefix.is_empty(){crate::markdown::Answer{text:prefix.to_string()}}
                        for item in [id]{crate::approvals::Inbox{key:"{d.session}-{item}",id:item.to_string(),thread:d.session.clone(),preview:crate::approvals::preview(&p.answer)}}
                    }else{crate::markdown::Answer{text:p.answer.clone()}}
                    if p.expired || p.delivery == penelope_companion::chat_status::Delivery::Uncertain {
                        button{class:"outline",disabled:!d.draft.is_empty(),onclick:{
                            let text=p.question.clone();
                            move |_|{let mut a=s.write();if a.threads[i].draft.is_empty(){a.threads[i].draft=text.clone();}}
                        },"Reprendre dans le brouillon"}
                    }
                    if let Some(w) = &p.widget {
                        widgets::Preview { widget: w.clone() }
                        button{class:"outline",onclick:{let w=w.clone();move |_|{let mut x=s.write();x.nav(Widgets);x.widget_focus=w.key()}},"Ouvrir dans Widgets"}
                    }

                    if let Some(stats)=&p.metrics {
                        crate::metrics::Footer{key:"{p.key}", stats:stats.clone()}
                    }
                }
            }
        }        for item in a.link.queue.iter().filter(|t|t["session"]==d.session && t["op"]=="ask"){
            div{class:"turn",small{"Vous · À envoyer"} div{class:"message",{attachments::display(item["text"].as_str().unwrap_or_default())}}}
        }

    }
}
#[component]
pub fn Lists() -> Element {
    let mut filter = use_signal(String::new);
    let mut s = store();
    let a = s.read();
    rsx! {
        match a.page {
            Missions => rsx! { missions::Board{} },
            Memory => rsx! {
                div { class: "row",
                    h1 { class: "grow", "Mémoire" }
                    Btn {
                        icon: "plus",
                        label: "Nouvelle note",
                        class: "primary",
                        onclick: move |_| {
                            let mut x = s.write();
                            x.create_note();x.right = true;
                            x.drawer = 2;
                        },
                    }
                }
                input {
                    class: "field",
                    placeholder: "Rechercher…",
                    oninput: move |
                            e | filter.set(e.value()),
                }
                tools::More{group:"Mémoire".to_string()}
                if a.has_thread_notes(){div{class:"label","Notes partagées · {a.threads[a.ti].name}"}}
                for note in a.link.notes.iter().filter(|n|n["session"]==a.threads[a.ti].session){
                    details{class:"gap",summary{{note["name"].as_str().unwrap_or_default()}} p{{note["value"].as_str().unwrap_or_default()}}}
                }
                div{class:"label","Notes personnelles"}
                for (i, n) in a.notes.iter().enumerate() {
                    if format!("{} {}", n.name, n.body).to_lowercase().contains(&filter().to_lowercase()) {
                        button {
                            class: if i == a.ni { "wide pick selected" } else { "wide pick" },
                            onclick: move |_| {
                                let mut x = s.write();
                                x.ni = i;
                                x.right = true;
                                x.drawer = 2;
                            },
                            Icon { name: "brain" }
                            span { class: "grow cut",
                                b { "{n.name}" }
                                small { class: "cut", "{n.body}" }
                            }
                            span { class: "token",
                                if n.enabled {
                                    "Active"
                                } else {
                                    "Exclue"
                                }
                            }
                        }
                    }
                }
            },
            _ => rsx! {
                div { class: "row",
                    h1 { class: "grow", "Automatisations" }
                }
                tools::More{group:"Automatisations".to_string()}
                live::Activity {}
            },
        }
    }
}
#[component]
pub fn Details() -> Element {
    let mut s = store();
    let a = s.read();
    let title = match a.page {
        Rules => "Paramètres",
        Memory => "Note",
        Widgets => "Rendu à la volée",
        Missions => "Exécution",
        Chat => "Contexte",
        _ => "Définition",
    };
    rsx! {
        Panel { title,
            match a.page {
                Memory => rsx! {
                    NoteEditor { key: "{a.ni}", index: a.ni }
                },
                Chat => rsx! {
                    section {
                        b { "Notes de cette conversation" }
                        for n in a.link.notes.iter().filter(|n| n["session"]==a.threads[a.ti].session) {
                            details { class: "gap",
                                summary { {n["name"].as_str().unwrap_or_default()} }
                                p { {n["value"].as_str().unwrap_or_default()} }
                            }
                        }
                    }
                },
                _ => rsx! {
                    section {
                        h3 { "Galerie" }
                        p {"Décris le résultat souhaité, vérifie l’aperçu puis publie le widget pour les conversations."}
                    }
                    Btn {
                        icon: "message-square",
                        label: "Revenir au chat",
                        class: "wide outline",
                        onclick: move |_| s.write().nav(Chat),
                    }
                },
            }
        }
    }
}
#[component]
fn NoteEditor(index: usize) -> Element {
    let mut s = store();
    let a = s.read();
    let n = &a.notes[index];
    let mut content = use_signal(|| n.body.clone());
    rsx! {
        section {
            input {
                class: "field",
                value: "{n.name}",
                oninput: move | e | s
                        .write().notes[index].name = e.value(),
            }
            textarea {
                class: "field",
                value: "{content}",
                oninput: move |e| content.set(e.value()),
            }
            label { class: "row",
                input {
                    r#type: "checkbox",
                    checked: !n.enabled,
                    onchange: move | e | s.write()
                            .notes[index].enabled = !e.checked(),
                }
                "Exclure du rappel"
            }
            Btn {
                icon: "check",
                label: "Enregistrer sur ce fil",
                class: "wide primary gap",
                onclick: move | _ |
                        {
                    let mut x = s.write();
                    x.save_note(index,content());
                },
            }
        }
        section {
            h4 { "Historique · restaurer une version" }
            for (i, v) in n.versions.iter().enumerate().rev() {
                button {
                    class: "wide",
                    onclick: move | _ | content
                            .set(s.peek().notes[index].versions[i].clone()),
                    Icon { name: "history" }
                    span { class: "cut", "v{i+1} · {v}" }
                }
            }
        }
    }
}
#[component]
pub fn Overlay() -> Element {
    let mut s = store();
    let a = s.read();
    let query = a.query.clone().unwrap_or_default().to_lowercase();
    let ti = a.ti;
    rsx! {
        div {
            class: "shade",
            onclick: move |_| {
                let mut x = s.write();
                x.modal = None;
                x.query = None;
            },
            div {
                class: "dialog scroll",
                onclick: move | e | e
                        .stop_propagation(),
                div { class: "row",
                    b { class: "grow",
                        if a.query.is_some() {
                            "Commandes"
                        } else if a.modal.as_deref().is_some_and(|x|x.starts_with("thread/")){"Conversation"} else if a.modal.as_deref()==Some("mcp-url"){"Ajouter un MCP"}else if a.modal.as_deref()==Some("router") {"Moteur automatique"} else {
                            "Pénélope"
                        }
                    }
                    Btn {
                        icon: "x",
                        tip: "Fermer",
                        onclick: move |_| {
                            let mut x = s.write();
                            x.modal = None;
                            x.query = None;
                        },
                    }
                }
                if a.query.is_some() {
                    input {
                        class: "field",
                        autofocus: true,
                        value: "{query}",
                        placeholder: "Fil, mission, commande…",
                        oninput: move | e
                                | s.write().query = Some(e.value()),
                    }
                    if !query.is_empty(){actions::Choices{query:query.clone()}}else{button{class:"wide",onclick:move |_|s.write().query=Some("/".into()),Icon{name:"command"}"Toutes les commandes"}}
                    if !query.is_empty()&&!query.starts_with('/') {
                        for t in tools::TOOLS.iter().filter(|t|tools::visible(t)&&format!("{} {}",t.group,t.name).to_lowercase().contains(&query)){
                            button{class:"wide toolLine",onclick:move |_|{let mut x=s.write();x.query=None;x.modal=Some(format!("tool/{}",t.method))},
                                span{class:"grow","{t.name}"}small{"{t.group}"}}
                        }
                    }
                    for (page, icon, label) in NAV.into_iter() {
                        if label.to_lowercase().contains(&query) {
                            button {
                                class: "wide",
                                onclick: move |_| s.write().nav(page),
                                Icon { name: icon }
                                "{label}"
                            }
                        }
                    }
                    for (i, t) in a.threads.iter().enumerate() {
                        if t.name.to_lowercase().contains(&query) {
                            button {
                                class: "wide",
                                onclick: move |_| s.write().thread(i),
                                Icon { name: "message-square" }
                                "{t.name}"
                            }
                        }
                    }
                } else if let Some(mode) = a.modal.as_deref() {
                    if mode=="context-meter"{
                        context_meter::Details{}
                    }else if mode=="mcp-url"{
                        {quick_mcp()}
                    }else if let Some(tool)=mode.strip_prefix("tool/").and_then(|k|tools::TOOLS.iter().find(|t|t.method==k)){
                        tools::Tools{group:tool.group.to_string(),method:tool.method.to_string()}
                    }else if let Some(session)=mode.strip_prefix("thread/"){conversations::ThreadMenu{session:session.to_string()}}else if let Some(spec)=mode.strip_prefix("cmd/"){actions::Action{key:"{spec}",spec:spec.to_string()}}else if mode=="router"||mode.starts_with("router/"){routes::Picker{initial:mode.strip_prefix("router/").unwrap_or_default().to_owned()}}else if mode == "logo" {
                        h2 { "Choisir le logo" }
                        div { class: "marks",
                            for (i, name) in ["Ruban", "Trame", "Envol"].into_iter().enumerate() {
                                button {
                                    class: if i == a.logo { "symbol chosen" } else { "symbol" },
                                    aria_pressed: a.logo == i,
                                    onclick: move |_| s.write().logo = i,
                                    span { class: "sample", Symbol { index: i } }
                                    b { "{name}" }
                                    span { class: "row", Symbol { index: i } "Pénélope" }
                                }
                            }
                        }
                        p { class: "muted", "Le choix s’applique à cette session. L’icône du Mac reste Ruban." }
                        button { class: "primary wide", onclick: move |_| s.write().modal = None, "Fermer" }
                    } else if mode == "ref" {
                        h3{"Insérer une note"}
                        if !a.notes.iter().any(|n|n.enabled){small{"Aucune note active pour le moment."}}
                        for (i, n) in a.notes.iter().enumerate().filter(|(_, n)| n.enabled) {
                            button {
                                class: "wide",
                                onclick: move |_| {
                                    let mut x = s.write();
                                    let name = x.notes[i].name.clone();
                                    x.threads[ti].draft.push_str(&format!("@{name} "));
                                    x.modal = None;
                                },
                                "{n.name}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ActivityLabel(phase: String) -> Element {
    let label = match phase.as_str() {
        "context" => "Prépare le contexte",
        "attachment" => "Lit la pièce jointe",
        "writing" => "Rédige",
        "mcp" => "Interroge un MCP",
        "web" => "Consulte le Web",
        "files" => "Travaille sur les fichiers",
        "memory" => "Consulte la mémoire",
        "shell" => "Utilise le terminal",
        "tool" => "Utilise un outil",
        "review" => "Analyse le résultat",
        _ => "Réfléchis",
    };
    rsx! {span{class:"turnActivity",role:"status",aria_atomic:"true",span{key:"{label}","{label}"} span{aria_hidden:"true",i{}i{}i{}}}}
}

fn quick_mcp() -> Element {
    #[cfg(feature = "apple-shell")]
    return rsx! {crate::settings::QuickMcp{}};
    #[cfg(not(feature = "apple-shell"))]
    rsx! {}
}

#[component]
fn MacVoice() -> Element {
    #[cfg(all(feature = "desktop", target_os = "macos"))]
    {
        let s = store();
        let mut unavailable = use_signal(|| false);
        rsx! {
            button {aria_label:"Conversation vocale sur le Mac",onclick: move |_|{
                let a=s.read();
                unavailable.set(!open_voice_thread(&a.threads[a.ti].session));
            },Icon{name:"mic"}}
            if unavailable(){small{"Profil vocal V2 indisponible"}}
        }
    }
    #[cfg(not(all(feature = "desktop", target_os = "macos")))]
    rsx! {}
}

#[component]
fn WebVoice(thread: String) -> Element {
    use_drop(|| {
        let _ = document::eval("window.stopLocalVoice?.()");
    });
    rsx! {
        details{id:"local-voice","data-thread":thread,
            onmounted: move |_|{let _=document::eval(include_str!("voice.js"));},
            summary{Icon{name:"mic"} span{id:"voice-status",role:"status","Voix · micro coupé"}}
            small{id:"voice-session","Code local de penelope voice --web"}
            div{class:"row",
                input{id:"voice-key",r#type:"password",autocomplete:"off",placeholder:"Code à usage unique",aria_label:"Code vocal local"}
                button{id:"voice-connect","Parler"}
                button{id:"voice-end","Arrêter"}
            }
            div{class:"row",
                button{id:"voice-mic","Couper le micro"}
                button{id:"voice-sound","Couper le son"}
                button{id:"voice-cut","Interrompre"}
            }
            div{id:"voice-text"}
            div{id:"voice-answer"}
        }
    }
}
