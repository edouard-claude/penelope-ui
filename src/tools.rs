//! Présentation des actions exposées par le cœur.
use super::*;
pub use penelope_companion::tools::TOOLS;
use penelope_companion::tools::{Tool, desktop_only, follow_up_packet};
use serde_json::Value;
pub fn visible(t: &Tool) -> bool {
    !cfg!(feature = "apple-shell") || !desktop_only(t.method)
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
                button{class:"primary",disabled:busy()||tool.needs_input(&input()),onclick:move |_|{
                    let Some(packet)=tool.request(&session,&input(),&time(),&operation(),confirm()) else{confirm.set(true);return};
                    confirm.set(false);busy.set(true);result.set(None);error.set(String::new());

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
                if tool.follow_up(&value){
                    FollowUp{key:"{revision}",value,result,busy,error}
                }else{Results{value}}
            }
        }
    }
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

    let packet = follow_up_packet(&value, session, &answer(), confirm());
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
            let Some(request)=packet.clone() else{confirm.set(true);return};
            busy.set(true);error.set(String::new());confirm.set(false);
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
