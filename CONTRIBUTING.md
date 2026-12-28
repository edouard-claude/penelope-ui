# Contribuer à Pénélope UI

Les changements ciblés sont les plus simples à examiner. Décrire le comportement avant et après la modification. Pour une évolution visuelle, joindre les rendus bureau et mobile avec des données fictives. Ne jamais publier de conversation personnelle, de QR code ou de jeton.

## Vérifier le client partagé

Placer le dépôt du moteur dans `../penelope`. Depuis la racine du client, avec Rust stable sur macOS et les outils de compilation Apple installés, exécuter les mêmes contrôles Rust que la CI.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo test --locked
cargo test --locked --no-default-features --features apple-shell
cargo clippy --locked --all-targets -- -D warnings
for feature in web apple-shell; do
  cargo clippy --locked --target wasm32-unknown-unknown \
    --no-default-features --features "$feature" -- -D warnings
done
```

Les tests ignorés par défaut ont des prérequis spécifiques. Ne pas les lancer tous sur un profil personnel. Avec une version compatible du moteur dans `../penelope`, la commande suivante utilise un répertoire temporaire, des secrets de test et un daemon séparé.

```sh
(cd ../penelope && cargo build --locked -p penelope-cli --bin penelope)
./tools/verify-runtime.sh
```

La variable `PENELOPE_BIN` permet de choisir un autre exécutable. Le script teste notamment les transitions d’une boucle, les clics périmés et la mémoire. Le test optionnel de génération utilise `PENELOPE_REAL_ARTIFACT_DIR`, un dossier de réponses JSON du CLI contenant un workflow et un widget. Garder ces réponses hors du dépôt.

## Changer le catalogue

Installer les sources compatibles du moteur dans `../penelope`. Après une modification des commandes ou des méthodes RPC, régénérer l’index RPC et relire les différences.

```sh
(cd ../penelope && cargo test --locked -p penelope-telegram commands::)
python3 tools/coverage.py
git diff -- docs/moteur.md
```

## Vérifier sur Apple

Le [guide iPhone](docs/ios.md) décrit la génération du projet Xcode. Utiliser un simulateur dédié aux tests. Les parcours de test peuvent réinitialiser la session locale. Vérifier séparément sur appareil le microphone, Face ID, les interruptions et le passage du Wi-Fi au réseau cellulaire.

La CI vérifie les cibles Rust, les scripts, les métadonnées Apple et la syntaxe Swift. Elle ne signe aucune application et n’accède à aucun serveur personnel.

### Pont natif Rust et Swift

Le paquet Cargo autonome dans `native/` garde UniFFI hors du graphe WebAssembly. Depuis la racine de l’UI sur un Mac Apple Silicon, préparer les trois cibles avant d’ouvrir le projet Xcode.

```sh
rustup toolchain install 1.98 --profile minimal --component clippy,rustfmt
rustup target add --toolchain 1.98 aarch64-apple-ios aarch64-apple-ios-sim
./tools/native.sh simulator
./tools/native.sh device
./tools/apple-check.sh
```

Les scripts `ios.sh`, `device.sh` et `voice.sh` construisent le pont pour leur propre cible. Pour une compilation directe dans Xcode, relancer `tools/native.sh` pour la destination choisie après chaque modification du contrat ou du cœur. Les liaisons Swift, l’en-tête C et les archives statiques sont générés dans `target/native/`. Ne pas les versionner. La version du générateur est celle de la bibliothèque UniFFI verrouillée par `native/Cargo.lock`.

Pour une livraison coordonnée, publier le cœur avant la mise à jour de la référence du moteur dans la CI du client. Le retour arrière nécessite une paire de révisions compatibles.

### Contrôles de distribution et de consentement

`tools/voice-consent.sh` crée puis retire son propre simulateur iOS 27.
Installer XcodeGen et dioxus-cli 0.7.10, avec les cibles Rust wasm32 et aarch64-apple-ios-sim.
Le test injecte le refus biométrique et compte les demandes de microphone.
Conserver la recette matérielle sur iPhone.

Pour chaque verrou, lancer `cargo audit` et
`cargo deny --locked --all-features check -W unmaintained advisories`.
Cargo Audit examine aussi les entrées hors cible. Vérifier le chemin avec
`cargo tree --locked --target all --all-features -i <crate>`, puis avec
les fonctionnalités de la cible livrée. Les abandons de maintenance restent
visibles. Mettre à jour leurs dépendances parentes dès qu'une version compatible
est disponible.
