use super::*;
pub(super) use penelope_companion::settings::mcp::{ServerForm, auth_methods, inspect};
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
                server.write().set_endpoint(e.value(),adding);
            }}
            if adding&&!f.local{
                button{class:"hi",disabled:loading()||f.endpoint.trim().is_empty(),onclick:move |_|{
                    let url=server.peek().endpoint.trim().to_owned();
                    confirm.set(false);loading.set(true);report.set(None);
                    spawn(async move{
                        let (method,params)=inspect(limited,&url);let result=rpc::call(method,params).await;
                        if !server.peek().local && server.peek().endpoint.trim()==url{
                            if let Ok(data)=&result{
                                server.write().suggest(data,&mut name.write());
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
                    for (id,title) in auth_methods(limited){
                        button{class:if f.auth==id{"primary"}else{"hi"},onclick:move |_|{
                            confirm.set(false);server.write().select_auth(id);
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
                    let (method,data)=match server.peek().quick(&name()){
                        Ok(data)=>data,Err(e)=>{message.set(e.into());return;}
                    };
                    if !confirm(){confirm.set(true);message.set(format!("Ajouter {} au Mac ?",string(&data["url"])));return;}
                    busy.set(true);confirm.set(false);message.set("Ajout en cours…".into());
                    spawn(async move{
                        match rpc::call(method,data).await{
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
