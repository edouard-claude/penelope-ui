use super::*;
#[cfg(not(feature = "apple-shell"))]
use base64::{Engine as _, engine::general_purpose::STANDARD};
fn history(x: &mut State, reverse: bool) {
    let previous = if reverse { x.redo.pop() } else { x.undo.pop() };
    if let Some(f) = previous {
        let old = std::mem::replace(x.flow_mut(), f);
        if reverse {
            x.undo.push(old)
        } else {
            x.redo.push(old)
        }
        x.node = x.flows[x.fi].entry;
        x.pending = None;
    }
}
#[component]
pub fn Canvas() -> Element {
    let mut s = store();
    let a = s.read();
    let i = a.fi;
    let live = a.page == Live;
    let mut zoom = use_signal(|| 1.0_f64);
    let mut offset = use_signal(|| (0., 0.));
    let mut drag = use_signal(|| None::<(Option<usize>, f64, f64, f64, f64)>);
    let r = live.then(|| &a.runs[a.ri]);
    let f = r.map_or(&a.flows[i], |r| &r.flow);
    let locked = live;
    let visible = &f.nodes;
    let h = f.nodes.iter().map(|n| n.y + 80.).fold(0., f64::max);
    let mut viewport = use_signal(|| (780.0_f64, 650.0_f64));
    let (width, height) = viewport();
    let z = zoom()
        * ((height - 82.) / h)
            .min((width - 32.) / 394.)
            .clamp(0.24, 1.08);
    let (ox, oy) = offset();
    let tr = format!(
        "translate({ox}px, {oy}px) scale({z}) translate(-184px, -{}px)",
        h / 2.,
    );
    let title = f.name.clone();
    let details = f.thread;
    rsx! {
        div { class: "conversation wrap",
            div { class: "wfbar",
                Btn {
                    icon: "workflow",
                    label: "Workflows",
                    class: "crumb",
                    onclick: move | _ | s.write()
                            .nav(Library),
                }
                Icon { name: "chevron-right" }
                if locked {
                    b { class: "grow cut", "{title}" }
                } else {
                    input {
                        class: "field",
                        value: "{title}",
                        oninput: move |e| s.write().flow_mut().name = e.value(),
                    }
                }
                if let Some(t) = details {
                    Btn {
                        icon: "message-square",
                        tip: "Retour au chat",
                        onclick: move |
                                _ | s.write().thread(t),
                    }
                }
                if live {
                    Btn {
                        icon: "pencil",
                        class: "outline",
                        label: "Modifier",
                        onclick: move |_| s.write().copy_edit(i),
                    }
                } else {
                    Btn {
                        icon: "plus",
                        class: "outline",
                        label: "Étape",
                        onclick: move | _ | s.write()
                                .modal = Some("add".into()),
                    }
                    Btn {
                        icon: "download",
                        tip: "Exporter",
                        class: "outline",
                        onclick: move |_| s.write().modal = Some("json".into()),
                    }
                    Btn {
                        icon: "play",
                        class: "primary",
                        label: "Lancer sur le Mac",
                        onclick: move |_| {
                            execution::start(s,i,None);
                        },
                    }
                }
            }
            div {
                class: "surface",
                onresize: move |e| if let Ok(size)=e.get_content_box_size(){viewport.set((size.width,size.height))},
                onpointerdown: move |e| {
                    let p = e.client_coordinates();
                    let (x, y) = offset();
                    drag.set(Some((None, p.x, p.y, x, y)))
                },
                onpointermove: move |e| {
                    let start = *drag.peek();
                    if let Some((id, x, y, l, t)) = start {
                        let p = e.client_coordinates();
                        if let Some(id) = id {
                            let mut xstate = s.write();
                            let n = xstate.flow_mut().edit(id);
                            n.x = l + (p.x - x) / z;
                            n.y = t + (p.y - y) / z;
                        } else {
                            offset.set((l + p.x - x, t + p.y - y))
                        }
                    }
                },
                onpointerup: move |e| {
                    let start=*drag.peek();
                    if let Some((Some(id),x,y,_,_))=start{
                        let p=e.client_coordinates();
                        if (p.x-x).abs()+(p.y-y).abs()<6.0 { let mut a=s.write();a.node=id;a.drawer=2; }
                    }
                    drag.set(None)
                },
                onpointercancel: move | _
                        | drag.set(None),
                onpointerleave: move |_| drag.set(None),
                div { id: "plane", style: "top:48%;left:50%;transform:{tr}",
                    for n in visible {
                        for (k, dest) in n.edges.iter().copied().enumerate() {
                            if visible.iter().any(|t| t.id == dest) {
                                Wire {
                                    key: "{n.id}-{k}",
                                    from: n.clone(),
                                    to: f.node(dest).clone(),
                                    slot: k,
                                    locked,
                                    active: r.is_some_and(| r | r.at == dest && r.history.last()
                                            .is_some_and(| h | h.0 == n.id)),
                                }
                            }
                        }
                    }
                    for n in visible {
                        {
                            let id = n.id;
                            let x = n.x;
                            let y = n.y;
                            let kind = n.kind;
                            let current = r.is_some_and(|r| r.at == id && id != 0);
                            let done = r
                                .is_some_and(|r| {
                                    r.history.iter().any(|h| h.0 == id) || id == 0 && r.at == 0
                                });
                            let class = if current && kind == 2 {
                                "waiting"
                            } else if current {
                                "current"
                            } else if done {
                                "finished"
                            } else if !locked && a.node == id {
                                "hot"
                            } else {
                                ""
                            };
                            let icon = if done && !current {
                                "circle-check"
                            } else {
                                ["sparkles", "layers", "git-branch", "circle-check"][kind]
                            };
                            let info = if current {
                                r.unwrap().state.text()
                            } else if done {
                                "Terminé"
                            } else {
                                KINDS[kind]
                            };
                            rsx! {
                                div {
                                    key: "{id}",
                                    class: "node arrive {class}",
                                    class: if id == 0 { "end" } else { "" },
                                    style: "left:{x}px;top:{y}px",
                                    tabindex: 0,
                                    onpointerdown: move |e| {
                                        e.stop_propagation();
                                        if !locked {
                                            let mut a = s.write();
                                            let linked = a.pending.is_some();
                                            a.select(id);
                                            if !linked {a.drawer=0;}
                                            if !linked {
                                                a.snapshot();
                                                let p = e.client_coordinates();
                                                drag.set(Some((Some(id), p.x, p.y, x, y)))
                                            }
                                        } else if live {
                                            s.write().modal = Some(format!("node-{id}"))
                                        }
                                    },
                                    onkeydown: move | e | {
                                        if !locked && e.key() == Key::Enter {
                                            s.write().select(id)
                                        }
                                    },
                                    if !locked {
                                        button { class: "port in", title: "Entrée" }
                                    }
                                    span { class: "tile",
                                        Icon { name: icon }
                                    }
                                    div { class: "cut",
                                        if id != 0 {
                                            small {
                                                if f.entry == id {
                                                    "Départ · "
                                                }
                                                "{info}"
                                            }
                                        }
                                        b { class: "cut", "{n.name}" }
                                    }
                                    if !locked {
                                        for k in 0..n.edges.len() {
                                            button {
                                                class: if k == 1 { "port branch" } else { "port" },
                                                title: "Relier cette sortie",
                                                onpointerdown: move |e| {
                                                    e.stop_propagation();
                                                    s.write().pending = Some((id, k));
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div {
                    class: "floatbar row",
                    onpointerdown: move |e| e.stop_propagation(),
                    if !locked {
                        Btn {
                            icon: "undo-2",
                            tip: "Annuler",
                            onclick: move | _ | history(&
                                    mut s.write(), false),
                        }
                        Btn {
                            icon: "redo-2",
                            tip: "Rétablir",
                            onclick: move
                                    | _ | history(& mut s.write(), true),
                        }
                    }
                    Btn {
                        icon: "minus",
                        tip: "Réduire",
                        onclick: move |_| zoom.set((zoom() - 0.12).max(0.3)),
                    }
                    small { "{(z*100.).round()} %" }
                    Btn {
                        icon: "plus",
                        tip: "Agrandir",
                        onclick: move |
                                _ | zoom.set((zoom() + 0.12).min(3.)),
                    }
                    Btn {
                        icon: "scan",
                        tip: "Centrer",
                        onclick: move |_| {
                            zoom.set(1.);
                            offset.set((0., 0.))
                        },
                    }
                }
            }
            div { class: "minihead row", id: "hint",
                if let Some(run) = r {
                    span { class: "grow cut", "{run.state.text()} · {run.flow.node(run.at).name}" }
                    RunButtons { index: a.ri }
                } else if a.pending.is_some() {
                    "Sélectionne le nœud cible"
                    Btn {
                        icon: "x",
                        label: "Annuler",
                        onclick: move |_| s.write().pending = None,
                    }
                } else {
                    Icon { name: "mouse-pointer-2" }
                    "Déplace les étapes · Clique sur une sortie puis sur sa cible · + pour insérer"
                }
            }
        }
    }
}
#[component]
fn Wire(from: Node, to: Node, slot: usize, locked: bool, active: bool) -> Element {
    let mut s = store();
    let id = from.id;
    let (x, y) = (
        from.x + if slot == 1 { 224. } else { 112. },
        from.y + if slot == 1 { 37. } else { 74. },
    );
    let (u, v) = (to.x + 112., to.y);
    let back = v <= y + 10.;
    let side = back || slot == 1;
    let via = from.x.max(to.x) + 347.;
    let mid = (y + v) / 2.;
    let d = if side {
        format!(
            "M{x} {y} v{} H{via} V{} H{u} V{}",
            if slot == 1 { 0 } else { 24 },
            v - 28.,
            v - 6.,
        )
    } else {
        format!("M{x} {y} C{x} {mid} {u} {mid} {u} {}", v - 6.)
    };
    let arrow = format!("M{} {} l5 8 5 -8", u - 5., v - 13.);
    let left = if side { via } else { (x + u) / 2. };
    let top = if side { mid - 13. } else { mid };
    let label = if from.kind == 2 {
        from.labels[slot].clone()
    } else {
        "+".into()
    };
    rsx! {
        svg {
            class: "wire",
            stroke: if active { "var(--mint)" } else if side { "#efb771" } else { "var(--accent)" },
            fill: "none",
            path {
                d,
                stroke_dasharray: if back || active { "6 5" } else { "none" },
                class: if active { "edgeLive" } else { "" },
            }
            path { d: arrow }
        }
        if locked && from.kind == 2 {
            span {
                class: if side { "wiretag loop" } else { "wiretag" },
                style: "left:{left}px;top:{top}px",
                if back {
                    "↺ "
                }
                "{label}"
            }
        } else if !locked {
            button {
                class: if side { "wiretag loop" } else { "wiretag" },
                style: "left:{left}px;top:{top}px",
                onpointerdown: move |e| e.stop_propagation(),
                onclick: move |_| {
                    if !locked {
                        let mut x = s.write();
                        x.node = id;
                        x.right = true;
                        x.drawer = 2;
                        if from.kind != 2 {
                            x.modal = Some("add".into());
                        }
                    }
                },
                if back {
                    "↺ "
                }
                "{label}"
            }
        }
    }
}
#[component]
pub fn RunButtons(index: usize) -> Element {
    let mut s = store();
    let a = s.read();
    let r = &a.runs[index];
    let i = r.source;
    rsx! {
        match r.state{
            Status::Running=>rsx!{button{class:"outline",onclick:move |_|execution::control(s,index,"pause",""),"Pause"}},
            Status::Paused=>rsx!{button{class:"outline",onclick:move |_|execution::control(s,index,"resume",""),"Reprendre"}},
            Status::Waiting=>rsx!{
                if r.question.is_some()&&r.flow.node(r.at).kind==2{
                    for c in &r.flow.node(r.at).labels{
                        button{class:"outline",onclick:{let choice=c.clone();move |_|execution::control(s,index,"answer",&choice)},"{c}"}
                    }
                }else{button{onclick:move |_|s.write().modal=Some("cmd/approvals".into()),"Approbations"}}
            },
            _=>rsx!{button{class:"outline",onclick:move |_|execution::start(s,i,None),"Relancer"}}
        }
        button{class:"outline",onclick:move |_|execution::refresh(s,index),"Actualiser"}
    }
}
#[component]
pub fn Inspector() -> Element {
    let mut s = store();
    let a = s.read();
    let live = a.page == Live;
    let f = &a.flows[a.fi];
    let id = a.node;
    let n = f.node(id);
    let ri = a.ri;
    let title = if live {
        "Exécution du Mac"
    } else {
        "Propriétés"
    };
    rsx! {
        panels::Panel { title,
            if live {
                {
                    let r = &a.runs[ri];
                    let step = r.flow.node(r.at);
                    rsx! {
                        section {
                            small { "{r.state.text()}" }
                            h2 { "{step.name}" }
                            if r.at != 0 {
                                div { class: "sourceq", "{step.prompt}" }
                            }
                            p { "{r.history.len()} étapes exécutées · limite de {r.flow.limit}" }
                            div { class: "pile",
                                RunButtons { index: ri }
                                if !matches!(r.state, Status::Done | Status::Stopped) {
                                    Btn {
                                        icon: "x",
                                        label: "Arrêter",
                                        class: "outline",
                                        onclick: move |_| execution::control(s,ri,"cancel",""),
                                    }
                                }
                            }
                        }
                        section {
                            h4 { "Journal du parcours" }
                            for (j, (node, result)) in r.history.iter().enumerate() {
                                div { class: "trail",
                                    b { "{j+1} · {r.flow.node(*node).name}" }
                                    small { "{result}" }
                                }
                            }
                        }
                        p { "Cette exécution conserve la version lancée." }
                        Btn {
                            icon: "layers",
                            label: "Voir dans Missions",
                            class: "wide outline",
                            onclick: move |_| s.write().nav(Missions),
                        }
                    }
                }
            } else {
                section {
                    label {
                        "Identifiant du workflow"
                        input {
                            class: "field",
                            value: "{f.slug}",
                            oninput: move | e | s.write().flow_mut()
                                    .slug = e.value(),
                        }
                    }
                    label {
                        "Limite d’étapes exécutées"
                        input {
                            class: "field",
                            r#type: "number",
                            value: "{f.limit}",
                            oninput: move | e | s.write()
                                    .flow_mut().limit = e.value().parse().unwrap_or_default(),
                        }
                    }
                }
                if id != 0 {
                    section {
                        div { class: "row",
                            b { "{KINDS[n.kind]}" }
                            span { class: "grow" }
                            Btn {
                                icon: "trash-2",
                                tip: "Supprimer",
                                onclick: move |_| {
                                    let mut x = s.write();
                                    x.snapshot();
                                    if x.flow_mut().remove(id) {
                                        x.node = x.flow_mut().entry
                                    } else {
                                        x.error = "Impossible de retirer cette étape".into()
                                    }
                                },
                            }
                        }
                        input {
                            class: "field",
                            id: "nodeName",
                            value: "{n.name}",
                            onfocus: move | _ | s
                                    .write().snapshot(),
                            oninput: move |e| s.write().selected().name = e.value(),
                        }
                        label {
                            if n.kind == 2 {
                                "Question"
                            } else {
                                "Consigne"
                            }
                            textarea {
                                class: "field",
                                value: "{n.prompt}",
                                onfocus: move |_| s.write().snapshot(),
                                oninput: move |e| s.write().selected().prompt = e.value(),
                            }
                        }
                        label { class: "row",
                            input {
                                r#type: "radio",
                                checked: f.entry == id,
                                onchange: move |_| {
                                    let mut x = s.write();
                                    x.snapshot();
                                    x.flow_mut().entry = id;
                                },
                            }
                            "Étape de départ"
                        }
                    }
                }
                section {
                    b { "Sorties" }
                    for (k, t) in n.edges.iter().enumerate() {
                        div { class: "edgeRow",
                            if n.kind == 2 {
                                input {
                                    class: "field",
                                    value: "{n.labels[k]}",
                                    oninput: move |e| s.write().selected().labels[k] = e.value(),
                                }
                            }
                            select {
                                class: "field",
                                value: "{t}",
                                onchange: move |e| {
                                    let mut x = s.write();
                                    x.snapshot();
                                    x.selected().edges[k] = e.value().parse().unwrap();
                                },
                                for target in &f.nodes {
                                    option {
                                        value: "{target.id}",
                                        selected: * t == target
                                                .id,
                                        "{target.name}"
                                    }
                                }
                            }
                        }
                    }
                    p { "Pour créer une boucle, cible une étape précédente." }
                }
                Btn {
                    icon: "code-xml",
                    label: "Voir le JSON",
                    class: "wide outline",
                    onclick: move | _ |
                            s.write().modal = Some("json".into()),
                }
            }
        }
    }
}
pub fn export_link(f: &Flow) -> Element {
    match f.json() {
        Err(e) => {
            rsx! {
                p { class: "orange", "{e}" }
            }
        }
        Ok(json) => {
            #[cfg(not(feature = "apple-shell"))]
            let link = {
                let url = format!("data:application/json;base64,{}", STANDARD.encode(&json));
                rsx! {a {class: "download primary", href: url, download: "{f.slug}.workflow.json", "Télécharger le JSON"}}
            };
            #[cfg(feature = "apple-shell")]
            let link = {
                let message = serde_json::json!({"export":json,"name":f.slug});
                rsx! {button{class:"primary",onclick:move |_|{
                    let task=document::eval("window.webkit.messageHandlers.penelope.postMessage(await dioxus.recv())");
                    let _=task.send(&message);
                }, "Partager le JSON"}}
            };
            rsx! {
                {link}
                pre { "{json}" }
            }
        }
    }
}
