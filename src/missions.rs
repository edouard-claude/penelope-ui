//! Une lecture du fil connu ne crée ni session ni mission. Le Mac confirme le
//! fil et la session. Seule une réponse fraîche permet de demander un arrêt.
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize, Serialize, Clone)]
pub struct Mission {
    pub id: String,
    session_id: String,
    goal: String,
    state: String,
    turns: u32,
    note: String,
    budget_usd: f64,
    #[serde(default)]
    spent_usd: f64,
    #[serde(default)]
    hold: Option<Reason>,
}
#[derive(Deserialize, Serialize, Clone)]
struct Reason {
    why: String,
}
impl Mission {
    fn status(&self) -> (&'static str, &'static str) {
        match self.state.as_str() {
            "running" | "waiting" if self.hold.is_some() => ("Paused", "En pause"),
            "running" => ("Running", "En cours"),
            "waiting" => ("Waiting", "En attente du propriétaire"),
            "reported" => ("Reported", "Résultat annoncé, à vérifier"),
            "done" => ("Done", "Terminée"),
            "blocked" => ("Blocked", "Bloquée"),
            "budget" => ("Budget", "Limite atteinte"),
            "failed" => ("Failed", "En échec"),
            "stopped" => ("Stopped", "Arrêtée"),
            _ => ("Unknown", "État inconnu"),
        }
    }
}
#[derive(Default, Deserialize, Serialize)]
pub struct Tracking {
    #[serde(default)]
    pub known: BTreeMap<String, Mission>,
    pub selected: Option<String>,
    #[serde(skip)]
    fresh: std::collections::HashSet<String>,
    #[serde(skip)]
    drafts: BTreeMap<String, String>,
    #[serde(skip)]
    revision: u64,
    #[serde(skip)]
    empty: std::collections::HashSet<String>,
}
impl Tracking {
    pub fn current(&self, key: &str) -> Option<&Mission> {
        self.known
            .get(key)
            .filter(|m| self.fresh.contains(key) && matches!(m.status().0, "Running" | "Paused"))
    }
    pub fn leave(&mut self) {
        self.fresh.clear();
        self.drafts.clear();
        self.empty.clear();
        self.revision += 1;
    }
    pub fn forget(&mut self, key: &str) {
        self.invalidate(key);
        self.known.remove(key);
    }
    pub fn invalidate(&mut self, key: &str) {
        self.fresh.remove(key);
        self.drafts.remove(key);
        self.empty.remove(key);
        self.revision += 1;
    }
    fn observe(&mut self, key: &str, revision: u64, reply: Value) {
        if self.revision != revision {
            return;
        }
        self.invalidate(key);
        if reply["thread"] != key || reply["session"].as_str().is_none_or(str::is_empty) {
            return;
        }
        if let Some(goal) = reply["voice_draft"].as_str().filter(|g| {
            !g.is_empty() && g.len() <= 1024 && !g.contains("--") && !g.contains(char::is_control)
        }) {
            self.drafts.insert(key.into(), goal.to_string());
        }
        if reply.get("mission") == Some(&Value::Null) {
            self.known.remove(key);
            self.empty.insert(key.into());
            return;
        }
        let Ok(mut m) = serde_json::from_value::<Mission>(reply["mission"].clone()) else {
            return;
        };
        if m.session_id != reply["session"] || !valid_id(&m.id) {
            return;
        }
        let Some(spent) = reply["spent_usd"].as_f64() else {
            return;
        };
        m.spent_usd = spent;
        self.fresh.insert(key.into());
        self.known.insert(key.into(), m);
    }
    pub fn counts(&self) -> (usize, usize) {
        let mut counts = (0, 0);
        for m in self.fresh.iter().filter_map(|k| self.known.get(k)) {
            match m.status().0 {
                "Running" => counts.0 += 1,
                "Waiting" => counts.1 += 1,
                _ => {}
            }
        }
        counts
    }
    #[cfg(feature = "apple-shell")]
    pub fn activities(&self) -> Vec<Value> {
        self.known.iter().map(|(k,m)|serde_json::json!({"id":m.id,"status":if self.fresh.contains(k){m.status().0}else{"Unknown"},"count":m.turns})).collect()
    }
}
fn valid_id(id: &str) -> bool {
    id.strip_prefix("m_")
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
pub fn open(mut s: Store, i: usize) {
    let mut a = s.write();
    if i >= a.threads.len() {
        return;
    }
    a.ti = i;
    a.tracking.selected = None;
    a.nav(Missions);
}
#[cfg(any(test, feature = "apple-shell"))]
pub fn route(a: &mut State, value: &str) {
    a.tracking.selected = None;
    a.nav(Missions);
    if let Some(id) = value.strip_prefix("mission:").filter(|id| valid_id(id))
        && let Some(i) = a
            .threads
            .iter()
            .position(|t| a.tracking.known.get(&t.session).is_some_and(|m| m.id == id))
    {
        a.ti = i;
        a.tracking.selected = Some(id.into());
    } else {
        a.error = "Lien historique ou mission indisponible.".into();
    }
}
#[cfg(feature = "apple-shell")]
impl State {
    pub fn safe_restore(&mut self) -> bool {
        if self.threads.get(self.ti).is_none() || self.notes.get(self.ni).is_none() {
            return false;
        }
        self.restore();
        let len = self.threads.len();
        self.tabs.retain(|i| *i < len);
        self.logo %= 3;
        self.link
            .queue
            .retain(|v| matches!(v["op"].as_str(), Some("ask" | "note")));
        let known = &self.workspace.threads;
        self.tracking
            .known
            .retain(|k, m| valid_id(&m.id) && known.iter().any(|t| &t.session == k));
        true
    }
}
pub fn use_monitor(mut s: Store) {
    use_future(move || async move {
        loop {
            #[cfg(feature = "desktop")]
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            #[cfg(not(feature = "desktop"))]
            gloo_timers::future::TimeoutFuture::new(3000).await;
            let (key, rev) = {
                let a = s.peek();
                if !actions::controls(&a) {
                    let stale = !a.tracking.fresh.is_empty() || !a.tracking.empty.is_empty();
                    drop(a);
                    if stale {
                        s.write().tracking.leave();
                    }
                    continue;
                }
                if a.page != Missions || a.modal.is_some() {
                    continue;
                }
                (a.threads[a.ti].session.clone(), a.tracking.revision)
            };
            let packet = actions::Request::new(key.clone(), "mission", "status").packet();
            let reply = actions::call(packet).await.unwrap_or_default();
            let mut a = s.write();
            if a.page == Missions
                && a.modal.is_none()
                && a.threads[a.ti].session == key
                && actions::controls(&a)
            {
                a.tracking.observe(&key, rev, reply);
            }
        }
    });
}
#[component]
pub fn Board() -> Element {
    let mut s = store();
    let a = s.read();
    let i = a.ti;
    let key = &a.threads[i].session;
    let tracking = &a.tracking;
    let selected = tracking.known.get(key);
    let expired = tracking
        .selected
        .as_ref()
        .is_some_and(|id| selected.is_none_or(|m| &m.id != id));
    rsx! {
        h1{"Missions"}
        tools::More{group:"Missions".to_string()}
        label{"Conversation"
            select{class:"field",value:"{i}",onchange:move|e|if let Ok(index)=e.value().parse::<usize>(){open(s,index)},
                for (j,t) in a.threads.iter().enumerate(){option{value:"{j}",selected:i==j,"{t.name}"}}
            }
        }
        if expired{p{class:"warn","Cette mission n’est plus celle du fil."}}
        else if let Some(m)=selected{
            section{class:"real-list",
                h2{"{m.goal}"}
                small{"{m.id}"}
                if !tracking.fresh.contains(key){p{class:"warn","Dernier état connu · actualisation indisponible"}}
                p{strong{"{m.status().1}"}" · {m.turns} tours"}
                if let Some(reason)=&m.hold{p{"{reason.why}"}}
                p{"{m.note}"}
                small{"Session · {m.spent_usd:.3} USD / {m.budget_usd:.2} USD"}
                if tracking.current(key).is_some(){
                    button{class:"outline",onclick:move |_|actions::select(&mut s.write(),"mission","stop"),"Arrêter…"}
                }
            }
        } else if tracking.empty.contains(key){p{"Aucune mission dans ce fil."}}
        else {p{role:"status","État indisponible · connexion au Mac requise"}}
        if !expired && tracking.current(key).is_none() && let Some(goal)=tracking.drafts.get(key).cloned(){
            section{class:"real-list",
                h2{"Brouillon vocal"}
                p{"{goal}"}
                small{"Vérifie le texte et ajoute toi-même la commande après --check."}
                button{class:"outline",disabled:!a.threads[i].draft.is_empty(),onclick:move |_|{
                    let mut a=s.write();
                    if a.threads[i].draft.is_empty(){
                        a.thread(i);
                        a.threads[i].draft=format!("/mission {goal} --check ");
                    }
                },"Préparer dans le fil"}
            }
        }
        if !a.history.is_empty() || !a.titles.is_empty(){
            details{
                summary{"Historique V1 · lecture seule"}
                for item in &a.history{
                    p{{item.flow.as_ref().map_or(item.name.as_str(),|f|&f.name)}" · {item.state}"}
                }
                for title in &a.titles{p{"{title.name}"}}
            }
        }
        button{class:"outline",onclick:move |_|s.write().thread(i),"Ouvrir la conversation"}
        button{class:"primary",onclick:move |_|{let mut a=s.write();a.thread(i);if a.threads[i].draft.is_empty(){a.threads[i].draft="/mission ".into();}},"Nouvelle mission"}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn sample(k: &str) -> Value {
        json!({"thread":k,"session":"s_1","spent_usd":0.5,"mission":{"session_id":"s_1","id":format!("m_{}","a".repeat(64)),"turns":2,"budget_usd":1,"state":"running","note":"","goal":"Lire"}})
    }
    #[test]
    fn voice_draft_requires_the_active_thread_and_cannot_set_a_check() {
        let mut t = Tracking::default();
        let key = "ui-main";
        for (thread, goal) in [("autre", "Lire"), (key, "Lire --check autre")] {
            t.observe(
                key,
                t.revision,
                json!({"thread":thread,"session":"s_1","mission":null,"voice_draft":goal}),
            );
            assert!(t.drafts.is_empty());
        }
        t.observe(
            key,
            t.revision,
            json!({"thread":key,"session":"s_1","mission":null,"voice_draft":"Analyser Noula"}),
        );
        assert_eq!(t.drafts[key], "Analyser Noula");
        assert!(t.current(key).is_none());
        t.leave();
        assert!(t.drafts.is_empty());
    }

    #[test]
    fn reconnect_requires_a_fresh_matching_identity() {
        let mut t = Tracking::default();
        let k = "ui-main";
        t.observe(k, 0, sample(k));
        let id = t.current(k).unwrap().id.clone();
        let before = t.revision;
        t.leave();
        t.observe(k, before, sample(k));
        assert!(t.current(k).is_none());
        assert_eq!(t.known[k].id, id);
        let mut unrelated = sample(k);
        unrelated["session"] = json!("s_2");
        t.observe(k, t.revision, unrelated);
        assert!(t.current(k).is_none());
        t.observe(k, t.revision, sample(k));
        assert_eq!(t.current(k).unwrap().id, id);
        let mut next = sample(k);
        next["mission"]["id"] = json!(format!("m_{}", "b".repeat(64)));
        t.observe(k, t.revision, next);
        assert_ne!(t.current(k).unwrap().id, id);
        assert_eq!(t.known.len(), 1);
    }
    #[test]
    fn status_is_scoped_and_late_results_do_not_reopen_controls() {
        let mut a = State::new();
        let t = &mut a.tracking;
        t.observe("ui-main", 0, sample("other"));
        assert!(t.known.is_empty());
        t.observe("ui-main", 1, sample("ui-main"));
        let id = t.current("ui-main").unwrap().id.clone();
        t.observe("ui-main", 2, Value::Null);
        t.observe("ui-main", 1, sample("ui-main"));
        assert!(t.current("ui-main").is_none());
        route(&mut a, &format!("mission:{id}"));
        assert_eq!(a.tracking.selected.as_deref(), Some(id.as_str()));
        route(&mut a, "run:0");
        assert!(a.tracking.selected.is_none() && !a.error.is_empty());
        assert!(a.link.queue.is_empty());
        let t = &mut a.tracking;
        t.observe(
            "ui-main",
            t.revision,
            json!({"thread":"ui-main","session":"s_1","mission":null}),
        );
        assert!(t.known.is_empty() && t.empty.contains("ui-main"));
    }
}

#[test]
#[cfg(feature = "apple-shell")]
fn restored_history_never_queues_an_action_or_authorizes_stop() {
    let mut state = State::new();
    state.threads[0].draft = "texte".into();
    let mut raw = serde_json::to_value(state).unwrap();
    raw["page"] = serde_json::json!("Live");
    raw["link"]["queue"] = serde_json::json!([{"op":"ask","text":"bonjour","session":"ui-main","id":"q"},{"op":"run","confirmed":true}]);
    raw.as_object_mut().unwrap().remove("tracking");
    let mut state: State = serde_json::from_value(raw).unwrap();
    assert!(state.safe_restore());
    assert!(state.page == Missions);
    assert_eq!(state.link.queue.len(), 1);
    assert_eq!(state.link.queue[0]["id"], "q");
    assert_eq!(state.threads[0].draft, "texte");
    actions::select(&mut state, "mission", "stop");
    assert!(state.modal.is_none() && state.command.is_none());
}
