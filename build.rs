use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=icons");
    let mut s = String::from("fn svg_asset(name:&str)->&'static str{match name{");
    for f in fs::read_dir("icons").unwrap() {
        let p = f.unwrap().path();
        if p.extension().is_some_and(|v| v == "svg") {
            s.push_str(&format!(
                "{:?}=>{:?},",
                p.file_stem().unwrap(),
                fs::read_to_string(&p).unwrap(),
            ));
        }
    }
    s.push_str("_=>\"\"}}");
    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("icons.rs"),
        s,
    )
    .unwrap();
}
