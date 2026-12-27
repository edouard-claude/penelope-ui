# Architecture du compagnon

Le Mac et l’iPhone utilisent les mêmes composants Dioxus. Sur Mac, Rust s’exécute dans le processus desktop. Sur iPhone, le client Rust compile en WebAssembly avec la fonctionnalité `apple-shell`. SwiftUI héberge la WebView et gère les fonctions du système. Le profil `web` permet de vérifier la présentation sans accès au Mac.

## Suivre un message

1. [Le compositeur](../src/panels.rs) recueille le texte. Les [commandes](../src/actions.rs) sont interceptées avant l’envoi au journal.
2. [La synchronisation](../src/live.rs) met le tour en file avec son identifiant et le choix de secours du fil. Sur Mac, elle appelle `~/Library/Application Support/PenelopeSync/mac.sh surface`. Sur iPhone, [le pont Swift](../ios/Host/Companion.swift) transmet la requête à la passerelle.
3. Le client remplace le tour en attente à la réception du résultat. L’état de présence et la provenance d’une réponse sont deux informations distinctes.
4. [Le décodeur](../src/artifacts.rs) vérifie les champs du brouillon ou du dessin. Une réponse du modèle ne déclenche pas la publication d’un workflow.

## Piloter le Mac

Le [pont RPC](../src/settings/rpc.rs) contrôle les permissions du jeton et de la socket locale. Le téléphone passe par [PhoneSettings](../ios/Host/PhoneSettings.swift), le canal WebRTC appairé et [MacSettings](../mac/MacSettings.swift). La commande est vérifiée côté Mac. Les identifiants du moteur ne sont pas confiés à la WebView.

[Les approbations](../src/approvals.rs) utilisent les décisions renvoyées par le moteur. Le [gestionnaire de commandes](../src/settings/dispatch.rs) vérifie la session et la portée avant la décision.

## Exécuter un workflow

[Le modèle](../src/model.rs) et [l’éditeur](../src/editor.rs) décrivent le graphe. Le [gestionnaire local](../src/settings/workflow.rs) valide la définition, la publie sous un nouvel identifiant puis demande son exécution ou sa planification. [Le suivi](../src/execution.rs) lit la trace du moteur. Une réponse à un point de décision porte la visite et la question courantes.

## Modifier le contrat

Pour une nouvelle action, mettre à jour le moteur et ses tests, le gestionnaire côté Mac, les vues partagées puis l’[index RPC](moteur.md). Garder les capacités natives dans les adaptateurs Apple. Les scripts de génération et les contrôles à lancer figurent dans [Contribuer](../CONTRIBUTING.md).
