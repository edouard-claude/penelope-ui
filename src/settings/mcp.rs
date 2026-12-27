use super::*;

#[derive(Clone, Default)]
pub(super) struct ServerForm {
    auth: String,
    user: String,
    password: String,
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
            let mut packet = json!({"config":patch});
            if !self.local && matches!(self.auth.as_str(), "basic" | "bearer") {
                use base64::Engine;
                if self.password.trim().is_empty() || self.password.contains(['\r', '\n']) {
                    return Err("Saisis le secret.");
                }
                let value = if self.auth == "basic" {
                    if self.user.is_empty() || self.user.contains(':') {
                        return Err("Indique un identifiant sans deux-points.");
                    }
                    format!(
                        "Basic {}",
                        base64::engine::general_purpose::STANDARD
                            .encode(format!("{}:{}", self.user, self.password))
                    )
                } else {
                    format!("Bearer {}", self.password.trim())
                };
                packet["authorization"] = json!(value);
            }
            Ok(packet)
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
    #[props(default = false)] limited: bool,
    mut name: Signal<String>,
    mut confirm: Signal<bool>,
) -> Element {
    let mut report = use_signal(|| None::<Result<Value, &'static str>>);
    let mut loading = use_signal(|| false);
    let f = server.read();
    rsx! {
        div{oninput:move |_|confirm.set(false),
            if adding&&!limited{div{class:"row",for (local,title) in [(false,"HTTP"),(true,"Processus local")]{
                button{class:if f.local==local{"primary"}else{"hi"},onclick:move |_|{
                    confirm.set(false);report.set(None);server.set(ServerForm{local,timeout:"45s".into(),..Default::default()});
                },"{title}"}
            }}}
            p{if f.local{"Commande"}else{"Adresse du serveur"}}
            input{class:"field",value:"{f.endpoint}",placeholder:if adding&&!f.local{"https://serveur.exemple/mcp"}else if adding{"Obligatoire"}else{"Vide pour conserver la valeur"},disabled:loading(),oninput:move|e|{
                report.set(None);
                let mut v=server.write();
                v.endpoint=e.value();
                if adding && !v.local{v.password.clear();v.user.clear();v.key.clear();v.secret.clear();v.auth.clear();}
            }}
            if adding&&!f.local{
                button{class:"hi",disabled:loading()||f.endpoint.trim().is_empty(),onclick:move |_|{
                    let url=server.peek().endpoint.trim().to_owned();
                    confirm.set(false);loading.set(true);report.set(None);
                    spawn(async move{
                        let result=rpc::call(if limited{"ui.mcp.lookup"}else{"ui.mcp.inspect"},json!({"url":url})).await;
                        if !server.peek().local && server.peek().endpoint.trim()==url{
                            if let Ok(data)=&result{
                                if name.peek().is_empty(){name.set(string(&data["suggestion"]));}
                                if let Some([scheme])=data["auth"].as_array().map(Vec::as_slice) && server.peek().auth.is_empty(){
                                    server.write().auth=string(scheme);
                                }
                            }
                            report.set(Some(result));
                            confirm.set(false);
                        }
                        loading.set(false);
                    });
                },Icon{name:"plug"} if loading(){"Analyse…"}else{"Analyser depuis le Mac"}}
                if let Some(reply)=&*report.read(){
                    match reply{
                        Err(e)=>rsx!{p{"{e}"}},
                        Ok(r)=>rsx!{
                            div{class:"mcpReport",
                                strong{{string(&r["host"])}}
                                if r["status"]==401||r["status"]==403{
                                    small{"Accès restreint · HTTP "{r["status"].to_string()}}
                                    if r["auth"].as_array().is_some_and(|a|!a.is_empty()){
                                        small{"Proposé par le serveur · "{r["auth"].as_array().unwrap().iter().map(string).collect::<Vec<_>>().join(" / ")}}
                                    }else{small{"Méthode non précisée par le serveur."}}
                                }else{small{"MCP "{string(&r["protocol"])}" · "{string(&r["name"])}}}
                            }
                        }
                    }
                }
                p{"Authentification"}
                div{class:"row",style:"flex-wrap:wrap",
                    for (id,title) in [("","Aucune"),("basic","Basic"),("bearer","Bearer"),("header","En-tête"),("oauth","OAuth")].into_iter().filter(|(id,_)|!limited||!matches!(*id,"header"|"oauth")){
                        button{class:if f.auth==id{"primary"}else{"hi"},onclick:move |_|{
                            confirm.set(false);let mut v=server.write();v.auth=id.into();v.password.clear();v.user.clear();v.key.clear();v.secret.clear();
                        },"{title}"}
                    }
                }
                if f.auth=="basic"{
                    input{class:"field",autocomplete:"off",placeholder:"Identifiant",value:"{f.user}",oninput:move|e|server.write().user=e.value()}
                }
                if matches!(f.auth.as_str(),"basic"|"bearer"){
                    input{class:"field",r#type:"password",autocomplete:"new-password",placeholder:if f.auth=="basic"{"Mot de passe"}else{"Jeton"},value:"{f.password}",oninput:move|e|server.write().password=e.value()}
                    small{"Enregistrement dans le coffre du Mac à la confirmation."}
                }
                if f.auth=="oauth"{small{"Enregistre le serveur puis ouvre OAuth dans sa fiche pour autoriser l’accès."}}
            }
            if f.local{
                label{"Arguments · un par ligne"
                    textarea{class:"field",style:"min-height:60px;height:60px",placeholder:"Vide pour conserver les arguments",value:"{f.args}",oninput:move|e|server.write().args=e.value()}
                }
            }
            if !limited{div{class:"row",
                label{class:"grow","Délai maximal" input{class:"field",value:"{f.timeout}",oninput:move|e|server.write().timeout=e.value()}}
                label{input{r#type:"checkbox",checked:f.disabled,onchange:move|e|{confirm.set(false);server.write().disabled=e.checked()}}" Garder désactivé"}
            }
            }if !adding||f.local||f.auth=="header"{small{"Lier un secret existant · facultatif"}
            div{class:"row",
                input{class:"field",placeholder:if f.local{"Variable d’environnement"}else{"En-tête HTTP"},value:"{f.key}",oninput:move|e|server.write().key=e.value()}
                input{class:"field",placeholder:"Nom du secret",value:"{f.secret}",oninput:move|e|server.write().secret=e.value()}
            }}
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

#[cfg(feature = "apple-shell")]
#[component]
pub(crate) fn QuickMcp() -> Element {
    let mut name = use_signal(String::new);
    let server = use_signal(|| ServerForm::from(&Value::Null));
    let mut confirm = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut message = use_signal(String::new);
    let mut saved = use_signal(|| false);
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
    });
    rsx! {
        if saved(){p{"Serveur enregistré sur le Mac. Tu peux vérifier sa connexion dans le menu prise."}}
        else{
            fieldset{disabled:busy(),style:"border:0;min-width:0;padding:0;margin:0",
                small{"URL HTTPS · Face ID à chaque opération"}
                input{class:"field",placeholder:"Nom du serveur",value:"{name}",oninput:move|e|{name.set(e.value());confirm.set(false);}}
                Fields{server,adding:true,limited:true,confirm,name}
                p{role:"status",style:"overflow-wrap:anywhere","{message}"}
                button{class:"primary",onclick:move |_|{
                    let key=name().trim().to_string();
                    if !valid_name(&key)||key.contains('.') {message.set("Choisis un nom sans espace ni point.".into());return;}
                    let data=match server.peek().payload(&key,&Value::Null){
                        Ok(data)=>data,Err(e)=>{message.set(e.into());return;}
                    };
                    if !confirm(){confirm.set(true);message.set(format!("Ajouter {} au Mac ?",string(&data["config"]["url"])));return;}
                    busy.set(true);confirm.set(false);message.set("Ajout en cours…".into());
                    spawn(async move{
                        match rpc::call("ui.mcp.url",json!({"name":key,"url":data["config"]["url"],"authorization":data["authorization"]})).await{
                            Ok(_)=>saved.set(true),
                            Err(e)=>message.set(e.into())
                        }
                        busy.set(false);
                    });
                },if confirm(){"Confirmer avec Face ID"}else{"Ajouter au Mac"}}
            }
        }
    }
}
