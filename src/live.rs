//! Même projection du journal sur Mac et iPhone. Un envoi garde son identifiant.
use super::*;
use serde_json::Value;
#[cfg(any(test, feature = "apple-shell"))]
use serde_json::json;

#[cfg(any(feature = "desktop", feature = "apple-shell"))]
pub use penelope_companion::live::id;
impl State {
    pub fn receive(&mut self, v: Value, sent: bool) {
        if self.workspace.receive(v, sent) {
            self.save_metadata()
        }
    }
    pub fn fallback(&mut self, model: Option<String>) {
        self.workspace.fallback(model);
        self.modal = None;
    }
}
#[cfg(feature = "desktop")]
async fn exchange(input: Value) -> Option<Value> {
    tokio::task::spawn_blocking(move || {
        use std::{
            io::Write,
            process::{Command, Stdio},
        };
        let path = std::path::PathBuf::from(std::env::var_os("HOME")?)
            .join("Library/Application Support/PenelopeSync/mac.sh");
        let mut child = Command::new(path)
            .arg("surface")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        child
            .stdin
            .take()?
            .write_all(input.to_string().as_bytes())
            .ok()?;
        let out = child.wait_with_output().ok()?;
        if !out.status.success() {
            return None;
        }
        serde_json::from_slice(&out.stdout).ok()
    })
    .await
    .ok()
    .flatten()
}
#[cfg(feature = "apple-shell")]
async fn exchange(input: Value) -> Option<Value> {
    let mut bridge = document::eval(
        r#"
        const packet=await dioxus.recv();
        const response=await new Promise(resolve=>{
          const timer=setTimeout(()=>resolve(null),20000);
          window.penelopeResponse=(key,body)=>{if(key===packet.key){clearTimeout(timer);resolve(body);}};
          window.webkit.messageHandlers.penelope.postMessage(packet);
        });
        dioxus.send(response);
    "#,
    );
    bridge.send(json!({"key":id(),"sync":input})).ok()?;
    bridge.recv().await.ok()
}
#[cfg(not(any(feature = "desktop", feature = "apple-shell")))]
async fn exchange(_: Value) -> Option<Value> {
    None
}

pub fn use_live(mut s: Store) {
    use_future(move || async move {
        let mut poller = penelope_companion::live::Poller::default();
        loop {
            #[cfg(feature = "desktop")]
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            #[cfg(not(feature = "desktop"))]
            gloo_timers::future::TimeoutFuture::new(300).await;
            let Some((packet, sent)) = poller.next(&s.peek().link) else {
                continue;
            };
            let v = exchange(packet).await.unwrap_or_default();
            if s.peek().link.changed(&v, sent) {
                s.write().receive(v, sent)
            }
            poller.observed(&s.peek().link);
        }
    });
}

#[component]
pub fn Badge() -> Element {
    let mut s = store();
    let a = s.read();
    let open = a.link.open;
    let label = if a.link.status.is_empty() {
        "Connexion…"
    } else {
        a.link.status.as_str()
    };
    let color = match label {
        "À jour" => "#439c83",
        "Hors ligne" | "Retard" => "#d68c45",
        _ => "#9981eb",
    };
    rsx! {
        button{class:"sync-badge",title:"État de la synchronisation",onclick:move |_|s.write().link.open = !open,
            i{style:"background:{color}"}
            {if label=="À jour"{routes::host(&a)}else{label}}
        }
    }
}

#[component]
pub fn Activity(rules: bool) -> Element {
    let s = store();
    let a = s.read();
    let data = a.runtime("snapshot");
    let receipt = a.runtime("receipt");
    let key = if rules { "rules" } else { "runs" };
    let items = data[key].as_array().cloned().unwrap_or_default();
    rsx! {
        section{class:"real-list",
            div{class:"row",b{"Sur le Mac"} span{class:"grow"} small{{receipt["text"].as_str().unwrap_or_default()}}}
            if items.is_empty(){small{if data.is_null(){"En attente du Mac"}else{"Aucune activité partagée"}}}
            for row in items{
                Job{row:row.clone(),rules}
            }
        }
    }
}
#[component]
fn Job(row: Value, rules: bool) -> Element {
    let mut s = store();
    let state = row["state"].as_str().unwrap_or_default();
    let active = row["active"] == true;
    let label = match state {
        "running" => "En cours",
        "paused" => "En pause",
        "blocked" => "À vérifier",
        "done" => "Terminé",
        "failed" => "Échec",
        "cancelled" => "Arrêté",
        _ => {
            if active {
                "Active"
            } else {
                "En pause"
            }
        }
    };
    let id = row["id"].as_str().unwrap_or_default().to_owned();
    let title = if active { "Suspendre" } else { "Reprendre" };
    rsx! {
        div{class:"real-job",
            div{class:"row",b{class:"cut grow",{row["name"].as_str().unwrap_or_default()}} small{"{label}"}}
            small{{row[if rules{"expr"}else{"label"}].as_str().unwrap_or_default()}}
            div{class:"row",
                if !rules{button{class:"outline",disabled:!actions::controls(&s.read()),onclick:move |_|execution::follow(s,id.clone()),"Suivre dans Workflows"}}
                else {
                    button{class:"outline",disabled:!actions::controls(&s.read()),onclick:move |_| {
                        let id=id.clone();
                        spawn(async move {
                            let result=actions::call(penelope_companion::execution::schedule(&id,!active)).await;
                            s.write().error=match result {Ok(_)=>"Planification modifiée sur le Mac.",Err(e)=>e}.into();
                        });
                    },"{title}"}
            }}
        }
    }
}

#[test]
fn received_draft_replaces_pending_once() {
    let mut a = State::new();
    let mut data = json!({"seq":1,"turns":[{"session":"ui-main","id":"q","question":"workflow","result":{"state":"started","host":"mac"}}]});
    a.receive(data.clone(), false);
    assert!(a.threads[0].posts[0].active);
    data["seq"] = json!(2);
    data["turns"][0]["result"] = json!({"host":"mac","state":"answered","artifact":{"kind":"workflow","name":"Analyse","steps":[{"name":"Lecture","prompt":"Analyser","next":0}]}});
    let before = a.flows.len();
    a.receive(data.clone(), false);
    a.receive(data, false);
    assert!(!a.threads[0].posts[0].active);
    assert_eq!(a.flows.len(), before + 1);
    assert_eq!(a.threads[0].posts[0].flow, Some(before));
    assert_eq!(a.flows[before].name, "Analyse");
}
