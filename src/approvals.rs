//! Cartes natives. Les scripts n'ont jamais accès aux décisions.
use super::*;
use serde_json::{Value, json};

pub use cards::{hint, preview};
use penelope_companion::approvals as cards;
fn scope(v: &Value) -> String {
    match v {
        Value::Object(m) if m.len() == 1 && m.contains_key("$origin") => scope(&m["$origin"]),
        Value::Object(m) => m
            .iter()
            .map(|(k, v)| {
                format!(
                    "{} · {}",
                    match k.as_str() {
                        "url" => "Site",
                        "$cmd_prefix" => "Famille de commandes",
                        "$path_prefix" => "Préfixe du chemin",
                        "command" => "Commande",
                        "path" => "Chemin",
                        _ => k,
                    },
                    scope(v)
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
        Value::Array(a) => a.iter().map(scope).collect::<Vec<_>>().join(" · "),
        Value::String(s) => s.clone(),
        _ => v.to_string(),
    }
}

fn receipt_text(value: cards::Receipt) -> &'static str {
    match value {
        cards::Receipt::Approved => "Autorisation accordée",
        cards::Receipt::Denied => "Refus enregistré",
        cards::Receipt::Closed => "Demande traitée, retirée ou expirée",
    }
}

fn reference(id: &str) -> &str {
    id.get(id.len().saturating_sub(6)..).unwrap_or_default()
}

async fn request_card(mut state: Store, packet: Value) -> Result<Value, &'static str> {
    let result = fetch_card(packet.clone()).await?;
    if result["state"].is_string() || result.as_array().is_some_and(Vec::is_empty) {
        let mut a = state.write();
        a.link.observe_approval(&packet, &result);
        a.save_metadata();
    }
    Ok(result)
}

async fn fetch_card(packet: Value) -> Result<Value, &'static str> {
    #[cfg(feature = "apple-shell")]
    {
        let method = cards::phone_method(&packet);
        let result = settings::rpc::call(method, packet).await;
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        result
    }
    #[cfg(not(feature = "apple-shell"))]
    actions::call(packet).await
}

#[component]
pub(super) fn Inbox(
    #[props(default)] id: String,
    #[props(default)] thread: String,
    #[props(default)] preview: String,
) -> Element {
    #[cfg(feature = "apple-shell")]
    let blocked = cards::unavailable(store().read().link.presence["state"].as_str());
    #[cfg(not(feature = "apple-shell"))]
    let blocked = None::<&str>;
    let mut busy = use_signal(|| false);
    let mut data = use_signal(|| None::<Result<Value, &'static str>>);
    let mut version = use_signal(|| 0u32);
    let state = store();
    let receipt = state.read().link.receipt(&thread, &id);
    let request = cards::inbox(&thread, &id);
    // Un montage, même dans un volet replié, ne doit jamais déclencher Face ID.
    let initial = cfg!(feature = "desktop") && receipt.is_none();
    let mut load = move |_| {
        if busy() {
            return;
        }
        busy.set(true);
        let params = request.clone();
        spawn(async move {
            data.set(Some(request_card(state, params).await));
            version += 1;
            busy.set(false);
        });
    };
    let refresh = load.clone();
    use_future(move || {
        let mut refresh = refresh.clone();
        async move {
            if initial {
                refresh(())
            }
        }
    });
    let number = reference(&id);
    if let Some(value) = receipt
        && !data
            .read()
            .as_ref()
            .is_some_and(|r| matches!(r,Ok(v) if v.as_array().is_some_and(|a| !a.is_empty())))
    {
        return rsx! { small{role:"status", "{receipt_text(value)} · #{number}"} };
    }
    rsx! {
        section{class:"approvalBox",
            div{class:"approvalHead",
                b{if id.is_empty()&&cfg!(feature="apple-shell"){"Demandes des fils associés"}else if id.is_empty(){"Demandes du Mac"}else if data.read().is_none(){"Historique · #{number}"}else{"Demande · #{number}"}}
                if receipt.is_none()&&blocked.is_none()&&!busy(){button{class:"purple",onclick:move |_|load(()),if data.read().is_none(){"Vérifier sur le Mac"}else{"Actualiser"}}}
            }
            if data.read().is_none()&&!preview.is_empty(){span{"{preview}"}}
            if let Some(message)=blocked{small{"{message}"}}
            else if busy(){small{"Vérification…"}}
            else if let Some(result)=data(){
                match result{
                    Err(e)=>rsx!{small{"{e}"}},
                    Ok(v)=>rsx!{
                        if let Some(items)=v.as_array(){
                            if items.is_empty(){small{if id.is_empty(){"Aucune demande en attente"}else{"Demande traitée, retirée ou expirée"}}}
                            for (cid,card) in items.iter().map(|c|(c["id"].as_str().unwrap_or_default(),c)){
                                Card{key:"{version}-{cid}",card:card.clone(),thread:card["thread"].as_str().unwrap_or(&thread).to_owned()}
                            }
                        }
                    }
                }
            }
        }
    }
}

fn label(a: &Value, k: &str) -> &'static str {
    match k {
        "once" if a["checkpoint"] == true => "Continuer",
        "once" if a["clash"] == true => "Remplacer",
        "once" if a["subject"] == "workflow_start" => "Lancer",
        "once" if a["kind"] == "memory_proposal" => "Mémoriser",
        "once" if a["kind"] == "plan_proposal" || a["kind"] == "config_change" => "Appliquer",
        "once" => "Autoriser une fois",
        "session" if a["scheduled"] == true => "Pour cette planification",
        "session" => "Pour cette session",
        "run" => "Pour cette exécution",
        "always" => "Toujours",
        "plus5" => "+5 $",
        "plus20" => "+20 $",
        "exception" => "Garder en exception",
        "retry" => "Relancer",
        "done" => "Déjà fait",
        "deny" if a["kind"] == "effect_unknown" || a["clash"] == true => "Ignorer",
        "deny" if a["checkpoint"] == true || a["kind"] == "budget_exceeded" => "Arrêter",
        "deny" => "Refuser",
        _ => "",
    }
}

#[component]
fn Card(card: Value, thread: String) -> Element {
    let shared = store();
    let number = reference(card["id"].as_str().unwrap_or_default());
    let title_thread = if card["thread"].is_string() {
        let state = store();
        let a = state.read();
        Some(
            a.threads
                .iter()
                .find(|t| t.session == thread)
                .map(|t| t.name.clone())
                .unwrap_or_else(|| "Fil associé".into()),
        )
    } else {
        None
    };
    let mut choice = use_signal(String::new);
    let mut reason = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut outcome = use_signal(String::new);
    let selected = choice();
    if outcome.read().is_empty()
        && let Some(receipt) = shared
            .read()
            .link
            .receipt(&thread, card["id"].as_str().unwrap_or_default())
    {
        return rsx! {small{role:"status","{receipt_text(receipt)} · #{number}"}};
    }
    let subject = card["subject"].as_str().unwrap_or_default();
    let title = match subject {
        "http_fetch" => "Consulter une page web",
        "shell_exec" => "Exécuter une commande",
        "workflow_start" => "Démarrer un workflow",
        _ => subject,
    };
    let risk = match card["risk"].as_str() {
        Some("external") => "Accès externe",
        Some("destructive") => "Destructif",
        Some("write") => "Écriture",
        Some(k) => k,
        None => "",
    };
    let mut info = card["info"].clone();
    let args = info["arguments"].take();
    let why = args["pourquoi"]
        .as_str()
        .or(info["why"].as_str())
        .unwrap_or_default()
        .to_owned();
    info["why"] = Value::Null;
    let mut rest = args.clone();
    if rest["pourquoi"].is_string() {
        rest["pourquoi"] = Value::Null
    }
    let text = label(&card, &selected);
    let params = cards::decision(&card, &thread, &selected, &reason());
    let daily = info["scope"] == "jour" && selected.starts_with("plus");
    rsx! {
        div{class:"approvalBody",role:"group",aria_label:"Décision d’approbation",
            if let Some(name)=title_thread{b{"{name}"}}
            small{"{title} · {risk} · #{number}"}
            if card["double"]==true{b{"Action sensible · double confirmation"}}
            if card["kind"]=="effect_unknown"{b{"L’action a-t-elle déjà abouti ?"}}
            if card["clash"]==true{b{"Ce souvenir en contredit un autre."}}
            if !why.is_empty(){strong{"{why}"}}
            if !rest.is_null(){tools::Results{value:rest}}
            if args.is_null(){
                for k in ["items","request","changes","plan"] {
                    if !info[k].is_null(){tools::Results{value:info[k].clone()}}
                }
                tools::Results{value:{let mut more=info.clone();for key in ["items","request","changes","plan"]{more[key]=Value::Null;}more}}
            }
            details{summary{"Contexte et validité"} small{"{subject}"}
                if !args.is_null(){tools::Results{value:info}}
                small{"Expire le " {card["expires"].as_str().unwrap_or_default()}}
            }
            if !outcome.read().is_empty(){b{role:"status","{outcome}"}}
            else if selected.is_empty(){
                div{class:"approvalButtons",
                    for action in card["actions"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|k|!label(&card,k).is_empty()){
                        button{class:if action=="once"{"primary"}else{"outline"},onclick:{let k=action.to_string();move |_|choice.set(k.clone())},{label(&card,action)}}
                    }
                }
                if card["actions"]==json!([]){small{"Cette décision nécessite la mise à jour du moteur."}}
            }else{
                b{"{text} ?"}
                if selected=="deny"{input{class:"field",placeholder:"Motif facultatif",aria_label:"Motif du refus",maxlength:"250",value:"{reason}",disabled:busy(),oninput:move|e|reason.set(e.value())}}
                if ["always","session","run"].contains(&selected.as_str()){
                    if selected=="always"{small{"Une règle permanente sera créée."}}
                    if card["patterns"].as_array().is_some_and(|v|!v.is_empty()){
                        span{{scope(&card["patterns"])}}
                    }else if card["patterns"].is_null(){small{"Autorise les futures requêtes vers la même origine que cette URL."}}
                    else{small{"Cette autorisation couvre tout l’outil {title}."}}
                }
                if selected=="retry"{small{"L’action a peut-être déjà réussi. La relancer peut produire un doublon."}}
                div{class:"approvalButtons",
                    button{class:"primary",disabled:busy(),onclick:move |_|{
                        if busy(){return}
                        let Some(request)=params.clone() else {outcome.set("Demande invalide. Actualise avant de réessayer.".into());return};busy.set(true);
                        spawn(async move{
                            let result=request_card(shared, request).await;
                            outcome.set(match result{
                                Ok(v) if v["state"]=="denied"=>"Refus enregistré".into(),
                                Ok(v) if v["state"]=="approved" && daily=>"Plafond relevé. Renvoie ta demande.".into(),
                                Ok(v) if v["state"]=="approved"=>format!("Décision enregistrée · {text}"),
                                Err(e)=>format!("{e} Actualise avant de réessayer."),
                                _=>"Décision non confirmée. Actualise avant de réessayer.".into()
                            });
                            busy.set(false);
                        });
                    },if busy(){"Envoi…"}else{"Confirmer"}}
                    button{class:"outline",disabled:busy(),onclick:move |_|{choice.set(String::new());reason.set(String::new())},"Annuler"}
                }
            }
        }
    }
}

#[test]
fn scope_shows_the_site_without_internal_operators() {
    assert_eq!(
        scope(&json!([{"url":{"$origin":"https://example.org"}}])),
        "Site · https://example.org"
    );
}
