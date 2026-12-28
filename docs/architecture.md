# Architecture du compagnon

Le Mac et l’iPhone utilisent les mêmes composants Dioxus. Sur Mac, Rust s’exécute dans le processus desktop. Sur iPhone, le client Rust compile en WebAssembly avec la fonctionnalité `apple-shell`. SwiftUI héberge la WebView et gère les fonctions du système. Le profil `web` permet de vérifier la présentation sans accès au Mac.

## Frontière entre le cœur et les interfaces

Le dépôt voisin `../penelope` fournit deux bibliothèques Rust. `penelope-commands` décrit le catalogue partagé avec Telegram. `penelope-companion` gère les conversations, la projection du journal, les intentions de commande, les validations et les graphes. Cette bibliothèque compile aussi en WebAssembly pour conserver les brouillons et l’édition hors connexion. Dioxus conserve la navigation, le rendu, les saisies et les adaptateurs de transport.

La fonctionnalité Cargo `host` ajoute les services du Mac. Le module portable ne peut ni lire le jeton du daemon ni appeler sa socket. Les contrôles du client aident à la saisie. Le Mac revérifie chaque requête indépendamment de l’état de l’écran.

## Suivre un message

1. [Le compositeur](../src/panels.rs) transmet le texte au cœur. Le module `actions` résout la commande et retourne l’effet à présenter.
2. `Workspace` conserve l’identifiant du tour et le choix de secours du fil. [Le transport](../src/live.rs) appelle `mac.sh surface` sur Mac ou [le pont Swift](../ios/Host/Companion.swift) sur iPhone.
3. Le cœur projette le résultat dans le fil, distingue présence et provenance et décode les artefacts. Une réponse du modèle ne publie jamais un workflow.

## Piloter le Mac

[PhoneSettings](../ios/Host/PhoneSettings.swift) demande l’authentification système. [MacSettings](../mac/MacSettings.swift) reçoit le paquet WebRTC, ajoute les droits locaux et appelle le binaire Rust `penelope-companion` inclus dans Pénélope → Accès iPhone. Le module `device` vérifie les droits. Le service `settings::rpc` vérifie le jeton et la socket, limite les méthodes et filtre les réponses. Le daemon reste responsable des décisions. Les identifiants locaux restent sur le Mac.

## Exécuter un workflow

[L’éditeur](../src/editor.rs) transmet les gestes à `Workspace`. Le module `execution` prépare la publication et fige le graphe de l’exécution. Le service `settings::workflow` reconstruit et valide la définition avant d’appeler le daemon. [Le suivi](../src/execution.rs) transmet les observations au cœur. Une réponse à un point de décision porte la visite et la question courantes.

## Modifier le contrat

Pour une nouvelle action, mettre à jour le moteur et ses tests, le gestionnaire côté Mac, les vues partagées puis l’[index RPC](moteur.md). Garder les capacités natives dans les adaptateurs Apple. Les scripts de génération et les contrôles à lancer figurent dans [Contribuer](../CONTRIBUTING.md).

## Galerie et demandes d’accès

Le client envoie une description et, pour une modification, la révision de départ. Le module Rust `penelope-sync` demande une proposition au modèle sans outils, valide les blocs et leurs exemples, puis projette le brouillon depuis le journal. Publier et supprimer sont des opérations distinctes. La publication compare la révision de départ à la version courante.

Pour les réponses, le moteur fournit au modèle les noms, usages et signatures des widgets publiés. Il valide les arguments du composant sélectionné et fige la présentation du tour. Une erreur d’identifiant est récupérable si une seule signature correspond. La présentation dans les anciens messages reste indépendante des modifications de la galerie.

La première version du contrat accepte 24 widgets publiés, 5 blocs par widget et 40 lignes par argument de liste. Le client dessine les données et gère les interactions locales. Le fond de carte utilise les [tuiles OpenStreetMap](https://operations.osmfoundation.org/policies/tiles/) uniquement après un geste explicite.

Les scripts de compilation Mac acceptent `PENELOPE_MAC_SIGN_IDENTITY` pour sélectionner une identité Apple locale stable. L’identité reste hors du dépôt. Sans cette variable la signature reste ad hoc. Voir la [documentation Apple sur les exigences de signature](https://developer.apple.com/documentation/technotes/tn3127-inside-code-signing-requirements).

## Pont natif Apple

La bibliothèque statique [penelope-apple](../native/src/lib.rs) expose des types UniFFI aux deux hôtes Swift. Le même code de domaine Rust est compilé pour les deux plateformes. Sur Mac, le pont est intégré à l’auxiliaire Voix. Le processus desktop Dioxus continue d’utiliser le compagnon directement. Sur iPhone, le pont est intégré à l’application hôte. La WebView communique toujours par messages avec cet hôte. L’extension ActivityKit reçoit uniquement des données de présentation et ne charge aucune bibliothèque Rust.

| Module de penelope-companion | Responsabilité de Rust | Adaptateur Apple |
| --- | --- | --- |
| link | Signalisation, changements de réseau, temporisations, renouvellement du bail | WebRTC, surveillance du réseau, WebSocket et trousseau |
| voice_wire | Décodage fragmenté, ordre de lecture et interruption | Capture et restitution audio, session système |
| notify | Suivi des tours, expiration, dédoublonnage et choix des alertes | Stockage du suivi, notifications et Live Activities |
| phone_access et authentication | Route, méthode, délai, portée par dépôt ou session | Cycle de vie et authentification système |
| decision | Choix du défi et admissibilité des réponses | Défi à usage unique, horloge monotone, Secure Enclave et CryptoKit |

Le contrôle final des droits reste sur le Mac. Une autorisation de dépôt vaut pour un fichier et ses fragments. La fermeture du canal détruit la session locale. Les tests dans `tools/chat-test` et `tools/decision-test` appellent les fonctions Swift générées pour vérifier le contrat complet.
