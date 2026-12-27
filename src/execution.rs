//! Le graphe d'une exécution est immuable. Seules les visites du moteur le colorent.
use super::*;
use serde_json::{Value, json};

fn node(flow: &Flow, v: &Value) -> Option<usize> {
    let id = v.as_str()?.strip_prefix("step-")?.parse::<usize>().ok()?;
    flow.nodes.iter().any(|n| n.id == id).then_some(id)
}
fn apply(r: &mut Run, data: &Value) -> bool {
    if data["id"] != r.id {
        return false;
    }
    let Some(visit) = data["visit"].as_u64().filter(|n| *n >= r.visit) else {
        return false;
    };
    let state = match data["state"].as_str() {
        Some("running") => Status::Running,
        Some("waiting" | "blocked") => Status::Waiting,
        Some("paused") => Status::Paused,
        Some("done") => Status::Done,
        Some("failed" | "cancelled") => Status::Stopped,
        _ => return false,
    };
    r.at = if state == Status::Done {
        0
    } else {
        node(&r.flow, &data["step"]).unwrap_or(r.at)
    };
    r.question = data["question"].as_str().map(String::from);
    r.state = state;
    r.visit = visit;
    if let Some(items) = data["history"].as_array() {
        r.history = items
            .iter()
            .filter(|v| v["ended"] == true)
            .filter_map(|v| {
                Some((
                    node(&r.flow, &v["step"])?,
                    v["result"].as_str().unwrap_or("Terminée").to_owned(),
                ))
            })
            .collect();
    }
    true
}

pub fn start(mut s: Store, i: usize, rule: Option<usize>) {
    let a = s.peek();
    if a.publishing {
        return;
    }
    let flow = a.flows[i].clone();
    let mut packet =
        json!({"name":"wf_publish","flow":flow,"nonce":uuid::Uuid::new_v4().to_string()});
    let mut err = flow.json().err();
    if !actions::controls(&a) {
        err = Some("Contrôle du Mac indisponible.".into())
    }
    if let Some(j) = rule {
        let r = &a.rules[j];
        if !r.on {
            err = Some("Active la règle avant publication.".into())
        }
        packet["schedule"] = json!({"when":r.when,"time":r.time});
    }
    drop(a);
    if let Some(e) = err {
        s.write().error = e;
        return;
    }
    s.write().publishing = true;
    spawn(async move {
        let result = actions::call(packet).await;
        let mut a = s.write();
        a.publishing = false;
        match result {
            Ok(v) if v["scheduled"] == true => a.error = "Planification créée sur le Mac.".into(),
            Ok(v) if v["id"].is_string() => {
                let mut r = Run {
                    id: v["id"].as_str().unwrap_or_default().to_owned(),
                    source: i,
                    at: flow.entry,
                    flow,
                    state: Status::Running,
                    visit: 0,
                    question: None,
                    history: vec![],
                };
                if !apply(&mut r, &v) {
                    a.error = "Vérifie l’exécution dans Missions.".into();
                    return;
                }
                let j = a.runs.len();
                a.runs.push(r);
                a.watch(j);
                a.monitor = 75;
            }
            Err(e) => a.error = e.into(),
            _ => a.error = "Réponse incomplète. Vérifie Missions avant de relancer.".into(),
        }
    });
}
pub fn control(s: Store, index: usize, op: &str, choice: &str) {
    request(s, index, Some((op, choice)), true)
}
pub fn refresh(s: Store, index: usize) {
    request(s, index, None, true)
}
fn request(mut s: Store, i: usize, action: Option<(&str, &str)>, manual: bool) {
    let a = s.peek();
    if a.polling || !actions::controls(&a) {
        if manual {
            drop(a);
            s.write().error = "Mac indisponible ou requête en cours.".into()
        }
        return;
    }
    let r = &a.runs[i];
    let mut p = json!({"name":"wf_track","id":r.id,"background":!manual});
    if let Some((op, choice)) = action {
        p["op"] = json!(op);
        p["choice"] = json!(choice);
        p["question"] = json!(r.question);
        p["visit"] = json!(r.visit);
        p["step"] = json!(format!("step-{}", r.at));
    }
    drop(a);
    s.write().polling = true;
    if manual {
        s.write().monitor = 75
    }
    spawn(async move {
        let mut result = actions::call(p.clone()).await;
        if result.as_ref().is_ok_and(|v| v["accepted"] == true) {
            result = actions::call(json!({"name":"wf_track","id":p["id"]})).await;
        }
        let mut a = s.write();
        a.polling = false;
        match result {
            Ok(v) if apply(&mut a.runs[i], &v) => {
                if manual {
                    a.error.clear()
                }
            }
            _ => {
                a.monitor = 0;
                a.error = "Suivi interrompu. Actualise l’exécution sur le Mac.".into()
            }
        }
    });
}
pub fn use_monitor(mut s: Store) {
    use_future(move || async move {
        loop {
            #[cfg(feature = "desktop")]
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            #[cfg(not(feature = "desktop"))]
            gloo_timers::future::TimeoutFuture::new(2000).await;
            let a = s.peek();
            let i = a.ri;
            let active = a.page == Live
                && a.modal.is_none()
                && a.monitor > 0
                && a.runs
                    .get(i)
                    .is_some_and(|r| !matches!(r.state, Status::Stopped | Status::Done))
                && actions::controls(&a);
            drop(a);
            if active {
                if cfg!(feature = "apple-shell") {
                    s.write().monitor -= 1;
                }
                request(s, i, None, false);
            }
        }
    });
}

pub fn follow(mut s: Store, id: String) {
    if let Some(j) = s.peek().runs.iter().position(|r| r.id == id) {
        // La lecture du signal doit être terminée avant la navigation.
        spawn(async move {
            s.write().watch(j);
            refresh(s, j);
        });
        return;
    }
    if s.peek().polling {
        return;
    }
    s.write().polling = true;
    spawn(async move {
        let result = async {
            let data = actions::call(json!({"name":"wf_track","id":id})).await?;
            let value =
                actions::call(json!({"name":"wf_open","workflow":data["workflow"]})).await?;
            let f: Flow = serde_json::from_value(value).map_err(|_| "Format incompatible.")?;
            let mut r = Run {
                id,
                at: f.entry,
                flow: f,
                state: Status::Running,
                question: None,
                history: vec![],
                source: 0,
                visit: 0,
            };
            if !apply(&mut r, &data) {
                return Err("État d’exécution inconnu.");
            }
            Ok(r)
        }
        .await;
        let mut a = s.write();
        a.polling = false;
        match result {
            Ok(mut run) => {
                run.source = a.flows.len();
                a.flows.push(run.flow.clone());
                let index = a.runs.len();
                a.runs.push(run);
                a.watch(index);
            }
            Err(e) => a.error = e.into(),
        }
    });
}
