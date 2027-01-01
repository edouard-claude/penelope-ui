<img align="right" src="docs/assets/penelope.png" width="80" height="80" alt="">

# Pénélope UI V2

[![CI](https://github.com/edouard-claude/penelope-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/edouard-claude/penelope-ui/actions/workflows/ci.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-9876ff)](LICENSE)
[![Moteur Pénélope](https://img.shields.io/badge/moteur-Pénélope-272438)](https://github.com/edouard-claude/penelope)

**Commencer une mission sur le Mac, la suivre sur l’iPhone et garder la main sur les décisions.**

Pénélope UI est l’interface de [Pénélope](https://github.com/edouard-claude/penelope), une assistante personnelle qui travaille sur ton Mac. Le chat, le suivi des missions et les réglages partagent leurs composants Rust et Dioxus. Sur iPhone, trois onglets donnent accès aux conversations, aux missions et à l’atelier.

[Installation](#lancer-linterface) · [iPhone](docs/ios.md) · [Voix](docs/voix.md) · [Architecture](docs/architecture.md) · [Sync](https://github.com/edouard-claude/penelope/blob/main/docs/sync.md) · [Relais](https://github.com/edouard-claude/penelope-relay) · [Contribuer](CONTRIBUTING.md)

## Choisir le modèle du fil

Le client 2.0.0 utilise le compagnon et le daemon Pénélope V2. Dans une conversation liée au Mac, ouvre le sélecteur pour voir le modèle, la portée du choix et l’état du traitement. Le Mac reste responsable du budget, des outils et des approbations.

| Choix | Quand l’utiliser |
|---|---|
| MLX | Travailler localement ou revenir au modèle par défaut. |
| OpenRouter | Choisir le dialogue pour conserver le contexte autorisé. L’export avec aperçu envoie uniquement le texte accepté. |
| Codex via ChatGPT | Relier le compte depuis le Mac et sélectionner un modèle disponible sur le forfait. Les jetons restent sur le Mac. |

Pour une seule question distante, choisis le prochain message écrit. Le fil reprend ensuite son modèle précédent. Si l’envoi est bloqué, vérifie les [droits du projet et de la session](https://github.com/edouard-claude/penelope/blob/main/docs/v2/PRISE-EN-MAIN.md#inférence). Le partage de texte entre fournisseurs doit avoir été autorisé avant les messages concernés.

## Suivre une mission

Depuis la conversation, ouvre **Suivre la mission du fil**. Choisis un fil connu dans Missions pour consulter son dernier état, son budget et la note de vérification. La lecture ne démarre rien. Le Mac doit confirmer l’identité de la mission avant un arrêt. Les artefacts V1 restent consultables en lecture seule.

Les cartes d’approbation affichent les choix autorisés par le moteur. La consultation sur iPhone démarre sur demande. Chaque décision nécessite sa propre authentification.

Les nouveaux appairages V2 utilisent une clé de signature du Secure Enclave de l’iPhone. Après validation biométrique, l’iPhone signe la demande complète et un défi du Mac valable 20 secondes et utilisable une seule fois. Le Mac vérifie la signature avec la clé publique associée. Cette vérification ne constitue pas une attestation matérielle distante. Sans clé, les décisions V2 restent bloquées.

Les associations v1 conservent la vérification biométrique locale. Pour migrer, mets à jour les deux applications, révoque l’association sur le Mac puis scanne le nouveau QR et compare le code sur les deux appareils avant de confirmer. Recommence cet appairage après un changement des données biométriques ou si la biométrie était indisponible à l’association.

## Suivre le contexte du chat

L’anneau près du sélecteur de modèle indique la part de la fenêtre utilisée au dernier appel. Il passe à l’orange à 75 % puis au rouge à 90 %. Le signe ≈ indique une capacité estimée. Un anneau pointillé indique qu’aucune mesure n’est disponible. Pour les anciens fils, ouvre le détail du contexte sur le Mac.

Sur Mac et iPhone, touche l’anneau puis choisis **Résumer le contexte** pour confirmer la compaction de la session du Mac. Les anciens échanges restent visibles et le prochain appel fournit la nouvelle mesure. Cette action nécessite un Mac disponible et les droits de contrôle. Le sélecteur affiche le profil du fil, les attentes et les demandes d’export à valider sur le Mac.

## Consulter les souvenirs du fil

Ouvre Projet dans les actions d'un fil relié au Mac. Rattache le fil par
identifiant, puis cherche un extrait ou ouvre Connaissances. Source affiche la
référence conservée, les preuves et les dates disponibles. Un extrait externe
peut être périmé. Corriger conserve l'historique. Oublier demande confirmation
et vise aussi les dérivés. Bilan indique la dernière consolidation utile.

Le contrôle passe par le Mac et le canal appairé. Le navigateur autonome sans
accès aux commandes du Mac ne donne pas accès aux souvenirs.

## Créer un widget dans Atelier

Ouvre **Widgets → Créer** et dicte ou saisis une description. Par exemple, « Quand je cherche des restaurants, affiche une carte OpenStreetMap avec un point par adresse ». Vérifie l’aperçu, demande une modification en texte, puis choisis **Publier dans le chat**. Le modèle peut alors proposer ce widget quand il dispose des coordonnées.

Dans **Modifier**, décris uniquement le changement souhaité. Le moteur valide les modifications et génère un nouvel aperçu. Le widget actif reste inchangé tant que tu ne publies pas le brouillon.

Pour revenir en arrière sur Mac ou iPhone, ouvre le widget publié puis **Historique des versions → Restaurer → Confirmer**. Les vingt publications précédentes sont proposées, de la plus récente à la plus ancienne. La restauration crée une nouvelle version sans appel au modèle. Tu peux donc aussi annuler une restauration.

Le moteur compose des cartes, listes, graphiques à barres, indicateurs, jauges et textes. Une nouvelle combinaison de ces blocs ne demande aucune mise à jour. Un nouveau type de rendu demande un composant compatible. Le fond de carte est chargé uniquement sur demande, directement depuis [OpenStreetMap](https://www.openstreetmap.org/copyright).

## Sur iPhone

<p align="center">
  <img src="docs/ios-commandes.png" width="30%" alt="Suggestions de commandes dans le chat">
  &nbsp;&nbsp;
  <img src="docs/ios-atelier.png" width="30%" alt="Atelier et réglages du Mac">
</p>

Tape `/` pour retrouver une commande. Depuis l’atelier, consulte les réglages du Mac associé. Le contrôle distant nécessite une autorisation sur le Mac et une authentification sur le téléphone.

Pour le chat sur le même Wi-Fi, lance `~/.local/penelope-v2/bin/pair-v2` sur le Mac. Garde le QR privé. Sur l’iPhone, ouvre **Voix → Scanner le QR du Mac**, puis vérifie le Mac proposé. Le chat fonctionne sans activer le microphone. La voix utilise un consentement et un code temporaires distincts. Voir [Voix et iPhone](https://github.com/edouard-claude/penelope/blob/main/docs/v2/PRISE-EN-MAIN.md#voix-et-iphone).

Les connexions hors du réseau local nécessitent une infrastructure supplémentaire. [Pénélope Relay](https://github.com/edouard-claude/penelope-relay) facilite les connexions WebRTC. [Pénélope Sync](https://github.com/edouard-claude/penelope/blob/main/docs/sync.md) synchronise les fils partagés. Une perte de connexion au Mac n’autorise aucun transfert automatique du fil vers OpenRouter.

## Lancer l’interface

**Installation complète sur Mac.** Suis la [prise en main V2](https://github.com/edouard-claude/penelope/blob/main/docs/v2/PRISE-EN-MAIN.md). L’archive du cœur contient le CLI et le daemon. L’application Mac se construit localement avec les deux dépôts voisins. Ne réutilise pas la base V1. Pour reprendre tes données, consulte la [migration](https://github.com/edouard-claude/penelope/blob/main/docs/v2/MIGRATION.md).

Une fois les services démarrés, ouvre l’application ou la [surface Web locale](http://127.0.0.1:18284).

```sh
"$HOME/.local/penelope-v2/bin/penelope-admin" service status
open "$HOME/Applications/Pénélope V2.app"
```

**Développement.** Pour ouvrir le client seul avec Rust 1.98 et les outils Xcode, place les dépôts côte à côte. La [CI](.github/workflows/ci.yml) fixe la révision exacte du cœur. Les builds utilisent Cargo et les SDK Apple sans Python obligatoire.

```sh
git clone --branch v2 https://github.com/edouard-claude/penelope.git
git clone --branch v2 https://github.com/edouard-claude/penelope-ui.git
cd penelope-ui
cargo +1.98 run --locked --no-default-features --features desktop --bin penelope-ui
```

Le navigateur autonome sert à examiner l’interface. Il ne dispose ni du socket RPC local ni des droits du client Mac. Les notifications push et les activités en direct liées aux exécutions réelles restent à raccorder.

<details>
<summary>Compiler pour iPhone ou pour le navigateur</summary>

Installer la cible WebAssembly et le CLI Dioxus. Pour le simulateur, installer également Xcode, le simulateur iOS 27 et XcodeGen.

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
./tools/ios.sh
```

Pour le navigateur, lancer ces commandes à la place de `./tools/ios.sh`. Cette variante sert à examiner le rendu sans les ponts natifs.

```sh
"$HOME/.cargo/bin/dx" serve --platform web --no-default-features --features web --addr 127.0.0.1 --port 41873
```

Ouvrir [localhost](http://127.0.0.1:41873). Pour un appareil physique, suivre le [guide de signature et d’association](docs/ios.md).
</details>

## Documentation

[Navigation et ergonomie](docs/ergonomie.md) · [Présence et commandes](docs/pilotage.md) · [Index des méthodes RPC](docs/moteur.md) · [Sécurité](SECURITY.md) · [Historique](CHANGELOG.md)

## Licence

Le code original est distribué sous [licence MIT](LICENSE). Les [polices et icônes tierces](NOTICES.txt) et [WebRTC](ios/Host/WebRTC-LICENSE.txt) conservent leurs licences respectives.
