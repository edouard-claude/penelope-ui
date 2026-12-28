# Signaler un problème de sécurité

Utiliser le [signalement privé de GitHub](https://github.com/edouard-claude/penelope-ui/security/advisories/new). Indiquer le commit, la plateforme, les conditions de reproduction et l’impact constaté. Employer un compte de test et retirer les données personnelles.

Ne jamais joindre de fichier de trousseau, jeton RPC, QR code d’association, clé APNs, certificat privé ou export de conversation. En cas d’exposition, révoquer l’accès concerné et remplacer le secret.

## Périmètre

Les composants Rust et les ponts Apple sont maintenus sur la branche `main`. Les services déployés, l’hébergement du relais et les fournisseurs d’inférence sont administrés séparément.

Le pilotage distant peut modifier les réglages du Mac. N’autoriser qu’un téléphone de confiance. La révocation n’efface pas les données déjà téléchargées. Le mode de secours peut transmettre l’historique et les notes partagées à un fournisseur tiers.

Le moteur valide les blocs et les arguments avant affichage. Le client ne lance plus les anciens scripts Rhai. Le chargement volontaire du fond OpenStreetMap communique la zone visible et l’adresse IP du client au fournisseur de tuiles.

## Vérifications Apple

Le script `tools/apple-check.sh` contrôle les types du Mac, de l’iPhone et de l’extension, puis teste la signature des demandes et la reprise de révocation avec un répertoire temporaire. Le test Rust `bridge_keeps_every_method_and_its_scope` compare le pont UniFFI à `Method::ALL` et vérifie les autorisations de chaque méthode. Les tests de boucle locale utilisent des identités éphémères et un daemon jetable.

La version [159.0.0 de WebRTC](https://github.com/stasel/WebRTC/releases/tag/159.0.0) est vérifiée par SHA-256. La révision amont `e4a7ca72d35873b589b3b5cb85bb016c60b2534d` est celle du [manifeste Chromium 159.0.8154.58](https://chromium.googlesource.com/chromium/src/+/refs/tags/159.0.8154.58/DEPS). Cette correspondance de révision ne certifie pas l’absence de défaut dans le binaire Apple.

Pour une distribution macOS, lancer `PENELOPE_MAC_MODE=distribution PENELOPE_MAC_SIGN_IDENTITY="…" ./tools/macos.sh` avec le nom exact unique ou l’empreinte complète du certificat. Le mode par défaut `development` est réservé aux essais locaux. Tous les exécutables et le framework sont signés avec le runtime renforcé. La signature ad hoc reste réservée au développement et peut entraîner de nouvelles demandes d’accès au trousseau après reconstruction.

## Limites de l’appairage actuel

La biométrie conditionne le départ de l’appel dans l’application iOS. Le Mac contrôle séparément le droit à la voix, mais ne reçoit pas de preuve matérielle de la biométrie. Pour les décisions en v2, le Mac vérifie la signature de la requête et d’un défi unique valable 20 secondes. L’application utilise une clé Secure Enclave protégée par biométrie. Le Mac ne dispose pas d’attestation matérielle distante. Réappairer les appareils v1 pour activer cette protection.

Les nouveaux QR v2 associent au secret une clé publique Ed25519 du Mac, propre à cette association. Le téléphone vérifie chaque message de signalisation du Mac, y compris lors des reconnexions. Les signatures lient la phase, le défi, l’appel et les données transmises. Au premier appairage, comparer les six chiffres sur les deux écrans avant de confirmer sur le Mac. Le code dépend du défi et des identités, y compris la clé de décision si disponible. Si les codes diffèrent, arrêter et générer un autre QR. Ne jamais partager le QR.

Les associations v1 déjà épinglées conservent leur protocole d’origine. Elles ne bénéficient pas de la nouvelle signature du Mac. Pour les migrer, révoquer, oublier le Mac et refaire l’association après mise à jour des deux appareils. Les nouveaux scans v1 sont refusés. Aucun repli de v2 vers v1 n’est négocié.
