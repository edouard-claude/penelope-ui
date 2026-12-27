use dioxus::prelude::*;
use serde_json::{Value, json};
pub async fn call(method: &'static str, params: Value) -> Result<Value, &'static str> {
    let mut pipe = document::eval(
        r#"
        const request=await dioxus.recv();
        const response=await new Promise(resolve=>{
            const pending = window.penelopeRequests ??= new Map();
            window.penelopeAdmin=(id,result)=>pending.get(id)?.(result);
            const finish = result => {
                pending.delete(request.id);
                clearTimeout(expire);
                resolve(result);
            };
            const expire=setTimeout(()=>finish({error:"timeout"}),request.params?.name==="mien"?780000:25000);
            pending.set(request.id, finish);
            window.webkit.messageHandlers.penelope.postMessage({admin:request});
        });
        dioxus.send(response);
    "#,
    );
    let fail = "Réponse manquante. Actualise avant de réessayer.";
    pipe.send(json!({"id":uuid::Uuid::new_v4().to_string(),"method":method,"params":params}))
        .map_err(|_| fail)?;
    let mut out: Value = pipe.recv().await.map_err(|_| fail)?;
    if out.get("result").is_some() {
        return Ok(out["result"].take());
    }
    Err(match out["error"].as_str() {
        Some("denied") if matches!(method, "ui.approvals" | "ui.decide") => {
            "Mac connecté. Dans Pénélope Voix, active « Autoriser les décisions de l’iPhone »."
        }
        Some("stale") => "Demande déjà traitée, retirée ou expirée. Actualise la carte.",
        Some("offline") if matches!(method, "ui.approvals" | "ui.decide") => {
            "Liaison avec Pénélope Voix impossible. Vérifie l’accès iPhone sur le Mac."
        }
        Some("denied") if matches!(method, "ui.mcp.url" | "ui.mcp.lookup") => {
            "Dans Pénélope Voix sur le Mac, active « Ajouter des MCP depuis l’iPhone »."
        }
        Some("refused") if matches!(method, "ui.mcp.url" | "ui.mcp.lookup") => {
            "Vérifie l’URL HTTPS sans paramètres, le nom du serveur et l’accès du Mac."
        }
        Some("denied") if method == "ui.deposit" => {
            "Dans Voix sur le Mac, active « Autoriser le dépôt de fichiers »."
        }
        Some("deposit") => "Le Mac a refusé le fichier. Vérifie le format et la taille.",
        Some("pair") => "Associe d’abord ton iPhone dans Chat → Voix.",
        Some("noSession") => {
            "Aucun échange sur le Mac pour ce fil. Envoie un message quand le Mac est actif."
        }
        Some("denied") if method == "ui.read" => {
            "Dans Voix sur le Mac, active « Autoriser les consultations » pour cet iPhone."
        }
        Some("denied") => "Sur le Mac, autorise les réglages de cet iPhone dans Pénélope · Voix.",
        Some("busy") => "Une autre demande est en cours. Attends sa réponse avant de réessayer.",
        Some("auth") => "Authentification requise sur l’iPhone.",
        Some("voice") => "Termine la conversation vocale avant de piloter le Mac.",
        Some("offline") => "Mac indisponible. Vérifie que l’accès iPhone est actif.",
        Some("owner") => "Renseigne ton identifiant Telegram dans Configuration.",
        Some("refused") => "Action refusée par le Mac. Vérifie les paramètres.",
        _ => fail,
    })
}
