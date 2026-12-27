use super::*;
use crate::metrics::tokens;

fn number(v: &Value) -> String {
    v.as_u64().map_or_else(|| "…".into(), |x| x.to_string())
}
fn usd(v: &Value) -> String {
    v.as_f64()
        .map_or_else(|| "non défini".into(), |x| format!("{x:.4} $"))
}
pub(super) fn render(key: &str, v: &Value) -> Element {
    match key {
        "context" => {
            let last = &v["last"];
            let total = number(&v["totals"]["calls"]);
            let prompt = tokens(&last["prompt"]);
            let model = last["model"].as_str().unwrap_or("Dernier appel");
            let window = tokens(&v["window"]);
            let cached = tokens(&last["cached"]);
            let compactions = number(&v["compactions"]);
            rsx! {
                if last["prompt"].is_number(){
                    strong{"{model}"}
                    if let Some(sample)=penelope_companion::context::Sample::local(v){
                        progress{aria_label:"Fenêtre de contexte",value:number(&last["prompt"]),max:number(&v["window"])}
                        div{"{prompt} / {window} jetons · {cached} en cache"}
                        if sample.estimated{small{"Capacité estimée"}}
                    }else{div{"{prompt} jetons · {cached} en cache"}}
                }else{div{"Aucun appel de modèle enregistré sur ce fil."}}
                small{"Appels · {total}   Compactions · {compactions}"}
                for tile in v["tiles"].as_array().into_iter().flatten(){
                    div{class:"fact",span{ {tile["label"].as_str().unwrap_or("Autre")} }strong{ {tokens(&tile["tokens"])} }}
                }
            }
        }
        "status" => rsx! {
            strong{"Mac · Pénélope "{v["version"].as_str().unwrap_or_default()}}
            for (label,field) in [("Sessions actives","sessions_active"),("Exécutions","runs_active"),("En attente d’approbation","approvals_pending"),("Tours en attente","turns_queued"),("Serveurs MCP prêts","mcp_ready")]{
                if v[field].is_number(){div{class:"fact",span{"{label}"}strong{{number(&v[field])}}}}
            }
            if v["spent_today_usd"].is_number(){div{class:"fact","Aujourd’hui" strong{{usd(&v["spent_today_usd"])}}}}
        },
        "usage" | "budget" if v.is_array() => rsx! {
            if v.as_array().is_some_and(Vec::is_empty){p{"Aucune consommation enregistrée."}}
            for row in v.as_array().into_iter().flatten(){
                div{class:"factItem",
                    div{class:"fact",strong{{row["label"].as_str().or(row["key"].as_str()).unwrap_or("Consommation")}}span{{usd(&row["costUsd"])}}}
                    small{"Appels · "{number(&row["calls"])}"   Jetons · "{tokens(&row["tokens"])}}
                }
            }
        },
        "budget" => {
            rsx! {div{"Dépensé · "{usd(&v["spent_usd"])}}div{"Plafond · "{usd(&v["limit_usd"])}}}
        }
        "mode" => {
            rsx! {strong{{v["label"].as_str().or(v["mode"].as_str()).unwrap_or("Mode par défaut")}}}
        }
        "projet" => {
            rsx! {strong{{v["project"].as_str().filter(|s|!s.is_empty()).unwrap_or("Aucun projet associé")}}}
        }
        "quiet" if !v["quiet_hours"].is_object() && !v["quiet_hours"].is_array() => {
            rsx! {div{"Heures silencieuses · "{v["quiet_hours"].as_str().filter(|s|!s.is_empty()).unwrap_or("désactivées")}}}
        }
        _ if v["text"].is_string() => {
            rsx! {div{style:"white-space:pre-wrap", {v["text"].as_str().unwrap_or_default()}}}
        }
        _ => rsx! {tools::Results{value:v.clone()}},
    }
}
