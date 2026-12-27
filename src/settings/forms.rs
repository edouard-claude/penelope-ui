use super::*;

fn protected(key: &str) -> bool {
    let key = key.to_lowercase();
    [
        "api_key",
        "secret",
        "password",
        "credential",
        "authorization",
        "private_key",
        "access_key",
        "passphrase",
        "headers",
        "cookie",
    ]
    .iter()
    .any(|x| key.contains(x))
        || key.ends_with("token")
        || key.ends_with("env")
        || key.ends_with("args")
}
pub(super) fn visible(key: &str, v: &Value) -> String {
    if protected(key) || v.is_array() || v.is_object() {
        return "•••".into();
    }
    if v.is_null() {
        return "Non défini".into();
    }
    if let Some(s) = v.as_str() {
        if s.contains("://") && (s.contains('@') || s.contains('?')) {
            return "•••".into();
        }
        return s.into();
    }
    v.to_string()
}
fn flatten(prefix: &str, v: &Value, out: &mut Vec<(String, Value)>) {
    if let Some(map) = v.as_object() {
        for (k, v) in map {
            if k.contains('.') {
                continue;
            }
            let path = if prefix.is_empty() {
                k.clone()
            } else {
                format!("{prefix}.{k}")
            };
            flatten(&path, v, out)
        }
    } else {
        out.push((prefix.into(), v.clone()))
    }
}
#[component]
pub(super) fn Config() -> Element {
    let mut ui = use_context::<Ui>();
    let v = ui.read();
    let mut fields = Vec::new();
    flatten("", &v.data, &mut fields);
    let query = v.query.to_lowercase();
    fields.retain(|(key, _)| key.to_lowercase().contains(&query));
    let groups: std::collections::BTreeSet<_> = fields
        .iter()
        .map(|(k, _)| k.split('.').next().unwrap())
        .collect();
    rsx! {
        div{class:"row",input{class:"field grow",placeholder:"Filtrer par chemin, ex. voice ou sandbox",value:"{v.query}",oninput:move |e|ui.write().query=e.value()}
            button{title:"Relire le fichier de configuration",onclick:move |_|ask(ui,"config.reload","","Recharger la configuration depuis le disque"),Icon{name:"refresh-cw"}"Recharger"}
        }
        if v.data["owner"]["telegram_user_id"]==0{
            div{class:"box2",
                strong{"Propriétaire à renseigner"}
                p{"Le moteur exige ton identifiant numérique Telegram avant toute autre modification de configuration."}
                button{class:"hi",onclick:move |_|{
                    let mut state=ui.write();state.edit="owner.telegram_user_id".into();state.detail=json!(0);
                },"Définir le propriétaire"}
            }
        }
        small{"{fields.len()} paramètres · les valeurs sensibles restent masquées"}
        for group in groups{
            details{key:"{group}-{query}",open:!query.is_empty(),summary{"{group}"}
                for (key,value) in fields.iter().filter(|(k,_)|k.split('.').next()==Some(group)){
                    button{class:"configline",onclick:{let key=key.clone();let value=value.clone();move |_|{let mut v=ui.write();v.edit=key.clone();v.detail=value.clone();}},
                        span{class:"grow","{key}"}small{class:"cut",{visible(key,value)}}Icon{name:"chevron-right"}
                    }
                }
            }
        }
    }
}

fn parse_value(old: &Value, raw: &str) -> Option<Value> {
    if old.is_string() {
        return Some(json!(raw));
    }
    let parsed = serde_json::from_str::<Value>(raw).ok()?;
    (old.is_null() || std::mem::discriminant(old) == std::mem::discriminant(&parsed))
        .then_some(parsed)
}
pub(super) fn valid_name(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && !s.starts_with('.')
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
}
#[component]
pub(super) fn Editor() -> Element {
    let mut ui = use_context::<Ui>();
    let v = ui.read();
    let tab = v.tab;
    let adding = v.edit == "+";
    let mut name = use_signal(|| {
        if adding {
            String::new()
        } else {
            v.edit.clone()
        }
    });
    let oauth = tab == 0 && !adding && v.detail["url"].is_string();
    let mut text = use_signal(|| match tab {
        0 if adding => "url = \"\"\ntimeout = \"45s\"\n".to_string(),
        0 if !oauth => "{}".into(),
        2 if visible(&v.edit, &v.detail) != "•••" => v
            .detail
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| v.detail.to_string()),
        _ => String::new(),
    });
    let config = &v.detail["config"];
    let server = use_signal(|| mcp::ServerForm::from(config));
    let mut advanced = use_signal(|| false);
    let guided = tab == 0 && !oauth && !advanced();
    let mut confirm = use_signal(|| false);
    let hint = match tab {
        0 if adding => "Déclaration TOML · un serveur par fichier",
        0 if oauth => "Adresse de retour OAuth",
        0 | 5 => "Champs à modifier au format JSON",
        1 => "Nouvelle valeur · identifiant, mot de passe ou clé",
        2 if v.detail.is_string() => "Valeur texte",
        2 => "Valeur JSON",
        _ => "Modèle ou alias",
    };
    let save = move |_| {
        let key = name().trim().to_owned();
        if key.is_empty()
            || (tab == 0 && key.contains('.'))
            || (matches!(tab, 0 | 1 | 5) && !valid_name(&key))
        {
            msg(
                ui,
                "Nom incorrect. Utilise des lettres, chiffres, points, tirets ou underscores.",
                true,
            );
            return;
        }
        let raw = text();
        if !guided && raw.trim().is_empty() && tab != 2 {
            msg(ui, "Saisis une valeur.", true);
            return;
        }
        if tab == 1 && adding && rows(&ui.peek().data).iter().any(|x| x == &key) {
            msg(ui, "Ce nom existe déjà. Utilise Remplacer.", true);
            return;
        }
        let (method, p) = match tab {
            0 if guided => {
                let result = server.peek().payload(&key, &ui.peek().detail["config"]);
                let Ok(p) = result else {
                    msg(ui, result.unwrap_err(), true);
                    return;
                };
                (
                    if p["authorization"].is_string() {
                        "ui.mcp.connect"
                    } else if adding {
                        "mcp.add"
                    } else {
                        "mcp.edit"
                    },
                    p,
                )
            }
            0 if adding => ("mcp.add", json!({"name":key,"toml":raw})),
            0 if oauth => ("mcp.auth", json!({"name":key,"callback":raw})),
            0 | 5 => {
                let Ok(patch) = serde_json::from_str::<Value>(&raw) else {
                    msg(ui, "JSON invalide.", true);
                    return;
                };
                if patch
                    .as_object()
                    .is_none_or(|x| x.is_empty() || x.contains_key("name"))
                {
                    msg(ui, "Indique les champs à modifier, sans le nom.", true);
                    return;
                }
                (
                    if tab == 0 { "mcp.edit" } else { "hooks.edit" },
                    json!({"name":key,"patch":patch}),
                )
            }
            1 => ("secret.set", json!({"name":key,"value":raw})),
            2 => {
                let Some(value) = parse_value(&ui.peek().detail, &raw) else {
                    msg(ui, "Type incorrect. Vérifie la valeur JSON.", true);
                    return;
                };
                if key == "owner.telegram_user_id" && value.as_u64().unwrap_or_default() == 0 {
                    msg(
                        ui,
                        "Indique ton identifiant numérique Telegram positif.",
                        true,
                    );
                    return;
                }
                if key != "owner.telegram_user_id"
                    && ui.peek().data["owner"]["telegram_user_id"] == 0
                {
                    msg(
                        ui,
                        "Renseigne ton identifiant Telegram dans Configuration avant de modifier ce réglage.",
                        true,
                    );
                    return;
                }
                if protected(&key)
                    && value.is_string()
                    && !raw.is_empty()
                    && !(raw.starts_with("${SECRET:") && raw.ends_with('}'))
                {
                    msg(ui, "Utilise une référence au trousseau.", true);
                    return;
                }
                ("config.set", json!({"path":key,"value":value}))
            }
            _ => ("model.set", json!({"target":key,"model":raw})),
        };
        if !confirm() {
            confirm.set(true);
            return;
        }
        confirm.set(false);
        if tab == 1 || oauth {
            text.set(String::new())
        }
        invoke(ui, method, p);
    };
    rsx! {
        button{class:"hi",onclick:move |_|{let mut v=ui.write();v.edit.clear();v.detail=Value::Null;v.message.clear();},"Retour"}
        if adding{
            p{if tab==3{"Cible · primary, classifier, vision, stt…"}else{"Nom"}}
            input{class:"field",autocomplete:"off",value:"{name}",oninput:move|e|{confirm.set(false);name.set(e.value())}}
        }else{h3{"{v.edit}"}}
        if tab==0&&!oauth{
            button{class:"hi",onclick:move |_|{confirm.set(false);advanced.toggle()},if advanced(){"Formulaire"}else{"Mode avancé"}}
        }
        if tab==0&&adding&&advanced(){
            div{class:"row",
                button{class:"hi",onclick:move |_|{confirm.set(false);text.set("url = \"\"\ntimeout = \"45s\"\n".into())},"HTTP"}
                button{class:"hi",onclick:move |_|{confirm.set(false);text.set("command = \"\"\nargs = []\nlazy_start = true\n".into())},"Processus local"}
            }
        }
        if tab==0&&!oauth{
            p{class:"sub","Le serveur peut exécuter des commandes ou joindre un service externe. Utilise des références de secrets dans env et headers."}
            if !adding{
                details{summary{"Configuration actuelle et outils"}
                    for (k,val) in config.as_object().into_iter().flatten(){div{class:"row",span{class:"grow","{k}"}code{{visible(k,val)}}}}
                    for t in rows(&v.detail["tools"]){div{{string(&t["name"])}}}
                }
            }
        }
        if oauth{
            p{"Ouvre cette URL dans ton navigateur, puis colle l’adresse de retour."}
            code{{string(&v.detail["url"])}}
        }
        if tab==2&&visible(&v.edit,&v.detail)=="•••"{
            p{class:"sub","Valeur masquée. La saisie remplacera la valeur complète."}
        }
        if guided{mcp::Fields{server,adding,confirm,name}}
        else{
        p{"{hint}"}
        if tab==1||oauth{
            input{class:"field",r#type:"password",autocomplete:"new-password",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }else if matches!(tab,0|5)||v.detail.is_array(){
            textarea{class:"field",spellcheck:"false",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }else if v.detail.is_boolean(){
            div{class:"row",for opt in ["true","false"]{button{class:if text()==opt{"primary"}else{"hi"},onclick:move |_|{confirm.set(false);text.set(opt.into())},"{opt}"}}}
        }else{
            input{class:"field",autocomplete:"off",value:"{text}",oninput:move|e|{confirm.set(false);text.set(e.value())}}
        }
        }
        div{class:"row actions",button{class:"primary",onclick:save,if confirm(){"Confirmer la modification"}else{"Enregistrer"}}
            if confirm(){button{onclick:move |_|confirm.set(false),"Annuler"}}
        }
    }
}

#[test]
fn values() {
    assert_eq!(parse_value(&json!(""), "true"), Some(json!("true")));
    assert_eq!(parse_value(&json!(3), "true"), None);
    assert_eq!(parse_value(&json!([]), "[2]"), Some(json!([2])));
    assert!(valid_name("prod.api-key") && !valid_name("../file"));
    for k in ["telegram.token", "providers.a.api_key", "password", "env"] {
        assert_eq!(visible(k, &json!("hidden")), "•••");
    }
}
