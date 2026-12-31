use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io,
    path::Path,
    process::Command,
};

const HASH: &str = "34c3be7fbb40818e1f56215d58998811771692c8324d4583a1237ecc6fbaffa7";
const URL: &str =
    "https://github.com/stasel/WebRTC/releases/download/159.0.0/WebRTC-M159.xcframework.zip";
const BUNDLE: &str = "WebRTC.xcframework";

fn hash(path: &Path) -> Result<String> {
    let mut h = Sha256::new();
    io::copy(&mut File::open(path)?, &mut h)?;
    Ok(format!("{:x}", h.finalize()))
}

fn validate(bundle: &Path) -> Result<()> {
    let info = plist::Value::from_file(bundle.join("Info.plist"))?;
    let libs = info
        .as_dictionary()
        .and_then(|d| d.get("AvailableLibraries"))
        .and_then(plist::Value::as_array)
        .context("AvailableLibraries")?;
    for name in [
        "ios-arm64",
        "ios-x86_64_arm64-simulator",
        "macos-x86_64_arm64",
    ] {
        let mut matches = libs
            .iter()
            .filter_map(plist::Value::as_dictionary)
            .filter(|d| d.get("LibraryIdentifier").and_then(plist::Value::as_string) == Some(name));
        ensure!(
            matches
                .next()
                .and_then(|d| d.get("LibraryPath"))
                .and_then(plist::Value::as_string)
                == Some("WebRTC.framework")
                && matches.next().is_none(),
            "Tranche {name} invalide"
        );
        let framework = bundle.join(name).join("WebRTC.framework");
        let info = plist::Value::from_file(framework.join(if name.starts_with("macos") {
            "Resources/Info.plist"
        } else {
            "Info.plist"
        }))?;
        ensure!(
            info.as_dictionary()
                .and_then(|d| d.get("CFBundleExecutable"))
                .and_then(plist::Value::as_string)
                == Some("WebRTC"),
            "Exécutable incorrect"
        );
        for part in ["WebRTC", "Headers/WebRTC.h", "Modules/module.modulemap"] {
            let p = framework.join(part);
            ensure!(
                p.is_file()
                    && p.metadata()?.len() > 0
                    && p.canonicalize()?.starts_with(bundle.canonicalize()?),
                "Fichier incorrect {part}"
            );
        }
    }
    Ok(())
}

pub fn prepare(root: &Path) -> Result<()> {
    fs::create_dir_all(root)?;
    ensure!(!root.is_symlink(), "Cache redirigé");
    let lock = File::options()
        .append(true)
        .create(true)
        .open(root.join(".prepare.lock"))?;
    lock.lock()?;
    let stage = tempfile::tempdir_in(root)?;
    let zip = stage.path().join("verified.zip");
    let cache = root.join("rtc.zip");
    if cache.try_exists()? {
        ensure!(
            !cache.is_symlink() && cache.is_file() && cache.metadata()?.len() < 64 << 20,
            "Cache incorrect"
        );
        fs::copy(&cache, &zip)?;
    } else {
        ensure!(
            Command::new("/usr/bin/curl")
                .args([
                    "-q",
                    "-fsSL",
                    "--proto",
                    "=https",
                    "--retry",
                    "3",
                    "--max-time",
                    "180",
                    "--max-filesize",
                    "67108864",
                    URL,
                    "-o"
                ])
                .arg(&zip)
                .status()?
                .success(),
            "Téléchargement impossible"
        );
    }
    ensure!(hash(&zip)? == HASH, "Somme WebRTC incorrecte");
    ensure!(
        Command::new("/usr/bin/unzip")
            .env_remove("UNZIP")
            .env_remove("UNZIPOPT")
            .arg("-q")
            .arg(&zip)
            .arg("-d")
            .arg(stage.path())
            .status()?
            .success(),
        "Extraction impossible"
    );
    let fresh = stage.path().join(BUNDLE);
    validate(&fresh)?;
    if !cache.try_exists()? {
        fs::rename(zip, cache)?;
    }
    let target = root.join(BUNDLE);
    let old = stage.path().join("previous");
    if target.is_symlink() || target.try_exists()? {
        fs::rename(&target, &old)?;
    }
    if let Err(e) = fs::rename(fresh, &target) {
        if old.is_symlink() || old.try_exists()? {
            fs::rename(old, target)?;
        }
        return Err(e.into());
    }
    Ok(())
}

pub fn verify() -> Result<()> {
    use std::{collections::BTreeMap, path::PathBuf};
    fn tree(p: &Path, items: &mut BTreeMap<PathBuf, String>) -> Result<()> {
        for entry in fs::read_dir(p)? {
            let path = entry?.path();
            let value = if path.is_symlink() {
                format!("->{}", path.read_link()?.display())
            } else if path.is_dir() {
                tree(&path, items)?;
                String::new()
            } else {
                hash(&path)?
            };
            items.insert(path, value);
        }
        Ok(())
    }
    let cache = Path::new("target/rtc");
    prepare(cache)?;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let zip = root.join("rtc.zip");
    fs::copy(cache.join("rtc.zip"), &zip)?;
    let bundle = root.join(BUNDLE);
    let manifest = || -> Result<_> {
        let mut items = BTreeMap::new();
        tree(&bundle, &mut items)?;
        Ok(items)
    };
    prepare(root)?;
    let expected = manifest()?;
    prepare(root)?;
    ensure!(manifest()? == expected);
    fs::remove_file(bundle.join("Info.plist"))?;
    File::create(bundle.join("residu"))?;
    std::thread::scope(|scope| -> Result<()> {
        let a = scope.spawn(|| prepare(root));
        prepare(root)?;
        a.join()
            .map_err(|_| anyhow::anyhow!("Préparation interrompue"))?
    })?;
    ensure!(manifest()? == expected);
    fs::write(zip, "invalide")?;
    ensure!(prepare(root).is_err() && manifest()? == expected);
    Ok(())
}
