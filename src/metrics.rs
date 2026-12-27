//! Mesures du tour confirmé par le journal. Les anciens échanges restent sans compteur.
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Metrics {
    duration_ms: u64,
    tokens: Option<Tokens>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Tokens {
    input: u64,
    output: u64,
    cached: u64,
}

fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('\u{202f}')
        }
        out.push(c)
    }
    out
}
fn duration(ms: u64) -> String {
    match ms {
        0 => "< 1 ms".into(),
        1..1000 => format!("{ms} ms"),
        1000..59950 => format!("{:.1} s", ms as f64 / 1000.).replace('.', ","),
        _ => {
            let s = ms.saturating_add(500) / 1000;
            format!("{} min {:02} s", s / 60, s % 60)
        }
    }
}
impl Metrics {
    fn summary(&self) -> String {
        let time = duration(self.duration_ms);
        match &self.tokens {
            Some(t) => format!(
                "{} tokens · {time}",
                count(t.input.saturating_add(t.output))
            ),
            None => time,
        }
    }
}

#[component]
pub(crate) fn Footer(stats: Metrics) -> Element {
    let summary = stats.summary();
    rsx! {
        details{class:"turnStats",
            summary{aria_label:"{summary} · Détails de la réponse", "{summary}"}
            div{
                if let Some(t)=&stats.tokens{
                    span{"Entrée · "{count(t.input)}}
                    if t.cached>0 && t.cached<=t.input{span{"dont "{count(t.cached)}" en cache"}}
                    span{"Sortie · "{count(t.output)}}
                }
            }
            small{"Durée du tour côté moteur, outils compris."}
        }
    }
}

#[test]
fn display_usage() {
    let m: Metrics = serde_json::from_str(
        r#"{"duration_ms":3250,"tokens":{"input":5761,"output":22,"cached":2000}}"#,
    )
    .unwrap();
    assert_eq!(m.summary(), "5 783 tokens · 3,2 s");
    assert_eq!(duration(74), "74 ms");
    assert_eq!(duration(59996), "1 min 00 s");
    assert_eq!(duration(182000), "3 min 02 s");
    assert_eq!(
        serde_json::from_str::<Metrics>(r#"{"duration_ms":125}"#)
            .unwrap()
            .summary(),
        "125 ms"
    );
}
