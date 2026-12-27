use super::*;
fn engine(state: Option<&str>, status: &str) -> &'static str {
    match state {
        Some("mac") => "Mac actif",
        Some("vps") => "VPS · OpenRouter",
        Some("catchup") => "Mac en reprise",
        Some("offline") => "Moteurs hors ligne",
        _ if status == "À associer" => "À associer",
        _ if status == "Hors ligne" => "Hors ligne",
        _ => "Connexion…",
    }
}
pub fn host(s: &State) -> &'static str {
    engine(s.link.presence["state"].as_str(), &s.link.status)
}

#[test]
fn engine_follows_presence_only() {
    for (state, expected) in [
        ("mac", "Mac actif"),
        ("vps", "VPS · OpenRouter"),
        ("catchup", "Mac en reprise"),
        ("mac", "Mac actif"),
        ("offline", "Moteurs hors ligne"),
    ] {
        assert_eq!(engine(Some(state), "À jour"), expected);
    }
    assert_eq!(engine(None, "À associer"), "À associer");
    assert_eq!(engine(None, "Hors ligne"), "Hors ligne");
    assert_eq!(engine(None, ""), "Connexion…");
}
#[component]
pub fn Picker(initial: String) -> Element {
    let mut s = store();
    let mut query = use_signal(|| initial);
    let catalog::Source { state, mut request } = use_context::<catalog::Source>();
    let data = state.read();
    let status = data.status();
    let q = query().to_lowercase();
    let a = s.read();
    let session = a.threads[a.ti].session.clone();
    let selected = a.link.models.get(&session);
    let ready = a.link.routing && !a.link.presence.is_null();
    let options = data
        .rows
        .iter()
        .filter(|e| {
            q.split_whitespace()
                .all(|w| e[0].to_lowercase().contains(w) || e[1].to_lowercase().contains(w))
        })
        .collect::<Vec<_>>();
    rsx! {
        div{class:"row", Icon{name:"monitor"} strong{{host(&a)}} span{class:"grow"}small{"Sync · {a.link.status}"}}
        p{class:"sub",match a.link.presence["state"].as_str(){
            Some("mac")=>"Le Mac traite les messages. Le VPS prend le relais uniquement si le Mac devient indisponible.",
            Some("vps")=>"Mac indisponible. Le VPS utilise OpenRouter avec le contexte du fil. Retour automatique au Mac après synchronisation.",
            Some("catchup")=>"Le Mac rattrape le journal du VPS avant de reprendre la main.",
            _=>"Le Mac est prioritaire dès que sa disponibilité est confirmée.",
        }}
        div{class:"label","Modèle de secours du VPS"}
        if let Some(id)=selected{p{class:"purple","{id}"}}
        button{disabled:!ready,class:if selected.is_none(){"routeOption selected"}else{"routeOption"},onclick:move |_|{
            s.write().fallback(None);
        },Icon{name:"rotate-ccw"}span{class:"grow",strong{"Par défaut"}small{"Suivre la configuration du serveur"}} if selected.is_none(){Icon{name:"check"}}}
        if selected.is_some_and(|id| !data.rows.is_empty() && !data.rows.iter().any(|r| &r[0]==id)){p{class:"purple","Modèle absent du catalogue. Choisis un autre secours."}}
        div{class:"row",strong{"OpenRouter · {options.len()}"}span{class:"grow"}small{"{status}"}button{aria_label:"Actualiser les modèles et les tarifs",disabled:data.busy,onclick:move |_|request+=1,Icon{name:"rotate-ccw"}}}
        p{class:"sub","Ce choix ne change pas la priorité du Mac. Tarifs indicatifs en $ par million de tokens."}
        if !ready{p{class:"purple","Sélection disponible dès que la sync compatible est connectée."}}
        input{class:"field",aria_label:"Rechercher un modèle",placeholder:"Rechercher un modèle ou un fournisseur",value:"{query}",oninput:move |e|query.set(e.value())}
        div{class:"routes scroll",
            if options.is_empty() && !data.rows.is_empty(){p{"Aucun modèle correspondant."}}
            for [id,title,price_in,price_out] in options{
                button{key:"{id}",class:if selected==Some(id){"routeOption selected"}else{"routeOption"},disabled:!ready,
                    onclick:{let id=id.clone();move |_|{s.write().fallback(Some(id.clone()));}},
                    span{class:"grow",strong{"{title}"}small{"{id}"} small{"Entrée {price_in} · Sortie {price_out}"}} if selected==Some(id){Icon{name:"check"}}
                }
            }
        }
    }
}

#[component]
pub fn MacSettings() -> Element {
    let mut target = use_context::<Signal<Option<(usize, String)>>>();
    let mut preferences = use_context::<Signal<bool>>();
    rsx! {
        button{title:"Modèles et routage du Mac",onclick:move |_|{
            target.set(Some((3,String::new())));preferences.set(true);
        },Icon{name:"sliders-horizontal"}"Modèles du Mac"}
    }
}
