use dioxus::prelude::*;
use penelope_companion::catalog::Catalog;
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
#[derive(Clone, Copy)]
pub struct Source {
    pub state: Signal<Catalog>,
    pub request: Signal<u32>,
}
pub fn use_catalog() {
    let Source { mut state, request } = use_context_provider(|| Source {
        state: Signal::new(Catalog::default()),
        request: Signal::new(0),
    });
    let store = crate::store();
    use_effect(move || {
        let manual = request() > 0;
        if !state.peek().busy() {
            state.write().begin();
            let a = store.peek();
            let thread = a.threads[a.ti].session.clone();
            spawn(async move {
                let input = if manual {
                    "Actualiser les modèles OpenRouter"
                } else {
                    "catalog"
                };
                let result = crate::actions::call(
                    serde_json::json!({"name":"inference","thread":thread,"input":input}),
                )
                .await;
                let data = result
                    .as_ref()
                    .ok()
                    .and_then(|v| Catalog::snapshot(if manual { &v["catalog"] } else { v }));
                if manual || data.is_some() {
                    state.write().complete(data, now());
                } else {
                    state.set(Catalog::default());
                }
            });
        }
    });
}
