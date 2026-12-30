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
            }
            form{class:"row",onsubmit:move|e|{
                e.prevent_default();
                open(state,&format!(":chercher {}",query()));
            },
                input{class:"field grow",r#type:"search",placeholder:"Chercher dans ce périmètre",aria_label:"Recherche mémoire",value:"{query}",oninput:move |e|query.set(e.value())}
                button{r#type:"submit","Chercher"}
            }
            if let Some(items)=projects {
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
