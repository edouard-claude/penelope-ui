use super::*;

fn entries(book: &Value) -> impl Iterator<Item = &Value> {
    rows(&book["published"]).iter().chain(rows(&book["drafts"]))
}
fn matches_id(v: &Value, id: &str) -> bool {
    !id.is_empty() && (v["id"] == id || v["key"] == id)
}
fn name(v: &Value) -> String {
    if v["spec"]["name"].is_string() {
        text(&v["spec"]["name"])
    } else {
        text(&v["brief"]).chars().take(66).collect()
    }
}
fn status(v: &Value) -> &'static str {
    if v["key"].is_string() {
        return "Disponible dans le chat";
    }
    match v["state"].as_str() {
        Some("ready") => "Brouillon",
        Some("started") => "Création en cours…",
        Some("failed") => "À reformuler",
        _ => "En attente…",
    }
}

#[component]
pub fn Studio() -> Element {
    let mut s = store();
    let a = s.read();
    let book = &a.link.library;
    let selected = &a.widget_focus;
    let item = entries(book).find(|v| matches_id(v, selected));
    let pending = a.link.queue.iter().any(|v| v["id"] == *selected);
    rsx! {
        section{class:"widgetStudio",
            if !a.link.widget_error.is_empty(){p{role:"alert","{a.link.widget_error}"}}
            if !selected.is_empty(){
                button{class:"backGallery",onclick:move |_|s.write().widget_focus.clear(),Icon{name:"blocks"} "Galerie"}
                if pending{p{role:"status","Envoi de ta description…"}}
                else if selected=="+"{Design{item:Value::Null}}
                else if let Some(item)=item{Design{key:"{selected}",item:item.clone()}}
                else{p{"Ce widget n’est plus dans la galerie."}}
            }else{
                div{class:"row",
                    h2{class:"grow","Galerie de widgets"}
                    button{class:"primary",disabled:book["version"]!=1,onclick:move |_|{let mut a=s.write();a.widget_focus="+".into();a.link.widget_error.clear()},Icon{name:"plus"} "Créer"}
                }
                if book["version"]!=1{p{"Connexion au catalogue de Pénélope…"}}
                else if entries(book).next().is_none(){
                    div{class:"galleryEmpty",Icon{name:"sparkles"}
                        strong{"Que veux-tu retrouver dans tes réponses ?"}
                        p{"Décris une carte avec des repères, un suivi de budget ou un comparatif. Pénélope te proposera un aperçu."}
                    }
                }
                for (collection,title) in [("published","Dans le chat"),("drafts","Brouillons")]{
                    if !rows(&book[collection]).is_empty(){
                        h3{"{title}"}
                        div{class:"galleryGrid",
                            for (id,item) in rows(&book[collection]).iter().map(|v|(text(&v["id"]),v)){
                                button{class:"galleryCard",key:"{id}",onclick:move |_|s.write().widget_focus=id.clone(),
                                    div{class:"row",
                                        Icon{name:match item["spec"]["blocks"][0]["kind"].as_str(){Some("map")=>"map-pin",Some("list")=>"list-checks",Some("bars"|"gauge"|"metric")=>"chart-line",_=>"sparkles"}}
                                        b{class:"grow",{name(item)}} Icon{name:"chevron-right"}
                                    }
                                    if item["spec"]["usage"].is_string(){span{{text(&item["spec"]["usage"])}}}
                                    small{{status(item)}}
                                }
                            }
                        }
                    }
                }
                button{class:"wide",onclick:move |_|actions::select(&mut s.write(),"approvals",""),Icon{name:"circle-check"} "Approbations" span{class:"grow"} small{"Intégré"}}
            }
        }
    }
}
#[component]
fn Design(item: Value) -> Element {
    let mut s = store();
    let new = item.is_null();
    let published = item["key"].is_string();
    let ready = item["state"] == "ready";
    let failed = item["state"] == "failed";
    let mut editing = use_signal(|| new || failed);
    let mut brief = use_signal(|| {
        if failed {
            text(&item["brief"])
        } else {
            String::new()
        }
    });
    let mut deleting = use_signal(|| false);
    let rev = text(&item["id"]);
    let save = {
        let revision = rev.clone();
        move |remove: bool| {
            let mut a = s.write();
            a.link
                .queue
                .push(json!({"op":"publish","id":live::id(),"revision":revision,"remove":remove}));
            a.link.widget_error.clear();
            a.widget_focus.clear();
        }
    };
    let remove = save.clone();
    let mut save = save;
    let mut remove = remove;
    let disabled = s.read().link.queue.iter().any(|q| q["revision"] == rev);
    rsx! {
        if new{h2{"Créer un widget"}}
        else{
            small{{status(&item)}}
            h2{{name(&item)}}
            if ready{
                p{{text(&item["spec"]["usage"])}}
                small{"Aperçu · données d’exemple"}
                Presentation{view:item["spec"]["preview"].clone()}
            }else if failed{p{role:"alert","Pénélope n’a pas produit de widget valide. Précise les données à afficher puis réessaie."}}
            else{div{role:"status",class:"turnActivity","Pénélope prépare l’aperçu" span{i{}i{}i{}}}}
        }
        if editing()||failed{
            label{r#for:"widgetPrompt",if new||failed{"Que doit afficher Pénélope et dans quelles situations ?"}else{"Que veux-tu modifier ?"}}
            if new&&brief.read().is_empty(){
                div{class:"row galleryActions",
                    for (title,prompt) in [
                        ("Carte","Quand je recherche des lieux, crée une carte OpenStreetMap avec des points nommés et les adresses."),
                        ("Comparatif","Pour une comparaison de prix, montre les montants sous forme de barres et ajoute une synthèse."),
                        ("Objectif","Pour le suivi d’un objectif, affiche une jauge de progression et les prochaines étapes.")
                    ]{
                        button{class:"outline",onclick:move |_|brief.set(prompt.into()),"{title}"}
                    }
                }
            }
            textarea{id:"widgetPrompt",class:"field",maxlength:"1000",value:"{brief}",placeholder:"Quand je cherche des restaurants, propose une carte OpenStreetMap avec un point par adresse et une liste des noms.",oninput:move|e|brief.set(e.value())}
            small{"La génération utilise le Mac en priorité et le modèle de secours si le Mac est absent."}
            button{class:"primary",disabled:brief.read().trim().is_empty()||disabled,onclick:move |_|{
                let id=live::id();
                let mut a=s.write();
                a.link.queue.push(json!({"op":"design","id":id,"brief":brief().trim(),"base":(!new).then_some(&rev)}));
                a.widget_focus=id;
                a.link.widget_error.clear();
            },Icon{name:"sparkles"}"Générer l’aperçu"}
        }
        if !new&&(ready||failed){
            div{class:"row galleryActions",
                if ready&&!published&&!editing(){button{class:"primary",disabled,onclick:move |_|save(false),Icon{name:"check"} "Publier dans le chat"}}
                if ready{button{class:"outline",onclick:move |_|{editing.toggle();deleting.set(false);},Icon{name:"pencil"} if editing(){"Annuler"}else{"Modifier"}}}
                if !editing()||failed{
                    if deleting(){button{class:"outline",disabled,onclick:move |_|remove(true),"Confirmer la suppression"} button{onclick:move |_|deleting.set(false),"Annuler"}}
                    else{button{class:"outline",onclick:move |_|deleting.set(true),Icon{name:"trash-2"} "Supprimer"}}
                }
            }
        }
    }
}
