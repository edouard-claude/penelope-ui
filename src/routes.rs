use super::*;
use penelope_companion::chat_status::ChatStatus;
pub use penelope_companion::live::host;

fn tone(status: ChatStatus) -> &'static str {
    use ChatStatus::*;
    match status {
        Ready => "ready",
        Unconfirmed | Expired | Offline => "warning",
        Running | Resuming => "working",
        BusyElsewhere => "other",
        _ => "waiting",
    }
}

#[component]
pub fn StatusButton() -> Element {
    let mut s = store();
    let a = s.read();
    let status = a.chat_status(catalog::now());
    let engine = host(&a);
    let label = match status {
        ChatStatus::Ready | ChatStatus::BusyElsewhere => engine,
        ChatStatus::Resuming => "Reprise…",
        ChatStatus::CatchingUp => "Synchro…",
        _ => status.label(),
    };
    let description = format!("{engine} · {} · {}", status.label(), status.detail());
    let color = tone(status);
    rsx! {
        button{class:"routeLabel",aria_label:format!("{description} Moteur et secours"),title:description,
            onclick:move |_|s.write().modal=Some("router".into()),
            i{class:"chatSignal {color}",aria_hidden:"true"}
            span{class:"cut",role:"status",aria_live:"polite","{label}"}
            Icon{name:"chevron-down"}
        }
    }
}

#[component]
pub fn Picker(initial: String) -> Element {
    let mut s = store();
    let mut query = use_signal(|| initial);
    let catalog::Source { state, mut request } = use_context::<catalog::Source>();
    let data = state.read();
    let status = data.status(catalog::now());

    let a = s.read();
    let session = a.threads[a.ti].session.clone();
    let selected = a.link.models.get(&session);
    let ready = a.link.fallback_ready();
    let options = data.search(&query());
    let activity = a.chat_status(catalog::now());
    let color = tone(activity);
    rsx! {
        div{class:"row", Icon{name:"monitor"} strong{{host(&a)}} span{class:"grow"}i{class:"chatSignal {color}",aria_hidden:"true"}small{{activity.label()}}}
        p{class:"sub",role:"status",{activity.detail()}}
        if a.link.presence["state"]=="vps" {
            p{class:"sub","OpenRouter prend le relais jusqu’au retour du Mac."}
        }
        div{class:"label","Modèle de secours du VPS"}
        if let Some(id)=selected{p{class:"purple","{id}"}}
        button{disabled:!ready,class:if selected.is_none(){"routeOption selected"}else{"routeOption"},onclick:move |_|{
            s.write().fallback(None);
        },Icon{name:"rotate-ccw"}span{class:"grow",strong{"Par défaut"}small{"Suivre la configuration du serveur"}} if selected.is_none(){Icon{name:"check"}}}
        if selected.is_some_and(|id| !data.rows.is_empty() && !data.rows.iter().any(|r| &r[0]==id)){p{class:"purple","Modèle absent du catalogue. Choisis un autre secours."}}
        div{class:"row",strong{"OpenRouter · {options.len()}"}span{class:"grow"}small{"{status}"}button{aria_label:"Actualiser les modèles et les tarifs",disabled:data.busy(),onclick:move |_|request+=1,Icon{name:"rotate-ccw"}}}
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
