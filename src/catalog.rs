use dioxus::prelude::*;
use penelope_companion::catalog::Catalog;
#[cfg(feature = "desktop")]
use penelope_companion::catalog::io;
#[cfg(not(feature = "desktop"))]
use penelope_companion::catalog::{LIMIT, Operation, URL};

pub(crate) fn now() -> u64 {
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
async fn update(mut state: Signal<Catalog>) {
    if state.write().begin() {
        let result = Catalog::refresh(io, now).await;
        state.write().complete(result, now());
    }
}
#[derive(Clone, Copy)]
pub struct Source {
    pub state: Signal<Catalog>,
    pub request: Signal<u32>,
}
pub fn use_catalog() {
    let Source { mut state, request } = use_context_provider(|| Source {
        state: Signal::new(Catalog::loading()),
        request: Signal::new(0),
    });
    use_effect(move || {
        if request() > 0 {
            spawn(update(state));
        }
    });
    use_future(move || async move {
        state.set(Catalog::load(io, now).await);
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

#[cfg(not(feature = "desktop"))]
async fn io(op: Operation) -> Option<String> {
    let (op, data) = match op {
        Operation::Read => ("read", String::new()),
        Operation::Fetch => ("fetch", String::new()),
        Operation::Save(text) => ("save", text),
    };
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
    pipe.send(serde_json::json!({"id":uuid::Uuid::new_v4().to_string(),"op":op,"data":data,"native":cfg!(feature="apple-shell"),"url":URL})).ok()?;
    pipe.recv::<String>()
        .await
        .ok()
        .filter(|s| s.len() <= LIMIT)
}
