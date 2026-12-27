//! Garde-fou contre la réintroduction de l'accès au daemon et des écritures
//! métier dans les composants. Le transport du compagnon reste autorisé.
use std::{fs, path::Path};

fn check_views(root: &Path) {
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check_views(&path);
            continue;
        }
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        for forbidden in [
            "rpc.token",
            "rpc.sock",
            "UnixStream",
            "device-access",
            "wf_publish",
            "wf_track",
            "wf_schedule",
            "wf_open",
            "secret.set",
            "config.set",
            "mcp.add",
            "approval.decide",
            "session.purge",
            "mem.forget",
            "wf.run",
            "wf.validate",
        ] {
            assert!(
                !source.contains(forbidden),
                "{} doit passer par le cœur pour {forbidden}",
                path.display()
            );
        }
    }
}
#[test]
fn views_do_not_drive_the_daemon() {
    check_views(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path());
}
