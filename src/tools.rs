//! Registre fermé partagé par la recherche, les écrans métier et le pont du Mac.
//! Chaque opération définit son contexte, sa saisie et son niveau de confirmation.
use super::*;
use serde_json::{Value, json};

pub struct Tool {
    pub group: &'static str,
    pub name: &'static str,
    pub method: &'static str,
    field: &'static str,
    hint: &'static str,
    write: bool,
}
macro_rules! tools {
    ($( $group:literal => [$(($name:literal,$method:literal,$field:literal,$hint:literal,$write:literal)),* $(,)?] ),* $(,)?) => {
        pub static TOOLS:&[Tool]=&[$($(Tool{group:$group,name:$name,method:$method,field:$field,hint:$hint,write:$write},)*)*];
    }
}
tools! {
    "Conversation"=>[
        ("Exporter le fil sur le Mac","export","","",true),
        ("Détail du dernier tour", "audit.show", "", "", false),
        ("Utiliser ce fil dans le terminal", "session.switch", "", "", true),

        ("Contexte du fil","context","","",false),
        ("Arrêter les traitements du fil","chat.stop","","",true),
        ("Modèle du fil","session.model","","",false),
        ("Estimer la purge du fil","session.purge_preview","","",false),
        ("Plan de travail du fil","wf.plan.show","","",false),
        ("État de la mission","mission.status","","",false),
    ],
    "Missions"=>[
        ("Demandes à valider","approvals","","",false),
        ("Tâches du Mac","jobs","","",false),
        ("Intentions en attente","intent.list","","",false),
        ("Annuler une intention","intent.cancel","id","Identifiant de l’intention",true),
        ("Autorisations permanentes","policies","","",false),
        ("Révoquer une autorisation","policy.revoke","id","Identifiant de la règle",true),
    ],
    "Workflows"=>[
        ("Valider le workflow du Mac", "wf.validate", "id", "Identifiant du workflow", false),
        ("Espaces de travail Git", "wf.worktrees", "", "", false),
        ("Piloter une exécution", "wf.control", "run", "Identifiant de l’exécution", true),

        ("Workflows du Mac","wf.list","","",false),
        ("Définition du workflow","wf.show","id","Identifiant du workflow",false),
        ("Exécutions du Mac","wf.runs","","",false),
        ("Trace d’une exécution","wf.trace","run","Identifiant de l’exécution",false),
    ],
    "Automatisations"=>[
        ("Planifier un workflow", "schedule.add", "workflow", "Identifiant du workflow sur le Mac", true),
        ("Rediriger vers le propriétaire", "schedule.move", "id", "Identifiant de la planification", true),

        ("Planifications du Mac","schedule.list","","",false),
        ("Mettre en pause","schedule.pause","id","Identifiant de la planification",true),
        ("Reprendre la planification","schedule.resume","id","Identifiant de la planification",true),
        ("Exécuter maintenant","schedule.run_now","id","Identifiant de la planification",true),
        ("Supprimer la planification","schedule.rm","id","Identifiant de la planification",true),
    ],
    "Mémoire"=>[
        ("Proposer de scinder un souvenir", "mem.split", "uid", "Identifiant du souvenir", true),

        ("Rechercher un souvenir","mem.search","query","Texte à rechercher",false),
        ("Souvenirs proposés","mem.candidates","","",false),
        ("Changements de mémoire","mem.diff","since","Depuis le (AAAA-MM-JJ)",false),
        ("Historique d’une note","mem.history","uid","Identifiant de la note",false),
        ("Signaux d’un souvenir","mem.signals","uid","Identifiant du souvenir",false),
        ("Restaurer une version","mem.restore","id","Numéro de version",true),
        ("Examiner les doublons","mem.reclaim","","",false),
        ("Réindexer la mémoire","mem.reindex","","",true),
        ("Retraiter les entrées rejetées","mem.retry_rejected","","",true),
    ],
    "Modèles"=>[
        ("État de la connexion Codex", "model.auth", "", "", false),

        ("Simuler le routage","model.route_test","text","Message de test sans inférence",false),
        ("Activer un profil","model.profile","name","Nom du profil existant",true),
        ("Rétablir le rôle par défaut","model.unset","target","Nom du rôle",true),
    ],
    "Skills"=>[
        ("Installer une skill", "skill.install", "source", "Dépôt GitHub et chemin de la skill", true),

        ("Détails d’une skill","skill.show","name","Nom de la skill",false),
        ("Restaurer la version précédente","skill.rollback","name","Nom de la skill",true),
    ],
    "Hooks"=>[
        ("Exécuter un test du hook", "hooks.test", "name", "Nom du hook", true),
("Détails du hook","hooks.show","name","Nom du hook",false)],
    "Vault de notes"=>[
        ("Vérifier les liens","vault.lint","","",false),
        ("Synchroniser le coffre","vault.sync","","",true),
    ],
    "Configuration"=>[("Personnaliser Pénélope","onboard.next","","",true)],
    "Moteur"=>[
        ("Emplacements du Mac", "paths", "", "", false),
        ("Créer une sauvegarde locale", "backup", "", "", true),
        ("Aperçu de l’import Hermes", "import.hermes", "", "", false),
        ("Réindexer l’historique", "history.reindex", "", "", true),
        ("Reconstruire les vues du journal", "store.rebuild", "", "", true),
        ("Arrêter le moteur", "shutdown", "", "", true),

        ("État de la configuration","config.status","","",false),
        ("Sessions du Mac","session.list","","",false),
        ("Vérifier le journal d’audit","audit.verify","","",false),
        ("Vérifier l’historique","history.verify","","",false),
        ("Métriques du moteur","metrics","","",false),
        ("Diagnostic du Mac","doctor","","",false),
    ],
}

pub fn desktop_only(method: &str) -> bool {
    matches!(
        method,
        "store.rebuild"
            | "shutdown"
            | "backup"
            | "history.reindex"
            | "import.hermes"
            | "skill.install"
            | "hooks.test"
            | "paths"
            | "audit.show"
    )
}
pub fn visible(t: &Tool) -> bool {
    !cfg!(feature = "apple-shell") || !desktop_only(t.method)
}
#[cfg(all(feature = "desktop", unix))]
pub fn prepare(
    method: &str,
    arg: &str,
    session: impl FnOnce() -> Result<String, &'static str>,
) -> Result<(&'static str, Value), &'static str> {
    let tool = TOOLS
        .iter()
        .find(|t| t.method == method)
        .ok_or("Action inconnue")?;
    let arg = arg.trim();
    if tool.field.is_empty() != arg.is_empty() || arg.len() > 4096 {
        return Err("Saisie invalide");
    }
    let mut data = json!({});
    if !tool.field.is_empty() {
        data[tool.field] = json!(arg)
    }
    if tool.group == "Conversation" {
        data["session"] = json!(session()?);
    }
    match method {
        "backup" => data = json!({"snapshot":true}),
        "model.auth" => data = json!({"action":"status"}),
        "import.hermes" => data = json!({"apply":false,"test":false}),
        "schedule.move" => data["private"] = json!(true),
        "wf.control" => {
            let (op, run) = arg.split_once('|').ok_or("Opération requise")?;
            if !["pause", "resume", "cancel", "retry-step"].contains(&op) || run.is_empty() {
                return Err("Opération invalide");
            }
            data = json!({"op":op,"run":run});
        }
        "schedule.add" => {
            let (time, id) = arg.split_once('|').ok_or("Horaire requis")?;
            let (hr, min) = time.split_once(':').ok_or("Horaire invalide")?;
            let hr = hr.parse::<u8>().map_err(|_| "Heure requise")?;
            let min = min.parse::<u8>().map_err(|_| "Minute requise")?;
            if hr > 23 || min > 59 || id.is_empty() {
                return Err("Horaire ou workflow invalide");
            }
            data = json!({"kind":"cron","spec":{"expr":format!("{min} {hr} * * *")},"target":{"type":"workflow","workflowId":id,"params":{}}});
        }

        "model.profile" => data["action"] = json!("use"),
        "mem.reclaim" => data["dry_run"] = json!(true),
        "mem.restore" => data["id"] = json!(arg.parse::<u64>().map_err(|_| "Numéro attendu")?),
        _ => {}
    }
    Ok((tool.method, data))
}

#[component]
pub fn Results(value: Value) -> Element {
    match value {
        Value::Null => rsx! {small{"Aucun résultat"}},
        Value::Bool(b) => rsx! {span{if b{"Oui"}else{"Non"}}},
        Value::Object(map) if map.is_empty() => rsx! {small{"Aucun élément"}},
        Value::Object(map) => rsx! {div{class:"facts",
            for (key,v) in map.into_iter().filter(|(_,v)|!v.is_null()){
                if v.is_object()||v.is_array(){
                    details{summary{{key.replace('_'," ")}}Results{value:v}}
                }else{
                    div{class:"fact",small{{key.replace('_'," ")}}Results{value:v}}
                }
            }
        }},
        Value::Array(items) => rsx! {
            if items.is_empty(){small{"Aucun élément"}}
            for item in items{div{class:"factItem",Results{value:item}}}
        },
        Value::String(s) => rsx! {span{class:"factText","{s}"}},
        _ => rsx! {span{"{value}"}},
    }
}

#[component]
pub fn More(group: String) -> Element {
    let mut opened = use_signal(|| false);
    if !TOOLS.iter().any(|t| t.group == group && visible(t)) {
        return rsx! {};
    }
    let label = match group.as_str() {
        "Missions" => "Validations et tâches du Mac",
        "Workflows" => "Bibliothèque et exécutions du Mac",
        "Automatisations" => "Planifications du Mac",
        "Mémoire" => "Souvenirs du Mac",
        "Modèles" => "Profils et simulation du routage",
        "Moteur" => "Diagnostic et maintenance",
        "Configuration" => "Personnalisation",
        "Skills" => "Gérer les skills",
        "Hooks" => "Inspecter les hooks",
        _ => "Actions du Mac",
    };
    rsx! {
        button{class:"wide toolMore",aria_expanded:opened(),onclick:move |_|opened.toggle(),Icon{name:"ellipsis"}"{label}"}
        if opened(){Tools{group}}
    }
}
#[component]
pub fn Tools(group: String, #[props(default)] method: String) -> Element {
    let s = store();
    let mut choice = use_signal(|| method);
    let mut search = use_signal(String::new);
    let mut input = use_signal(String::new);
    let mut result = use_signal(|| None::<Value>);
    let mut time = use_signal(|| "08:00".to_string());
    let mut operation = use_signal(|| "pause".to_string());
    let mut error = use_signal(String::new);
    let mut confirm = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let a = s.read();
    #[cfg(feature = "apple-shell")]
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
    });
    let Some(tool) = TOOLS
        .iter()
        .find(|t| t.method == choice() && t.group == group && visible(t))
    else {
        return rsx! {
            if TOOLS.iter().filter(|t|t.group==group&&visible(t)).count()>5{
                input{class:"field",aria_label:"Filtrer les actions",placeholder:"Filtrer les actions",value:"{search}",oninput:move |e|search.set(e.value())}
            }
            for item in TOOLS.iter().filter(|t|t.group==group && visible(t)&&t.name.to_lowercase().contains(&search().to_lowercase())){
                button{class:"wide toolLine",onclick:move |_|choice.set(item.method.into()),span{class:"grow","{item.name}"} Icon{name:"chevron-right"}}
            }
        };
    };
    let session = a.threads[a.ti].session.clone();
    let revision = result
        .read()
        .as_ref()
        .map(|val| format!("{}-{}", val["question"]["n"], val["fingerprint"]))
        .unwrap_or_default();
    rsx! {
        div{class:"toolForm",
            button{class:"purple",disabled:busy(),onclick:move |_|{choice.set(String::new());input.set(String::new());result.set(None);error.set(String::new());confirm.set(false);},"‹ {group}"}
            h3{"{tool.name}"}
            if !actions::controls(&a){p{"Le contrôle du Mac est indisponible."}}
            else if tool.method=="approvals"{crate::approvals::Inbox{}}
            else{
                if group=="Conversation"{small{"{a.threads[a.ti].name}"}}
                if !tool.hint.is_empty(){
                    input{class:"field",placeholder:tool.hint,aria_label:tool.hint,value:"{input}",disabled:busy(),oninput:move |e|{input.set(e.value());confirm.set(false);result.set(None);error.set(String::new());}}
                }
                if tool.method=="schedule.add"{
                    label{"Tous les jours à l’heure du Mac" input{class:"field",r#type:"time",value:"{time}",oninput:move |e|{time.set(e.value());confirm.set(false);}}}
                }
                if tool.method=="wf.control"{
                    select{class:"field",aria_label:"Action",value:"{operation}",onchange:move |e|{operation.set(e.value());confirm.set(false);},
                        for (op,title) in [("pause","Mettre en pause"),("resume","Reprendre"),("retry-step","Réessayer l’étape"),("cancel","Annuler l’exécution")]{
                            option{value:op,"{title}"}
                        }
                    }
                }
                if tool.method=="skill.install"{p{class:"warn","Une skill tierce peut contenir du code. Vérifie la source et ses permissions avant de continuer."}}
                if tool.method=="shutdown"{p{class:"warn","Les traitements du Mac seront interrompus. La relance peut nécessiter un accès au Mac."}}
                if tool.method=="backup"{p{class:"sub","La rotation habituelle des sauvegardes du Mac s’applique."}}
                if confirm(){p{class:"warn","Confirmer « {tool.name} » sur le Mac ?"}}
                if tool.method=="onboard.next" && result.read().is_some(){small{"Parcours de personnalisation"}}else{
                button{class:"primary",disabled:busy()||!tool.field.is_empty()&&input().trim().is_empty(),onclick:move |_|{
                    if tool.write&&!confirm(){confirm.set(true);return}
                    confirm.set(false);busy.set(true);result.set(None);error.set(String::new());
                    let arg=match tool.method{
                        "schedule.add"=>format!("{}|{}",time(),input().trim()),
                        "wf.control"=>format!("{}|{}",operation(),input().trim()),
                        _=>input(),
                    };
                    let packet=json!({"name":"tool","operation":tool.method,"input":arg,"thread":session});
                    spawn(async move{
                        match actions::call(packet).await{
                            Ok(data)=>result.set(Some(data)),
                            Err(msg)=>error.set(msg.into()),
                        }
                        busy.set(false);
                    });
                },if busy(){"En cours…"}else if confirm(){"Confirmer"}else if tool.write{"Continuer"}else{"Consulter"}}}
            }
            if !error().is_empty(){p{class:"warn","{error}"}}
            if let Some(value)=result(){
                if value["question"].is_object() || value["done"]==true&&value["rel"].is_string() || tool.method=="wf.plan.show"&&value["fingerprint"].is_string(){
                    FollowUp{key:"{revision}",value,result,busy,error}
                }else{Results{value}}
            }
        }
    }
}
#[test]
#[cfg(all(feature = "desktop", unix))]
fn closed_contracts() {
    let mut seen = std::collections::HashSet::new();
    for t in TOOLS {
        assert!(seen.insert(t.method));
        assert!(
            prepare(
                t.method,
                match t.method {
                    "wf.control" => "pause|123",
                    "schedule.add" => "08:15|abc",
                    _ if t.field.is_empty() => "",
                    _ => "12",
                },
                || Ok("session".into())
            )
            .is_ok()
        )
    }
    assert!(prepare("config.set", "", || unreachable!()).is_err());
    assert_eq!(
        prepare("mem.reclaim", "", || unreachable!()).unwrap().1["dry_run"],
        true
    );
}

#[component]
fn FollowUp(
    value: Value,
    mut result: Signal<Option<Value>>,
    mut busy: Signal<bool>,
    mut error: Signal<String>,
) -> Element {
    let mut answer = use_signal(String::new);
    let mut confirm = use_signal(|| false);
    let s = store();
    let a = s.read();
    let session = &a.threads[a.ti].session;
    let q = &value["question"];
    let question = q.is_object();
    let launch = value["fingerprint"].is_string();
    let action = if launch {
        "Lancer ce plan"
    } else if question {
        "Suivant"
    } else {
        "Enregistrer les préférences"
    };
    let packet = if launch {
        json!({"name":"launch_plan","thread":session,"fingerprint":value["fingerprint"],"version":value["draft"]["plan"]["version"]})
    } else if question {
        json!({"name":"welcome_answer","rel":q["rel"],"n":q["n"],"input":answer()})
    } else {
        json!({"name":"welcome_save","rel":value["rel"]})
    };
    rsx! {
        if question{
            small{"Question {q[\"position\"]} / {q[\"total\"]}"}
            strong{{q["text"].as_str().unwrap_or_default()}}
            small{{q["hint"].as_str().unwrap_or_default()}}
            for choice in q["choices"].as_array().into_iter().flatten().filter_map(Value::as_str){
                button{class:if answer()==choice{"wide hi"}else{"wide"},onclick:{let c=choice.to_string();move |_|answer.set(c.clone())},"{choice}"}
            }
            if q["choices"].as_array().is_none_or(Vec::is_empty){
                input{class:"field",aria_label:"Ta réponse",value:"{answer}",placeholder:"Laisser vide pour passer",oninput:move |e|answer.set(e.value())}
            }
        }else if launch{
            Results{value:value["draft"].clone()}
        }else{p{{value["text"].as_str().unwrap_or_default()}}}
        button{class:"hi",disabled:busy()||!actions::controls(&a),onclick:move |_|{
            if !question&&!confirm(){confirm.set(true);return}
            busy.set(true);error.set(String::new());confirm.set(false);
            let request=packet.clone();
            spawn(async move{
                match actions::call(request).await{
                    Ok(data)=>result.set(Some(data)),
                    Err(msg)=>error.set(msg.into()),
                }
                busy.set(false);
            });
        },if confirm(){"Confirmer"}else{"{action}"}}
    }
}
