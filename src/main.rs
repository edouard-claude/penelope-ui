#![forbid(unsafe_code)]
use dioxus::prelude::*;
use model::{Page::*, *};
mod actions;
mod approvals;
mod artifacts;
mod attachments;
mod catalog;
mod conversations;
mod editor;
mod execution;
mod live;
mod markdown;
mod metrics;
mod mobile;
mod model;
mod owner;
mod panels;
mod routes;
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
mod settings;
mod tools;
mod widgets;
use widgets::Widget;
include!(concat!(env!("OUT_DIR"), "/icons.rs"));
fn main() {
    #[cfg(all(feature = "desktop", unix))]
    if std::env::args().nth(1).as_deref() == Some("--settings-request") {
        settings::serve_phone();
        return;
    }
    #[cfg(all(feature = "desktop", target_os = "macos"))]
    if std::env::var_os("HOME").is_some_and(|h| {
        std::path::PathBuf::from(h)
            .join("Library/Application Support/PenelopeUI/resume-voice")
            .is_file()
    }) {
        open_voice(true);
    }
    #[cfg(feature = "desktop")]
    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            dioxus::desktop::Config::new().with_window(
                dioxus::desktop::WindowBuilder::new()
                    .with_title("Pénélope")
                    .with_inner_size(dioxus::desktop::LogicalSize::new(1390., 890.)),
            ),
        )
        .launch(App);
    #[cfg(not(feature = "desktop"))]
    dioxus::launch(App)
}
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone)]
struct Thread {
    session: String,
    name: String,
    draft: String,
    posts: Vec<Post>,
}
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone)]
struct Post {
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    active: bool,
    #[cfg_attr(feature = "apple-shell", serde(default))]
    metrics: Option<metrics::Metrics>,
    key: String,
    via: String,
    question: String,
    answer: String,
    flow: Option<usize>,
    widget: Option<Widget>,
    #[cfg_attr(feature = "apple-shell", serde(default))]
    approval: Option<String>,
}
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone)]
struct Note {
    name: String,
    body: String,
    versions: Vec<String>,
    enabled: bool,
}
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone)]
struct Rule {
    name: String,
    when: String,
    time: String,
    flow: usize,
    on: bool,
}
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
struct State {
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    attachment: Option<attachments::Draft>,
    link: live::Link,
    drawer: usize,
    page: Page,
    left: bool,
    right: bool,
    logo: usize,
    light: bool,
    query: Option<String>,
    error: String,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    command: Option<actions::Request>,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    modal: Option<String>,
    flows: Vec<Flow>,
    fi: usize,
    runs: Vec<Run>,
    ri: usize,
    node: usize,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    publishing: bool,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    polling: bool,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    monitor: usize,
    pending: Option<(usize, usize)>,
    undo: Vec<Flow>,
    redo: Vec<Flow>,
    threads: Vec<Thread>,
    ti: usize,
    tabs: Vec<usize>,
    ask: String,
    notes: Vec<Note>,
    ni: usize,
    rules: Vec<Rule>,
    ai: usize,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    widget_focus: String,
}
impl State {
    fn new() -> Self {
        let flows = MODELS
            .iter()
            .enumerate()
            .map(|(i, (slug, title, steps))| Flow::new(title, slug, steps, i == 2 || i == 4))
            .collect::<Vec<_>>();
        let runs = vec![];
        let threads = vec![Thread {
            session: "ui-main".into(),
            name: "Conversation".into(),
            draft: String::new(),
            posts: vec![],
        }];
        let notes = vec![Note {
            name: "Nouvelle note".into(),
            body: String::new(),
            versions: vec![],
            enabled: true,
        }];
        let rules = vec![];
        Self {
            attachment: None,
            drawer: 0,
            page: Chat,
            link: live::Link::default(),
            left: true,
            right: true,
            logo: 0,
            light: false,
            query: None,
            error: String::new(),
            command: None,
            modal: None,
            flows,
            fi: 0,
            runs,
            ri: 0,
            node: 1,
            publishing: false,
            polling: false,
            monitor: 0,
            pending: None,
            undo: vec![],
            redo: vec![],
            threads,
            ti: 0,
            tabs: vec![0],
            ask: EXAMPLE.into(),
            notes,
            ni: 0,
            rules,
            ai: 0,
            widget_focus: String::new(),
        }
    }
    fn has_thread_notes(&self) -> bool {
        self.link
            .notes
            .iter()
            .any(|n| n["session"] == self.threads[self.ti].session && n["value"].is_string())
    }
    fn has_inspector(&self) -> bool {
        match self.page {
            Chat => self.has_thread_notes(),
            Atelier | Widgets => false,
            Missions => !self.runs.is_empty(),
            Rules => !self.rules.is_empty(),
            _ => true,
        }
    }
    fn nav(&mut self, p: Page) {
        self.drawer = 0;
        self.page = p;
        self.widget_focus.clear();
        self.command = None;
        self.query = None;
        self.error.clear();
        self.pending = None;
        self.modal = None;
    }
    fn thread(&mut self, i: usize) {
        self.ti = i;
        if !self.tabs.contains(&i) {
            self.tabs.push(i)
        }
        self.nav(Chat)
    }
    fn ask_chat(&mut self) {
        self.fresh();
        self.threads[self.ti].draft = self.ask.clone();
    }
    fn send(&mut self, force: bool) {
        let q = std::mem::take(&mut self.threads[self.ti].draft)
            .trim()
            .to_owned();
        if q.is_empty() {
            return;
        }
        if !force && actions::intercept(self, &q) {
            return;
        }
        self.enqueue(if force {
            format!("Crée un brouillon de workflow modifiable pour cette demande : {q}")
        } else {
            q
        });
    }
    fn editor(&mut self, i: usize) {
        self.fi = i;
        self.node = self.flows[i].entry;
        self.undo.clear();
        self.redo.clear();
        self.nav(Editor)
    }
    fn copy_edit(&mut self, i: usize) {
        if i < 6 {
            let mut f = self.flows[i].clone();
            f.slug.push_str(&format!("-{}", self.flows.len()));
            f.name.push_str(" · copie");
            self.flows.push(f);
            self.editor(self.flows.len() - 1)
        } else {
            self.editor(i)
        }
    }
    fn snapshot(&mut self) {
        if self.undo.len() >= 60 {
            self.undo.remove(0);
        }
        self.undo.push(self.flows[self.fi].clone());
        self.redo.clear()
    }
    fn flow_mut(&mut self) -> &mut Flow {
        &mut self.flows[self.fi]
    }
    fn selected(&mut self) -> &mut Node {
        let id = self.node;
        self.flow_mut().edit(id)
    }
    fn select(&mut self, id: usize) {
        if let Some((src, k)) = self.pending.take() {
            self.snapshot();
            self.flow_mut().edit(src).edges[k] = id;
            self.node = src;
        } else {
            self.node = id
        }
        self.right = true;
        self.drawer = 2;
    }
    fn watch(&mut self, i: usize) {
        self.ri = i;
        self.fi = self.runs[i].source;
        self.node = self.flows[self.fi].entry;
        self.monitor = 75;
        self.nav(Live)
    }
}
type Store = Signal<State>;
fn store() -> Store {
    use_context::<Store>()
}
#[component]
fn Icon(name: &'static str) -> Element {
    rsx! {
        span { class: "ico", dangerous_inner_html: svg_asset(name) }
    }
}
#[component]
fn Mark() -> Element {
    let s = store();
    let index = s.read().logo;
    rsx! { Symbol { index } }
}

#[component]
fn Symbol(index: usize) -> Element {
    let svg = [
        include_str!("../assets/ruban.svg"),
        include_str!("../assets/trame.svg"),
        include_str!("../assets/envol.svg"),
    ][index];
    rsx! { span { class: "mark", dangerous_inner_html: svg } }
}
#[component]
fn Btn(
    icon: &'static str,
    #[props(default)] label: &'static str,
    #[props(default)] tip: &'static str,
    #[props(default)] class: &'static str,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let title = if tip.is_empty() { label } else { tip };
    rsx! {
        button {
            class,
            title,
            aria_label: title,
            onclick: move |e| onclick.call(e),
            Icon { name: icon }
            "{label}"
        }
    }
}
#[component]
fn App() -> Element {
    catalog::use_catalog();
    let mut s = use_context_provider(|| Signal::new(conversations::initial()));
    #[cfg(feature = "apple-shell")]
    mobile::use_apple(s);
    use_context_provider(|| Signal::new(None::<(usize, String)>));
    let mut preferences = use_context_provider(|| Signal::new(false));
    #[cfg(feature = "apple-shell")]
    use_future(move || async move {
        let mut events = document::eval(
            "window.penelopeSettings=(on)=>dioxus.send(on); await new Promise(()=>{});",
        );
        while let Ok(on) = events.recv::<bool>().await {
            if !on
                && s.peek()
                    .modal
                    .as_deref()
                    .is_some_and(|x| x.starts_with("cmd/"))
            {
                s.write().modal = None;
            }
            preferences.set(on);
        }
    });
    live::use_live(s);
    execution::use_monitor(s);
    let a = s.read();
    let p = a.page;
    let rank = match p {
        Chat => 0,
        Missions => 1,
        Library => 2,
        Editor => 3,
        Live => 4,
        Memory => 5,
        Rules => 6,
        Widgets => 7,
        Atelier => 8,
    };
    let mode = if p == Chat {
        ""
    } else if matches!(p, Editor | Live) {
        "dashboard visual"
    } else {
        "dashboard"
    };
    let native = if cfg!(feature = "apple-shell") {
        "apple-shell"
    } else {
        ""
    };
    let lc = if a.left { "" } else { "no-left" };
    let rc = if a.right && a.has_inspector() {
        ""
    } else {
        "no-right"
    };
    let drawer = ["", "show-left", "show-right"][a.drawer];
    let theme = if a.light { "light" } else { "" };
    rsx! {
        document::Title { "Pénélope · Atelier" }
        style {
            {include_str!("style.css")}
            {include_str!("ui.css")}
            {include_str!("mobile.css")}
            {include_str!("motion.css")}
            {include_str!("approvals.css")}
            {include_str!("gallery.css")}
        }
        div {
            id: "shell",
            "data-place":"{rank}/{a.ti}",
            onmounted:move |_|{let _=document::eval(include_str!("motion.js"));},
            class: "{mode} {theme} {drawer} {lc} {rc} {native}",
            tabindex: "0",
            onkeydown: move |e| {
                if *preferences.peek() {return;}
                let k = e.key().to_string().to_lowercase();
                let m = e.modifiers();
                if m.meta() || m.ctrl() {
                    match k.as_str() {
                        "," if cfg!(all(feature="desktop",unix)) => {e.prevent_default();preferences.set(true);},
                        "k" => {
                            e.prevent_default();
                            s.write().query = Some(String::new());
                        }
                        "j" => {
                            e.prevent_default();
                            s.write().fresh()
                        }
                        "b" => {
                            e.prevent_default();
                            let mut x = s.write();
                            if m.shift() { x.right = !x.right } else { x.left = !x.left }
                        }
                        _ => {}
                    }
                }
                if e.key() == Key::Escape {
                    let mut x = s.write();
                    x.query = None;
                    x.modal = None;
                    x.error.clear();
                    x.pending = None;
                    x.drawer = 0;
                }
            },
            div { id: "app",
                if a.drawer != 0 {button { class: "scrim", aria_label:"Fermer le volet", onclick:move |_|s.write().drawer=0 }}
                Sidebar {}
                main {
                    Top {}
                    mobile::PhoneBar {}
                    if matches!(p, Editor | Live) {
                        editor::Canvas {}
                    } else {
                        div { id: "feed", class: "scroll grow",
                            div { class: "wrap conversation",
                                match p {
                                    Atelier => rsx!{mobile::AtelierView{}},
                                    Library => rsx! {
                                        panels::LibraryView {}
                                    },
                                    Chat => rsx! {
                                        panels::ChatView {}
                                    },
                                    Widgets => rsx! {
                                        widgets::Studio {}
                                    },
                                    _ => rsx! {
                                        panels::Lists {}
                                    },
                                }
                            }
                        }
                    }
                    if p == Chat {
                        if let Some(req) = &a.command {
                            actions::ReplyCard {key:"{req.id}",req:req.clone()}
                        }
                        panels::Composer {}
                    }
                }
                article {
                    match p {
                        Editor | Live => rsx! {
                            editor::Inspector {}
                        },
                        _ => rsx! {
                            panels::Details {}
                        },
                    }
                }
            }
            if preferences() { Preferences {} }
            mobile::PhoneNav {}
            footer {
                live::Badge {}
                span { class: "grow" }
                if p==Live {"Exécution du Mac"}
                Btn {
                    icon: "command",
                    label: "Commandes",
                    onclick: move | _ | s.write().query =
                            Some(String::new()),
                }
            }
            if a.link.open {
                button { class:"toast",onclick:move |_|s.write().link.open=false,"{a.link.detail} · Mac ↔ VPS ↔ iPhone ×" }
            }
            if !a.error.is_empty() {
                button { class: "toast", onclick: move |_| s.write().error.clear(), "{a.error} ×" }
            }
            if a.query.is_some() || a.modal.is_some() {
                panels::Overlay {}
            }
        }
    }
}
const NAV: [(Page, &str, &str); 5] = [
    (Missions, "layers", "Missions"),
    (Library, "workflow", "Workflows"),
    (Rules, "clock-3", "Automatisations"),
    (Memory, "brain", "Mémoire"),
    (Widgets, "blocks", "Widgets"),
];
#[component]
fn Preferences() -> Element {
    #[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
    return settings::Panel();
    #[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
    rsx! {}
}
#[component]
fn Sidebar() -> Element {
    let mut preferences = use_context::<Signal<bool>>();
    let mut s = store();
    let a = s.read();
    let data = a.runtime("snapshot");
    let active = data["runs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["state"] == "running")
        .collect::<Vec<_>>();
    let count = active.len();
    let waiting = active
        .iter()
        .filter(|r| r["choices"].as_array().is_some_and(|c| !c.is_empty()))
        .count();
    rsx! {
        aside {
            div { class: "brand",
                button {
                    class: "wordmark",
                    title: "Choisir le logo",
                    onclick: move |_| s.write().modal = Some("logo".into()),
                    Mark {}
                    "Pénélope"
                }
                span { class: "grow" }
                Btn {
                    icon: "square-pen",
                    tip: "Nouveau fil",
                    onclick: move |_| s.write().fresh(),
                }
            }
            div { class: "side scroll grow",
                button { onclick: move | _ | {let mut x=s.write();x.drawer=0;x.query=Some(String::new())},
                    Icon { name: "search" }
                    "Rechercher ou agir"
                    span { class: "grow" }
                    if !cfg!(feature="apple-shell"){kbd { "⌘ K" }}
                }
                div {class:"desktop-sections",
                    button{class:if a.page==Missions{"active"}else{""},onclick:move |_|s.write().nav(Missions),
                        Icon{name:"layers"}"Missions" span{class:"grow"}
                        if waiting>0{span{class:"count","{waiting} à valider"}}else if count>0{span{class:"count","{count}"}}
                    }
                    details{class:"atelierGroup",open:!matches!(a.page,Chat|Missions),
                        summary{Icon{name:"blocks"}"Atelier" span{class:"grow"}Icon{name:"chevron-right"}}
                        for (page,icon,title) in NAV.into_iter().skip(1){
                            button{class:if a.page==page||page==Library&&matches!(a.page,Editor|Live){"active"}else{""},
                                onclick:move |_|s.write().nav(page),Icon{name:icon}"{title}"}
                        }
                    }
                }
                for (label,items) in [("Conversations",(0..a.threads.len()).rev().collect::<Vec<_>>())]
                {
                    div { class: "label", "{label}" }
                    for i in items {
                        div{class:"threadRow",key:"{a.threads[i].session}",
                            button {
                                class: if a.page == Chat && a.ti == i { "active grow" } else { "grow" },
                                aria_label:format!("Ouvrir le fil {}",a.threads[i].name),
                                onclick: move |_| s.write().thread(i),
                                Icon { name:"message-square" }
                                span { class: "cut", "{a.threads[i].name}" }
                            }
                            button{class:"threadMore",aria_label:format!("Actions du fil {}",a.threads[i].name),onclick:move |_|{
                                let mut x=s.write();x.modal=Some(format!("thread/{}",x.threads[i].session));
                            },Icon{name:"ellipsis"}}
                        }
                    }
                }
            }
            if cfg!(feature="apple-shell"){
                button {class:"phone-settings",aria_label:"Réglages",onclick:move |_|{
                    s.write().drawer=0;
                    let _=document::eval("window.webkit.messageHandlers.penelope.postMessage('preferences')");
                },Icon{name:"settings-2"} "Réglages"}
            }
            if cfg!(all(feature="desktop",unix)){
                button {style:"margin:6px 10px 12px;gap:11px",onclick:move |_|preferences.set(true),
                    Icon{name:"settings-2"} "Réglages" span{class:"grow"} kbd{"⌘ ,"}
                }
            }
            div { class: "row user",
                div { class: "avatar", "V" }
                "Vous"
                span { class: "grow" }
                Btn {
                    icon: "moon",
                    tip: "Changer de thème",
                    onclick: move |_| {
                        let mut a = s.write();
                        a.light = !a.light;
                    },
                }
            }
        }
    }
}
#[component]
fn Top() -> Element {
    let mut s = store();
    let a = s.read();
    rsx! {
        header {
            Btn {
                icon: "panel-left",
                tip: "Barre latérale",
                onclick: move | _ |
                    {
                    let mut a = s.write();
                    a.drawer = if a.drawer == 1 { 0 } else { 1 };
                    a.left = !a.left;
                },
            }
            div { class: "tablist grow",
                if !matches!(a.page,Chat|Atelier|Missions) {mobile::Crumbs{}}
                if !matches!(a.page,Chat|Atelier) {
                    button {
                        class: "active",
                        onclick: move |_| {
                            let mut a = s.write();
                            if a.page==Widgets{a.widget_focus.clear()}else if matches!(a.page, Editor | Live) {
                                a.nav(Library)
                            } else {
                                a.drawer = if a.drawer == 2 { 0 } else { 2 };
                                a.right = !a.right;
                            }
                        },
                        Icon { name: "workflow" }
                        {
                            match a.page {
                                Missions => "Missions",
                                Memory => "Mémoire",
                                Rules => "Automatisations",
                                Widgets => "Widgets",
                                _ => "Workflows",
                            }
                        }
                    }
                }
                for i in a.tabs.iter().copied() {
                    div { class: if a.ti == i && a.page == Chat { "tab sel" } else { "tab" },
                        button { onclick: move |_| s.write().thread(i),
                            Icon { name: "message-square" }
                            span { class: "cut", "{a.threads[i].name}" }
                        }
                        Btn {
                            icon: "x",
                            class: "close",
                            tip: "Fermer le fil",
                            onclick: move |_| {
                                let mut x = s.write();
                                x.tabs.retain(|j| *j != i);
                                if x.page == Chat && x.ti == i {
                                    if let Some(&j) = x.tabs.last() { x.thread(j) } else { x.fresh() }
                                }
                            },
                        }
                    }
                }
            }
            Btn {
                icon: "plus",
                tip: "Nouveau fil",
                onclick: move |_| s.write().fresh(),
            }
            VoiceButton {}
            Btn {
                icon: "maximize-2",
                tip: "Concentration",
                onclick: move |_| {
                    let mut a = s.write();
                    a.left = !(a.left || (a.has_inspector() && a.right));
                    a.right = a.left;
                },
            }
            if a.has_inspector(){Btn {
                icon: "panel-right",
                tip: "Inspecteur",
                onclick: move |_| {
                    let mut a = s.write();
                    a.drawer = if a.drawer == 2 { 0 } else { 2 };
                    a.right = !a.right;
                },
            }}
        }
    }
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
#[component]
fn VoiceButton() -> Element {
    let mut missing = use_signal(|| false);
    let label = if missing() {
        "Lancer tools/macos.sh"
    } else {
        "Voix"
    };
    rsx! {
        Btn {
            icon: "activity",
            label,
            tip:"Dialogue vocal sur Mac ou iPhone",
            onclick: move |_| {
                missing.set(!open_voice(false));
            }
        }
    }
}

#[cfg(not(all(feature = "desktop", target_os = "macos")))]
#[component]
fn VoiceButton() -> Element {
    rsx! {}
}

#[cfg(all(feature = "desktop", target_os = "macos"))]
fn open_voice(background: bool) -> bool {
    let helper = std::env::current_exe().ok().and_then(|path| {
        let contents = path.parent()?.parent()?;
        let bundle = contents.join("Helpers/Voix.app");
        if bundle.is_dir() {
            Some(bundle)
        } else {
            Some(contents.join("Penelope.app/Contents/Helpers/Voix.app"))
        }
    });
    helper.is_some_and(|app| {
        let mut open = std::process::Command::new("/usr/bin/open");
        if background {
            open.arg("-g");
        }
        app.is_dir() && open.arg(app).status().is_ok_and(|s| s.success())
    })
}
