# Pilotage du compagnon

Le badge indique le moteur disponible. La source de chaque réponse indique qui a réellement pris ce tour. Les données de présence ne sont pas restaurées depuis la sauvegarde de l’interface.

Le sélecteur de secours est propre au fil. Les deux clients partagent le choix dans la projection `ui-fallback-v1`. Chaque envoi conserve le modèle choisi au moment de sa mise en file. Le Mac reste prioritaire, même avec un modèle personnalisé. Le VPS attend le délai de grâce avant de réclamer le tour. Le journal conserve une seule prise. Une réponse incertaine ne provoque pas de deuxième appel. Le secours voit les notes partagées et l’historique du fil, sans les outils du Mac.

## Présence et disponibilité

À chaque actualisation, la passerelle interroge les deux workers par NATS, hors JetStream. Chaque certificat ne peut publier que sa propre réponse. Le délai de sondage est de 1,2 seconde. Une réponse est ignorée si la dernière lecture du journal remonte à plus de 12 secondes.

| État | Condition | Actions iOS |
|---|---|---|
| Hors ligne | Pas de réponse exploitable | Aucune commande Mac |
| VPS actif | Seul le VPS répond | Chat, notes partagées, choix du secours |
| Reprise | Mac en retard ou tour VPS en cours | Attente du rattrapage avant contrôle |
| Mac en ligne | Journal rattrapé et services locaux disponibles | Chat local prioritaire |
| Contrôle autorisé | Mac en ligne, accès iPhone actif et autorisation explicite dans Pénélope Voix | Réglages et commandes via WebRTC |

Sur le Mac, l’autorisation de pilotage expire à l’arrêt de l’accès. Le processus Voix renouvelle un témoin local après un ping de signalisation réussi, toutes les quatre secondes. Le worker ignore un témoin vieux de onze secondes. Le Mac vérifie aussi l’autorisation à réception de chaque demande. La signalisation ne suffit pas à prouver que le canal WebRTC est utilisable. Le téléphone établit ce canal avant Face ID, avec dix secondes pour la connexion et vingt-deux secondes pour la requête complète. Une perte du contrôle ferme le panneau. Les modifications de réglages ne sont jamais rejouées.

## Commandes

La recherche et la saisie de / dans le chat donnent accès au catalogue. Les commandes sont interceptées avant la file de chat. Le pont du Mac traduit une liste fermée d’actions en RPC. Les paramètres de session ciblent le fil partagé déjà connu du Mac. Le mode vocal et les réglages distants partagent la liaison et restent exclusifs.

Seules les commandes de Pénélope sont régénérées avec `python3 tools/catalog.py`. Chaque client interroge directement `https://openrouter.ai/api/v1/models` sans clé ni contenu du fil. Il conserve les modèles texte compatibles et leurs tarifs par million de tokens dans un cache local de l’application. Le catalogue est actualisé au bout d’une heure pendant l’utilisation, ou sur demande dans le sélecteur. Après un échec, le dernier catalogue valide reste accessible et une nouvelle tentative intervient après cinq minutes. Les prix de l’API publique OpenRouter sont indicatifs. La présence d’un modèle dans ce catalogue ne garantit pas son accès pour un compte donné.

`/retiens` écrit un souvenir et `/forget` oublie les souvenirs d’une session après confirmation. `/mien` importe un document dont on confirme être l’auteur, dans la limite de 150 000 octets. `/p` prépare un brouillon à partir d’un prompt MCP. La commande `/home` reste spécifique aux sujets Telegram.

/dream fournit un aperçu, /upgrade vérifie la version, /logs consulte les serveurs MCP. /accueil déroule la personnalisation avec validation finale. /export affiche le contenu de session. Les commandes de session ne réécrivent pas le journal partagé. La parité avec les parcours Telegram est partielle.
