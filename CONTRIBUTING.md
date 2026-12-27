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
