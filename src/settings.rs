use super::Icon;
use dioxus::prelude::*;
use serde_json::Value;
mod forms;
mod mcp;
#[cfg(feature = "apple-shell")]
pub(crate) use mcp::QuickMcp;
mod models;
#[cfg(all(feature = "desktop", unix))]
pub(crate) use penelope_companion::settings::rpc;
#[cfg(feature = "apple-shell")]
#[path = "settings/phone.rs"]
pub(crate) mod rpc;
use forms::*;
use penelope_companion::settings::{
    Action, Outcome, Packet, Shortcut, execute, rows, shortcut, string,
};

const SECTIONS: &[(&str, &str)] = &[
    ("Serveurs MCP", "plug"),
    ("Secrets", "database"),
    ("Configuration", "sliders-horizontal"),
    ("Modèles", "sparkles"),
    ("Skills", "layers"),
    ("Hooks", "zap"),
    ("Vault de notes", "brain"),
    ("Consommation", "chart-line"),
    ("Moteur", "activity"),
];
#[derive(Default)]
struct View {
    tab: usize,
    selected: bool,
    data: Value,
    backend: String,
    busy: bool,
    message: String,
    error: bool,
    edit: String,
    detail: Value,
    query: String,
    confirm: Option<(Action, String, &'static str)>,
}
type Ui = Signal<View>;
fn msg(mut ui: Ui, text: &str, error: bool) {
    let mut v = ui.write();
    v.message = text.into();
    v.error = error;
}
fn apply(mut ui: Ui, action: Action, name: &str) {
    if let Some(label) = action.confirmation() {
        ui.write().confirm = Some((action, name.into(), label));
    } else {
        invoke(ui, Some(action.packet(name)))
    }
}
fn invoke(mut ui: Ui, request: Option<Packet>) {
    if ui.peek().busy {
        return;
    }
    let tab = ui.peek().tab;
    {
        let mut v = ui.write();
        v.busy = true;
        v.confirm = None;
        v.message.clear();
    }
    spawn(async move {
        let result = execute(rpc::call, tab, request).await;
        let mut v = ui.write();
        match result {
            Err(error) => {
                v.message = error.into();
                v.error = true;
            }
            Ok(Outcome::Edit(key, detail)) => {
                v.edit = key;
                v.detail = detail;
            }
            Ok(Outcome::Tested { tools, millis }) => {
                v.error = false;
                v.message = format!(
                    "Connexion réussie · {} outils · {}",
                    tools,
                    millis
                        .map(crate::metrics::duration)
                        .unwrap_or_else(|| "…".into())
                );
            }
            Ok(Outcome::Data {
                data,
                backend,
                warnings,
            }) => {
                if let Some(backend) = backend {
                    v.backend = backend;
                }
                if let Some(warn) = warnings {
                    v.edit.clear();
                    v.detail = Value::Null;
                    v.error = warn || data.is_null();
                    v.message = if data.is_null() {
                        "Modification envoyée. Actualisation impossible."
                    } else if warn {
                        "Enregistré avec avertissements. Vérifie la configuration."
                    } else {
                        "Modification appliquée"
                    }
                    .into();
                }
                v.data = data;
            }
        }
        v.busy = false;
    });
}
fn switch(mut ui: Ui, tab: usize) {
    if ui.peek().busy {
        return;
    }
    ui.set(View {
        tab,
        selected: true,
        ..Default::default()
    });
    invoke(ui, None);
}
#[allow(non_snake_case)]
pub fn Panel() -> Element {
    let mut open = use_context::<Signal<bool>>();
    let mut ui = use_context_provider(|| Signal::new(View::default()));
    let mut pending = use_signal(|| None::<(usize, String)>);
    let mut target = use_context::<Signal<Option<(usize, String)>>>();
    use_effect(move || {
        let requested = target.write().take();
        if let Some((i, args)) = requested {
            if !args.is_empty() {
                pending.set(Some((i, args)))
            }
            switch(ui, i)
        } else if !cfg!(feature = "apple-shell") {
            switch(ui, 0);
        }
    });
    use_effect(move || {
        if ui.read().busy {
            return;
        }
        let Some((i, args)) = pending.write().take() else {
            return;
        };
        if ui.peek().tab != i || ui.peek().data.is_null() {
            return;
        }
        match shortcut(i, &args) {
            Some(Shortcut::Create) => ui.write().edit = "+".into(),
            Some(Shortcut::Action(action, name)) => apply(ui, action, name),
            None => {}
        }
    });
    let v = ui.read();
    let tab = v.tab;
    let title = SECTIONS[tab].0;
    let layout = if v.selected {
        "prefgrid selected"
    } else {
        "prefgrid"
    };
    #[cfg(feature = "apple-shell")]
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('settingsEnd')");
    });
    rsx! {
        style{{include_str!("settings/style.css")}}
        dialog{id:"prefs",aria_label:"Réglages",onmounted:move |_|{let _=document::eval("document.getElementById('prefs').showModal()");},
            onkeydown:move |e|{e.stop_propagation();if e.key()==Key::Escape{e.prevent_default();if !ui.peek().busy{open.set(false)}}},
            div{class:"{layout}",
                nav{class:"side scroll",
                    div{class:"row",h3{class:"grow","Réglages"}button{class:"prefsMobile",aria_label:"Fermer les réglages",onclick:move |_|open.set(false),Icon{name:"x"}}}
                    if cfg!(feature="apple-shell"){p{class:"sub","Mac en ligne · contrôle autorisé"}}
                    for (i,(label,icon)) in SECTIONS.iter().copied().enumerate(){
                        button{class:if v.selected&&i==tab{"active"}else{""},disabled:v.busy,onclick:move |_|switch(ui,i),Icon{name:icon} "{label}"}
                    }
                }
                div{class:"prefbody",
                    div{class:"row prefhead",button{class:"prefsMobile",aria_label:"Toutes les rubriques",onclick:move |_|ui.set(View::default()),disabled:v.busy,Icon{name:"chevron-right"}}strong{class:"grow","{title}"}
                        button{title:"Actualiser",disabled:v.busy,onclick:move |_|switch(ui,tab), Icon{name:"refresh-cw"}}
                        button{aria_label:"Fermer",disabled:v.busy,onclick:move |_|open.set(false),Icon{name:"x"}}
                    }
                    if v.busy{div{class:"notice","Connexion au moteur…"}}
                    else if !v.message.is_empty(){div{class:if v.error{"notice warn"}else{"notice"},role:"status","{v.message}"}}
                    if let Some((method,name,label))=v.confirm.clone(){
                        div{class:"notice warn row",span{class:"grow","{label} {name} ?"}
                            button{onclick:move |_|ui.write().confirm=None,"Annuler"}
                            button{class:"primary",onclick:move |_|invoke(ui,Some(method.packet(&name))),"Confirmer"}
                        }
                    }
                    fieldset{class:"scroll",disabled:v.busy||v.confirm.is_some(),
                        if !v.data.is_null(){
                            if !v.edit.is_empty(){Editor{key:"{tab}-{v.edit}"}}
                            else{div{key:"{tab}",List{} crate::tools::More{group:SECTIONS[tab].0.to_string()}}}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn List() -> Element {
    let mut ui = use_context::<Ui>();
    let v = ui.read();
    let d = &v.data;
    let tab = v.tab;
    rsx! {
        match tab{
            0|1=>rsx!{
                div{class:"row",
                    small{class:"grow",if tab==0{"Serveurs locaux et distants"}else{"{v.backend} · valeurs masquées"}}
                    button{class:"primary",onclick:move |_|ui.write().edit="+".into(),Icon{name:"plus"} if tab==0{"Ajouter un serveur"}else{"Ajouter un secret"}}
                }
                if tab==0{
                    for f in rows(&d["invalid"]){p{class:"warn","Déclaration invalide · "{string(&f["file"])}}}
                    if rows(&d["servers"]).is_empty(){div{class:"box2","Aucun serveur déclaré."}}
                    for item in rows(&d["servers"]){Server{item:item.clone()}}
                }else{
                    p{class:"sub","Utilise une référence dans les champs env ou headers de tes serveurs MCP."}
                    if rows(d).is_empty(){div{class:"box2","Aucun secret enregistré."}}
                    for name in rows(d).iter().filter_map(Value::as_str).map(str::to_owned){
                        div{class:"entry row",
                            code{class:"grow",{format!("${{SECRET:{name}}}")}}
                            button{onclick:{let n=name.clone();move |_|ui.write().edit=n.clone()},"Remplacer"}
                            button{title:"Supprimer",onclick:move |_|apply(ui,Action::RemoveSecret,&name),Icon{name:"trash-2"}}
                        }
                    }
                }
            },
            2=>rsx!{Config{}},
            3=>rsx!{models::Models{}},
            4=>rsx!{
                button{class:"hi",onclick:move |_|apply(ui,Action::Skills,""),"Recharger les skills"}
                for skill in rows(d){div{class:"entry",strong{{string(&skill["name"])}} small{" · "{string(&skill["scope"])}} div{class:"sub",{string(&skill["description"])}}}}
            },
            5=>rsx!{
                if rows(&d["hooks"]).is_empty(){p{"Aucun hook chargé."}}
                for h in rows(&d["hooks"]){div{class:"entry row",span{class:"grow",{string(&h["name"])}}button{onclick:{let name=string(&h["name"]);move |_|ui.write().edit=name.clone()},"Modifier"}}}
                p{class:"sub","Déclarations invalides · "{rows(&d["invalid"]).len().to_string()}}
            },
            6=>rsx!{
                p{"Vérification des notes locales"}
                for k in ["ok","files","issues"]{Info{label:k,value:d[k].clone()}}
            },
            7=>rsx!{
                if rows(d).is_empty(){p{"Aucune consommation."}}
                for item in rows(d){div{class:"entry row",span{class:"grow",{string(&item["label"])}}small{{format!("{} appels · {} tokens",item["calls"],crate::metrics::tokens(&item["tokens"]))}} strong{{format!("{:.4} $",item["costUsd"].as_f64().unwrap_or_default())}}}}
            },
            _=>rsx!{for k in ["version","uptime_s","config_generation","sessions_active","runs_active"]{Info{label:k,value:d[k].clone()}}},
        }
    }
}
#[component]
fn Info(label: &'static str, value: Value) -> Element {
    let title = match label {
        "ok" => "État valide",
        "files" => "Fichiers",
        "issues" => "Points à vérifier",
        "version" => "Version",
        "uptime_s" => "Durée de fonctionnement",
        "config_generation" => "Révision de la configuration",
        "sessions_active" => "Sessions actives",
        "runs_active" => "Exécutions en cours",
        _ => label,
    };
    rsx! {div{class:"entry",small{"{title}"} div{if label=="uptime_s" && let Some(seconds)=value.as_u64(){{crate::metrics::duration(seconds.saturating_mul(1000))}}else{crate::tools::Results{value}}}}}
}
#[component]
fn Server(item: Value) -> Element {
    let ui = use_context::<Ui>();
    let name = string(&item["name"]);
    let state = string(&item["state"]);
    let disabled = state.eq_ignore_ascii_case("disabled");
    rsx! {div{class:"entry",
        div{class:"row",strong{class:"grow","{name}"} small{{format!("{} · {} outils · {}",string(&item["transport"]),item["tools"],state)}}}
        div{class:"row actions",
            button{class:"hi",onclick:{let n=name.clone();move |_|apply(ui,Action::Show,&n)},"Configurer"}
            button{onclick:{let n=name.clone();move |_|apply(ui,Action::Test,&n)},"Tester"}
            button{onclick:{let n=name.clone();move |_|apply(ui,Action::Auth,&n)},"OAuth"}
            button{onclick:{let n=name.clone();move |_|apply(ui,if disabled{Action::Enable}else{Action::Disable},&n)},if disabled{"Activer"}else{"Désactiver"}}
            button{title:"Redémarrer",onclick:{let n=name.clone();move |_|apply(ui,Action::Restart,&n)},Icon{name:"rotate-ccw"}}
            button{title:"Supprimer",onclick:move |_|apply(ui,Action::RemoveServer,&name),Icon{name:"trash-2"}}
        }
    }}
}
