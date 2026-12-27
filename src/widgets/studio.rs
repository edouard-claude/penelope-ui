use super::*;
use penelope_companion::widgets::gallery::{BRIEF_LIMIT, Collection, Entry, Stage, valid_brief};

fn status(item: &Entry) -> &'static str {
    if item.published {
        return "Disponible dans le chat";
    }
    match item.stage {
        Stage::Ready => "Brouillon",
        Stage::Started => "Création en cours…",
        Stage::Failed => "À reformuler",
        Stage::Pending => "En attente…",
    }
}

#[component]
pub fn Studio() -> Element {
    let mut s = store();
    let a = s.read();
    let selected = &a.widget_focus;
    let item = a.link.gallery_entry(selected);
    let pending = a.link.designing(selected);
    let published = a
        .link
        .gallery_items(Collection::Published)
        .collect::<Vec<_>>();
    let drafts = a.link.gallery_items(Collection::Drafts).collect::<Vec<_>>();
    rsx! {
        section{class:"widgetStudio",
            if !a.link.widget_error.is_empty(){p{role:"alert","{a.link.widget_error}"}}
            if !selected.is_empty(){
                button{class:"backGallery",onclick:move |_|s.write().widget_focus.clear(),Icon{name:"blocks"} "Galerie"}
                if pending{p{role:"status","Envoi de ta description…"}}
                else if selected=="+"{Design{item:None}}
                else if let Some(item)=item{Design{key:"{selected}",item:Some(item)}}
                else{p{"Ce widget n’est plus dans la galerie."}}
            }else{
                div{class:"row",
                    h2{class:"grow","Galerie de widgets"}
                    button{class:"primary",disabled:!a.link.gallery_ready(),onclick:move |_|{let mut a=s.write();a.widget_focus="+".into();a.link.widget_error.clear()},Icon{name:"plus"} "Créer"}
                }
                if !a.link.gallery_ready(){p{"Connexion au catalogue de Pénélope…"}}
                else if published.is_empty()&&drafts.is_empty(){
                    div{class:"galleryEmpty",Icon{name:"sparkles"}
                        strong{"Que veux-tu retrouver dans tes réponses ?"}
                        p{"Décris une carte avec des repères, un suivi de budget ou un comparatif. Pénélope te proposera un aperçu."}
                    }
                }
                for (collection,title) in [(published,"Dans le chat"),(drafts,"Brouillons")]{
                    if !collection.is_empty(){
                        h3{"{title}"}
                        div{class:"galleryGrid",
                            for item in collection{
                                button{class:"galleryCard",key:"{item.id}",onclick:{let id=item.id.clone();move |_|s.write().widget_focus=id.clone()},
                                    div{class:"row",
                                        Icon{name:match item.kind.as_str(){"map"=>"map-pin","list"=>"list-checks","bars"|"gauge"|"metric"=>"chart-line",_=>"sparkles"}}
                                        b{class:"grow","{item.name}"} Icon{name:"chevron-right"}
                                    }
                                    if !item.usage.is_empty(){span{"{item.usage}"}}
                                    small{{status(&item)}}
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
fn Design(item: Option<Entry>) -> Element {
    let mut s = store();
    let new = item.is_none();
    let failed = item.as_ref().is_some_and(Entry::failed);
    let mut editing = use_signal(|| new || failed);
    let mut brief = use_signal(|| {
        item.as_ref()
            .filter(|i| i.failed())
            .map(|i| i.brief.clone())
            .unwrap_or_default()
    });
    let mut deleting = use_signal(|| false);
    let rev = item.as_ref().map(|i| i.id.clone());
    let save = {
        let revision = rev.clone().unwrap_or_default();
        move |remove: bool| {
            let mut a = s.write();
            if a.link.change_widget(&revision, remove) {
                a.widget_focus.clear();
            }
        }
    };
    let mut remove = save.clone();
    let mut save = save;
    let disabled = rev.as_deref().is_some_and(|id| s.read().link.changing(id));
    rsx! {
        if let Some(entry)=&item{
            small{{status(entry)}}
            h2{"{entry.name}"}
            if entry.published && entry.number>0{small{"Version {entry.number}"}}
            if entry.ready(){
                p{"{entry.usage}"}
                small{"Aperçu · données d’exemple"}
                Presentation{view:entry.preview.clone()}
            }else if failed{p{role:"alert","Pénélope n’a pas produit de widget valide. Précise les données à afficher puis réessaie."}}
            else{div{role:"status",class:"turnActivity","Pénélope prépare l’aperçu" span{i{}i{}i{}}}}
        }else{h2{"Créer un widget"}}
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
            textarea{id:"widgetPrompt",class:"field",maxlength:"{BRIEF_LIMIT}",value:"{brief}",placeholder:"Quand je cherche des restaurants, propose une carte OpenStreetMap avec un point par adresse et une liste des noms.",oninput:move|e|brief.set(e.value())}
            small{"La génération utilise le Mac en priorité et le modèle de secours si le Mac est absent."}
            button{class:"primary",disabled:!valid_brief(&brief.read())||disabled,onclick:move |_|{
                let mut a=s.write();
                if let Some(id)=a.link.design_widget(&brief(),rev.as_deref()){
                    a.widget_focus=id;
                }
            },Icon{name:"sparkles"}"Générer l’aperçu"}
        }
        if let Some(entry)=&item && !entry.history.is_empty() && !editing() && !deleting(){
            History{key:"{entry.id}",entry:entry.clone(),disabled}
        }
        if let Some(entry)=item.filter(Entry::removable){
            div{class:"row galleryActions",
                if entry.publishable()&&!editing(){button{class:"primary",disabled,onclick:move |_|save(false),Icon{name:"check"} "Publier dans le chat"}}
                if entry.ready(){button{class:"outline",onclick:move |_|{editing.toggle();deleting.set(false);},Icon{name:"pencil"} if editing(){"Annuler"}else{"Modifier"}}}
                if !editing()||failed{
                    if deleting(){button{class:"outline",disabled,onclick:move |_|remove(true),"Confirmer la suppression"} button{onclick:move |_|deleting.set(false),"Annuler"}}
                    else{button{class:"outline",onclick:move |_|deleting.set(true),Icon{name:"trash-2"} "Supprimer"}}
                }
            }
        }
    }
}

#[component]
fn History(entry: Entry, disabled: bool) -> Element {
    let mut s = store();
    let mut chosen = use_signal(String::new);
    rsx! {
        details{class:"widgetHistory",
            summary{"Historique des versions"}
            for version in entry.history{
                div{key:"{version.id}",class:"widgetRevision",
                    strong{"Version {version.number} · {version.name}"}
                    if !version.brief.is_empty(){small{"{version.brief}"}}
                    if chosen()==version.id{
                        p{"Restaurer la version {version.number} ? La version actuelle restera dans l’historique."}
                        div{class:"row galleryActions",
                            button{class:"primary",disabled,onclick:{
                                let revision=entry.id.clone();
                                move |_|{
                                    let mut a=s.write();
                                    if a.link.restore_widget(&revision,&chosen()){a.widget_focus.clear();}
                                }
                            },"Confirmer"}
                            button{onclick:move |_|chosen.set(String::new()),"Annuler"}
                        }
                    }else{
                        button{class:"outline",disabled,onclick:move |_|chosen.set(version.id.clone()),"Restaurer"}
                    }
                }
            }
        }
    }
}
