use anyhow::{Result, ensure};
use plist::{Dictionary, Value};
use std::path::Path;

pub fn bundle(args: &[String]) -> Result<()> {
    ensure!(args.len() == 3);
    for (dir, name, exe, suffix) in [
        (&args[0], "Pénélope V2", "penelope-ui-v2", ""),
        (&args[1], "Voix Pénélope V2", "Voix", ".voix"),
    ] {
        let mut dict = Dictionary::new();
        for (key, value) in [
            ("CFBundleName", name),
            ("CFBundleDisplayName", name),
            ("CFBundleExecutable", exe),
            ("CFBundlePackageType", "APPL"),
            ("CFBundleShortVersionString", "2.0.0"),
            ("CFBundleVersion", "7"),
            ("CFBundleIconFile", "Ruban.icns"),
            (
                "NSCameraUsageDescription",
                "Joindre une photo au chat local.",
            ),
            (
                "NSMicrophoneUsageDescription",
                "Dialoguer avec Pénélope V2 sur ce Mac.",
            ),
            (
                "NSLocalNetworkUsageDescription",
                "Accepter un appel vocal depuis l’iPhone.",
            ),
        ] {
            dict.insert(key.into(), value.into());
        }
        dict.insert(
            "CFBundleIdentifier".into(),
            format!("local.penelope.atelier.v2{suffix}").into(),
        );
        dict.insert("LSUIElement".into(), (!suffix.is_empty()).into());
        dict.insert("NSHighResolutionCapable".into(), true.into());
        let mut environment = Dictionary::new();
        for key in ["PENELOPE_HOME", "PENELOPE_V2_HOME"] {
            environment.insert(key.into(), args[2].clone().into());
        }
        dict.insert("LSEnvironment".into(), environment.into());
        Value::Dictionary(dict).to_file_xml(Path::new(dir).join("Contents/Info.plist"))?;
    }
    Ok(())
}

pub fn rights(args: &[String]) -> Result<()> {
    ensure!(args.len() > 1);
    let mut dict = Dictionary::new();
    for key in &args[1..] {
        ensure!(matches!(
            key.as_str(),
            "device.camera" | "device.audio-input" | "cs.disable-library-validation"
        ));
        dict.insert(format!("com.apple.security.{key}"), true.into());
    }
    Value::Dictionary(dict).to_file_xml(&args[0])?;
    Ok(())
}
