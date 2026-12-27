//! Même projection du journal sur Mac et iPhone. Un envoi garde son identifiant.
use super::*;
use serde_json::{Value, json};

pub fn id() -> String {
    format!("ui-{}", uuid::Uuid::new_v4())
}

#[derive(Default)]
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
pub struct Link {
    #[cfg_attr(feature = "apple-shell", serde(default))]
    pub titles: std::collections::HashMap<String, String>,
    #[cfg_attr(feature = "apple-shell", serde(default))]
    pub removed: std::collections::HashSet<String>,
    #[cfg_attr(feature = "apple-shell", serde(default))]
    pub models: std::collections::HashMap<String, String>,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    pub routing: bool,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    pub library: Value,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    pub widget_error: String,
    #[cfg_attr(feature = "apple-shell", serde(skip))]
    pub presence: Value,
    pub seq: u64,
    pub queue: Vec<Value>,
    pub status: String,
    pub detail: String,
    pub notes: Vec<Value>,
    pub open: bool,
}
impl State {
    pub fn fallback(&mut self, model: Option<String>) {
        let name = self.threads[self.ti].session.clone();
        self.link.queue.push(
            json!({"op":"note","session":"ui-fallback-v1","id":id(),"name":name,"value":model}),
        );
        if let Some(value) = model {
            self.link.models.insert(name, value);
        } else {
            self.link.models.remove(&name);
        }
        self.link.status = "Envoi…".into();
        self.modal = None;
    }
    pub fn enqueue(&mut self, text: String) {
        if text.len() > 32000 {
            self.error = "Message trop long".into();
            self.threads[self.ti].draft = text;
            return;
        }
        let session = self.threads[self.ti].session.clone();
        let mut item = json!({"op":"ask","id":id(),"session":session,"text":text});
        if let Some(model) = self.link.models.get(&session) {
            if !self.link.routing {
                self.error = "En attente de la sync compatible. Message conservé.".into();
                self.threads[self.ti].draft = text;
                return;
            }
            item["model"] = json!(model);
        }
        self.link.queue.push(item);
        self.link.status = "Envoi…".into();
    }
    pub fn share_note(&mut self, index: usize) {
        let n = &self.notes[index];
        if n.name.trim().is_empty() || n.name.len() > 128 || n.body.len() > 4096 {
            self.error = "Vérifie le titre et la taille de la note".into();
            return;
        }
        self.link.queue.push(json!({"op":"note","id":id(),"session":self.threads[self.ti].session,"name":n.name,"value":n.enabled.then_some(&n.body)}));
        self.link.status = "Envoi…".into()
    }
    pub fn receive(&mut self, v: Value, sent: bool) {
        self.link.presence = v["presence"].clone();
        if v["unpaired"] == true {
            self.link.status = "À associer".into();
            self.link.detail = "Voix → Scanner le QR du Mac".into();
            return;
        }
        let Some(seq) = v["seq"].as_u64() else {
            self.link.status = "Hors ligne".into();
            self.link.detail = "Nouvelle tentative automatique".into();
            return;
        };
        if sent && !self.link.queue.is_empty() {
            self.link.queue.remove(0);
        }
        if seq < self.link.seq {
            self.link.status = "Retard".into();
            return;
        }
        self.link.routing = v["routing"] == 1;
        self.link.seq = seq;
        self.link.library = v["widgets"].clone();
        if let Some(e) = v["widget_error"].as_str() {
            self.link.widget_error = e.into();
        }
        self.link.notes = v["notes"].as_array().cloned().unwrap_or_default();
        if self.link.routing {
            self.link.models.clear();
            for entry in self.link.notes.iter().chain(self.link.queue.iter()) {
                if entry["session"] != "ui-fallback-v1" {
                    continue;
                }
                if let Some(name) = entry["name"].as_str() {
                    if let Some(value) = entry["value"].as_str() {
                        self.link.models.insert(name.into(), value.into());
                    } else {
                        self.link.models.remove(name);
                    }
                }
            }
        }
        // Le dernier renommage non acquitté prime sur un ancien instantané.
        let mut changed = false;
        for entry in self.link.notes.iter().chain(&self.link.queue) {
            if entry["session"] != "ui-titles-v1" {
                continue;
            }
            let (Some(key), Some(value)) = (entry["name"].as_str(), entry["value"].as_str()) else {
                continue;
            };
            if self.link.removed.contains(key)
                || value.trim().is_empty()
                || value.chars().count() > 60
                || value.chars().any(char::is_control)
            {
                continue;
            }
            if let Some(t) = self.threads.iter_mut().find(|t| t.session == key)
                && t.name != value
            {
                t.name = value.to_owned();
                changed = true;
            }
            if self.link.titles.get(key).is_none_or(|old| old != value) {
                self.link.titles.insert(key.into(), value.into());
                changed = true;
            }
        }
        if changed {
            self.save_metadata()
        }
        let mut status = if self.link.library["drafts"].as_array().is_some_and(|d| {
            d.iter()
                .any(|w| matches!(w["state"].as_str(), Some("started" | "pending")))
        }) {
            "En cours"
        } else {
            "À jour"
        };
        let mut source = "JetStream";
        for t in v["turns"].as_array().into_iter().flatten() {
            let Some(session) = t["session"].as_str() else {
                continue;
            };
            if self.link.removed.contains(session) {
                continue;
            }
            let question = t["question"].as_str().unwrap_or_default().to_owned();
            let i = self
                .threads
                .iter()
                .position(|d| d.session == session)
                .unwrap_or_else(|| {
                    self.threads.push(Thread {
                        session: session.into(),
                        name: String::new(),
                        draft: String::new(),
                        posts: vec![],
                    });
                    self.threads.len() - 1
                });
            let d = &mut self.threads[i];
            if d.posts.is_empty() {
                d.name = self
                    .link
                    .titles
                    .get(session)
                    .cloned()
                    .unwrap_or_else(|| question.chars().take(36).collect());
            }
            let result = &t["result"];
            let via = match result["host"].as_str() {
                Some("mac") => "Mac",
                Some("vps") => "VPS · OpenRouter",
                _ => "Journal",
            };
            source = via;
            let via = if result["host"] == "vps" {
                format!(
                    "{} · {}",
                    via,
                    t["model"].as_str().unwrap_or("Modèle par défaut du VPS")
                )
            } else {
                via.to_string()
            };
            let answer = match result["state"].as_str() {
                Some("answered") => result["text"].as_str().unwrap_or_default(),
                Some("uncertain") => "Réponse incertaine. Aucun renvoi automatique.",
                Some("started") => {
                    status = "En cours";
                    "En cours…"
                }
                _ => {
                    status = "En attente";
                    "En attente de prise en charge…"
                }
            };
            // Les anciens relais ne projettent pas les métadonnées du Mac.
            let envelope = answer
                .strip_prefix("\u{1e}penelope.v1:")
                .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
                .unwrap_or_default();
            let approval = result["approval_id"]
                .as_str()
                .or_else(|| envelope["approval_id"].as_str())
                .filter(|id| approvals::valid(id) && via == "Mac")
                .map(str::to_owned);
            let key = t["id"].as_str().unwrap_or_default();
            let index = d.posts.iter().position(|p| p.key == key);
            if index.is_some_and(|j| d.posts[j].widget.is_some() || d.posts[j].flow.is_some()) {
                continue;
            }
            {
                let mut flow = None;
                let mut widget = None;
                let mut answer = if approval.is_some() {
                    "Approbation requise"
                } else {
                    answer
                }
                .to_owned();
                let raw = answer.trim();
                let parsed = serde_json::from_str::<Value>(
                    raw.strip_prefix("```json")
                        .and_then(|v| v.strip_suffix("```"))
                        .unwrap_or(raw),
                )
                .unwrap_or_default();
                let artifact = if result["artifact"].is_object() {
                    &result["artifact"]
                } else {
                    &parsed
                };
                if let Some(view) = widgets::presentation(&result["view"]) {
                    widget = Some(view);
                } else if matches!(artifact["kind"].as_str(), Some("workflow" | "widget")) {
                    match artifacts::decode(artifact, i) {
                        Some(artifacts::Draft::Flow(f)) => {
                            flow = Some(self.flows.len());
                            self.flows.push(f);
                            answer = "Brouillon prêt à modifier.".into();
                        }
                        Some(artifacts::Draft::Widget(w)) => {
                            widget = Some(w);
                            answer = "Visualisation".into();
                        }
                        None => {
                            answer =
                                "Proposition invalide. Demande à Pénélope de corriger le format."
                                    .into()
                        }
                    }
                }
                let post = Post {
                    active: result["state"] == "started",
                    metrics: if result["state"] == "answered" {
                        serde_json::from_value(result["metrics"].clone()).ok()
                    } else {
                        None
                    },
                    key: key.into(),
                    via,
                    question,
                    answer,
                    flow,
                    widget,
                    approval,
                };
                if let Some(j) = index {
                    d.posts[j] = post
                } else {
                    d.posts.push(post)
                }
            }
        }
        if self.link.notes.iter().any(|n| {
            n["session"] == "ui-runtime-v1"
                && n["name"].as_str().is_some_and(|s| s.starts_with("cmd-"))
        }) {
            status = "Attente Mac";
        }
        self.link.status = if self.link.queue.is_empty() {
            status
        } else {
            "Envoi…"
        }
        .into();
        self.link.detail = format!(
            "{} · journal nº {seq} · dernière réponse : {source} · {} à envoyer",
            routes::host(self),
            self.link.queue.len()
        );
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
        let mut wait = 0;
        loop {
            #[cfg(feature = "desktop")]
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            #[cfg(not(feature = "desktop"))]
            gloo_timers::future::TimeoutFuture::new(300).await;
            let action = s.peek().link.queue.first().cloned();
            if wait > 0
                && (action.is_none()
                    || matches!(s.peek().link.status.as_str(), "Hors ligne" | "À associer"))
            {
                wait -= 1;
                continue;
            }
            let sent = action.is_some();
            let v = exchange(action.unwrap_or_else(|| json!({"op":"poll"})))
                .await
                .unwrap_or_default();
            if sent
                || v["presence"] != s.peek().link.presence
                || v["widgets"] != s.peek().link.library
                || (v["routing"] == 1 && !s.peek().link.routing)
                || v["seq"].as_u64() != Some(s.peek().link.seq)
                || matches!(
                    s.peek().link.status.as_str(),
                    "" | "Hors ligne" | "À associer"
                )
            {
                s.write().receive(v, sent)
            }
            wait = match s.peek().link.status.as_str() {
                "En cours" | "En attente" => 3,
                "Hors ligne" => 10,
                _ => 8,
            };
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

impl State {
    pub fn runtime(&self, key: &str) -> Value {
        self.link
            .notes
            .iter()
            .find(|v| v["session"] == "ui-runtime-v1" && v["name"] == key)
            .and_then(|v| serde_json::from_str(v["value"].as_str()?).ok())
            .unwrap_or_default()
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
                            let result=actions::call(json!({"name":"wf_schedule","id":id,"active":!active})).await;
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
