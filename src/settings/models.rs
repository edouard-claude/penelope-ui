//! Le profil, ses rôles et le routage hybride proviennent du Mac.
use super::*;
use crate::catalog::Source;

pub(super) async fn enrich(data: &mut Value) {
    let Ok(config) = rpc::call("config.get", json!({})).await else {
        return;
    };
    data["cloud_enabled"] = json!(config["providers"]["openrouter"]["enabled"] == true);
    data["hybrid"] = config["models"]["routing"]["hybrid"].clone();
    data["needs_owner"] = json!(config["owner"]["telegram_user_id"] == 0);
    #[cfg(feature = "desktop")]
    if let Some(base) = config["providers"]["local"]["base_url"].as_str() {
        data["served"] = json!(served(base).await.unwrap_or_default());
    }
}

#[cfg(feature = "desktop")]
async fn served(base: &str) -> Option<Vec<String>> {
    let url = reqwest::Url::parse(&format!("{}/models", base.trim_end_matches('/'))).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !matches!(url.host_str(), Some("127.0.0.1" | "[::1]"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
    {
        return None;
    }
    let mut res = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(2))
        .build()
        .ok()?
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let mut raw = vec![];
    while let Some(chunk) = res.chunk().await.ok()? {
        if raw.len() + chunk.len() > 512 * 1024 {
            return None;
        }
        raw.extend_from_slice(&chunk);
    }
    let v: Value = serde_json::from_slice(&raw).ok()?;
    Some(
        rows(&v["data"])
            .iter()
            .filter_map(|r| r["id"].as_str())
            .filter(|s| s.len() <= 512)
            .map(str::to_owned)
            .collect(),
    )
}

fn display(id: &str) -> &str {
    id.split("/models--")
        .nth(1)
        .and_then(|s| s.split('/').next())
        .and_then(|s| s.split_once("--"))
        .map(|(_, m)| m)
        .unwrap_or(id)
}
fn options(d: &Value) -> Vec<(String, String, String)> {
    let mut out = vec![(
        "primary".into(),
        "Modèle principal".into(),
        string(&d["primary"]["label"]),
    )];
    for (k, title) in [
        ("low", "Simple"),
        ("medium", "Intermédiaire"),
        ("high", "Complexe"),
    ] {
        if let Some(alias) = d["routing"][k]["alias"].as_str() {
            out.push((format!("routing.{k}"), title.into(), alias.into()))
        }
    }
    for r in rows(&d["roles"]) {
        out.push((string(&r["role"]), string(&r["name"]), string(&r["label"])));
    }
    out
}
const LIMITS: [(&str, &str); 3] = [
    ("max_usd_per_million", "Plafond en $ / million de tokens"),
    ("local_chars", "Seuil local en caractères"),
    ("local_ms", "Délai local en ms"),
];
fn limit_value(key: &str, s: &str) -> Option<Value> {
    let n = if key == "max_usd_per_million" {
        json!(s.replace(',', ".").parse::<f64>().ok()?)
    } else {
        json!(s.parse::<u64>().ok()?)
    };
    (n.as_f64()? > 0.).then_some(n)
}
fn assignment(target: &str, value: &str) -> (&'static str, Value) {
    if let Some(key) = target.strip_prefix("alias/") {
        (
            "config.set",
            json!({"path":format!("models.aliases.{key}"),"value":value}),
        )
    } else if let Some(key) = target.strip_prefix("hybrid.") {
        (
            "config.set",
            json!({"path":format!("models.routing.hybrid.{key}"),"value":if LIMITS.iter().any(|x|x.0==key){limit_value(key,value).unwrap_or_default()}else{json!(value)}}),
        )
    } else {
        ("model.set", json!({"target":target,"model":value}))
    }
}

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
    let mut choices = targets.clone();
    if h.is_object() {
        for (key, title) in LIMITS {
            choices.push((format!("hybrid.{key}"), title.into(), h[key].to_string()))
        }
    }
    let can_balance = d["cloud_enabled"] == true
        && string(&h["cloud"]).starts_with("openrouter:")
        && LIMITS
            .iter()
            .all(|(k, _)| h[*k].as_f64().is_some_and(|n| n > 0.));
    for (key, title) in [
        ("local", "Serveur local"),
        ("cloud", "Modèle distant"),
        ("mode", "Mode d’inférence"),
    ] {
        if h.is_object() {
            choices.push((format!("hybrid.{key}"), title.into(), string(&h[key])))
        }
    }
    for a in rows(&d["aliases"]) {
        let alias = string(&a["alias"]);
        {
            choices.push((
                format!("alias/{alias}"),
                format!("Alias · {alias}"),
                string(&a["model"]),
            ))
        }
    }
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
        let local = target == "hybrid.local";
        let cloud = target == "hybrid.cloud";
        let limit = LIMITS
            .iter()
            .find(|(key, _)| target == format!("hybrid.{key}"))
            .map(|t| t.0);
        let is_mode = target == "hybrid.mode";
        let alias = target.starts_with("alias/");
        let external = candidate.starts_with("openrouter:")
            || candidate == "balanced"
            || rows(&d["aliases"])
                .iter()
                .any(|a| a["alias"] == candidate && string(&a["model"]).starts_with("openrouter:"));
        let matches = |s: &str| s.to_lowercase().contains(&query);
        return rsx! {
            div{class:"modelForm",
                button{class:"purple",onclick:move |_|edit.set(String::new()),"‹ Modèles"}
                h2{"{name}"}small{"Actuellement · " if old.is_empty(){"Non défini"}else{"{old}"}}
                if limit.is_some(){
                    input{class:"field",inputmode:"decimal",aria_label:name.clone(),placeholder:"Valeur positive",value:"{selected}",oninput:move |e|{selected.set(e.value());confirm.set(false);}}
                }else if is_mode{
                    for (id,label,hint) in [("local_only","Local uniquement","Le chat reste sur le serveur local."),("balanced","Hybride","Les demandes peuvent être envoyées au fournisseur distant.") ]{
                        button{class:"configline",disabled:id=="balanced"&&!can_balance,onclick:move |_|{selected.set(id.into());confirm.set(false);},span{class:"grow",strong{"{label}"}small{"{hint}"}} if id==candidate{Icon{name:"check"}}}
                    }
                    if !can_balance{p{class:"sub","Le mode hybride nécessite OpenRouter activé dans Configuration, un modèle distant et trois seuils positifs dans Routage."}}
                }else{
                    input{class:"field",aria_label:"Filtrer les modèles",placeholder:"Rechercher un modèle ou un alias",value:"{filter}",oninput:move |e|filter.set(e.value())}
                    div{class:"scroll modelChoices",
                        for a in rows(&d["aliases"]).iter().filter(|a|{
                            let m=string(&a["model"]);
                            (!local||m.starts_with("local:"))&&(!cloud||m.starts_with("openrouter:"))&&(matches(&m)||matches(&string(&a["alias"])))
                        }){
                            button{class:"configline",onclick:{let id=string(&a[if alias||local||cloud{"model"}else{"alias"}]);move |_|{selected.set(id.clone());confirm.set(false);}},
                                span{class:"grow",strong{{string(&a["alias"])}}small{{string(&a["model"])}}}Icon{name:"chevron-right"}}
                        }
                        if !cloud{
                            for id in rows(&d["served"]).iter().filter_map(Value::as_str).filter(|id|!id.starts_with('/')&&matches(id)){
                                button{class:"configline",onclick:{let id=format!("local:{id}");move |_|{selected.set(id.clone());confirm.set(false);}},"{id}"}
                            }
                        }
                        if !local{
                            div{class:"label","OpenRouter · chat · $ / million de tokens"}
                            for [id,label,p,c] in models.rows.iter().filter(|r|matches(&r[0])||matches(&r[1])){
                                button{class:"configline",onclick:{let key=format!("openrouter:{id}");move |_|{selected.set(key.clone());confirm.set(false);}},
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
                    button{class:"primary",disabled:candidate.is_empty()||candidate==old||local&&!candidate.starts_with("local:")||cloud&&!candidate.starts_with("openrouter:")||limit.is_some_and(|k|limit_value(k,&candidate).is_none()),onclick:move |_|{
                        if !confirm(){confirm.set(true);return}
                        let (method,params)=assignment(&target,&selected());
                        invoke(ui,method,params);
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
#[test]
fn targets_and_display() {
    assert_eq!(
        limit_value("max_usd_per_million", "1,25"),
        Some(json!(1.25))
    );
    assert!(limit_value("local_ms", "0").is_none());
    assert_eq!(display("/cache/models--org--Model/snapshots/hash"), "Model");
    assert_eq!(
        assignment("hybrid.mode", "balanced").1["path"],
        "models.routing.hybrid.mode"
    );
    assert_eq!(assignment("primary", "fast").1["target"], "primary");
}
