//! Cartes natives. Les scripts n'ont jamais accès aux décisions.
use super::*;
use serde_json::{Value, json};

pub(super) fn valid(id: &str) -> bool {
    id.strip_prefix("a_").is_some_and(|s| {
        s.len() == 26
            && s.bytes()
                .all(|b| b.is_ascii_digit() || b.is_ascii_uppercase())
    })
}
pub(super) fn hint<'a>(answer: &'a str, via: &str) -> Option<(&'a str, &'a str)> {
    if via != "Mac" {
        return None;
    }
    let (prefix, body) = answer.rsplit_once("⚠️  approbation requise : ")?;
    let (_, tail) = body.rsplit_once("\n→ penelope approve ")?;
    let (id, other) = tail.trim_end().split_once("   ou   penelope deny ")?;
    (id == other && valid(id)).then_some((prefix, id))
}

// Avant Face ID, ne montrer que le motif déjà présent dans le fil.
pub(super) fn preview(answer: &str) -> String {
    let Some((_, body)) = answer.rsplit_once("⚠️  approbation requise : ") else {
        return String::new();
    };
    let Some((header, tail)) = body.split_once('\n') else {
        return String::new();
    };
    let what = header
        .split_once(" (risque ")
        .map(|v| v.0)
        .unwrap_or_default();
    let Ok(v) = serde_json::from_str::<Value>(tail.split("\n→").next().unwrap_or("")) else {
        return what.to_owned();
    };
    v["pourquoi"]
        .as_str()
        .unwrap_or(what)
        .chars()
        .take(240)
        .collect()
}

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

#[cfg(any(test, feature = "apple-shell"))]
fn unavailable(route: Option<&str>) -> Option<&'static str> {
    match route {
        Some("mac") => None,
        Some("catchup") => Some("Synchronisation du Mac en cours. La demande reste en attente."),
        Some("vps") => Some("VPS actif · la décision nécessite le retour du Mac."),
        Some("offline") => Some("Mac hors ligne. La demande reste en attente."),
        _ => Some("Vérification de la connexion au Mac…"),
    }
}

async fn request_card(packet: Value) -> Result<Value, &'static str> {
    #[cfg(feature = "apple-shell")]
    {
        let method = if packet["name"] == "approval_decide" {
            "ui.decide"
        } else {
            "ui.approvals"
        };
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
    let blocked = unavailable(store().read().link.presence["state"].as_str());
    #[cfg(not(feature = "apple-shell"))]
    let blocked = None::<&str>;
    let mut busy = use_signal(|| false);
    let mut data = use_signal(|| None::<Result<Value, &'static str>>);
    let mut version = use_signal(|| 0u32);
    let request = json!({"name":"approvals","thread":thread,"id":id,"scope":"paired"});
    // Un montage, même dans un volet replié, ne doit jamais déclencher Face ID.
    let initial = cfg!(feature = "desktop");
    let mut load = move |_| {
        if busy() {
            return;
        }
        busy.set(true);
        let params = request.clone();
        spawn(async move {
            data.set(Some(request_card(params).await));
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
    rsx! {
        section{class:"approvalBox",
            div{class:"approvalHead",
                b{if id.is_empty()&&cfg!(feature="apple-shell"){"Demandes des fils associés"}else if id.is_empty(){"Demandes du Mac"}else{"Approbation"}}
                if blocked.is_none()&&!busy(){button{class:"purple",onclick:move |_|load(()),if cfg!(feature="apple-shell")&&data.read().as_ref().is_none_or(Result::is_err){"Consulter avec Face ID"}else if data.read().is_none(){"Vérifier sur le Mac"}else{"Actualiser"}}}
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
    let params = json!({"name":"approval_decide","id":card["id"],"thread":thread,"action":selected,"reason":reason(),"confirmed":true});
    let daily = info["scope"] == "jour" && selected.starts_with("plus");
    rsx! {
        div{class:"approvalBody",role:"group",aria_label:"Décision d’approbation",
            if let Some(name)=title_thread{b{"{name}"}}
            small{"{title} · {risk}"}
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
                        busy.set(true);
                        let request=params.clone();
                        spawn(async move{
                            let result=request_card(request).await;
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
fn cli_is_only_a_hint() {
    let id = "a_01234567890123456789012345";
    let line = format!(
        "⚠️  approbation requise : http_fetch (risque external)\n{{}}\n→ penelope approve {id}   ou   penelope deny {id}"
    );
    assert_eq!(hint(&line, "Mac"), Some(("", id)));
    assert!(hint(&line, "VPS").is_none());
    assert!(hint(&(line + "x"), "Mac").is_none());
}

#[test]
fn scope_shows_the_site_without_internal_operators() {
    assert_eq!(
        scope(&json!([{"url":{"$origin":"https://example.org"}}])),
        "Site · https://example.org"
    );
}

#[test]
fn online_approvals_are_independent_from_administration() {
    assert!(unavailable(Some("mac")).is_none());
    for state in [Some("catchup"), Some("offline"), Some("vps"), None] {
        assert!(unavailable(state).is_some())
    }
}
