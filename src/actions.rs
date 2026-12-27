//! Le catalogue est partagé avec Telegram. Les commandes ne deviennent jamais des messages.
use super::*;
use serde_json::{Value, json};
type Entry = [String; 5];
fn entries() -> Vec<Entry> {
    serde_json::from_str(include_str!("../assets/commands.json")).expect("catalogue de commandes")
}
mod intent;
mod results;
const ALIASES: &[(&str, &str)] = &[
    ("contexte", "context"),
    ("statut", "status"),
    ("état", "status"),
    ("etat", "status"),
    ("titre", "title"),
    ("aide", "help"),
    ("modèles", "models"),
    ("modeles", "models"),
    ("modèle", "model"),
    ("modele", "model"),
    ("consommation", "usage"),
    ("approbations", "approvals"),
    ("diagnostic", "doctor"),
    ("workflows", "wf"),
    ("rappel", "recall"),
];
fn canonical(key: &str) -> &str {
    ALIASES
        .iter()
        .find(|(alias, _)| *alias == key)
        .map_or(key, |(_, cmd)| cmd)
}
fn matches_prefix(name: &str, prefix: &str) -> bool {
    name.starts_with(prefix)
        || ALIASES
            .iter()
            .any(|(alias, cmd)| *cmd == name && alias.starts_with(prefix))
}
use intent::{Intent, plan};
#[derive(Clone, PartialEq)]
pub(super) struct Request {
    pub id: String,
    thread: String,
    key: String,
    input: String,
}
#[cfg(all(feature = "desktop", unix))]
pub(super) fn requires_confirmation(key: &str, arg: &str) -> bool {
    plan(key, arg) == Intent::Confirm
}
fn open_linked(a: &mut State, v: &Value) {
    let Some(key) = v["thread"].as_str() else {
        return;
    };
    let i = if let Some(i) = a.threads.iter().position(|t| t.session == key) {
        i
    } else {
        let name = a
            .link
            .titles
            .get(key)
            .cloned()
            .or_else(|| v["title"].as_str().map(String::from))
            .unwrap_or_else(|| "Conversation".into());
        a.link.removed.remove(key);
        a.link.titles.insert(key.into(), name.clone());
        a.threads.push(Thread {
            session: key.into(),
            name,
            draft: String::new(),
            posts: vec![],
        });
        a.save_metadata();
        a.threads.len() - 1
    };
    a.thread(i)
}
pub fn select(a: &mut State, name: &str, arg: &str) {
    let arg = arg.trim();
    a.drawer = 0;
    a.query = None;
    a.modal = None;
    a.command = None;
    a.error.clear();
    match plan(name, arg) {
        Intent::New => {
            a.fresh();
            if !arg.is_empty() {
                select(a, "title", arg)
            }
        }
        Intent::Threads => {
            let q = arg.to_lowercase();
            let mut hits = a
                .threads
                .iter()
                .enumerate()
                .filter(|(_, t)| t.name.to_lowercase() == q || t.session == arg)
                .map(|(i, _)| i);
            if !arg.is_empty()
                && let Some(i) = hits.next()
                && hits.next().is_none()
            {
                a.thread(i)
            } else {
                a.query = Some(arg.into())
            }
        }
        Intent::Picker => {
            a.modal = Some(if arg.is_empty() {
                "router".into()
            } else {
                format!("router/{arg}")
            })
        }
        Intent::Page(page) => a.nav(page),
        Intent::Help => a.query = Some(format!("/{}", arg.trim_start_matches('/'))),
        Intent::Welcome => a.modal = Some("tool/onboard.next".into()),
        Intent::Hint(msg) => a.error = msg.into(),
        Intent::Need(hint) => {
            a.nav(Chat);
            a.threads[a.ti].draft = format!("/{name} {arg}");
            a.error = hint.into();
        }
        Intent::Direct | Intent::Settings(_) => {
            a.nav(Chat);
            let thread = a.threads[a.ti].session.clone();
            if name == "title"
                && (!controls(a) || cfg!(all(feature = "web", not(feature = "apple-shell"))))
            {
                a.rename(&thread, arg);
                if a.error.is_empty() {
                    a.error = if a.link.routing {
                        "Fil renommé · contrôle de la session Mac désactivé"
                    } else {
                        "Fil renommé sur cet appareil"
                    }
                    .into()
                }
                return;
            }
            a.command = Some(Request {
                id: live::id(),
                thread,
                key: name.into(),
                input: arg.into(),
            });
        }
        Intent::Form | Intent::Confirm => a.modal = Some(format!("cmd/{name} {arg}")),
    }
}
pub fn intercept(a: &mut State, line: &str) -> bool {
    let Some(raw) = line.strip_prefix('/') else {
        return false;
    };
    let (key, arg) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
    let normalized = key.to_lowercase();
    let key = canonical(&normalized);
    if entries().iter().any(|e| e[0] == key) {
        select(
            a,
            key,
            if key == "secret"
                && arg.trim().starts_with("rm ")
                && arg.split_whitespace().count() == 2
            {
                arg.trim()
            } else if matches!(key, "secret" | "secrets") {
                ""
            } else {
                arg.trim()
            },
        );
    } else {
        a.query = None;
        a.command = None;
        a.error = "Commande inconnue. Corrige le nom ou utilise /help.".into();
        a.threads[a.ti].draft = line.into();
        a.drawer = 0;
    }
    true
}
#[component]
pub fn Choices(query: String) -> Element {
    let mut s = store();
    let all = use_hook(entries);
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

fn field(key: &str) -> Option<&'static str> {
    Some(match key {
        "title" | "fork" => "Titre du fil",
        "rewind" => "Nombre de tours",
        "projet" => "Projet ou aucun",
        "budget" => "Plafond en USD, off ou vide pour consulter",
        "mode" => "ask, reads, auto ou default",
        "mission" => "Objectif --check commande, status ou stop",
        "run" => "Identifiant du workflow suivi de paramètres clé=valeur",
        "resume" => "Identifiant de l’exécution",
        "appris" => "Nombre de jours",
        "accueil" => "profil, outils, style ou limites",
        "pratique" | "oublie" => "Identifiant de mémoire (UID)",
        "recall" => "Recherche dans la mémoire",
        "quiet" => "Plage horaire ou vide pour consulter",
        "skill" => "Nom de la skill à restaurer",
        "logs" => "Serveur MCP",
        "approvals" => "Demandes à valider",
        "purge" => "Recopie PURGER pour effacer le contenu de la session du Mac",
        _ => return None,
    })
}
pub fn controls(a: &State) -> bool {
    !cfg!(feature = "apple-shell")
        || (a.link.presence["state"] == "mac" && a.link.presence["control"] == true)
}
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
pub(super) fn limited_read(name: &str, arg: &str) -> bool {
    match name {
        "context" | "status" | "mode" | "quiet" => arg.is_empty(),
        "budget" => matches!(arg, "" | "session"),
        "usage" => matches!(
            arg,
            "" | "turn"
                | "turns"
                | "tours"
                | "day"
                | "jours"
                | "model"
                | "models"
                | "modèles"
                | "modeles"
                | "session"
                | "sessions"
                | "role"
                | "roles"
                | "rôles"
        ),
        _ => false,
    }
}
const OFFLINE: &str = "Contrôle du Mac indisponible. Dans Voix sur le Mac, active l’accès iPhone et autorise les réglages.";
#[component]
pub(super) fn ReplyCard(req: Request) -> Element {
    let mut s = store();
    let mut preferences = use_context::<Signal<bool>>();
    let mut target = use_context::<Signal<Option<(usize, String)>>>();
    let mut result = use_signal(|| None::<Result<Value, &'static str>>);
    let key = req.key.clone();
    let enabled = controls(&s.peek());
    #[cfg(feature = "apple-shell")]
    let limited =
        !enabled && s.peek().link.presence["state"] == "mac" && limited_read(&key, &req.input);
    #[cfg(not(feature = "apple-shell"))]
    let limited = false;
    #[cfg(feature = "apple-shell")]
    use_drop(move || {
        if (enabled || limited) && !*preferences.peek() {
            let _ =
                document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
        }
    });
    use_future(move || {
        let req = req.clone();
        async move {
            if !enabled && !limited {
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
            let packet = json!({"name":req.key,"input":req.input,"thread":req.thread});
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
            if req.key == "switch"
                && let Ok(v) = &reply
            {
                open_linked(&mut s.write(), v);
                return;
            }
            if req.key == "title"
                && let Ok(v) = &reply
                && let Some(title) = v["title"].as_str()
            {
                let mut x = s.write();
                x.rename(&req.thread, title);
                x.command = None;
                return;
            }
            if req.key == "note" && reply.is_ok() {
                let mut x = s.write();
                x.command = None;
                x.error = "Note enregistrée dans le journal du jour.".into();
                return;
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
    if matches!(key, "mien" | "p" | "retiens" | "forget" | "oublie") {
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
    let mut output = use_signal(|| None::<Result<Value, &'static str>>);
    let mut busy = use_signal(|| false);
    let mut purge = use_signal(String::new);
    let label = match key {
        "purge" => "Effacer le contenu de cette session sur le Mac",
        "close" => "Fermer cette session sur le Mac et vider sa file",
        "fork" => "Dupliquer la session du Mac",
        "rewind" => "Retirer les derniers tours de la session du Mac",
        "compact" => "Compacter le contexte",
        "restart" => "Redémarrer le moteur du Mac",
        "upgrade" if arg == "rollback" => "Restaurer la version précédente et redémarrer le moteur",
        "upgrade" => "Installer la mise à jour et redémarrer le moteur",
        "mode" => "Changer les autorisations du fil",
        "run" => "Lancer le workflow",
        "resume" => "Reprendre le workflow",
        "mission" if arg == "stop" => "Arrêter la mission",
        "mission" => "Lancer la mission avec sa commande de vérification",
        "budget" => "Modifier le plafond en dollars",
        "skill" => "Restaurer la version précédente de la skill",
        "projet" => "Modifier le projet du fil",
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
                Ok(v)=>rsx!{tools::Results{value:v.clone()}},
                Err(e)=>rsx!{p{class:"warn","{e}"}},
            }
        }else{
            small{"Mac · "{thread.name.clone()}}
            if !arg.is_empty(){div{class:"message","{arg}"}}
            if matches!(key,"close"|"purge"|"rewind"){p{class:"warn","Le journal partagé conserve les échanges."}}
            if key=="purge"{input{class:"field",placeholder:"Recopie PURGER",value:"{purge}",oninput:move|e|purge.set(e.value())}}
            div{class:"row actions",
                button{disabled:busy(),onclick:move |_|s.write().modal=None,"Annuler"}
                button{class:"primary",disabled:busy()||(key=="purge"&&purge()!="PURGER"),onclick:move |_|{
                    if busy(){return}
                    busy.set(true);
                    let packet=json!({"name":command,"input":argument,"thread":session,"confirmed":true,"proof":purge()});
                    let fork=command=="fork";
                    spawn(async move{
                        let reply=call(packet).await;
                        if fork && let Ok(v)=&reply {open_linked(&mut s.write(),v);return}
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
        let _ = params;
        Err("Moteur indisponible sur le Web")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slash_commands_never_enter_chat() {
        let mut state = State::new();
        let all = entries();
        assert_eq!(all.len(), 53);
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
            state.threads[state.ti].draft = line.into();
            state.send(false);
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

fn prefix(draft: &str) -> Option<String> {
    let key = draft.strip_prefix('/')?;
    (!key.contains(char::is_whitespace)).then(|| key.to_lowercase())
}
#[component]
pub fn Suggestions() -> Element {
    let mut s = store();
    let a = s.read();
    let all = use_hook(entries);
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
fn slash_only_at_start() {
    assert_eq!(prefix("/"), Some(String::new()));
    assert_eq!(prefix("/Mo"), Some("mo".into()));
    assert_eq!(prefix("/model "), None);
    assert_eq!(prefix("texte /"), None);
}

#[test]
fn title_is_bound_to_the_original_thread_and_survives_refresh() {
    let mut a = State::new();
    a.receive(json!({"seq":1,"routing":1,"turns":[]}), false);
    a.threads[0].draft = "/title  Voyage au Japon ".into();
    a.send(false);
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
        ("run", "review"),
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
