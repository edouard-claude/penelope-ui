use super::*;
use crate::catalog::Source;
use penelope_companion::settings::models::*;
#[component]
pub(super) fn Models() -> Element {
    let ui = use_context::<Ui>();
    let v = ui.read();
    let d = &v.data;
    let h = &d["hybrid"];
    let mode = string(&h["mode"]);
    let mut edit = use_signal(String::new);
    let mut filter = use_signal(String::new);
    let mut section = use_signal(|| 0usize);
    let mut confirm = use_signal(|| false);
    let mut selected = use_signal(String::new);
    let targets = options(d);
    let choices = choices(d);
    let can_balance = can_balance(d);
    let open = move |key: String| {
        edit.set(key);
        selected.set(String::new());
        filter.set(String::new());
        confirm.set(false);
    };
    let source = use_context::<Source>();
    let models = source.state.read();
    let query = filter().to_lowercase();
    let profile = string(&d["profile"]);
    let primary = string(&d["primary"]["model"]);
    let title = match mode.as_str() {
        "local_only" => "Local uniquement",
        "balanced" => "Hybride",
        _ => "Routage du profil",
    };
    let mut open = open;
    let current = edit();
    if let Some((target, name, old)) = choices.into_iter().find(|t| t.0 == current) {
        let candidate = selected();
        let field = Target(&target);
        let local = field.local();
        let cloud = field.cloud();
        let limit = field.limit();
        let is_mode = field.mode();
        let external = is_external(d, &candidate);
        let packet = field.prepare(d, &old, &candidate);
        let matches = |s: &str| s.to_lowercase().contains(&query);
        return rsx! {
            div{class:"modelForm",
                button{class:"purple",onclick:move |_|edit.set(String::new()),"‹ Modèles"}
                h2{"{name}"}small{"Actuellement · " if old.is_empty(){"Non défini"}else{"{old}"}}
                if limit.is_some(){
                    input{class:"field",inputmode:"decimal",aria_label:name.clone(),placeholder:"Valeur positive",value:"{selected}",oninput:move |e|{selected.set(e.value());confirm.set(false);}}
                }else if is_mode{
                    for (id,label,hint,enabled) in modes(d){
                        button{class:"configline",disabled:!enabled,onclick:move |_|{selected.set(id.into());confirm.set(false);},span{class:"grow",strong{"{label}"}small{"{hint}"}} if id==candidate{Icon{name:"check"}}}
                    }
                    if !can_balance{p{class:"sub","Le mode hybride nécessite OpenRouter activé dans Configuration, un modèle distant et trois seuils positifs dans Routage."}}
                }else{
                    input{class:"field",aria_label:"Filtrer les modèles",placeholder:"Rechercher un modèle ou un alias",value:"{filter}",oninput:move |e|filter.set(e.value())}
                    div{class:"scroll modelChoices",
                        for a in rows(&d["aliases"]).iter().filter(|a|{
                            let m=string(&a["model"]);
                            field.accepts(&m)&&(matches(&m)||matches(&string(&a["alias"])))
                        }){
                            button{class:"configline",onclick:{let id=field.alias_choice(a);move |_|{selected.set(id.clone());confirm.set(false);}},
                                span{class:"grow",strong{{string(&a["alias"])}}small{{string(&a["model"])}}}Icon{name:"chevron-right"}}
                        }
                        if !cloud{
                            for id in local_choices(d).filter(|id|matches(id)){
                                button{class:"configline",onclick:{let id=local_id(id);move |_|{selected.set(id.clone());confirm.set(false);}},"{id}"}
                            }
                        }
                        if !local{
                            div{class:"label","OpenRouter · chat · $ / million de tokens"}
                            for [id,label,p,c] in models.rows.iter().filter(|r|matches(&r[0])||matches(&r[1])){
                                button{class:"configline",onclick:{let key=cloud_id(id);move |_|{selected.set(key.clone());confirm.set(false);}},
                                    span{class:"grow",strong{"{label}"}small{"{id}"}}small{"{p} / {c}"}}
                            }
                        }
                    }
                    label{"Sélection ou identifiant personnalisé"
                        input{class:"field",value:"{selected}",placeholder:"fournisseur:modèle",oninput:move |e|{selected.set(e.value().trim().into());confirm.set(false);}}
                    }
                }
                if external{p{class:"warn","Ce choix peut transmettre des données à un fournisseur distant et générer des frais."}}
                if confirm(){p{"Appliquer « {candidate} » au Mac pour « {name} » ?"}}
                div{class:"row",button{onclick:move |_|edit.set(String::new()),"Annuler"}span{class:"grow"}
                    button{class:"primary",disabled:packet.is_none(),onclick:move |_|{
                        if !confirm(){confirm.set(true);return}
                        if let Some(p)=&packet{invoke(ui,Some(p.clone()));}
                        confirm.set(false);
                        edit.set(String::new());
                    },if confirm(){"Confirmer"}else{"Appliquer"}}
                }
            }
        };
    }
    let needle = filter().to_lowercase();
    rsx! {
        div{class:"modelForm",
            div{class:"modelHero",
                div{class:"row",Icon{name:"monitor"}strong{class:"grow","{title}"}small{"Profil · {profile}"}}
                if let Some(id)=d["served"].get(0).and_then(Value::as_str){h2{{display(id)}}small{"Serveur local · "{string(&h["local"])}}}
                else{h2{if h["local"].is_string(){{string(&h["local"])}}else{"{primary}"}}}
                p{class:"sub","Inférence du Mac. Le secours du VPS se règle dans le chat."}
                if h.is_object(){button{class:"hi",onclick:move |_|open("hybrid.mode".into()),"Changer de mode"}}
            }
            if d["needs_owner"]==true{div{class:"warn","Le moteur demande un identifiant Telegram avant d’enregistrer les réglages. " button{onclick:move |_|switch(ui,2),"Configuration"}}}
            div{class:"row modelTabs",for (i,name) in ["Routage","Rôles","Alias"].into_iter().enumerate(){
                button{aria_pressed:section()==i,onclick:move |_|{filter.set(String::new());section.set(i);},"{name}"}
            }}
            if section()==0{
                if h.is_object(){
                    for (k,label) in [("local","Inférence locale"),("cloud","Modèle distant")]{
                        button{class:"configline",onclick:move |_|open(format!("hybrid.{k}")),span{class:"grow","{label}"}small{if string(&h[k]).is_empty(){"Non défini"}else{{string(&h[k])}}}Icon{name:"chevron-right"}}
                    }
                }
                if h.is_object(){
                    details{summary{"Seuils du mode hybride"}
                        for (k,label) in LIMITS{
                            button{class:"configline",onclick:move |_|open(format!("hybrid.{k}")),span{class:"grow","{label}"} small{{h[k].to_string()}} Icon{name:"chevron-right"}}
                        }
                    }
                }
                for (k,label,key) in targets.iter().take_while(|t|t.0=="primary"||t.0.starts_with("routing.")){
                    button{class:"configline",onclick:{let k=k.clone();move |_|open(k.clone())},span{class:"grow","{label}"}small{"{key}"}Icon{name:"chevron-right"}}
                }
                small{"Classifieur " if d["routing"]["classifier"]==true{"actif"}else{"inactif"}" · Routage adaptatif " if d["routing"]["adaptive"]==true{"actif"}else{"inactif"}}
                for (k,chain) in d["routing"]["fallback"].as_object().into_iter().flatten(){
                    small{"Repli · {k}" for n in rows(chain){ " → "{string(n)} }}
                }
            }else{
                input{class:"field",placeholder:"Filtrer",aria_label:"Filtrer les affectations",value:"{filter}",oninput:move |e|filter.set(e.value())}
                for row in rows(&d[if section()==1{"roles"}else{"aliases"}]).iter().filter(|row|["role","name","model","alias","label"].iter().any(|k|string(&row[*k]).to_lowercase().contains(&needle))){
                    button{class:"configline",onclick:{let k=if section()==1{string(&row["role"])}else{format!("alias/{}",string(&row["alias"]))};move |_|open(k.clone())},
                        span{class:"grow",strong{if section()==1{{string(&row["name"])}}else{{string(&row["alias"])}}}
                            small{{string(&row["model"])}}}
                        if section()==1{small{{string(&row["why"])}}}
                        Icon{name:"chevron-right"}
                    }
                }
            }
        }
    }
}
