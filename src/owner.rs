//! Actions explicites du propriétaire. Les documents ne transitent pas par le journal.
use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
#[component]
pub fn Command(name: String, arg: String) -> Element {
    let mut s = store();
    let mut value = use_signal(|| arg);
    let mut file = use_signal(|| None::<(String, String)>);
    let mut busy = use_signal(|| false);
    let mut confirmed = use_signal(|| false);
    let mut response = use_signal(|| Value::Null);
    let mut error = use_signal(String::new);
    let mut selected = use_signal(String::new);
    let a = s.read();
    let thread = a.threads[a.ti].session.clone();
    let enabled = actions::controls(&a);
    let server = name == "p";
    let one = name == "oublie";
    let forget = name == "forget" || one;
    let import = name == "mien";
    let list = forget && selected().is_empty();
    let title = match name.as_str() {
        "mien" => "Document rédigé par moi",
        "retiens" => "Retenir en mémoire de fond",
        "oublie" => "Oublier un souvenir",
        "forget" => "Oublier les souvenirs d’une session",
        _ => "Prompts MCP",
    };
    let write = !server && !list;
    let mut params = json!({"name":name,"thread":thread,"input":value().trim(),"confirmed":confirmed(),"session":selected()});
    if let Some((filename, encoded)) = file() {
        params["filename"] = json!(filename);
        params["data"] = json!(encoded);
    }
    let initial = params.clone();
    let autoload = enabled && (list || server);
    use_future(move || {
        let packet = initial.clone();
        async move {
            if !autoload {
                return;
            }
            busy.set(true);
            match actions::call(packet).await {
                Ok(v) => response.set(v),
                Err(e) => error.set(e.into()),
            }
            busy.set(false);
        }
    });
    #[cfg(feature = "apple-shell")]
    use_drop(|| {
        let _ = document::eval("window.webkit.messageHandlers.penelope.postMessage('commandEnd')");
    });
    rsx! {
        h3{"{title}"}
        if !enabled{p{"Le contrôle du Mac est indisponible."}}
        else{
            if import{
                p{"Le Mac traitera ce fichier comme une source fiable. Sélectionne uniquement un document dont tu es l’auteur. Maximum 150 ko."}
                input{r#type:"file",disabled:busy(),onchange:move|e|{
                    file.set(None);confirmed.set(false);response.set(Value::Null);error.set(String::new());
                    if let Some(f)=e.files().into_iter().next(){
                        if f.size()>150000{error.set("Document trop volumineux.".into());return}
                        busy.set(true);spawn(async move{
                            match f.read_bytes().await{
                                Ok(data) if !data.is_empty()&&data.len()<=150000=>file.set(Some((f.name(),STANDARD.encode(data)))),
                                _=>error.set("Lecture du document impossible.".into())
                            }
                            busy.set(false);
                        });
                    }
                }}
                if let Some((filename,_))=file(){b{"{filename}"}}
            }else if !forget{
                textarea{class:"field",disabled:busy(),placeholder:if server{"Serveur prompt paramètre=valeur"}else{"Information à retenir, sans secret"},value:"{value}",oninput:move|e|{value.set(e.value());confirmed.set(false);response.set(Value::Null);}}
            }
            if let Some(rows)=response.read().as_array(){if rows.is_empty(){small{"Aucun résultat"}}
                for row in rows{
                    button{class:"wide",disabled:busy(),onclick:{
                        let label=row[if one{"uid"}else if forget{"id"}else{"name"}].as_str().unwrap_or_default().to_owned();
                        move|_|{
                            if forget{selected.set(label.clone())}else{let text=value();value.set(format!("{} {} ",text.trim(),label).trim_start().to_string());response.set(Value::Null)}
                            confirmed.set(false);
                        }
                    },{row["text"].as_str().or(row["title"].as_str()).or(row["name"].as_str()).or(row["id"].as_str()).unwrap_or("Session")} if forget&&selected()==row[if one{"uid"}else{"id"}]{" ✓"}}
                }
            }else if let Some(text)=response.read()["text"].as_str(){
                p{"Contenu fourni par le serveur MCP. Vérifie-le avant l’envoi au modèle."}
                div{class:"message","{text}"}
                button{class:"primary",onclick:{let text=text.to_owned();move |_|{
                    let mut a=s.write();let ti=a.ti;
                    a.threads[ti].draft=format!("[Prompt MCP · {}]\n{}",value(),text);
                    a.thread(ti);
                }},"Préparer dans le chat"}
            }else if !response.read().is_null(){tools::Results{value:response()}}
            if confirmed(){p{class:"warn",if one{"Effacer uniquement le souvenir sélectionné ?"}else if forget{"Effacer les souvenirs issus de cette session ? L’historique du chat restera intact."}else if import{"Je confirme être l’auteur de ce document."}else{"Enregistrer cette information sur le Mac ?"}}}
            if !error.read().is_empty(){p{class:"warn","{error}"}}
            div{class:"row actions",
                if !write || response.read().is_null()||response.read().is_array(){
                    button{class:"primary",disabled:busy()||(import&&file.read().is_none())||(name=="retiens"&&value.read().trim().is_empty()),onclick:move |_|{
                        if busy(){return}
                        if write&&!confirmed(){confirmed.set(true);return}
                        let packet=params.clone();
                        busy.set(true);error.set(String::new());
                        spawn(async move{
                            match actions::call(packet).await{
                                Ok(v)=>response.set(v),Err(e)=>error.set(e.into())
                            }
                            confirmed.set(false);busy.set(false)
                        });
                    },if busy(){"Traitement…"}else if list{"Choisir une session"}else if server{"Consulter"}else if confirmed(){"Confirmer"}else{"Continuer"}}
                }
                if confirmed(){button{disabled:busy(),onclick:move |_|confirmed.set(false),"Annuler"}}
            }
        }
    }
}
