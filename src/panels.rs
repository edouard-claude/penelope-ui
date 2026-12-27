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
pub fn LibraryView() -> Element {
    let mut s = store();
    let a = s.read();
    rsx! {
        div { class: "row",
            div { class: "grow",
                h1 { "Workflows" }
                small { "Crée un parcours dans le chat ou modifie une définition existante." }
            }
            Btn {
                icon: "plus",
                class: "outline",
                label: "Nouveau",
                onclick: move |_| {
                    let mut x = s.write();
                    let i = x.flows.len();
                    x.flows
                        .push(
                            Flow::new(
                                "Nouveau workflow",
                                &format!("workflow-{}", i + 1),
                                &["Première étape"],
                                false,
                            ),
                        );
                    x.editor(i)
                },
            }
        }
        tools::More{group:"Workflows".to_string()}
        div { class: "askwf",
            div { class: "row",
                Mark {}
                b { "Demander à Pénélope" }
                span { class: "grow" }
                small { "Brouillon dans le chat" }
            }
            textarea {
                id: "ask",
                aria_label: "Demande de workflow",
                value: "{a.ask}",
                oninput: move | e | s.write().ask = e
                        .value(),
                onkeydown: move |e| {
                    if e.key() == Key::Enter && !e.modifiers().shift() {
                        e.prevent_default();
                        let mut x = s.write();
                        x.ask_chat();
                        x.send(true)
                    }
                },
            }
            div { class: "row",
                Btn {
                    icon: "message-square",
                    label: "Ouvrir le chat",
                    onclick: move |_| s.write().ask_chat(),
                }
                span { class: "grow" }
                Btn {
                    icon: "arrow-up",
                    label: "Envoyer",
                    class: "primary",
                    onclick: move |_| {
                        let mut x = s.write();
                        if !x.ask.trim().is_empty() {
                            x.ask_chat();
                            x.send(true)
                        }
                    },
                }
            }
        }
        for (label, range) in [
            ("Mes workflows", (6..a.flows.len()).rev().collect::<Vec<_>>()),
            ("Modèles de Pénélope · parcours simplifiés", (0..6).collect()),
        ]
        {
            div { class: "wf-title", "{label}" }
            for i in range {
                {
                    let f = &a.flows[i];
                    let text = f
                        .nodes
                        .iter()
                        .filter(|n| n.id != 0)
                        .map(|n| n.name.as_str())
                        .collect::<Vec<_>>()
                        .join("  →  ");
                    let last = a.runs.iter().rposition(|r| r.source == i);
                    rsx! {
                        div { class: if a.fi == i { "flowrow selected" } else { "flowrow" },
                            button {
                                class: "pick",
                                onclick: move
                                |_| {
                                    let mut x = s.write();
                                    x.fi = i;
                                    x.right = true;
                                    x.drawer = 2;
                                },
                                span { class: "tile",
                                    Icon { name: "workflow" }
                                }
                                span { class: "grow",
                                    b { class: "cut", "{f.name}" }
                                    small { class: "cut", "{text}" }
                                }
                                span { class: "token",
                                    if i < 6 {
                                        "Modèle"
                                    } else if let Some(j) = last {
                                        "{a.runs[j].state.text()}"
                                    } else {
                                        "{f.nodes.len()-1} étapes"
                                    }
                                }
                            }
                            if let Some(j) = last {
                                Btn {
                                    icon: "activity",
                                    tip: "Suivre",
                                    onclick: move |_| s.write().watch(j),
                                }
                            }
                            Btn {
                                icon: "pencil",
                                tip: "Modifier dans Workflows",
                                onclick: move | _ | s.write()
                                        .copy_edit(i),
                            }
                        }
                    }
                }
            }
        }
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
                    button{aria_label:"Conversation vocale",id:"voice",onclick:move |_|{let _=document::eval("window.webkit.messageHandlers.penelope.postMessage('voice')");},Icon{name:"mic"}}
                }else if cfg!(all(feature="desktop",unix)){
                    routes::MacSettings{}
                }
                span { class: "grow" }
                button{class:"routeLabel",aria_label:format!("{} · Moteur et secours",routes::host(&a)),title:"Moteur actif et modèle de secours",onclick:move |_|s.write().modal=Some("router".into()),span{class:"cut",{routes::host(&a)}}Icon{name:"chevron-down"}}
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
                    if p.active{
                        ActivityLabel{phase:a.link.presence["activity"].as_str().unwrap_or_default().to_string()}
                    }else if let Some((prefix,id))=p.approval.as_deref().map(|id|("",id)).or_else(||crate::approvals::hint(&p.answer,&p.via)){
                        if !prefix.is_empty(){crate::markdown::Answer{text:prefix.to_string()}}
                        for item in [id]{crate::approvals::Inbox{key:"{d.session}-{item}",id:item.to_string(),thread:d.session.clone(),preview:crate::approvals::preview(&p.answer)}}
                    }else{crate::markdown::Answer{text:p.answer.clone()}}
                    if let Some(w) = &p.widget {
                        widgets::Preview { widget: w.clone() }
                        button{class:"outline",onclick:{let w=w.clone();move |_|{let mut x=s.write();x.widget=w.clone();x.nav(Widgets)}},"Ouvrir dans Widgets"}
                    }
                    if let Some(j) = p.flow {
                        div { class: "wfanswer",
                            b { "{a.flows[j].name}" }
                            div { class: "row",
                                Btn {
                                    icon: "workflow",
                                    label: "Ouvrir dans Workflows",
                                    class: "outline",
                                    onclick: move |_| s.write().editor(j),
                                }
                                if let Some(ri) = a.runs.iter().rposition(|r| r.source == j) {
                                    Btn {
                                        icon: "activity",
                                        label: "Suivre",
                                        onclick: move |_| s.write().watch(ri),
                                    }
                                }
                            }
                        }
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
fn plan(x: &mut State, f: usize) {
    x.rules.push(Rule {
        name: x.flows[f].name.clone(),
        flow: f,
        when: "En semaine".into(),
        time: "09:00".into(),
        on: false,
    });
    x.ai = x.rules.len() - 1;
    x.nav(Rules);
    x.right = true;
    x.drawer = 2;
}
#[component]
pub fn Lists() -> Element {
    let mut s = store();
    let a = s.read();
    let mut filter = use_signal(String::new);
    rsx! {
        match a.page {
            Missions => rsx! {
                div { class: "row",
                    h1 { class: "grow", "Missions" }
                    Btn {
                        icon: "plus",
                        label: "Nouvelle mission",
                        class: "primary",
                        onclick: move |_| s.write().nav(Library),
                    }
                }
                tools::More{group:"Missions".to_string()}
                live::Activity {rules:false}
                if !a.runs.is_empty(){small {"Exécutions suivies"}
                div { class: "row bar",
                    for tag in ["Toutes", "En cours", "À valider", "En pause", "Terminé"] {
                        button {
                            class: if filter() == tag { "hi" } else { "" },
                            onclick: move | _ | filter.set(tag
                                    .into()),
                            "{tag}"
                        }
                    }
                }
                div { class: "board",
                    for (i, r) in a.runs.iter().enumerate().rev() {
                        if filter().is_empty() || filter() == "Toutes" || filter() == r.state.text() {
                            div {
                                class: if i == a.ri { "job selected" } else { "job" },
                                onclick: move |_| {
                                    let mut x = s.write();
                                    x.ri = i;
                                    x.right = true;
                                    x.drawer = 2;
                                },
                                i { class: "dot" }
                                span { class: "tile",
                                    Icon { name: "workflow" }
                                }
                                div { class: "cut",
                                    b { "{r.flow.name}" }
                                    small { class: "cut", "{r.flow.node(r.at).name}" }
                                }
                                span { class: "sub", "{r.state.text()}" }
                                small { class: "progress", "{r.history.len()} étapes" }
                                Btn {
                                    icon: "arrow-up-right",
                                    tip: "Ouvrir le suivi",
                                    onclick: move |e: MouseEvent| {
                                        e.stop_propagation();
                                        s.write().watch(i)
                                    },
                                }
                            }
                        }
                    }
                }
            }
            },
            Memory => rsx! {
                div { class: "row",
                    h1 { class: "grow", "Mémoire" }
                    Btn {
                        icon: "plus",
                        label: "Nouvelle note",
                        class: "primary",
                        onclick: move |_| {
                            let mut x = s.write();
                            x.notes
                                .push(Note {
                                    name: "Nouvelle note".into(),
                                    body: String::new(),
                                    versions: vec![],
                                    enabled: true,
                                });
                            x.ni = x.notes.len() - 1;
                            x.right = true;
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
                    Btn {
                        icon: "plus",
                        label: "Nouvelle règle",
                        class: "primary",
                        onclick: move |_| {
                            let i = s.peek().fi;
                            plan(&mut s.write(), i)
                        },
                    }
                }
                tools::More{group:"Automatisations".to_string()}
                live::Activity {rules:true}
                small { "Brouillons locaux" }
                div { class: "board gap",
                    for (i, r) in a.rules.iter().enumerate() {
                        button {
                            class: if i == a.ai { "wide pick selected" } else { "wide pick" },
                            onclick: move |_| {
                                let mut x = s.write();
                                x.ai = i;
                                x.right = true;
                                x.drawer = 2;
                            },
                            Icon { name: "clock-3" }
                            span { class: "grow",
                                b { "{r.name}" }
                                small { "{r.when} · {r.time}" }
                            }
                            span { class: "token",
                                if r.on {
                                    "Active"
                                } else {
                                    "Suspendue"
                                }
                            }
                        }
                    }
                }
            },
        }
    }
}
#[component]
pub fn Details() -> Element {
    let mut s = store();
    let a = s.read();
    let i = a.fi;
    let f = &a.flows[i];
    let ri = a.ri;
    let copy_label = if i < 6 {
        "Modifier une copie"
    } else {
        "Modifier"
    };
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
                Library => rsx! {
                    section {
                        div { class: "row purple",
                            Icon { name: "workflow" }
                            "Workflow"
                        }
                        h2 { "{f.name}" }
                        for (k, n) in f.nodes.iter().filter(|n| n.id != 0).enumerate() {
                            div { class: "log row",
                                span { class: "tile", "{k+1}" }
                                "{n.name}"
                            }
                        }
                        p { "{f.slug}" }
                        div { class: "pile",
                            Btn {
                                icon: "pencil",
                                class: "primary",
                                label: copy_label,
                                onclick: move |_| s.write().copy_edit(i),
                            }
                            Btn {
                                icon: "play",
                                label: "Lancer sur le Mac",
                                class: "outline",
                                onclick: move |_| {
                                    execution::start(s,i,None);
                                },
                            }
                        }
                        div { class: "gap",
                            Btn {
                                icon: "clock-3",
                                label: "Planifier",
                                class: "wide outline",
                                onclick: move |_| plan(&mut s.write(), i),
                            }
                        }
                        if let Some(t) = f.thread {
                            Btn {
                                icon: "message-square",
                                label: "Retour au chat",
                                class: "wide",
                                onclick: move |_| s.write().thread(t),
                            }
                        }
                    }
                    section {

                        h4 { "Exécutions" }
                        for (j, r) in a.runs.iter().enumerate().rev().filter(|(_, r)| r.source == i) {
                            button { class: "wide", onclick: move |_| s.write().watch(j),
                                Icon { name: "activity" }
                                "#{j+1} · {r.state.text()}"
                            }
                        }
                    }
                },
                Missions => rsx! {
                    if a.runs.is_empty(){
                        section { b{"Journal partagé"} p{"Les exécutions du Mac apparaissent ici sur chaque appareil associé."} live::Badge{} }
                    }else{
                    section {
                        h2 { "{a.runs[ri].flow.name}" }
                        p { "{a.runs[ri].flow.node(a.runs[ri].at).name}" }
                        div { class: "pile",
                            editor::RunButtons { index: ri }
                        }
                        div { class: "gap",
                            Btn {
                                icon: "activity",
                                label: "Suivre dans Workflows",
                                class: "wide outline",
                                onclick: move | _ | s
                                        .write().watch(ri),
                            }
                        }
                    }
                }
                },
                Memory => rsx! {
                    NoteEditor { key: "{a.ni}", index: a.ni }
                },
                Rules => rsx! {
                    if a.ai<a.rules.len(){RuleEditor { key: "{a.ai}", index: a.ai }}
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
                        h3 { "Contrat du widget" }
                        p {
                            "Le script Rhai reçoit value, un entier entre 0 et 100. Il renvoie un fragment SVG de 360 × 230."
                        }
                        p {
                            "Le moteur Rust limite les opérations et la taille du résultat. L’aperçu utilise une image sans accès au DOM."
                        }
                        p { "Prototype pour scripts de confiance. Aucun appel au daemon ni au modèle." }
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
                    let n = &mut x.notes[index];
                    n.body = content();
                    if n.versions.last() != Some(&n.body) {
                        n.versions.push(n.body.clone())
                    }
                    x.share_note(index);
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
fn RuleEditor(index: usize) -> Element {
    let mut s = store();
    let a = s.read();
    let r = &a.rules[index];
    rsx! {
        section {
            input {
                class: "field",
                value: "{r.name}",
                oninput: move | e | s
                        .write().rules[index].name = e.value(),
            }
            "Déclencheur"
            select {
                class: "field",
                value: "{r.when}",
                onchange: move | e | s.write().rules[index].when = e
                        .value(),
                for name in [
                    "Chaque jour",
                    "En semaine",
                    "Chaque lundi",
                    "Webhook",
                    "Événement",
                    "Fichier modifié",
                ]
                {
                    option { value: name, selected: name == r
                                .when, "{name}" }
                }
            }
            input {
                class: "field",
                value: "{r.time}",
                oninput: move
                        | e | s.write().rules[index].time = e.value(),
            }
            "Workflow"
            select {
                class: "field",
                value: "{r.flow}",
                onchange: move | e | s.write().rules[index].flow =
                        e.value().parse().unwrap(),
                for (i, f) in a.flows.iter().enumerate() {
                    option { value: "{i}", selected: i == r.flow, "{f.name}" }
                }
            }
            label { class: "row",
                input {
                    r#type: "checkbox",
                    checked: r.on,
                    onchange: move | e | s.write()
                            .rules[index].on = e.checked(),
                }
                "Règle active"
            }
            p { "Le Mac crée une nouvelle planification avec cette version du workflow." }
            Btn{icon:"clock-3",label:"Planifier sur le Mac",class:"wide primary",onclick:move |_|{
                let i=s.peek().rules[index].flow;
                execution::start(s,i,Some(index));
            }}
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
                    for (i, r) in a.runs.iter().enumerate() {
                        if format!("{} {}", r.flow.name, r.state.text()).to_lowercase().contains(&query) {
                            button {
                                class: "wide",
                                onclick: move |_| s.write().watch(i),
                                Icon { name: "activity" }
                                "{r.flow.name} · {r.state.text()}"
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
                    if mode=="mcp-url"{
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
                    } else if mode == "add" {
                        h2 { "Insérer une étape" }
                        for (kind, label) in KINDS[..3].iter().copied().enumerate() {
                            button {
                                class: "wide",
                                onclick: move |_| {
                                    let mut x = s.write();
                                    x.snapshot();
                                    let id = x.node;
                                    x.node = x.flow_mut().insert(id, 0, kind);
                                    x.modal = None;
                                    x.right = true;
                                    x.drawer = 2;
                                },
                                "{label}"
                            }
                        }
                    } else if mode == "json" {
                        h2 { "Définition du workflow" }
                        {editor::export_link(&a.flows[a.fi])}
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
                    } else if let Some(id) = mode.strip_prefix("node-").and_then(|k| k.parse::<usize>().ok()) {
                        {
                            let r = &a.runs[a.ri];
                            let n = r.flow.node(id);
                            rsx! {
                                h2 { "{n.name}" }
                                p { "{n.prompt}" }
                                for (i, (_, text)) in r.history.iter().enumerate().filter(|(_, h)| h.0 == id) {
                                    p { "Étape {i+1} · {text}" }
                                }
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
        "workflow" => "Traite le workflow",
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
