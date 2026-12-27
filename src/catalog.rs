use dioxus::prelude::*;
use serde_json::{Value, json};
use std::collections::HashSet;

const TTL: u64 = 3600;
const RETRY: u64 = 300;
const URL: &str = "https://openrouter.ai/api/v1/models";
type Entry = [String; 4];

#[derive(Default)]
pub struct Catalog {
    pub rows: Vec<Entry>,
    at: u64,
    retry: u64,
    pub busy: bool,
    pub error: bool,
    pub volatile: bool,
}
fn now() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (js_sys::Date::now() / 1000.) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
    }
}
fn valid(id: &str) -> bool {
    id.len() <= 160
        && id.matches('/').count() == 1
        && id.split('/').all(|s| {
            !s.is_empty()
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_.:-".contains(&c))
        })
}
fn price(v: &Value) -> String {
    let Some(n) = v
        .as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .map(|n| n * 1e6)
        .filter(|n| n.is_finite() && *n >= 0.)
    else {
        return "variable".into();
    };
    if n > 0. && n < 0.00000001 {
        return "<0.00000001".into();
    }
    format!("{n:.8}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}
fn parse(raw: &str) -> Option<Vec<Entry>> {
    let v: Value = serde_json::from_str(raw).ok()?;
    let mut seen = HashSet::new();
    let rows: Vec<_> = v["data"]
        .as_array()?
        .iter()
        .filter_map(|m| {
            let id = m["id"].as_str()?;
            for field in ["input_modalities", "output_modalities"] {
                if !m["architecture"][field]
                    .as_array()?
                    .iter()
                    .any(|v| v == "text")
                {
                    return None;
                }
            }
            if !valid(id) || !seen.insert(id) {
                return None;
            }
            let p = &m["pricing"];
            Some([
                id.into(),
                m["name"].as_str().unwrap_or(id).into(),
                price(&p["prompt"]),
                price(&p["completion"]),
            ])
        })
        .collect();
    (!rows.is_empty()).then_some(rows)
}
impl Catalog {
    fn cached(raw: &str, t: u64) -> Option<Self> {
        let (at, rows): (u64, Vec<Entry>) = serde_json::from_str(raw).ok()?;
        if at == 0 || at > t || rows.is_empty() || rows.iter().any(|r| !valid(&r[0])) {
            return None;
        }
        Some(Self {
            rows,
            at,
            ..Default::default()
        })
    }
    fn due(&self, t: u64) -> bool {
        !self.busy
            && (t < self.at || (t >= self.retry && (self.rows.is_empty() || t - self.at >= TTL)))
    }
    pub fn status(&self) -> String {
        let age = now().saturating_sub(self.at) / 60;
        let age = if age >= 60 {
            format!("{} h", age / 60)
        } else {
            format!("{age} min")
        };
        match () {
            _ if self.busy => "Actualisation…".into(),
            _ if self.error && self.rows.is_empty() => "Catalogue indisponible".into(),
            _ if self.error => format!("Hors connexion · cache de {age}"),
            _ if self.volatile => "À jour · cache non enregistré".into(),
            _ if age == "0 min" => "À jour".into(),
            _ => format!("Actualisé il y a {age}"),
        }
    }
}
async fn update(mut state: Signal<Catalog>) {
    if state.peek().busy {
        return;
    }
    state.write().busy = true;
    if let Some(rows) = io("fetch", "").await.and_then(|s| parse(&s)) {
        let at = now();
        let saved = io("save", &json!([at, rows]).to_string()).await.is_some();
        state.set(Catalog {
            at,
            rows,
            volatile: !saved,
            ..Default::default()
        });
    } else {
        let mut c = state.write();
        c.error = true;
        c.retry = now() + RETRY;
        c.busy = false;
    }
}
#[derive(Clone, Copy)]
pub struct Source {
    pub state: Signal<Catalog>,
    pub request: Signal<u32>,
}
pub fn use_catalog() {
    let Source { mut state, request } = use_context_provider(|| Source {
        state: Signal::new(Catalog {
            busy: true,
            ..Default::default()
        }),
        request: Signal::new(0),
    });
    use_effect(move || {
        if request() > 0 {
            spawn(update(state));
        }
    });
    use_future(move || async move {
        let cache = io("read", "")
            .await
            .and_then(|s| Catalog::cached(&s, now()));
        state.set(cache.unwrap_or_default());
        loop {
            let due = state.peek().due(now());
            if due {
                update(state).await
            }
            #[cfg(feature = "desktop")]
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            #[cfg(not(feature = "desktop"))]
            gloo_timers::future::TimeoutFuture::new(30000).await;
        }
    });
}

#[cfg(feature = "desktop")]
async fn io(op: &str, data: &str) -> Option<String> {
    use std::{env, fs, path::PathBuf};
    const LIMIT: usize = 8 * 1024 * 1024;
    if op == "fetch" {
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .ok()?;
        let mut response = client.get(URL).send().await.ok()?;
        if response.status() != 200 {
            return None;
        }
        let mut buf = Vec::new();
        while let Some(chunk) = response.chunk().await.ok()? {
            if buf.len() + chunk.len() > LIMIT {
                return None;
            }
            buf.extend_from_slice(&chunk);
        }
        return String::from_utf8(buf).ok();
    }
    let root = if cfg!(target_os = "macos") {
        PathBuf::from(env::var_os("HOME")?).join("Library/Caches")
    } else {
        env::var_os("XDG_CACHE_HOME")
            .or_else(|| env::var_os("LOCALAPPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".cache")
            })
    };
    let dir = root.join("PenelopeUI");
    let path = dir.join("openrouter-v1.json");
    match op {
        "read" if fs::metadata(&path).ok()?.len() <= LIMIT as u64 => fs::read_to_string(path).ok(),
        "save" if data.len() <= LIMIT => {
            fs::create_dir_all(&dir).ok()?;
            let tmp = dir.join(uuid::Uuid::new_v4().to_string());
            fs::write(&tmp, data)
                .and_then(|_| fs::rename(&tmp, path))
                .inspect_err(|_| {
                    let _ = fs::remove_file(tmp);
                })
                .ok()?;
            Some(String::new())
        }
        _ => None,
    }
}

#[cfg(not(feature = "desktop"))]
async fn io(op: &str, data: &str) -> Option<String> {
    let mut pipe = document::eval(
        r#"
        const req=await dioxus.recv();
        let result=null;
        try {
            if(req.native){
                result=await new Promise(resolve=>{
                    const timer=setTimeout(()=>resolve(null),20000);
                    window.penelopeCatalog=(id,value)=>{
                        if(id===req.id){clearTimeout(timer);resolve(value)}
                    };
                    window.webkit.messageHandlers.penelope.postMessage({catalog:req});
                });
                delete window.penelopeCatalog;
            }else if(req.op==="fetch"){
                const r=await fetch(req.url,{credentials:"omit",redirect:"error",signal:AbortSignal.timeout(15000)});
                if(r.ok) result=await r.text();
            }else if(req.op==="read") result=localStorage.getItem("openrouter-v1");
            else {localStorage.setItem("openrouter-v1",req.data);result=""}
        }catch{}
        dioxus.send(result);
    "#,
    );
    pipe.send(json!({"id":uuid::Uuid::new_v4().to_string(),"op":op,"data":data,"native":cfg!(feature="apple-shell"),"url":URL})).ok()?;
    pipe.recv::<String>()
        .await
        .ok()
        .filter(|s| s.len() <= 8 * 1024 * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_new_providers_and_refreshes_prices() {
        let mut model = json!({"id":"test/new:beta","name":"New","architecture":{"input_modalities":["text"],"output_modalities":["text"]},"pricing":{"prompt":"0.000000035","completion":0.0000012}});
        let feed = |m: &Value| json!({"data":[m,m,{"id":"bad"}]}).to_string();
        let rows = parse(&feed(&model)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0], ["test/new:beta", "New", "0.035", "1.2"]);
        model["pricing"] = json!({"prompt":0,"completion":"-1"});
        assert_eq!(parse(&feed(&model)).unwrap()[0][2..], ["0", "variable"]);
        model["architecture"]["output_modalities"] = json!(["image"]);
        assert!(parse(&feed(&model)).is_none());
        assert!(parse(r#"{"data":[]}"#).is_none());
        assert!(parse("error").is_none());
    }

    #[test]
    fn stale_cache_remains_usable_during_retry() {
        let raw = r#"[100,[["test/id","title","0","1"]]]"#;
        assert!(Catalog::cached(raw, 99).is_none());
        assert!(Catalog::cached("broken", 100).is_none());
        let mut c = Catalog::cached(raw, 100 + TTL).unwrap();
        assert!(!c.due(99 + TTL));
        assert!(c.due(100 + TTL));
        c.retry = 100 + TTL + RETRY;
        c.error = true;
        assert!(!c.due(c.retry - 1));
        assert_eq!(c.rows[0][0], "test/id");
        assert!(c.due(c.retry));
        c.busy = true;
        assert!(!c.due(c.retry));
    }
}
