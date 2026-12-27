# Signaler un problème de sécurité

Utiliser le [signalement privé de GitHub](https://github.com/edouard-claude/penelope-ui/security/advisories/new). Indiquer le commit, la plateforme, les conditions de reproduction et l’impact constaté. Employer un compte de test et retirer les données personnelles.

Ne jamais joindre de fichier de trousseau, jeton RPC, QR code d’association, clé APNs, certificat privé ou export de conversation. En cas d’exposition, révoquer l’accès concerné et remplacer le secret.

## Périmètre

Les composants Rust et les ponts Apple sont maintenus sur la branche `main`. Les services déployés, l’hébergement du relais et les fournisseurs d’inférence sont administrés séparément.

Le pilotage distant peut modifier les réglages du Mac. N’autoriser qu’un téléphone de confiance. La révocation n’efface pas les données déjà téléchargées. Le mode de secours peut transmettre l’historique et les notes partagées à un fournisseur tiers.

Le moteur valide les blocs et les arguments avant affichage. Le client ne lance plus les anciens scripts Rhai. Le chargement volontaire du fond OpenStreetMap communique la zone visible et l’adresse IP du client au fournisseur de tuiles.

## Vérifications Apple

Le script `tools/apple-check.sh` contrôle les types du Mac, de l’iPhone et de l’extension, puis teste la signature des demandes et la reprise de révocation avec un répertoire temporaire. La CI compare le contrat des méthodes au fichier généré par le cœur. Les tests de boucle locale utilisent des identités éphémères et un daemon jetable.

La version [159.0.0 de WebRTC](https://github.com/stasel/WebRTC/releases/tag/159.0.0) est vérifiée par SHA-256. La révision amont `e4a7ca72d35873b589b3b5cb85bb016c60b2534d` est celle du [manifeste Chromium 159.0.8154.58](https://chromium.googlesource.com/chromium/src/+/refs/tags/159.0.8154.58/DEPS). Cette correspondance de révision ne certifie pas l’absence de défaut dans le binaire Apple.

Pour une distribution macOS, définir `PENELOPE_MAC_SIGN_IDENTITY` avec une identité stable. Tous les exécutables et le framework sont signés avec le runtime renforcé. La signature ad hoc reste réservée au développement et peut entraîner de nouvelles demandes d’accès au trousseau après reconstruction.

## Limites de l’appairage actuel

La biométrie conditionne le départ de l’appel dans l’application iOS. Le Mac contrôle séparément le droit à la voix, mais ne reçoit pas de preuve matérielle de la biométrie. Une signature par décision avec une clé Secure Enclave dédiée demanderait un nouveau protocole de défi et une migration de l’association existante.

Le QR v1 ne contient ni clé publique indépendante du Mac ni second code de vérification. Il reste confidentiel pendant toute sa durée de vie. Scanner le code directement sur le Mac et révoquer l’association en cas de doute. L’ajout d’une identité Mac au QR et d’un code comparé sur les deux écrans reste une évolution du protocole.
