//! Le catalogue est partagé avec Telegram. Les commandes ne deviennent jamais des messages.
use super::*;
use serde_json::{Value, json};
type Entry = [String; 5];
fn entries() -> Vec<Entry> {
    serde_json::from_str(include_str!("../assets/commands.json")).expect("catalogue de commandes")
}
pub fn select(a: &mut State, name: &str, arg: &str) {
    a.drawer = 0;
    a.query = None;
    a.modal = None;
    match name {
        "new" => {
            a.fresh();
            if !arg.is_empty() {
                a.threads[a.ti].name = arg.chars().take(60).collect()
            }
        }
        "sessions" | "switch" => a.query = Some(arg.into()),
        "accueil" if arg.is_empty() => a.modal = Some("tool/onboard.next".into()),
        "help" => a.query = Some("/".into()),
        "model" | "models" => a.modal = Some("router".into()),
        "wf" => a.nav(Library),
        "schedules" => a.nav(Rules),
        "runs" => a.nav(Missions),
        "note" => {
            a.notes.push(Note {
                name: if arg.is_empty() {
                    "Nouvelle note".into()
                } else {
                    arg.chars().take(40).collect()
                },
                body: arg.into(),
                versions: vec![],
                enabled: true,
            });
            a.ni = a.notes.len() - 1;
            a.nav(Memory)
        }
        _ => a.modal = Some(format!("cmd/{name} {arg}")),
    }
}
pub fn intercept(a: &mut State, line: &str) -> bool {
    let Some(raw) = line.strip_prefix('/') else {
        return false;
    };
    let (key, arg) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
    if entries().iter().any(|e| e[0] == key) {
        select(
            a,
            key,
            if matches!(key, "secret" | "secrets") {
                ""
            } else {
                arg.trim()
            },
        );
    } else {
        a.query = Some(format!("/{key}"));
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

fn tab(key: &str) -> Option<usize> {
    match key {
        "mcp" => Some(0),
        "secret" | "secrets" => Some(1),
        "config" => Some(2),
        "skills" => Some(4),
        "usage" => Some(7),
        "status" => Some(8),
        _ => None,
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
fn limitation(key: &str) -> Option<&'static str> {
    match key {
        "home" => Some("Le choix du sujet Telegram ne s’applique pas au compagnon."),
        _ => None,
    }
}
pub fn controls(a: &State) -> bool {
    !cfg!(feature = "apple-shell")
        || (a.link.presence["state"] == "mac" && a.link.presence["control"] == true)
}
#[component]
pub fn Action(spec: String) -> Element {
    let mut s = store();
    let (key, arg) = spec.split_once(' ').unwrap_or((&spec, ""));
    let Some(info) = entries().into_iter().find(|e| e[0] == key) else {
        return rsx! {"Commande inconnue"};
    };
    if matches!(key, "mien" | "p" | "retiens" | "forget") {
        return rsx! {crate::owner::Command{key:"{spec}",name:key.to_string(),arg:arg.to_string()}};
    }
    if key == "approvals" {
        return rsx! {crate::approvals::Inbox{}};
    }
    let mut input = use_signal(|| arg.to_string());
    let mut output = use_signal(String::new);
    let mut confirm = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut preferences = use_context::<Signal<bool>>();
    let mut target = use_context::<Signal<Option<usize>>>();
    let a = s.read();
    let session = a.threads[a.ti].session.clone();
    let command = key.to_owned();
    let enabled = controls(&a);
    let write = matches!(
        key,
        "purge"
            | "restart"
            | "rewind"
            | "run"
            | "resume"
            | "compact"
            | "close"
            | "fork"
            | "title"
            | "stop"
            | "skill"
            | "oublie"
    ) || (!input().is_empty()
        && matches!(
            key,
            "mission" | "quiet" | "approvals" | "mode" | "budget" | "projet"
        ));
    #[cfg(feature = "apple-shell")]
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
    });
    rsx! {
        h3{"/{key}"}
        p{{info[2].clone()}}
        if let Some(note)=limitation(key){p{class:"sub","{note}"}}
        else if !enabled{p{class:"sub","Contrôle du Mac indisponible. Vérifie la connexion et l’autorisation dans Pénélope · Voix."}}
        else if let Some(i)=tab(key){
            button{class:"primary",onclick:move |_|{
                target.set(Some(i));s.write().modal=None;
                #[cfg(feature="apple-shell")]
                {let _=document::eval("window.webkit.messageHandlers.penelope.postMessage('settingsStart')");}
                preferences.set(true);
            },"Ouvrir les réglages"}
        }else{
            small{"Mac · "{a.threads[a.ti].name.clone()}}
            if let Some(hint)=field(key){
                input{class:"field",aria_label:"Paramètre",placeholder:"{hint}",value:"{input}",disabled:busy(),oninput:move|e|{input.set(e.value());confirm.set(false);output.set(String::new());}}
            }
            if key=="purge"||key=="rewind"||key=="close"{p{class:"warn","Concerne uniquement la session du Mac. Le journal partagé conserve les échanges."}}
            if key=="upgrade"{p{class:"sub","Vérification de version uniquement."}}
            if key=="dream"{p{class:"sub","Aperçu sans modification de la mémoire."}}
            if confirm(){p{class:"warn","Confirmer /{key} sur le Mac ?"}}
            div{class:"row actions",
                button{class:"primary",disabled:busy(),onclick:move |_|{
                    if write&&!confirm(){confirm.set(true);return}
                    confirm.set(false);busy.set(true);output.set(String::new());
                    let packet=json!({"name":command,"input":input().trim(),"thread":session});
                    let cmd=command.clone();let thread=session.clone();
                    spawn(async move{
                        let result=call(packet).await;
                        if result.is_ok() && cmd == "title"
                            && let Some(t) = s.write().threads.iter_mut().find(|t| t.session == thread) {
                            t.name = input();
                        }
                        output.set(match result{Ok(v)=>display(&v),Err(e)=>e.into()});busy.set(false);
                    });
                },if busy(){"Connexion…"}else if confirm(){"Confirmer"}else if write{"Continuer"}else{"Consulter"}}
                button{onclick:move |_|select(&mut s.write(),"help",""),"Toutes les commandes"}
            }
            if !output().is_empty(){pre{class:"commandResult","{output}"}}
        }
    }
}
fn display(v: &Value) -> String {
    match v {
        Value::Array(rows) if rows.is_empty() => "Aucun résultat.".into(),
        Value::Array(rows) => rows
            .iter()
            .take(100)
            .map(display)
            .collect::<Vec<_>>()
            .join("\n\n"),
        Value::Object(map) => map
            .get("text")
            .and_then(Value::as_str)
            .map(str::to_string)
            .filter(|_| !map.contains_key("uid"))
            .unwrap_or_else(|| {
                map.iter()
                    .filter(|(_, v)| !v.is_null())
                    .map(|(key, v)| format!("{key} · {}", display(v)))
                    .collect::<Vec<_>>()
                    .join("\n")
            }),
        Value::String(text) => text.clone(),
        _ => v.to_string(),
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
    fn slash_commands_never_enter_sync() {
        let mut state = State::new();
        let all = entries();
        assert_eq!(all.len(), 53);
        for item in all {
            let name = &item[0];
            assert!(intercept(&mut state, &format!("/{name}")));
            assert!(state.link.queue.is_empty());
        }
        assert!(intercept(&mut state, "/secret service dummy"));
        assert!(!state.modal.as_ref().unwrap().contains("dummy"));
        assert!(intercept(&mut state, "/inconnue"));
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
        .filter(|e| e[0].starts_with(&key))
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
