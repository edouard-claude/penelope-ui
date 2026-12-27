//! Navigation tactile et échange de messages avec l’hôte WKWebView.
use super::*;

#[component]
pub(super) fn PhoneBar() -> Element {
    let mut s = store();
    let a = s.read();
    let title = match a.page {
        Chat => a.threads[a.ti].name.as_str(),
        Library | Editor | Live => "Workflows",
        Memory => "Mémoire",
        Rules => "Automatisations",
        Missions => "Missions",
        Atelier => "Atelier",
        Widgets => "Widgets",
    };
    rsx! {
        div{class:"phonebar",
            Btn{icon:"panel-left",tip:"Fils et navigation",onclick:move |_|s.write().drawer=1}
            if !matches!(a.page,Chat|Atelier|Missions){Crumbs{}}
            span{class:"cut", "{title}"}

            span{class:"grow"}
            if a.page==Chat{
                Btn{icon:"square-pen",tip:"Nouveau fil",onclick:move |_|s.write().fresh()}
                if a.has_inspector(){
                    Btn{icon:"at-sign",tip:"Notes de cette conversation",onclick:move |_|s.write().drawer=2}
                }
            }else if a.has_inspector(){
                Btn{icon:"panel-right",tip:"Détails et journal",onclick:move |_|s.write().drawer=2}
            }
        }
    }
}
#[component]
pub(super) fn PhoneNav() -> Element {
    let mut s = store();
    let a = s.read();
    rsx! {
        nav{class:"phonenav",aria_label:"Navigation principale",
            for (p,label,sym) in [(Chat,"Chat","message-square"),(Missions,"Missions","layers"),(Atelier,"Atelier","blocks")]{
                button{
                    class:if a.page==p||p==Atelier&&!matches!(a.page,Chat|Missions){"selected"}else{""},
                    onclick:move |_|s.write().nav(p),
                    Icon{name:sym} "{label}"
                }
            }
        }
    }
}

// Le pont reçoit exclusivement une restauration locale au démarrage, puis des
// destinations de navigation. Aucune URL ou notification ne lance une action.
#[cfg(feature = "apple-shell")]
pub(super) fn use_apple(mut state: Store) {
    let mut ready = use_signal(|| false);
    use_future(move || async move {
        let mut channel = document::eval(
            r#"
            window.penelopeRoute = value => dioxus.send(value);
            window.webkit.messageHandlers.penelope.postMessage("ready");
            await new Promise(() => {});
        "#,
        );
        while let Ok(value) = channel.recv::<String>().await {
            if !*ready.peek() {
                if let Ok(mut restored) = serde_json::from_str::<State>(&value) {
                    restored.runs.retain(|r| !r.id.is_empty());
                    if restored.ri >= restored.runs.len() {
                        restored.ri = 0;
                        if restored.page == Live {
                            restored.page = Missions
                        }
                    }
                    for t in &mut restored.threads {
                        t.posts.retain(|p| {
                            p.via != "Exemple" && !(p.via == "Atelier local" && p.flow.is_some())
                        });
                    }
                    restored.cleanup_empty();
                    restored.drawer = 0;
                    restored.query = None;
                    restored.pending = None;
                    restored.modal = None;
                    restored.error.clear();
                    state.set(restored)
                }
                ready.set(true);
                continue;
            }
            let mut a = state.write();
            match value.as_str() {
                "fallback" => {
                    a.nav(Chat);
                    a.modal = Some("router".into())
                }
                "atelier" => a.nav(Atelier),
                "chat" => a.nav(Chat),
                "missions" => a.nav(Missions),
                "workflows" => a.nav(Library),
                "memory" => a.nav(Memory),
                "rules" => a.nav(Rules),
                "new" => a.fresh(),
                "inbox" => {
                    a.nav(Missions);
                    a.query = Some("À valider".into())
                }
                "close" => a.drawer = 0,
                _ => {
                    if let Some(i) = value
                        .strip_prefix("run:")
                        .and_then(|n| n.parse::<usize>().ok())
                    {
                        if i < a.runs.len() {
                            a.watch(i)
                        } else {
                            a.nav(Missions)
                        }
                    }
                }
            }
        }
    });
    use_effect(move || {
        if !ready() {
            return;
        }
        let a = state.read();
        let tab = match a.page {
            Chat => "chat",
            Atelier | Widgets => "atelier",
            Library | Editor | Live => "workflows",
            Missions => "missions",
            Memory => "memory",
            Rules => "rules",
        };
        let runs = a
            .runs
            .iter()
            .enumerate()
            .map(|(id, r)| {
                serde_json::json!({
                    "id":id,"status":r.state,"count":r.history.len(),"total":r.flow.nodes.len()-1
                })
            })
            .collect::<Vec<_>>();
        let Ok(snapshot) = serde_json::to_string(&*a) else {
            return;
        };
        let message = serde_json::json!({"tab":tab,"snapshot":snapshot,"runs":runs,"current":a.ri,"tracking":a.page==Live});
        let task = document::eval(
            "window.webkit.messageHandlers.penelope.postMessage(await dioxus.recv());",
        );
        let _ = task.send(message);
    });
}

#[component]
pub(super) fn AtelierView() -> Element {
    let mut s = store();
    rsx! {
        div{class:"toolList",
            for (p,icon,name,detail) in [
                (Library,"workflow","Workflows","Créer, modifier et lancer un workflow"),
                (Rules,"clock-3","Automatisations","Planifier les exécutions"),
                (Memory,"brain","Mémoire","Organiser les notes et les joindre au chat"),
                (Widgets,"blocks","Widgets","Galerie et création en langage naturel"),
            ]{
                button{class:"wide",aria_label:name,onclick:move |_|s.write().nav(p),Icon{name:icon}
                    span{class:"grow",strong{"{name}"}small{"{detail}"}}Icon{name:"chevron-right"}}
            }
            if cfg!(feature="apple-shell"){
                button{class:"wide",aria_label:"Réglages du Mac",onclick:move |_|{let _=document::eval("window.webkit.messageHandlers.penelope.postMessage('preferences')");},
                    Icon{name:"settings-2"}span{class:"grow",strong{"Réglages du Mac"}small{"MCP, skills, modèles et secrets"}}Icon{name:"chevron-right"}}
            }
        }
    }
}

#[component]
pub(super) fn Crumbs() -> Element {
    let mut s = store();
    rsx! {div{class:"atelierCrumb",button{onclick:move |_|s.write().nav(Atelier),"Atelier"} Icon{name:"chevron-right"}}}
}
