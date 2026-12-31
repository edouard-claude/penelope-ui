//! Consultation privée, hors du journal de conversation. Les boutons empruntent
//! la même politique de confirmation que la palette de commandes.
use super::*;

fn open(mut state: Store, input: &str) {
    select(&mut state.write(), "projet", input);
}

fn status(value: &Value) -> &'static str {
    match value.as_str() {
        Some("confirmed") => "Confirmé",
        Some("observed") => "Observé",
        Some("candidate") => "À confirmer",
        Some("rejected") => "Écarté de la consolidation",
        Some("disputed") => "Contradiction",
        Some("invalid") => "Invalidé",
        Some("replaced") => "Remplacé",
        Some("expired") => "Expiré",
        Some("cancelled") => "Annulé",
        Some("future") => "À venir",
        _ => "Nouvelle observation",
    }
}

#[component]
pub(super) fn Memory(data: Value) -> Element {
    let state = store();
    let mut query = use_signal(String::new);
    let mut name = use_signal(String::new);
    let projects = data["projects"].as_array();
    let rows = data["recall"]["rows"].as_array();
    let active = data["project"].as_str().unwrap_or_default();
    rsx! {
        div{class:"memoryView",
            div{class:"row",
                button{onclick:move |_|open(state,":liste"),"Projets"}
                button{onclick:move |_|open(state,":profil"),"Connaissances"}
                button{onclick:move |_|open(state,":candidats"),"À confirmer"}
                button{onclick:move |_|open(state,":bilan"),"Bilan"}
                button{onclick:move |_|open(state,":veille liste"),"Veilles"}
            }
            form{class:"row",onsubmit:move|e|{
                e.prevent_default();
                open(state,&format!(":chercher {}",query()));
            },
                input{class:"field grow",r#type:"search",placeholder:"Chercher dans ce périmètre",aria_label:"Recherche mémoire",value:"{query}",oninput:move |e|query.set(e.value())}
                button{r#type:"submit","Chercher"}
            }
            if data["watches"].is_array(){
                Vigilance{data:data.clone()}
            }else if let Some(items)=projects {
                if let Some(first)=data["text"].as_str().and_then(|t|t.lines().next()).filter(|s|!s.is_empty()){small{"{first}"}}
                if active.is_empty(){strong{"Aucun projet actif"}}
                else{button{onclick:move |_|open(state,":détacher"),"Détacher ce fil"}}
                for item in items {
                    ProjectLine{item:item.clone(),current:item["id"]==active}
                }
                div{class:"row",
                    input{class:"field grow",placeholder:"Nom du projet",aria_label:"Nouveau projet",value:"{name}",oninput:move|e|name.set(e.value())}
                    button{disabled:name.read().trim().is_empty(),onclick:move |_|open(state,&format!(":créer {}",name())),"Créer"}
                }
            }else if let Some(items)=rows{
                small{"Périmètre · "{data["scope"].as_str().unwrap_or_default()}}
                if items.is_empty(){p{"Aucune trace accessible."}}
                for item in items{
                    MemoryLine{item:item.clone()}
                }
            }else{
                p{{data["text"].as_str().unwrap_or_default()}}
                if let Some(ms)=data["report"]["started"].as_i64(){small{"Dernière passe · "{date(ms)}}}
                if let Some(ms)=data["next"].as_i64(){small{"Prochaine échéance · "{date(ms)}}}
            }
        }
    }
}

fn date(ms: i64) -> String {
    // Date civile UTC sans dépendance ni demande au système du client.
    let z = ms.div_euclid(86_400_000) + 719468;
    let era = z.div_euclid(146097);
    let d = z - era * 146097;
    let year = (d - d / 1460 + d / 36524 - d / 146096) / 365;
    let day = d - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let j = day - (153 * month + 2) / 5 + 1;
    let m = if month < 10 { month + 3 } else { month - 9 };
    let y = year + era * 400 + i64::from(m <= 2);
    format!("{j:02}/{m:02}/{y} UTC")
}

#[component]
fn ProjectLine(item: Value, current: bool) -> Element {
    let id = item["id"].as_str().unwrap_or_default().to_owned();
    let name = item["name"].as_str().unwrap_or_default();
    let state = store();
    rsx! {div{class:"factItem",
        div{class:"fact",
            strong{"{name}"}
            if current{small{"Actif"}}
            else if item["archived"]==true{small{"Archivé"}}
            else{button{onclick:{let key=id.clone();move |_|open(state,&format!(":lier {key}"))},"Rattacher le fil"}}
        }
        small{"{id}"}
        if current{
            if let Some(desc)=item["details"]["description"].as_str(){p{"{desc}"}}
            for field in ["missions","documents"]{
                if let Some(values)=item["details"][field].as_array(){
                    for value in values{div{"{field} · "{value.as_str().unwrap_or_default()}}}
                }
            }
        }
    }}
}

#[component]
fn MemoryLine(item: Value) -> Element {
    let id = item["id"].as_i64().unwrap_or_default();
    let mut editing = use_signal(|| false);
    let mut value = use_signal(String::new);
    let source = item["source"].as_str().unwrap_or_default();
    let state = store();
    rsx! {
        div{class:"factItem",
            small{"#{id} · "{status(&item["state"])}" · {source} · "{item["account"].as_str().unwrap_or_default()}}
            p{{item["excerpt"].as_str().unwrap_or_default()}}
            small{{item["conversation"].as_str().unwrap_or_default()}" · "{item["reference"].as_str().unwrap_or_default()}}
            if let Some(ms)=item["observed_ms"].as_i64(){small{"Observé le "{date(ms)}}}
            if let Some(ms)=item["confirmed_ms"].as_i64(){small{"Confirmé le "{date(ms)}}}
            if item["origin"]=="external"{small{"Source externe · original non relu"}}
            div{class:"row",
                button{onclick:move |_|open(state,&format!(":source {id}")),"Source"}
                button{onclick:move |_|editing.toggle(),"Corriger"}
                button{onclick:move |_|open(state,&format!(":oublier {id} CONFIRMER")),"Oublier"}
            }
            if editing(){
                input{class:"field",placeholder:"Correction",aria_label:"Nouveau texte",value:"{value}",oninput:move |e|value.set(e.value())}
                button{disabled:value.read().trim().is_empty(),onclick:move |_|open(state,&format!(":corriger {id} {}",value())),"Vérifier la correction"}
            }
            for link in item["links"].as_array().into_iter().flatten(){
                if let Some(parent)=link[0].as_i64().filter(|_|link[1]!="lineage"){
                    button{onclick:move |_|open(state,&format!(":source {parent}")),"Voir la preuve #{parent}"}
                }
            }
        }
    }
}
#[test]
fn memory_dates_and_confirmation() {
    assert_eq!(date(0), "01/01/1970 UTC");
    assert_eq!(date(1767225600000), "01/01/2026 UTC");
    for op in [
        ":oublier 42 CONFIRMER",
        ":corriger 42 exemple",
        ":lier exemple",
        ":transfert autoriser essai CONFIRMER",
        ":transfert utiliser essai",
        ":transfert fermer essai",
        ":révoquer mail demo CONFIRMER",
    ] {
        assert!(matches!(plan("projet", op), Intent::Confirm));
    }
    assert!(matches!(plan("projet", ":candidats"), Intent::Direct));
    assert_eq!(status(&json!("rejected")), "Écarté de la consolidation");
    assert!(matches!(plan("projet", ":source 42"), Intent::Direct));
}

fn instant(value: &Value) -> String {
    value
        .as_i64()
        .map(|ms| {
            format!(
                "{} {:02} h {:02}",
                date(ms),
                ms.div_euclid(3_600_000).rem_euclid(24),
                ms.div_euclid(60_000).rem_euclid(60)
            )
        })
        .unwrap_or_else(|| "aucune".into())
}

fn command_watch(state: Store, action: &str) {
    open(state, &format!(":veille {action}"))
}
#[component]
fn Vigilance(data: Value) -> Element {
    let state = store();
    let stops = data["stops"].as_array().cloned().unwrap_or_default();
    let mut draft = use_signal(String::new);
    rsx! {
    div{class:"row",
    strong{"Autonomie · "{data["scope"].as_str().unwrap_or_default()}}
    button{onclick:move |_| command_watch(state,"liste"),"Actualiser"}
    button{onclick:move |_| command_watch(state,"jour"),"Dernières 24 h"}
    button{onclick:move |_| command_watch(state,"décisions"),"À décider"}
    }
    div{class:"row",
    if stops.iter().any(|v|v=="*"){
    strong{"Autonomie suspendue"}
    button{onclick:move |_|command_watch(state,"reprendre-tout CONFIRMER"),"Lever l’arrêt global"}
    }else{button{class:"warn",onclick:move |_|command_watch(state,"stop"),"Arrêter toute autonomie"}}
    if stops.iter().any(|v|v=="watches"){
    button{onclick:move |_|command_watch(state,"reprise CONFIRMER"),"Reprendre les veilles"}
    }else{button{onclick:move |_|command_watch(state,"pause"),"Suspendre les veilles"}}
    if stops.contains(&data["scope"]){
    button{onclick:move |_|command_watch(state,"reprise-projet CONFIRMER"),"Reprendre ce périmètre"}
    }else{button{onclick:move |_|command_watch(state,"pause-projet"),"Suspendre ce périmètre"}}
    }
    details{
    summary{"Créer une veille"}
    p{"Indique la source et le compte déjà autorisés, l’objectif et le niveau. La première lecture sert de référence."}
    textarea{class:"field",aria_label:"Configuration JSON de la veille",value:"{draft}",oninput:move|e|draft.set(e.value())}
    button{disabled:draft.read().trim().is_empty(),onclick:move |_|command_watch(state,&format!("créer {} CONFIRMER",draft())),"Vérifier avant création"}
    }
    if let Some(items)=data["watches"].as_array(){
    if items.is_empty(){small{"Aucune veille dans ce périmètre."}}
    for item in items{Watch{item:item.clone()}}
    }
    strong{"Inbox"}
    if let Some(items)=data["inbox"].as_array(){
    if items.is_empty(){small{"Aucun changement à afficher."}}
    for item in items{Alert{item:item.clone()}}
    }
    for item in data["methods"].as_array().into_iter().flatten(){
    Method{item:item.clone()}
    }
    }
}

#[component]
fn Watch(item: Value) -> Element {
    let state = store();
    let id = item["id"].as_i64().unwrap_or_default();
    let spec = &item["spec"];
    let active = item["state"] == "active";
    let status = match item["state"].as_str() {
        Some("active") => "Active",
        Some("off") => "Désactivée",
        Some("paused") => "Suspendue",
        Some("done") => "Terminée",
        other => other.unwrap_or_default(),
    };
    let mut edit = use_signal(|| spec.to_string());
    rsx! {
    div{class:"factItem",
    strong{"#{id} · "{spec["goal"].as_str().unwrap_or_default()}}
    small{"{status} · "{item["result"].as_str().unwrap_or_default()}}
    small{{spec["source"].as_str().unwrap_or_default()}" / "{spec["account"].as_str().unwrap_or_default()}" · niveau "{spec["level"].to_string()}}
    small{"Vérifications · "{item["checks"].to_string()}" / "{spec["max_checks"].to_string()}}
    small{"Dernière · "{instant(&item["checked"])}}
    if active{small{"Prochaine · "{instant(&item["due"])}}}
    small{"Changement · "{instant(&item["changed"])}}
    div{class:"row",
    if active{
    button{onclick:move |_|command_watch(state,&format!("vérifier {id}")),"Vérifier"}
    button{onclick:move |_|command_watch(state,&format!("suspendre {id}")),"Suspendre"}
    }else if item["state"]=="paused" || item["state"]=="off"{button{onclick:move |_|command_watch(state,&format!("reprendre {id}")),"Reprendre"}}
    if item["mission"].is_string(){button{onclick:move |_|select(&mut store().write(),"mission","status"),"Mission du fil"}}
    }
    details{
    summary{"Paramètres et droits"}
    textarea{class:"field",aria_label:"Paramètres de la veille {id}",value:"{edit}",oninput:move|e|edit.set(e.value())}
    div{class:"row",
    if spec["level"]!=4{button{onclick:move |_|command_watch(state,&format!("modifier {id} {} CONFIRMER",edit())),"Vérifier les modifications"}}
    button{onclick:move |_|command_watch(state,&format!("désactiver {id}")),"Désactiver"}
    button{onclick:move |_|command_watch(state,&format!("supprimer {id} CONFIRMER")),"Supprimer"}
    }
    }
    }
    }
}
#[component]
fn Alert(item: Value) -> Element {
    let state = store();
    let id = item["id"].as_i64().unwrap_or_default();
    rsx! {
    div{class:"factItem",
    strong{{item["reason"].as_str().unwrap_or_default()}}
    small{"Veille "{item["watch"].to_string()}" · "{instant(&item["at"])}" · "{item["state"].as_str().unwrap_or_default()}}
    if let Some(n)=item["batch"].as_i64(){small{"Groupe #{n}"}}
    p{{item["comment"].as_str().unwrap_or_default()}}
    if let Some(delivery)=item["delivery"].as_str(){small{"Livraison · {delivery}"}}
    div{class:"row",
    if let Some(p)=item["proof"].as_i64(){button{onclick:move |_|open(state,&format!(":source {p}")),"Source"}}
    if let Some(p)=item["previous"].as_i64(){button{onclick:move |_|open(state,&format!(":source {p}")),"Avant"}}
    if item["seen"].is_null(){
    button{onclick:move |_|command_watch(state,&format!("lu {id}")),"Marquer lu"}
    button{onclick:move |_|command_watch(state,&format!("reporter {id}")),"Reporter 1 h"}
    if item["decision"]=="prepare" || item["decision"]=="confirm"{
    button{onclick:move |_|command_watch(state,&format!("accepter {id}")),"Accepter sans exécuter"}
    button{onclick:move |_|command_watch(state,&format!("refuser {id}")),"Refuser"}
    }
    }
    }
    }
    }
}
#[component]
fn Method(item: Value) -> Element {
    let state = store();
    let id = item["id"].as_i64().unwrap_or_default();
    rsx! {
    div{class:"factItem",
    strong{"Skill · "{item["name"].as_str().unwrap_or_default()}" v{id}"}
    small{{item["state"].as_str().unwrap_or_default()}" · conseil local sans droit supplémentaire"}
    p{{item["body"].as_str().unwrap_or_default()}}
    div{class:"row",
    for p in [item["proof"].as_i64(),item["example"].as_i64()].into_iter().flatten(){
    button{onclick:move |_|open(state,&format!(":source {p}")),"Source #{p}"}
    }
    if item["state"]=="active"{
    button{onclick:move |_|command_watch(state,&format!("skill désactiver {id}")),"Désactiver"}
    }else if item["state"]!="rejected"{
    if item["tested"].is_null(){button{onclick:move |_|command_watch(state,&format!("skill tester {id}")),"Tester le format"}}
    else{button{onclick:move |_|command_watch(state,&format!("skill activer {id} CONFIRMER")),"Activer cette version"}}
    button{onclick:move |_|command_watch(state,&format!("skill refuser {id}")),"Refuser"}
    }
    }
    }
    }
}

#[test]
fn vigilance_controls() {
    assert_eq!(instant(&json!(1767225600000_i64)), "01/01/2026 UTC 00 h 00");
    for arg in [":veille stop", ":veille inbox", ":veille liste"] {
        assert!(matches!(plan("projet", arg), Intent::Direct))
    }
    for arg in [
        ":veille créer {} CONFIRMER",
        ":veille reprendre-tout CONFIRMER",
        ":veille skill activer 1 CONFIRMER",
        ":veille supprimer 1 CONFIRMER",
    ] {
        assert!(matches!(plan("projet", arg), Intent::Confirm))
    }
}
