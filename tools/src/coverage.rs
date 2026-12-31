use anyhow::{Context, Result, ensure};
use penelope_companion::tools::{TOOLS, desktop_only};
use regex::Regex;
use std::{collections::BTreeSet, fs, path::Path};

fn location(
    method: &str,
    settings: &str,
    dispatch: &str,
    commands: &BTreeSet<&str>,
) -> Result<String> {
    let special = match method {
        "session.compact" => "Commande /compact",
        "mem.show" => "Commande /pratique",
        "mem.dream" => "Commande /dream",
        "mem.audit" => "Commande /audit",
        "session.fork" => "Commande /fork",
        "mem.forget" => "Commande /oublie",
        "restart" => "Commande /restart",
        "chat.voice" => "État local et reçus du dialogue vocal sur le Mac",
        "chat.send" => "Chat via la sync et le CLI du Mac",
        "chat.stream" => "Flux du CLI. Le chat partagé affiche les états puis la réponse.",
        "session.new" => "Création différée par la sync au premier envoi",
        "session.switch" => "Conversation › Utiliser ce fil dans le terminal",
        "tail" => "Flux continu du terminal uniquement",
        "eval.run" => "Exécution dans le dépôt source uniquement",
        "restore" => "Restauration hors ligne avec le daemon arrêté",
        "onboard.answer" => "Configuration › Personnaliser Pénélope › Suivant",
        "onboard.write" => "Configuration › Personnaliser Pénélope › Enregistrer",
        "mem.note" => "Commande /note › Journal du jour",
        "mem.remember" => "Commande /retiens",
        "mem.forget_session" => "Commande /forget avec confirmation",
        "mem.document" => "Commande /mien avec confirmation de l’auteur",
        "mcp.prompt" => "Commande /p › Préparer un brouillon",
        "mcp.prompts" => "Commande /p › Choisir un serveur",
        "approval.decide" => "Carte d’approbation ou /approvals",
        "approve" => "Commande /approvals",
        "deny" => "Commande /approvals",
        "mission.start" => "Commande /mission",
        "mission.status" => "Missions, conversation sélectionnée ou /mission",
        "mission.stop" => "Missions ou /mission stop avec confirmation de l’identifiant",
        "session.budget" => "Commande /budget",
        "session.project" => "Commande /projet",
        "skill.rollback" => "Skills ou /skill rollback",
        "session.mode" => "Commande /mode",
        "session.export" => "Commande /export",
        "session.title" => "Commande /title",
        "mem.learned" => "Commande /appris",
        "mcp.logs" => "Commande /logs",
        "session.rewind" => "Commande /rewind",
        "session.close" => "Commande /close",
        "session.purge" => "Commande /purge",
        _ => "",
    };
    if !special.is_empty() {
        return Ok(special.into());
    }
    if let Some(tool) = TOOLS.iter().find(|t| t.method == method) {
        return Ok(format!("{} › {}", tool.group, tool.name));
    }
    let literal = format!("\"{method}\"");
    if settings.contains(&literal) {
        let label = match method.split('.').next().unwrap_or_default() {
            "config" => "Configuration",
            "secret" => "Secrets",
            "model" => "Modèles",
            "mcp" => "Serveurs MCP",
            "skill" => "Skills",
            "hooks" => "Hooks",
            "vault" => "Vault de notes",
            "status" => "Moteur",
            "usage" => "Consommation",
            _ => method,
        };
        return Ok(format!("Réglages › {label}"));
    }
    let name = Regex::new(r#""([a-z_]+)""#)?;
    for line in dispatch.lines().filter(|l| l.contains(&literal)) {
        if let Some(c) = name.captures(line)
            && commands.contains(&c[1])
        {
            return Ok(format!("Commande /{}", &c[1]));
        }
    }
    anyhow::bail!("Méthode sans accès documenté {method}")
}

pub fn run(check: bool) -> Result<()> {
    let root = Path::new("../penelope/crates");
    let api = fs::read_to_string(root.join("penelope-kernel/src/api.rs"))?;
    let src = api
        .split_once("pub mod method {")
        .context("method")?
        .1
        .split_once("\n}")
        .context("fin de method")?
        .0;
    let methods: Vec<_> = Regex::new(r#"pub const \w+: &str = "([^"]+)""#)?
        .captures_iter(src)
        .map(|c| c.extract::<1>().1[0])
        .collect();
    ensure!(!methods.is_empty() && methods.len() == methods.iter().collect::<BTreeSet<_>>().len());
    ensure!(TOOLS.iter().all(|t| methods.contains(&t.method)));
    let dir = root.join("penelope-companion/src/settings");
    let settings = ["mod.rs", "forms.rs", "mcp.rs", "models.rs"]
        .map(|p| fs::read_to_string(dir.join(p)))
        .into_iter()
        .collect::<std::io::Result<Vec<_>>>()?
        .join("\n");
    let dispatch = fs::read_to_string(dir.join("dispatch.rs"))?;
    let catalog = fs::read_to_string(root.join("penelope-commands/src/lib.rs"))?;
    let commands = Regex::new(r#"\bc\(\s*"([^"]+)""#)?
        .captures_iter(&catalog)
        .map(|c| c.extract::<1>().1[0])
        .collect();
    let path = "docs/moteur.md";
    let old = fs::read_to_string(path)?;
    let mut out = old
        .split_once("| --- | --- |\n")
        .context("table")?
        .0
        .to_owned();
    out.push_str("| --- | --- |\n");
    for m in &methods {
        let label = location(m, &settings, &dispatch, &commands)?;
        let suffix = if desktop_only(m) { " (desktop)" } else { "" };
        out.push_str(&format!("| `{m}` | {label}{suffix} |\n"));
    }
    if check {
        ensure!(
            old == out,
            "Actualiser le contrat via ./tools/check coverage"
        )
    } else {
        fs::write(path, out)?
    }
    println!("{} méthodes, {} actions", methods.len(), TOOLS.len());
    Ok(())
}
