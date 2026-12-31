<img align="right" src="docs/assets/penelope.png" width="80" height="80" alt="">

# Pénélope UI

La compilation et les essais utilisent Cargo et les SDK Apple sans interpréteur Python. Le choix du fournisseur appartient au cœur V2. MLX est facultatif.

**Branche v2 en coexistence locale.** Ouvrir Pénélope V2 dans les Applications du compte. Utiliser la [prise en main du cœur V2](https://github.com/edouard-claude/penelope/blob/v2/docs/v2/PRISE-EN-MAIN.md). Le chat iPhone utilise le QR Wi-Fi temporaire du Mac. Compiler avec le dépôt voisin `penelope` à la révision fixée dans [la CI](.github/workflows/ci.yml). Les RPC de workflows ont été retirés. Le client V2 attend le compagnon et le daemon V2. Le profil local utilise MLX. Sur Mac et iPhone appairé, le sélecteur distingue dialogue OpenRouter, choix pour un tour et export avec aperçu. Le dialogue et le repli Auto exigent les [droits explicites du profil](https://github.com/edouard-claude/penelope/blob/v2/docs/v2/PRISE-EN-MAIN.md#inférence). Les outils restent contrôlés par le Mac. Après connexion ChatGPT sur le Mac, le sélecteur propose Codex pour le fil, un tour ou la mission si le modèle du profil figure au catalogue du compte. Le forfait et les éventuels crédits ChatGPT s’appliquent. L’interface ne reçoit aucun jeton. Le Web autonome ne reçoit ni clé ni pouvoir de décision. Le paquet de coexistence est lié au compte macOS qui le construit. La distribution publique ci-dessous reste distincte.

[![CI](https://github.com/edouard-claude/penelope-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/edouard-claude/penelope-ui/actions/workflows/ci.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-9876ff)](LICENSE)
[![Moteur Pénélope](https://img.shields.io/badge/moteur-Pénélope-272438)](https://github.com/edouard-claude/penelope)

**Commencer une mission sur le Mac, la suivre sur l’iPhone et garder la main sur les décisions.**

Pénélope UI est l’interface de [Pénélope](https://github.com/edouard-claude/penelope), une assistante personnelle qui travaille sur ton Mac. Le chat, le suivi des missions et les réglages partagent leurs composants Rust et Dioxus. Sur iPhone, trois onglets donnent accès aux conversations, aux missions et à l’atelier.

[Installation](#lancer-linterface) · [iPhone](docs/ios.md) · [Voix](docs/voix.md) · [Architecture](docs/architecture.md) · [Sync](https://github.com/edouard-claude/penelope/blob/main/docs/sync.md) · [Relais](https://github.com/edouard-claude/penelope-relay) · [Contribuer](CONTRIBUTING.md)

## Suivre une mission

Depuis la conversation, ouvre **Suivre la mission du fil**. Choisis un fil connu dans Missions pour consulter son dernier état, son budget et la note de vérification. La lecture ne démarre rien. Le Mac doit confirmer l’identité de la mission avant un arrêt. Les artefacts V1 restent consultables en lecture seule.

Les cartes d’approbation affichent les choix autorisés par le moteur. La consultation sur iPhone démarre sur demande. Chaque décision nécessite sa propre authentification.

Les nouveaux appairages v2 utilisent une clé de signature du Secure Enclave de l’iPhone. Après validation biométrique, l’iPhone signe la demande complète et un défi du Mac valable 20 secondes et utilisable une seule fois. Le Mac vérifie la signature avec la clé publique associée. Cette vérification ne constitue pas une attestation matérielle distante. Sans clé, les décisions v2 restent bloquées.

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

**Qui répond quand tu changes de réseau ?** Le [moteur du Mac](https://github.com/edouard-claude/penelope) reste prioritaire, même en 5G. Pour la voix et les approbations, [Pénélope Relay](https://github.com/edouard-claude/penelope-relay) aide l’iPhone à joindre le Mac par WebRTC.

Le chat suit un autre chemin. La [passerelle HTTPS](https://github.com/edouard-claude/penelope-relay/blob/main/docs/passerelle.md) donne accès aux fils partagés. [Pénélope Sync](https://github.com/edouard-claude/penelope/tree/main/crates/penelope-sync), intégré au dépôt du moteur, synchronise ces fils via le journal JetStream du VPS. Sans Mac joignable, aucun secours automatique ne transmet le fil à OpenRouter. Le client Web autonome ne peut pas appeler le RPC local. Sur Mac et iPhone appairé, le sélecteur demande l’état du fil au Mac. La lecture distante du catalogue nécessite un clic explicite.


## Lancer l’interface

Pour les deux branches de revue, sur macOS avec Rust 1.98 et les outils de compilation de Xcode, ces commandes ouvrent l’interface seule.

```sh
git clone --branch v2 https://github.com/edouard-claude/penelope.git
git clone --branch v2 https://github.com/edouard-claude/penelope-ui.git
cd penelope-ui
cargo +1.98 run --locked
```


| Usage | Prérequis |
| --- | --- |
| Réglages et exécution locale | Daemon Pénélope compatible et socket RPC du compte macOS |
| Chat partagé | [Installer Sync sur le VPS et le Mac](https://github.com/edouard-claude/penelope/blob/main/docs/sync.md) et [configurer la passerelle](https://github.com/edouard-claude/penelope-relay/blob/main/docs/passerelle.md) |
| Voix locale | CLI Pénélope avec `voice --stdio`, transcription et synthèse configurées |
| Voix et contrôle à distance | [Relais WebRTC](https://github.com/edouard-claude/penelope-relay), [iPhone appairé](docs/ios.md) et Mac autorisé |

Le dépôt contient les clients. Les services de synchronisation et de relais sont séparés. Certaines méthodes récentes du compagnon nécessitent une version du moteur plus récente que la version publique. Les notifications push et les activités en direct liées aux exécutions réelles restent à raccorder.

<details>
<summary>Construire l’application macOS avec la voix</summary>

Depuis la racine de ce dépôt, placer le [moteur](https://github.com/edouard-claude/penelope) dans `../penelope` pour que Cargo trouve la bibliothèque partagée. Le script télécharge le framework WebRTC et vérifie son empreinte.

```sh
./tools/macos.sh
open target/Penelope.app
```

Voir le [guide vocal](docs/voix.md) pour configurer les modèles et le microphone.
</details>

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
