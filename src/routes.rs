use super::*;
use penelope_companion::chat_status::ChatStatus;
pub use penelope_companion::live::host;

fn tone(status: ChatStatus) -> &'static str {
    use ChatStatus::*;
    match status {
        Ready => "ready",
        Unconfirmed | Expired | Offline => "warning",
        Running | Resuming => "working",
        BusyElsewhere => "other",
        _ => "waiting",
    }
}

#[component]
pub fn StatusButton() -> Element {
    let mut s = store();
    let a = s.read();
    let status = a.chat_status(catalog::now());
    let engine = host(&a);
    let label = match status {
        ChatStatus::Ready | ChatStatus::BusyElsewhere => engine,
        ChatStatus::Resuming => "Reprise…",
        ChatStatus::CatchingUp => "Synchro…",
        _ => status.label(),
    };
    let description = format!("{engine} · {} · {}", status.label(), status.detail());
    let color = tone(status);
    rsx! {
        button{class:"routeLabel",aria_label:format!("{description} Inférence et contexte"),title:description,
            onclick:move |_|s.write().modal=Some("router".into()),
            i{class:"chatSignal {color}",aria_hidden:"true"}
            span{class:"cut",role:"status",aria_live:"polite","{label}"}
            Icon{name:"chevron-down"}
        }
    }
}

#[component]
pub fn Picker(initial: String) -> Element {
    let s = store();
    let mut query = use_signal(|| initial);
    let catalog::Source { state, mut request } = use_context::<catalog::Source>();
    let data = state.read();
    let status = data.status(catalog::now());

    let a = s.read();

    let mut info = use_signal(serde_json::Value::default);
    let mut busy = use_signal(|| false);
    let mut action = use_signal(|| ("Quel modèle utilises-tu ?".to_owned(), 0usize));
    use_effect(move || {
        let (input, _) = action();
        let a = s.peek();
        let thread = a.threads[a.ti].session.clone();
        busy.set(true);
        spawn(async move {
            let reply = inference(&thread, &input).await;
            let a = s.peek();
            if a.threads[a.ti].session == thread {
                info.set(reply.unwrap_or_else(|e| serde_json::json!({"text":e})));
            }
            busy.set(false);
        });
    });
    let v = info();
    let detail = v["text"].as_str().unwrap_or("Lecture du Mac…");
    let review = &v["review"];
    let rows = data.search(&query());
    let ready = !cfg!(feature = "web") && !busy();
    let router = v["policy"] == "Balanced" && v["resources"]["openrouter"] != false;
    let chatgpt = v["policy"] == "Balanced" && v["resources"]["chatgpt"].is_object();
    let mut submit = move |text: String| {
        action.with_mut(|a| {
            a.0 = text;
            a.1 += 1;
        })
    };
    rsx! {
        div{class:"row",Icon{name:"monitor"}strong{{host(&a)}}span{class:"grow"}small{"Inférence du fil"}}
        p{class:"sub",role:"status","{detail}"}
        if ready || busy(){
            div{class:"row",
                for (title,cmd) in [("MLX","Repasse sur MLX."),("Dialogue OpenRouter","Dialogue OpenRouter"),("Un tour","OpenRouter pour un tour"),("Auto","Routage automatique")]{
                    if title=="MLX" || router {
                        button{disabled:busy(),onclick:move |_|submit(cmd.into()),"{title}"}
                    }
                }
            }
            if chatgpt {
                div{class:"row",
                    button{disabled:busy(),onclick:move |_|submit("Passe sur Codex".into()),"Codex · ChatGPT"}
                    button{disabled:busy(),onclick:move |_|submit("Utilise Codex pour cette demande".into()),"Codex pour un tour"}
                }
                p{class:"sub","Utilise le quota et les éventuels crédits ChatGPT. Les outils restent sous le contrôle du Mac."}
            }
            if let Some(aliases)=v["resources"]["local_aliases"].as_array(){
                div{class:"row",
                    for alias in aliases.iter().filter_map(|a|a.as_str()){
                        button{disabled:busy(),onclick:{let cmd=format!("alias:{alias}");move |_|submit(cmd.clone())},"Local · {alias}"}
                    }
                }
            }
            if v["policy"]=="Balanced" {
                div{class:"row",
                    button{disabled:busy(),onclick:move |_|submit("Mission MLX".into()),"Mission sur MLX"}
                    if router {button{disabled:busy(),onclick:move |_|submit("Mission OpenRouter".into()),"Mission sur OpenRouter"}}
                    if chatgpt {button{disabled:busy(),onclick:move |_|submit("Mission Codex".into()),"Mission sur Codex"}}
                }
            }
            if router {
                div{class:"row",
                    for (title,cmd) in [("Demander avant repli","Demande avant repli"),("Sans attente","Local sans attente"),("Auto avec outils","Routage avec outils")]{
                        button{disabled:busy(),onclick:move |_|submit(cmd.into()),"{title}"}
                    }
                }
                p{class:"sub","Le dialogue suit les droits du profil. Auto permet un repli autorisé avant envoi. Les exports avec aperçu restent sans historique ni outils."}
                div{class:"row",
                    button{disabled:busy(),onclick:move |_|submit("Passe sur OpenRouter.".into()),"Aperçu par message"}
                    button{disabled:busy(),onclick:move |_|submit("Utilise OpenRouter pour cette demande.".into()),"Un seul export"}
                }
            }
            if v["pending_review"]==true {
                button{disabled:busy(),onclick:move |_|submit("preview".into()),"Consulter avec Face ID"}
            }
            if let Some(id)=review["id"].as_str(){
                div{class:"label","Export unique à vérifier"}
                pre{class:"scroll",style:"white-space:pre-wrap;overflow-wrap:anywhere;max-height:12rem;",{serde_json::to_string_pretty(review).unwrap_or_default()}}
                div{class:"row",
                    for decision in ["Autoriser","Refuser"]{
                        button{disabled:busy(),onclick:{let cmd=format!("{decision} {id}");move |_|submit(cmd.clone())},"{decision}"}
                    }
                }
            }
            details{
                summary{"Ressources et dépenses"}
                p{class:"sub","Coût du fil en USD · "{v["spent_usd"].to_string()}}
                pre{class:"scroll",{serde_json::to_string_pretty(&v["resources"]).unwrap_or_default()}}
                button{disabled:busy(),onclick:move |_|submit("Pourquoi es-tu en attente ?".into()),"Relire l’état"}
            }
            if router {
            div{class:"row",small{"{status}"}span{class:"grow"}button{disabled:data.busy(),onclick:move |_|request+=1,"Actualiser les modèles OpenRouter"}}
            input{class:"field",aria_label:"Rechercher un modèle",placeholder:"Filtrer les tarifs par million de tokens",value:"{query}",oninput:move |e|query.set(e.value())}
            div{class:"routes scroll",
                for [id,title,prompt,output] in rows{
                    div{class:"routeOption",key:"{id}",span{class:"grow",strong{"{title}"}small{"{id}"}small{"Entrée {prompt} · Sortie {output}"}}}
                }
            }
            }
        }else{
            p{class:"sub","Utilise le fil relié au Mac pour changer de cible ou consulter une demande d’export."}
        }
    }
}

async fn inference(thread: &str, input: &str) -> Result<serde_json::Value, &'static str> {
    #[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
    if input == "preview" {
        return settings::rpc::call(
            "ui.inference",
            serde_json::json!({"thread":thread,"preview":true}),
        )
        .await;
    }
    #[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
    for (prefix, approved) in [("Autoriser ", true), ("Refuser ", false)] {
        if let Some(id) = input.strip_prefix(prefix) {
            return settings::rpc::call(
                "ui.inference",
                serde_json::json!({"thread":thread,"id":id,"approved":approved}),
            )
            .await;
        }
    }
    actions::call(serde_json::json!({"name":"inference","thread":thread,"input":input})).await
}

#[component]
pub fn MacSettings() -> Element {
    let mut target = use_context::<Signal<Option<(usize, String)>>>();
    let mut preferences = use_context::<Signal<bool>>();
    rsx! {
        button{title:"Modèles et routage du Mac",onclick:move |_|{
            target.set(Some((3,String::new())));preferences.set(true);
        },Icon{name:"sliders-horizontal"}"Modèles du Mac"}
    }
}
