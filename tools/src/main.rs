#![forbid(unsafe_code)]
mod apple;
mod coverage;
mod rtc;
mod voice;
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{env, io, path::Path};
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("bundle") => apple::bundle(&args[1..]),
        Some("rights") => apple::rights(&args[1..]),
        Some("coverage") => coverage::run(args.get(1).is_some_and(|s| s == "--check")),
        Some("voice") => voice::run(),
        Some("rtc") => rtc::prepare(Path::new("target/rtc")),
        Some("test-rtc") => rtc::verify(),
        Some("session") => {
            let json: Value = serde_json::from_reader(io::stdin())?;
            let id = json["id"].as_str().context("session")?;
            ensure!(
                regex::Regex::new("^s_[a-zA-Z0-9_]+$")?.is_match(id),
                "Identifiant incorrect"
            );
            print!("{id}");
            Ok(())
        }
        Some("simulator") => {
            let json: Value = serde_json::from_reader(io::stdin())?;
            let phone = json["devices"]
                .as_object()
                .context("devices")?
                .iter()
                .filter(|(k, _)| k.contains("iOS-27-"))
                .flat_map(|(_, v)| v.as_array().into_iter().flatten())
                .filter(|v| v["name"].as_str().is_some_and(|s| s.starts_with("iPhone")))
                .min_by_key(|v| v["state"] != "Booted")
                .context("Aucun iPhone iOS 27")?;
            println!("{}", phone["udid"].as_str().context("udid")?);
            Ok(())
        }
        _ => bail!("Commande inconnue"),
    }
}
