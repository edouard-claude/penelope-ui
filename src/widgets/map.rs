//! Projection Web Mercator, sans géocodage ni transmission des libellés.
use super::*;

fn position(p: &Value) -> Option<(f64, f64)> {
    let (lat, lon) = (p["lat"].as_f64()?, p["lon"].as_f64()?);
    if lat.abs() > 85.0511 || lon.abs() > 180. {
        return None;
    }
    Some((
        (lon + 180.) / 360.,
        (1. - lat.to_radians().tan().asinh() / std::f64::consts::PI) / 2.,
    ))
}
fn bounds(pts: &[(f64, f64)]) -> (f64, f64, i32) {
    let mut lo = (1_f64, 1_f64);
    let mut hi = (0_f64, 0_f64);
    for &(x, y) in pts {
        lo = (lo.0.min(x), lo.1.min(y));
        hi = (hi.0.max(x), hi.1.max(y));
    }
    let extent = ((hi.0 - lo.0) / 290.).max((hi.1 - lo.1) / 163.);
    let zoom = (-((extent * 256.).log2())).floor().clamp(0., 16.) as i32;
    ((lo.0 + hi.0) / 2., (lo.1 + hi.1) / 2., zoom)
}
#[component]
pub(super) fn Map(data: Value) -> Element {
    let mut loaded = use_signal(|| false);
    let mut failed = use_signal(|| false);
    let mut selected = use_signal(|| None::<usize>);
    let mut zoom = use_signal(|| None::<i32>);
    let points = rows(&data)
        .iter()
        .filter_map(|p| Some((position(p)?, p)))
        .take(MAX_ITEMS)
        .collect::<Vec<_>>();
    let coords = points.iter().map(|(c, _)| *c).collect::<Vec<_>>();
    let (x, y, z) = bounds(&coords);
    let level = zoom().unwrap_or(z);
    let (x, y) = selected()
        .and_then(|i| coords.get(i))
        .copied()
        .unwrap_or((x, y));
    let count = 1_i32 << level;
    let scale = 256. * f64::from(count);
    let (left, top) = (x * scale - 180., y * scale - 115.);
    let mut tiles = Vec::new();
    if loaded() {
        for col in (left / 256.).floor() as i32..=((left + 360.) / 256.).floor() as i32 {
            for row in (top / 256.).floor() as i32..=((top + 230.) / 256.).floor() as i32 {
                if (0..count).contains(&row) {
                    let url = format!(
                        "https://tile.openstreetmap.org/{level}/{}/{row}.png",
                        col.rem_euclid(count)
                    );
                    tiles.push((
                        url,
                        (f64::from(col) * 256. - left) / 3.6,
                        (f64::from(row) * 256. - top) / 2.3,
                    ));
                }
            }
        }
    }
    if points.is_empty() {
        return rsx! {small{"Aucun point valide."}};
    }
    rsx! {
        div{class:"geoCanvas",
            for (url,c,r) in tiles{
                img{key:"{url}-{c}",src:"{url}",alt:"",style:"left:{c}%;top:{r}%",onerror:move |_|failed.set(true)}
            }
            for (idx,(px,py)) in coords.iter().enumerate(){
                button{class:"geoPin",title:text(&points[idx].1["label"]),aria_label:text(&points[idx].1["label"]),
                    style:format!("left:{}%;top:{}%",(px*scale-left)/3.6,(py*scale-top)/2.3),
                    onclick:move |_|selected.set(Some(idx)),"{idx+1}"}
            }
            if loaded(){
                div{class:"geoActions",
                    button{aria_label:"Zoom avant",disabled:level>=18,onclick:move |_|zoom.set(Some((level+1).min(18))),Icon{name:"plus"}}
                    button{aria_label:"Zoom arrière",disabled:level==0,onclick:move |_|zoom.set(Some((level-1).max(0))),Icon{name:"minus"}}
                }
                span{class:"geoCredit","© OpenStreetMap contributors · ODbL"}
            }
        }
        if !loaded(){
            button{class:"outline",onclick:move |_|loaded.set(true),Icon{name:"map-pin"}"Charger le fond OpenStreetMap"}
            small{"OpenStreetMap recevra la zone affichée et ton adresse IP."}
        }else{
            button{onclick:move |_|{zoom.set(None);selected.set(None);},"Recentrer"}
            if failed(){small{"Fond de carte partiellement indisponible."}}
        }
        for (idx,(_,p)) in points.into_iter().enumerate(){
            button{class:if selected()==Some(idx){"geoPlace hi"}else{"geoPlace"},onclick:move |_|{selected.set(Some(idx));zoom.set(Some(16));},
                b{"{idx+1}"} span{{text(&p["label"])} if p["detail"].is_string(){small{{text(&p["detail"])}}}}
            }
        }
    }
}
#[test]
fn points_fit() {
    use serde_json::json;
    let a = position(&json!({"lat":18.789,"lon":98.97})).unwrap();
    let b = position(&json!({"lat":18.797,"lon":98.98})).unwrap();
    let (x, y, z) = bounds(&[a, b]);
    assert!(a.0 < x && x < b.0 && a.1 > y && y > b.1 && (12..=16).contains(&z));
    assert!(position(&json!({"lat":999,"lon":1})).is_none())
}
