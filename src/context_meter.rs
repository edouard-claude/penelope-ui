//! Même compteur dans les deux présentations du chat.
use super::*;

#[component]
pub fn Ring() -> Element {
    let mut s = store();
    let catalog = use_context::<catalog::Source>().state;
    let g = s.read().gauge(&catalog.read());
    let label = format!("Contexte · {}", g.label);
    rsx! {
        button{class:"contextMeter {g.tone}",title:label.clone(),aria_label:label,
            onclick:move |_|s.write().modal=Some("context-meter".into()),
            span{class:"contextArc",style:"--fill:{g.percent}%",aria_hidden:"true"}
        }
    }
}

#[component]
pub fn Details() -> Element {
    let mut s = store();
    let catalog = use_context::<catalog::Source>().state;
    let a = s.read();
    let g = a.gauge(&catalog.read());
    let mac = a.link.presence["state"] == "mac";
    rsx! {
        h3{"Fenêtre de contexte"}
        div{class:"row contextMeter {g.tone}",
            span{class:"contextArc",style:"--fill:{g.percent}%",aria_hidden:"true"}
            strong{"{g.label}"}
        }
        p{class:"sub","Dernier appel du fil. Le prochain message et les pièces jointes ne sont pas encore comptés."}
        if g.estimated{small{"Capacité estimée par le moteur. Le modèle n’a pas déclaré sa limite."}}
        if mac{
            button{class:"wide",onclick:move |_|actions::select(&mut s.write(),"context",""),Icon{name:"chart-line"}"Détail du contexte sur le Mac"}
            if actions::controls(&a){
                button{class:"primary",onclick:move |_|actions::select(&mut s.write(),"compact",""),"Résumer le contexte…"}
            }else{p{class:"sub","La lecture seule ne permet pas de résumer le contexte. Cette action nécessite le contrôle du Mac."}}
        }else{
            p{class:"sub","Le résumé sera disponible au retour du Mac."}
        }
    }
}
