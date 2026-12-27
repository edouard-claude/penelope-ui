use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
const DIAL: &str = r##"let svg = "";
for i in 0..48 {
    let a = (i * 5.6 - 222.0) * 0.017453;
    let x = 180.0 + 102.0 * cos(a);
    let y = 140.0 + 102.0 * sin(a);
    let c = if i * 100 < value * 48 {
        if i < 36 { "#b4a2ff" } else { "#ffb571" }
    } else { "#444655" };
    svg += `<circle cx="${x}" cy="${y}" r="4" fill="${c}"/>`;
}
svg + `<text x="180" y="144" font-size="44">${value}%</text><text x="180" y="170">Capacité utilisée</text>`"##;
const WAVES: &str = r##"let svg = "";
for i in 0..9 {
    let path = "M0 230 ";
    for j in 0..91 {
        let x = j * 4;
        let y = 175 - i*10 + value*0.4 *
            sin(x/49.0 + i*0.4 + value/24.0);
        path += `L${x} ${y} `;
    }
    svg += `<path d="${path}L360 230Z" stroke="#8beed1" fill="#11312d" opacity=".68"/>`;
}
svg + `<text x="180" y="30">${value} tâches</text>`"##;
#[cfg_attr(feature = "apple-shell", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, PartialEq)]
pub struct Widget {
    pub name: String,
    pub code: String,
    pub value: i32,
}
impl Default for Widget {
    fn default() -> Self {
        Self::sample(0)
    }
}
impl Widget {
    fn sample(i: usize) -> Self {
        let (name, code) = if i == 0 {
            ("Charge des missions", DIAL)
        } else {
            ("Marée de tâches", WAVES)
        };
        Self {
            name: name.into(),
            code: code.into(),
            value: 68,
        }
    }
    fn draw(&self) -> Result<String, String> {
        if let Some(data) = self.code.strip_prefix("scene:v1:") {
            return Ok(image(&artifacts::render(data, self.value)?));
        }
        if self.code.len() > 12000 {
            return Err("Script trop long".into());
        }
        let mut engine = rhai::Engine::new();
        engine
            .set_max_operations(60000)
            .set_max_call_levels(12)
            .set_max_variables(48)
            .set_max_expr_depths(32, 16)
            .set_max_string_size(60000)
            .set_max_array_size(64)
            .set_max_map_size(32)
            .disable_symbol("eval");
        engine
            .register_fn("sin", f64::sin)
            .register_fn("cos", f64::cos);
        let mut scope = rhai::Scope::new();
        scope.push_constant("value", self.value);
        let fragment = engine
            .eval_with_scope::<String>(&mut scope, &self.code)
            .map_err(|e| e.to_string())?;
        Ok(image(&fragment))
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
#[component]
pub fn Studio() -> Element {
    let mut s = store();
    let a = s.read();
    let mut w = use_signal(|| s.peek().widget.clone());
    let mut rev = use_signal(|| 0);
    rsx! {
        h1 { "Widgets" }
        details{class:"approvalBox",summary{"Intégrés · Approbations"} small{"Outils et MCP · Workflows et plans · Mémoire · Budget · Effets incertains"} crate::approvals::Inbox{}}
        h3{"Widgets sur mesure"}
        small { "Script Rhai · rendu local par Rust" }
        div { class: "bar row",
            for (i, title) in ["Charge des missions", "Marée de tâches"].into_iter().enumerate() {
                button {
                    class: "outline",
                    onclick: move |_| {
                        let sample = Widget::sample(i);
                        s.write().widget = sample.clone();
                        w.set(sample);
                        rev += 1;
                    },
                    Icon { name: "code-xml" }
                    "{title}"
                }
            }
        }
        div { class: "lab",
            div {
                label {
                    "Nom"
                    input {
                        class: "field",
                        value: "{a.widget.name}",
                        oninput: move
                                | e | s.write().widget.name = e.value(),
                    }
                }
                label {
                    "Fonction de rendu · Rhai"
                    textarea {
                        id: "sourceCode",
                        class: "field",
                        spellcheck: "false",
                        value: "{a.widget.code}",
                        oninput: move |e| s.write().widget.code = e.value(),
                    }
                }
                Btn {
                    icon: "play",
                    class: "primary",
                    label: "Exécuter",
                    onclick: move |_| {
                        w.set(s.peek().widget.clone());
                        rev += 1;
                    },
                }
            }
            div {
                b { "Aperçu dynamique" }
                Preview { key: "{rev}", widget: w() }
                div { class: "pile",
                    Btn {
                        icon: "bookmark",
                        label: "Enregistrer",
                        class: "outline",
                        onclick: move |_| {
                            let item = w();
                            s.write().saved.push(item)
                        },
                    }
                    Btn {
                        icon: "send",
                        label: "Insérer dans le fil",
                        class: "primary",
                        onclick: move |_| {
                            let mut x = s.write();
                            let ti = x.ti;
                            x.threads[ti]
                                .posts
                                .push(Post {
                                    active:false,key:live::id(),metrics:None,approval:None,via:"Atelier local".into(),
                                    question: format!("Afficher {}", w.read().name),
                                    answer: "Widget local".into(),
                                    widget: Some(w()),
                                    flow: None,
                                });
                            x.thread(ti)
                        },
                    }
                }
                p { class: "muted", "Fil actif · {a.threads[a.ti].name}" }
            }
        }
        h3 { "Mes widgets · session locale" }
        for (i, item) in a.saved.iter().enumerate() {
            button {
                class: "outline",
                onclick: move |_| {
                    let mut x = s.write();
                    x.widget = x.saved[i].clone();
                    w.set(x.widget.clone());
                    rev += 1;
                },
                Icon { name: "blocks" }
                "{item.name}"
            }
        }
    }
}
#[test]
fn samples_render() {
    for i in 0..2 {
        let w = Widget::sample(i);
        assert!(w.draw().unwrap().len() > 1000)
    }
}
#[test]
fn infinite_loop_stops() {
    let w = Widget {
        code: "loop {}".into(),
        ..Widget::default()
    };
    assert!(w.draw().is_err())
}
