use super::*;
use penelope_companion::execution as engine;
pub fn start(mut s: Store, i: usize, rule: Option<usize>) {
    let a = s.peek();
    if a.publishing {
        return;
    }
    let publication = a.publication(i, rule, actions::controls(&a));
    drop(a);
    let mut publication = match publication {
        Ok(p) => p,
        Err(e) => {
            s.write().error = e;
            return;
        }
    };
    s.write().publishing = true;
    spawn(async move {
        let result = actions::call(publication.packet.take()).await;
        let mut a = s.write();
        a.publishing = false;
        if let Some(j) = a.published(publication, result) {
            a.watch(j)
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
    let p = engine::tracking(&a.runs[i], action, manual);
    drop(a);
    s.write().polling = true;
    if manual {
        s.write().monitor = 75
    }
    spawn(async move {
        let result = engine::track(actions::call, p).await;
        let mut a = s.write();
        a.polling = false;
        match result {
            Ok(v) if engine::apply(&mut a.runs[i], &v) => {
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
        let result = engine::follow(actions::call, id).await;
        let mut a = s.write();
        a.polling = false;
        match result {
            Ok(run) => {
                let index = a.register(run);
                a.watch(index);
            }
            Err(e) => a.error = e.into(),
        }
    });
}
