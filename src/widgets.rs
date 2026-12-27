use super::*;
use serde_json::{Value, json};
mod map;
mod studio;
use base64::{Engine as _, engine::general_purpose::STANDARD};
pub use studio::Studio;
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, PartialEq)]
pub struct Widget {
    pub name: String,
    pub code: String,
    pub value: i32,
}
impl Widget {
    fn draw(&self) -> Result<String, String> {
        let data = self.code.strip_prefix("scene:v1:").ok_or(
            "Ancien script local. Recrée ce widget en décrivant son rendu dans la galerie.",
        )?;
        Ok(image(&artifacts::render(data, self.value)?))
    }
}
fn image(fragment: &str) -> String {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 230" text-anchor="middle" fill="#dad9ed" font-family="sans-serif"><rect width="360" height="230" rx="12" fill="#17181e"/>{fragment}</svg>"##,
    );
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg))
}
#[component]
pub fn Preview(widget: Widget) -> Element {
    if let Some(v) = widget.view() {
        return rsx! {Presentation{view:v}};
    }
    rsx! {Drawing{widget}}
}
#[component]
fn Drawing(widget: Widget) -> Element {
    let mut value = use_signal(|| widget.value);
    let mut w = widget.clone();
    w.value = value();
    let rendered = w.draw();
    rsx! {
        div { class: "chart live",
            b { "{w.name}" }
            match rendered {
                Ok(url) => rsx! {
                    img { class: "liveimg", alt: "Rendu du widget", src: url }
                },
                Err(e) => rsx! {
                    pre { class: "orange", "{e}" }
                },
            }
            div { class: "row",
                input {
                    r#type: "range",
                    min: 0,
                    max: 100,
                    value: "{value}",
                    oninput: move | e | value.set(e
                            .value().parse().unwrap_or_default()),
                }
                output { "{value}" }
            }
        }
    }
}
#[test]
fn legacy_script_is_inert() {
    let w = Widget {
        name: "ancien".into(),
        code: "loop {}".into(),
        value: 10,
    };
    assert!(w.draw().is_err());
    assert!(w.view().is_none());
}
fn text(v: &Value) -> String {
    v.as_str().map(str::to_owned).unwrap_or_else(|| {
        if v.is_number() {
            v.to_string()
        } else {
            String::new()
        }
    })
}
fn rows(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn presentation(view: &Value) -> Option<Widget> {
    if !(1..=5).contains(&rows(&view["blocks"]).len()) || view.to_string().len() > 96000 {
        return None;
    }
    Some(Widget {
        name: text(&view["name"]),
        code: format!("view:v1:{view}"),
        value: 0,
    })
}
impl Widget {
    fn view(&self) -> Option<Value> {
        serde_json::from_str(self.code.strip_prefix("view:v1:")?).ok()
    }
    pub fn key(&self) -> String {
        self.view().map(|v| text(&v["key"])).unwrap_or_default()
    }
}

#[component]
fn Presentation(view: Value) -> Element {
    rsx! {
        section{class:"presentation",
            strong{{text(&view["name"])}}
            for (index,b) in rows(&view["blocks"]).iter().take(5).enumerate(){
                div{key:"{index}",class:"dataBlock",
                    small{{text(&b["title"])}}
                    match b["kind"].as_str(){
                        Some("map")=>rsx!{map::Map{data:b["data"].clone()}},
                        Some("bars"|"list")=>rsx!{Items{data:b["data"].clone(),bars:b["kind"]=="bars"}},
                        Some("metric")=>rsx!{strong{class:"metricValue",{text(&b["data"])}}},
                        Some("text")=>rsx!{span{{text(&b["data"])}}},
                        Some("gauge")=>rsx!{b{{text(&b["data"])}" %"} progress{max:"100",value:text(&b["data"])}},
                        _=>rsx!{small{"Présentation non prise en charge."}}
                    }
                }
            }
        }
    }
}
#[component]
fn Items(data: Value, bars: bool) -> Element {
    let items = rows(&data);
    let max = items
        .iter()
        .filter_map(|r| r["value"].as_f64())
        .map(f64::abs)
        .fold(0.0, f64::max)
        .max(f64::EPSILON);
    rsx! {for r in items.iter().take(40){
        div{class:"dataItem",
            div{class:"row",span{class:"grow",{text(&r["label"])}}if bars{b{{text(&r["value"])}}}}
            if bars{progress{max:"1",value:(r["value"].as_f64().unwrap_or_default().abs()/max).to_string()}}
            if r["detail"].is_string(){small{{text(&r["detail"])}}}
        }
    }}
}
