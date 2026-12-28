# Pénélope pour iPhone

L’application partage les composants Dioxus et le modèle Rust déjà utilisés sur le Mac et le web. Le paquet iOS inclut la variante WebAssembly construite avec la fonctionnalité `apple-shell`. Une application SwiftUI ouvre ces fichiers via une origine privée de WKWebView. Il n’y a ni serveur sur le téléphone ni URL de développement à renseigner. Le binaire macOS, l’app iOS et l’extension ActivityKit ont chacun leur paquet.

[Navigation et gestes](ergonomie.md) · [Commandes](ios-commandes.png) · [Atelier](ios-atelier.png)

## Choisir son relais

Pour le chat synchronisé, créer `ios/Host/RelayHost.txt` avant de compiler les deux apps. Le fichier contient uniquement le nom DNS de son propre relais, sans schéma ni port. Il reste local et sa valeur est incluse dans chaque application. Ne jamais y placer de jeton. Exemple à adapter avant compilation.

```sh
printf '%s\n' 'relais.example.org' > ios/Host/RelayHost.txt
```

Avec cette configuration, la signalisation et la passerelle du journal utilisent le port 8443. La passerelle doit exposer `/v1/device` et `/v1/sync`. Le Mac doit disposer des autorisations locales du relais. Sans ce fichier, le mode Wi-Fi local reste disponible. Un autre hôte saisi manuellement utilise la signalisation standard sur le port 443 et ne reçoit pas de jeton de synchronisation.

## Installation et association

Lancer `./tools/ios.sh` pour le simulateur, ou `TEAM_ID=… DEVICE_ID=… ./tools/device.sh` pour un iPhone connecté à Xcode avec le mode développeur. Les deux cibles utilisent l’équipe fournie à la compilation. Il faut une session Apple active, des profils pour l’application et son extension, et la capacité Push sur l’app. Une autre équipe peut nécessiter deux Bundle IDs disponibles et un nouvel appairage. Les identifiants sont définis dans ios/project.yml.

Sur le Mac, ouvrir Accès iPhone puis Accès distant. Sur le téléphone, toucher le micro du chat puis ouvrir le scanner. L’identité du téléphone est signée lors de la négociation WebRTC. Après établissement du canal, le Mac autorise la clé dérivée pour la passerelle du chat. La clé reste native dans le trousseau. Le Mac doit être disponible lors de cette première association. Les écritures du téléphone sont signées en Ed25519 avant leur transmission au journal. Le Mac vérifie la signature avec la clé publique de l’appareil associé. Le VPS conserve l’accès au contenu du journal. Une révocation effectuée depuis le Mac bloque localement le téléphone même hors connexion. Elle prend effet sur la passerelle après confirmation du serveur.

À la connexion, le téléphone reçoit les 100 derniers tours des fils partagés et les notes. Les lectures suivantes indiquent le dernier curseur connu. Le chat reste disponible via le VPS si le Mac dort. La voix et les workflows exigent le Mac. Le détail du badge montre la progression du journal. Les écrans Missions et Automatisations affichent au plus six exécutions et six règles du compagnon. Le suivi d’une exécution ouverte interroge le Mac toutes les deux secondes. Sur iPhone, actualiser manuellement après 75 interrogations ou si l’autorisation expire. En cas d’incertitude, vérifier la dernière exécution avant de relancer.

Les notifications APNs distantes et les activités verrouillées des vrais runs restent à raccorder. Les données locales déjà téléchargées ne sont pas effacées par la révocation à distance. Le journal transmet les propositions du modèle. Les modifications apportées ensuite au brouillon restent locales jusqu’à publication.

## Références Apple

[Stratégies d’arrière-plan](https://developer.apple.com/documentation/backgroundtasks/choosing-background-strategies-for-your-app) · [Inscription APNs](https://developer.apple.com/documentation/usernotifications/registering-your-app-with-apns) · [Activités en direct](https://developer.apple.com/documentation/activitykit/displaying-live-data-with-live-activities)

### Ajouter un MCP depuis le chat

Sur le Mac, dans Pénélope → Accès iPhone, cocher **Ajouter des MCP depuis l’iPhone** pour cet iPhone. **Autoriser les consultations** permet séparément de voir les serveurs prêts. Les réglages généraux peuvent rester désactivés.

Sur l’iPhone, ouvrir la prise puis **+**. Saisir l’URL HTTPS du service sans paramètres ni identifiants. **Analyser depuis le Mac** demande Face ID, tente la découverte MCP puis, si nécessaire, l’initialisation. Aucun outil n’est appelé pendant cette étape. Vérifier le domaine et la méthode annoncée avant de saisir un nouveau jeton Bearer ou des identifiants Basic. L’enregistrement demande une seconde validation Face ID. Le coffre du Mac conserve la valeur de l’en-tête Authorization.

Le droit limité ne permet ni la modification des serveurs existants, ni l’accès aux secrets existants, ni le lancement de processus. Utiliser les réglages du Mac pour OAuth, les en-têtes personnalisés et les commandes locales.

### Activité de la réponse

L’animation suit le tour en cours. Le Mac transmet une catégorie d’activité dans sa réponse de présence, sans texte de raisonnement ni arguments d’outil. Une étape plus courte que l’intervalle de consultation peut passer inaperçue. Sans indication plus précise, le chat conserve le libellé générique. Réduire les animations dans les réglages d’accessibilité désactive le mouvement.

Une réponse 503 de la passerelle laisse l’opération non confirmée. Le Mac renvoie la même
demande après 1, 2 et 4 secondes. Après ces tentatives, relancer l’inscription avec la même
identité. Une révocation reste en attente et reprend aussi au redémarrage. Seul le 204
confirme le changement. Un 409 impose de vérifier l’association avant tout remplacement.
