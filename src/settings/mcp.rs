use super::*;

#[derive(Clone, Default)]
pub(super) struct ServerForm {
    local: bool,
    endpoint: String,
    timeout: String,
    args: String,
    key: String,
    secret: String,
    disabled: bool,
}
impl ServerForm {
    pub fn from(v: &Value) -> Self {
        let local = v["transport"] == "stdio" || !string(&v["command"]).is_empty();
        let k = if local { "command" } else { "url" };
        let endpoint = if visible(k, &v[k]) == "•••" {
            String::new()
        } else {
            string(&v[k])
        };
        let timeout = if v["timeout"].is_string() {
            string(&v["timeout"])
        } else {
            "45s".into()
        };
        Self {
            local,
            endpoint,
            timeout,
            disabled: v["enabled"] == false,
            ..Default::default()
        }
    }
    pub fn payload(&self, name: &str, old: &Value) -> Result<Value, &'static str> {
        let adding = old.is_null();
        let mut patch = json!({});
        let key = if self.local { "command" } else { "url" };
        if !self.endpoint.trim().is_empty() {
            if !self.local
                && (!self.endpoint.starts_with("https://") && !self.endpoint.starts_with("http://")
                    || self.endpoint.contains('@'))
            {
                return Err("Indique une URL HTTP ou HTTPS sans identifiants.");
            }
            patch[key] = json!(self.endpoint.trim());
        } else if adding {
            return Err("Indique une adresse ou une commande.");
        }
        patch["timeout"] = json!(self.timeout.trim());
        patch["enabled"] = json!(!self.disabled);
        if self.local && !self.args.is_empty() {
            patch["args"] = json!(self.args.lines().collect::<Vec<_>>());
        }
        if !self.secret.is_empty() || !self.key.is_empty() {
            if self.key.trim().is_empty() || !valid_name(&self.secret) {
                return Err("Précise le champ et le nom du secret.");
            }
            let k = if self.local { "env" } else { "headers" };
            let mut map = old[k].as_object().cloned().unwrap_or_default();
            map.insert(
                self.key.trim().to_owned(),
                json!(format!("${{SECRET:{}}}", self.secret)),
            );
            patch[k] = Value::Object(map);
        }
        if adding {
            patch["name"] = json!(name);
            patch["transport"] = json!(if self.local { "stdio" } else { "http" });
            Ok(json!({"config":patch}))
        } else {
            patch.as_object_mut().unwrap().retain(|k, v| old[k] != *v);
            if patch == json!({}) {
                return Err("Aucune modification.");
            }
            Ok(json!({"name":name,"patch":patch}))
        }
    }
}

#[component]
pub(super) fn Fields(
    mut server: Signal<ServerForm>,
    adding: bool,
    mut confirm: Signal<bool>,
) -> Element {
    let f = server.read();
    rsx! {
        div{oninput:move |_|confirm.set(false),
            if adding{div{class:"row",for (local,title) in [(false,"HTTP"),(true,"Processus local")]{
                button{class:if f.local==local{"primary"}else{"hi"},onclick:move |_|{
                    confirm.set(false);server.set(ServerForm{local,timeout:"45s".into(),..Default::default()});
                },"{title}"}
            }}}
            p{if f.local{"Commande"}else{"Adresse du serveur"}}
            input{class:"field",value:"{f.endpoint}",placeholder:if adding{"Obligatoire"}else{"Vide pour conserver la valeur"},oninput:move|e|server.write().endpoint=e.value()}
            if f.local{
                label{"Arguments · un par ligne"
                    textarea{class:"field",style:"min-height:60px;height:60px",placeholder:"Vide pour conserver les arguments",value:"{f.args}",oninput:move|e|server.write().args=e.value()}
                }
            }
            div{class:"row",
                label{class:"grow","Délai maximal" input{class:"field",value:"{f.timeout}",oninput:move|e|server.write().timeout=e.value()}}
                label{input{r#type:"checkbox",checked:f.disabled,onchange:move|e|{confirm.set(false);server.write().disabled=e.checked()}}" Garder désactivé"}
            }
            small{"Lier un secret existant · facultatif"}
            div{class:"row",
                input{class:"field",placeholder:if f.local{"Variable d’environnement"}else{"En-tête HTTP"},value:"{f.key}",oninput:move|e|server.write().key=e.value()}
                input{class:"field",placeholder:"Nom du secret",value:"{f.secret}",oninput:move|e|server.write().secret=e.value()}
            }
        }
    }
}
#[test]
fn patch_preserves_unedited_fields() {
    let old = json!({"timeout":"20s","enabled":true,"command":"hello","args":["x"],"env":{"OLD":"retained"}});
    let mut f = ServerForm::from(&old);
    assert!(f.payload("demo", &old).is_err());
    f.secret = "repo.token".into();
    f.key = "API".into();
    assert_eq!(
        f.payload("demo", &old).unwrap()["patch"],
        json!({"env":{"OLD":"retained","API":"${SECRET:repo.token}"}})
    );
}
