//! Navigation et présentation des commandes résolues par le cœur.
use super::*;
#[cfg(test)]
use penelope_companion::actions::ALIASES;
pub use penelope_companion::actions::Request;
use penelope_companion::actions::{
    self as commands, Access, Client, Effect, Intent, Outcome, Parsed, entries, matches_prefix,
    plan, prefix,
};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
mod personal;
mod results;

const CLIENT: Client = if cfg!(feature = "apple-shell") {
    Client::Phone
} else if cfg!(feature = "web") {
    Client::Browser
} else {
    Client::Desktop
};
fn open_linked(a: &mut State, v: &Value) {
    let n = a.threads.len();
    if let Some(i) = commands::open_linked(a, v) {
        if a.threads.len() != n {
            a.save_metadata();
        }
        a.thread(i);
    }
}
fn retired(key: &str) -> bool {
    matches!(key, "wf" | "workflows" | "run" | "runs" | "resume")
}
pub fn select(a: &mut State, name: &str, arg: &str) {
    a.drawer = 0;
    a.query = None;
    a.modal = None;
    a.command = None;
    a.error.clear();
    if retired(name) {
        a.error = "Historique V1 · lecture seule".into();
        return;
    }
    if name == "mission" && arg == "stop" && a.tracking.current(&a.threads[a.ti].session).is_none()
    {
        a.error = "Actualise la mission du fil avant de l’arrêter.".into();
        return;
    }
    let selection = a.select_command(CLIENT, name, arg);
    if let Some(i) = selection.focus {
        a.thread(i);
    }
    match selection.effect {
        Effect::None => {}
        Effect::Threads(query) => a.query = Some(query),
        Effect::Picker(query) => {
            a.modal = Some(if query.is_empty() {
                "router".into()
            } else {
                format!("router/{query}")
            })
        }
        Effect::Page(page) => a.nav(page),
        Effect::Help(query) => a.query = Some(format!("/{query}")),
        Effect::Welcome => a.modal = Some("tool/onboard.next".into()),
        Effect::Hint(msg) => a.error = msg.into(),
        Effect::Need(hint) => {
            a.nav(Chat);
            a.error = hint.into();
        }
        Effect::Renamed => {
            a.nav(Chat);
            a.save_metadata();
            if a.error.is_empty() {
                a.error = if a.link.routing {
                    "Fil renommé · contrôle de la session Mac désactivé"
                } else {
                    "Fil renommé sur cet appareil"
                }
                .into()
            }
        }
        Effect::Submit(request) => {
            a.nav(Chat);
            a.command = Some(request);
        }
        Effect::Form(spec) => a.modal = Some(format!("cmd/{spec}")),
    }
}
pub fn intercept(a: &mut State, line: &str) -> bool {
    match commands::parse(line) {
        Parsed::Message => return false,
        Parsed::Command(key, arg) => select(a, &key, arg),
        Parsed::Unknown => {
            a.query = None;
            a.command = None;
            a.error = "Commande inconnue. Corrige le nom ou utilise /help.".into();
            let i = a.ti;
            a.threads[i].draft = line.into();
            a.drawer = 0;
        }
    }
    true
}
#[component]
pub fn Choices(query: String) -> Element {
    let mut s = store();
    let all = use_hook(|| entries().into_iter().collect::<Vec<_>>());
    let needle = query.trim_start_matches('/').trim();
    let mut hits = all
        .iter()
        .filter(|e| {
            e[0].contains(needle)
                || matches_prefix(&e[0], needle)
                || (!query.starts_with('/') && e[1..3].join(" ").to_lowercase().contains(needle))
        })
        .collect::<Vec<_>>();
    hits.sort_by_key(|e| !e[0].starts_with(needle));
    rsx! {
        div{class:"label","Commandes · {hits.len()}"}
        if hits.is_empty(){p{class:"sub","Aucune commande. Tape /help pour voir tout le catalogue."}}
        for [name,category,desc,_,_] in hits{
            button{key:"{name}",class:"actionChoice",onclick:{let name=name.clone();move |_|select(&mut s.write(),&name,"")},
                span{class:"grow",strong{"/{name}"}small{"{desc}"}}small{"{category}"}
            }
        }
    }
}

pub fn controls(a: &State) -> bool {
    CLIENT.controls(&a.link.presence)
}
const OFFLINE: &str = "Contrôle du Mac indisponible. Sur le Mac, ouvre Pénélope → Accès iPhone et vérifie la liaison.";
#[component]
pub(super) fn ReplyCard(req: Request) -> Element {
    let mut s = store();
    let mut preferences = use_context::<Signal<bool>>();
    let mut target = use_context::<Signal<Option<(usize, String)>>>();
    let mut result = use_signal(|| None::<Result<Value, &'static str>>);
    let key = req.key.clone();

    let access = CLIENT.access(&s.peek().link.presence, &req);
    let enabled = access != Access::Blocked;
    #[cfg(feature = "apple-shell")]
    let limited = access == Access::Read;
    #[cfg(feature = "apple-shell")]
    use_drop(move || {
        if enabled && !*preferences.peek() {
            let _ =
                document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        }
    });
    use_future(move || {
        let req = req.clone();
        async move {
            if !enabled {
                result.set(Some(Err(OFFLINE)));
                return;
            }
            if let Intent::Settings(i) = plan(&req.key, &req.input) {
                target.set(Some((i, req.input.clone())));
                #[cfg(feature = "apple-shell")]
                {
                    let _ = document::eval(
                        "window.webkit.messageHandlers.penelope.postMessage('settingsStart')",
                    );
                }
                preferences.set(true);
                s.write().command = None;
                return;
            }
            let last = s.peek().context_key(&req.thread);
            let packet = req.packet();
            #[cfg(feature = "apple-shell")]
            let reply = if limited {
                settings::rpc::call("ui.read", packet).await
            } else {
                call(packet).await
            };
            #[cfg(not(feature = "apple-shell"))]
            let reply = call(packet).await;
            if s.peek().command.as_ref().is_none_or(|r| r.id != req.id) {
                return;
            }

            if let Ok(v) = &reply {
                if req.key == "context" {
                    s.write().record_context(&req.thread, last, &req.key, v);
                }
                match req.outcome(v) {
                    Outcome::Open => {
                        open_linked(&mut s.write(), v);
                        return;
                    }
                    Outcome::Renamed(title) => {
                        let mut x = s.write();
                        x.rename(&req.thread, title);
                        x.command = None;
                        return;
                    }
                    Outcome::SavedNote => {
                        let mut x = s.write();
                        x.command = None;
                        x.error = "Note enregistrée dans le journal du jour.".into();
                        return;
                    }
                    Outcome::Show => {}
                }
            }
            result.set(Some(reply))
        }
    });
    rsx! {
        div{class:"wrap slashReply",
            div{class:"row",strong{class:"grow","/{key}"}Btn{icon:"x",tip:"Masquer le résultat",onclick:move |_|s.write().command=None}}
            match &*result.read(){
                None=>rsx!{small{"Connexion au Mac…"}},
                Some(Err(e))=>rsx!{p{class:"warn","{e}"}
                    if *e==OFFLINE {button{onclick:move |_|{
                        let mut state=s.write();
                        if let Some(r)=state.command.take(){select(&mut state,&r.key,&r.input)}
                    },"Vérifier l’accès"}}
                },
                Some(Ok(v))=>results::render(&key,v),
            }
        }
    }
}
#[component]
pub fn Action(spec: String) -> Element {
    let mut s = store();
    let (key, arg) = spec.split_once(' ').unwrap_or((&spec, ""));
    if commands::owner::Kind::parse(key).is_some() {
        return rsx! {crate::owner::Command{key:"{spec}",name:key.to_string(),arg:arg.to_string()}};
    }
    if key == "approvals" {
        return rsx! {crate::approvals::Inbox{}};
    }
    if plan(key, arg) != Intent::Confirm {
        return rsx! {p{"Commande invalide."}};
    }
    let a = s.read();
    let thread = &a.threads[a.ti];
    let command = key.to_owned();
    let argument = arg.to_string();
    let session = thread.session.clone();
    let stop_id = use_hook(|| a.tracking.current(&session).map(|m| m.id.clone()));
    let mut output = use_signal(|| None::<Result<Value, &'static str>>);
    let mut busy = use_signal(|| false);
    let mut purge = use_signal(String::new);
    let label = match key {
        "purge" => "Effacer le contenu de cette session sur le Mac",
        "close" => "Fermer cette session sur le Mac et vider sa file",
        "fork" => "Dupliquer la session du Mac",
        "rewind" => "Retirer les derniers tours de la session du Mac",
        "compact" => "Résumer le contexte",
        "restart" => "Redémarrer le moteur du Mac",
        "upgrade" if arg == "rollback" => "Restaurer la version précédente et redémarrer le moteur",
        "upgrade" => "Installer la mise à jour et redémarrer le moteur",
        "mode" => "Changer les autorisations du fil",
        "mission" if arg == "stop" => "Arrêter la mission",
        "mission" => "Lancer la mission avec sa commande de vérification",
        "budget" => "Modifier le plafond en dollars",
        "skill" => "Restaurer la version précédente de la skill",
        "projet" if arg.starts_with(":oublier ") => "Oublier le souvenir et ses dérivés",
        "projet" if arg.starts_with(":corriger ") => "Enregistrer une correction",
        "projet" => "Confirmer le changement de projet ou de mémoire",
        "quiet" => "Changer les heures silencieuses",
        "dream" => "Consolider la mémoire du Mac",
        _ => "Confirmer l’action",
    };
    #[cfg(feature = "apple-shell")]
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
    });
    rsx! {
        h3{"{label}"}
        if !controls(&a){p{"{OFFLINE}"}}
        else if let Some(reply)=&*output.read(){
            match reply{
                Ok(v) if key=="projet"=>rsx!{personal::Memory{data:v.clone()}},
                Ok(v) if key=="compact"=>rsx!{p{{v["text"].as_str().unwrap_or("Demande traitée par le Mac.")}}},
                Ok(v)=>rsx!{tools::Results{value:v.clone()}},
                Err(e)=>rsx!{p{class:"warn","{e}"}},
            }
        }else{
            small{"Mac · "{thread.name.clone()}}
            if key=="mission" && arg=="stop" { small{{stop_id.clone().unwrap_or_default()}} }
            if key=="compact"{p{"Pénélope résumera les anciens échanges pour libérer du contexte. Les messages resteront visibles dans le fil."}}
            if !arg.is_empty(){div{class:"message","{arg}"}}
            if matches!(key,"close"|"purge"|"rewind"){p{class:"warn","Le journal partagé conserve les échanges."}}
            if key=="purge"{input{class:"field",placeholder:"Recopie PURGER",value:"{purge}",oninput:move|e|purge.set(e.value())}}
            div{class:"row actions",
                button{disabled:busy(),onclick:move |_|s.write().modal=None,"Annuler"}
                button{class:"primary",disabled:busy()||!commands::proof_valid(key,&purge()),onclick:move |_|{
                    if busy(){return}
                    let Some(mut packet)=commands::confirmed(&command,&argument,&session,&purge()) else{return};busy.set(true);
                    if command=="mission" && argument=="stop" {
                        let Some(id)=stop_id.clone() else { busy.set(false);return };
                        packet["mission_id"]=Value::String(id);
                    }
                    let fork=command=="fork";
                    let action=command.clone();
                    let thread_id=session.clone();
                    let last=s.peek().context_key(&session);
                    spawn(async move{
                        let reply=call(packet).await;
                        if fork && let Ok(v)=&reply {open_linked(&mut s.write(),v);return}
                        if action=="mission" {s.write().tracking.invalidate(&thread_id);}
                        if action=="compact" && let Ok(v)=&reply{s.write().record_context(&thread_id,last,&action,v);}
                        output.set(Some(reply));busy.set(false);
                    });
                },if busy(){"En cours…"}else{"Confirmer"}}
            }
        }
    }
}
pub(super) async fn call(params: Value) -> Result<Value, &'static str> {
    #[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
    return settings::rpc::call("ui.command", params).await;
    #[cfg(not(any(feature = "apple-shell", all(feature = "desktop", unix))))]
    {
        let result =
            live::exchange(serde_json::json!({"admin":{"method":"ui.command","params":params}}))
                .await
                .ok_or("Moteur local indisponible")?;
        result
            .get("result")
            .cloned()
            .ok_or("Action indisponible sur le Web local")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slash_commands_never_enter_chat() {
        let mut state = State::new();
        let all = entries();
        assert_eq!(all.len(), 49);
        for item in all {
            let name = &item[0];
            let sample = item[3].split_once(' ').map_or("", |(_, arg)| arg);
            for arg in ["", sample] {
                assert!(
                    !matches!(plan(name, arg), Intent::Hint("Commande inconnue.")),
                    "Route manquante /{name}"
                );
            }
            assert!(intercept(&mut state, &format!("/{name}")));
            assert!(state.link.queue.is_empty());
        }
        for old in ["/run review", "/wf", "/workflows", "/resume r", "/runs"] {
            assert!(intercept(&mut state, old));
            assert!(
                state.modal.is_none() && state.command.is_none() && state.link.queue.is_empty()
            );
        }
        assert!(intercept(&mut state, "/secret service dummy"));
        assert_eq!(state.command.as_ref().unwrap().input, "");
        assert!(intercept(&mut state, "/inconnue"));
        assert!(state.query.is_none());
        assert_eq!(state.threads[state.ti].draft, "/inconnue");
        for (alias, name) in ALIASES {
            assert!(entries().iter().any(|e| e[0] == *name));
            assert!(matches_prefix(name, alias));
        }
        for line in ["/contexte", "/CONTEXT ", "/Contexte"] {
            let ti = state.ti;
            state.threads[ti].draft = line.into();
            state.send();
            assert_eq!(state.command.as_ref().unwrap().key, "context");
            assert!(state.query.is_none() && state.modal.is_none());
        }
        assert!(!intercept(&mut state, "ok"));
    }
    #[test]
    fn fallback_is_scoped_and_survives_a_poll() {
        let mut state = State::new();
        let name = state.threads[0].session.clone();
        let remote = json!({"seq":2,"routing":1,"presence":{"state":"mac"},"notes":[{"session":"ui-fallback-v1","name":name,"value":"test/cloud"}]});
        state.receive(remote, false);
        state.enqueue("test".into());
        assert_eq!(state.link.queue.last().unwrap()["model"], "test/cloud");
        state.fresh();
        state.enqueue("test".into());
        assert!(state.link.queue.last().unwrap().get("model").is_none());
        state.receive(json!({"seq":3,"routing":1,"presence":{"state":"vps"},"turns":[{"id":"ui-1","session":name,"model":"test/cloud","result":{"host":"mac","state":"answered","text":"ok"}}]}),false);
        assert_eq!(state.threads[0].posts.last().unwrap().via, "Mac");
        assert_eq!(controls(&state), !cfg!(feature = "apple-shell"));
    }
}

#[component]
pub fn Suggestions() -> Element {
    let mut s = store();
    let a = s.read();
    let all = use_hook(|| entries().into_iter().collect::<Vec<_>>());
    let Some(key) = prefix(&a.threads[a.ti].draft) else {
        return rsx! {};
    };
    let hits = all
        .iter()
        .filter(|e| matches_prefix(&e[0], &key))
        .collect::<Vec<_>>();
    rsx! {
        if !hits.is_empty(){
            div{class:"slashList scroll",role:"group",aria_label:"Commandes disponibles",
                for [name,_,desc,_,_] in hits{
                    button{key:"{name}",aria_label:"/{name}",onclick:{let name=name.clone();move |_|{
                        let mut x=s.write();let i=x.ti;
                        x.threads[i].draft=format!("/{name} ");
                        let _=document::eval("document.querySelector('.composer textarea')?.focus({preventScroll:true})");
                    }},strong{"/{name}"}span{class:"cut","{desc}"}}
                }
            }
        }
    }
}
#[test]
fn title_is_bound_to_the_original_thread_and_survives_refresh() {
    let mut a = State::new();
    a.receive(
        json!({"seq":1,"routing":1,"presence":{"state":"mac","control":true},"turns":[]}),
        false,
    );
    a.threads[0].draft = "/title  Voyage au Japon ".into();
    a.send();
    assert!(a.modal.is_none());
    let req = a.command.take().unwrap();
    assert_eq!(req.input, "Voyage au Japon");
    a.threads[0].draft = "brouillon".into();
    a.fresh();
    a.rename(&req.thread, "Voyage au Japon");
    assert_eq!(a.threads[0].name, "Voyage au Japon");
    assert_ne!(a.threads[a.ti].name, "Voyage au Japon");
    assert_eq!(a.link.queue.len(), 1);
    assert_eq!(a.link.queue[0]["op"], "note");
    let snapshot = json!({"seq":2,"routing":1,"notes":[{"session":"ui-titles-v1","name":"ui-main","value":"Voyage au Japon"}],"turns":[{"session":"ui-main","question":"Autre texte","id":"x","result":{"host":"mac","state":"answered","text":"ok"}}]});
    let mut b = State::new();
    b.receive(snapshot.clone(), false);
    assert_eq!(b.threads[0].name, "Voyage au Japon");
    b.rename("ui-main", "Nouveau titre");
    b.receive(snapshot, false);
    assert_eq!(b.threads[0].name, "Nouveau titre");
}
#[test]
fn slash_read_write_and_missing_arguments() {
    for (cmd, arg) in [
        ("usage", "turn"),
        ("status", ""),
        ("mission", "status"),
        ("mode", ""),
        ("budget", "sessions"),
        ("title", "Bali"),
        ("skill", "revue"),
        ("mcp", "logs redmine"),
        ("note", "Essai"),
    ] {
        assert!(matches!(plan(cmd, arg), Intent::Direct), "{cmd}");
    }
    for (cmd, arg) in [
        ("purge", ""),
        ("restart", ""),
        ("mode", "auto"),
        ("budget", "session 5"),
        ("upgrade", "install"),
        ("mission", "stop"),
        ("dream", ""),
        ("skill", "rollback revue"),
    ] {
        assert!(matches!(plan(cmd, arg), Intent::Confirm), "{cmd}");
    }
    let mut a = State::new();
    assert!(intercept(&mut a, "/title"));
    assert_eq!(a.threads[0].draft, "/title ");
    assert!(a.modal.is_none());
    assert!(intercept(&mut a, "/models deepseek"));
    assert_eq!(a.modal.as_deref(), Some("router/deepseek"));
}

#[cfg(all(test, feature = "apple-shell"))]
#[test]
fn title_without_control_does_not_issue_a_mac_command() {
    let mut a = State::new();
    a.receive(json!({"seq":1,"routing":1,"turns":[]}), false);
    a.threads[0].draft = "/title Voyage".into();
    a.send();
    assert!(a.command.is_none());
    assert_eq!(a.threads[0].name, "Voyage");
    assert_eq!(a.link.queue.len(), 1);
    assert_eq!(a.link.queue[0]["op"], "note");
}
