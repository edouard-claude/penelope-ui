use dioxus::prelude::*;
#[cfg(any(feature = "apple-shell", all(feature = "desktop", unix)))]
pub(crate) use penelope_companion::metrics::duration;
pub(crate) use penelope_companion::metrics::tokens;
use penelope_companion::metrics::{Metrics, exact};

#[component]
pub(crate) fn Footer(stats: Metrics) -> Element {
    let summary = stats.summary();
    rsx! {
        details{class:"turnStats",
            summary{aria_label:"{summary} · Détails de la réponse", "{summary}"}
            div{
                if let Some(t)=&stats.tokens{
                    span{"Total · "{exact(t.total())}}
                    span{"Entrée · "{exact(t.input)}}
                    if let Some(cached)=t.cached(){span{"dont "{exact(cached)}" en cache"}}
                    span{"Sortie · "{exact(t.output)}}
                }
            }
            small{"Durée du tour · "{exact(stats.duration_ms)}" ms, outils compris."}
        }
    }
}
