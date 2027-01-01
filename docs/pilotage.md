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
| Contrôle autorisé | Mac en ligne, accès iPhone actif et autorisation explicite dans Pénélope → Accès iPhone | Réglages et commandes via WebRTC |

Sur le Mac, l’autorisation de pilotage expire à l’arrêt de l’accès. Le processus Voix renouvelle un témoin local après un ping de signalisation réussi, toutes les quatre secondes. Le worker ignore un témoin vieux de onze secondes. Le Mac vérifie aussi l’autorisation à réception de chaque demande. La signalisation ne suffit pas à prouver que le canal WebRTC est utilisable. Le téléphone établit ce canal avant Face ID, avec dix secondes pour la connexion et vingt-deux secondes pour la requête complète. Une perte du contrôle ferme le panneau. Les modifications de réglages ne sont jamais rejouées.

## Commandes

La recherche et la saisie de / dans le chat donnent accès au catalogue. Les commandes sont interceptées avant la file de chat. Le pont du Mac traduit une liste fermée d’actions en RPC. Les paramètres de session ciblent le fil partagé déjà connu du Mac. Le mode vocal et les réglages distants partagent la liaison et restent exclusifs.

Le catalogue des commandes provient directement de la bibliothèque Rust `penelope-commands` du moteur. Chaque client interroge directement `https://openrouter.ai/api/v1/models` sans clé ni contenu du fil. Il conserve les modèles texte compatibles et leurs tarifs par million de tokens dans un cache local de l’application. Le catalogue est actualisé au bout d’une heure pendant l’utilisation, ou sur demande dans le sélecteur. Après un échec, le dernier catalogue valide reste accessible et une nouvelle tentative intervient après cinq minutes. Les prix de l’API publique OpenRouter sont indicatifs. La présence d’un modèle dans ce catalogue ne garantit pas son accès pour un compte donné.

Les réponses de consultation apparaissent au-dessus du champ de saisie. Un paramètre manquant laisse la commande dans le champ. Les actions sensibles affichent leur cible avant exécution. Les commandes ne partent pas au modèle. Un nom inconnu reste modifiable. Les alias français comme `/contexte`, `/statut` et `/titre` suivent les mêmes règles que leurs commandes d’origine.

Sur le Mac, dans **Accès iPhone**, coche **Autoriser les consultations** pour lire depuis l’iPhone appairé le contexte, le statut, la consommation, le budget, le mode et les heures silencieuses. Ce choix est conservé dans le trousseau pour cet iPhone. Face ID ouvre une session de lecture de dix minutes au maximum sur ce Mac après une consultation ou une décision. Les lectures ne prolongent pas la session. Le verrouillage et le passage en arrière-plan y mettent fin. Chaque décision exige toujours sa propre validation. Le Mac vérifie les commandes et filtre les données renvoyées. Les autres appels au moteur nécessitent **Autoriser les réglages de l’iPhone**. Un fil sans session Mac ne produit aucune statistique de contexte.

## Référence mobile et bureau

| Commandes | Comportement |
| --- | --- |
| `/new`, `/title` | Créer ou renommer un fil. Le titre est une métadonnée du compagnon, partagée si la synchronisation est disponible. Avec le contrôle du Mac, le client utilise le titre validé par le moteur. Sans autorisation, le titre de la session moteur reste inchangé. |
| `/sessions`, `/switch` | Rechercher les fils. Un nom unique ouvre directement le fil. Un identifiant `s_` doit correspondre à une session reliée au compagnon. |
| `/fork`, `/close`, `/purge`, `/compact`, `/rewind` | Confirmer l’action sur la session du Mac. La purge demande aussi de recopier `PURGER`. Ces opérations ne réécrivent pas le journal partagé. La copie reprend le contexte du moteur, sans recopier les anciens messages dans le fil. |
| `/export`, `/stop` | Consulter le contenu de la session ou interrompre le traitement sur le Mac. |
| `/model`, `/models` | Choisir le secours du fil. Le texte fourni filtre le catalogue, par exemple `/models deepseek`. |
| `/projet`, `/mode`, `/quiet` | Lire la valeur actuelle ou confirmer un changement. `/quiet off` désactive les heures silencieuses. |
| `/mission` | Lire l’état, arrêter avec `stop` ou proposer un objectif suivi de `--check` et de la commande de vérification. |
| `/budget`, `/usage`, `/context` | Consulter le plafond, les consommations ou le contexte. `/budget sessions` consulte les coûts. `/budget session 5` propose un plafond de cinq dollars. |
| `/audit`, `/appris`, `/pratique`, `/recall`, `/intentions` | Consulter la mémoire et les intentions. |
| `/note`, `/retiens`, `/mien` | Écrire dans le journal du jour avec le RPC `mem.note`, confirmer une mémorisation durable ou importer un document dont on est l’auteur (150 000 octets au maximum). |
| `/oublie`, `/forget`, `/dream` | Rechercher puis confirmer l’oubli d’un souvenir, sélectionner une session dont oublier les souvenirs ou confirmer la consolidation de la mémoire. |
| `/accueil`, `/help` | Ouvrir le parcours de personnalisation ou le catalogue de commandes. |
| `/mcp`, `/p`, `/logs` | Gérer les serveurs, préparer un prompt MCP avant envoi ou consulter les journaux d’un serveur avec `/logs mcp nom`. Sans serveur, `/logs` ouvre la rubrique Moteur. |
| `/skills`, `/skill` | Ouvrir la liste, afficher une skill par son nom ou confirmer sa restauration avec `/skill rollback nom`. |
| `/wf`, `/runs`, `/schedules` | Ouvrir les workflows, les missions ou les automatisations. |
| `/run`, `/resume` | Confirmer le lancement d’un workflow avec ses paramètres ou la reprise d’une exécution. |
| `/approvals`, `/policies` | Examiner les décisions en attente ou lire les règles d’autorisation. |
| `/status`, `/doctor`, `/config` | Consulter l’état, le diagnostic ou les réglages. |
| `/restart`, `/upgrade` | Confirmer le redémarrage ou vérifier la version. Les options `install` et `rollback` demandent confirmation et peuvent redémarrer le moteur. |
| `/secret`, `/secrets` | Utiliser le gestionnaire de secrets. `/secret rm nom` prépare une suppression. Saisir les valeurs dans le formulaire dédié, jamais dans le chat. |
| `/home` | Le choix du sujet d’accueil reste propre à Telegram. |

## Pièces jointes et outils du chat

Le bouton **+** ouvre la caméra, le sélecteur de photos et vidéos, les fichiers ou les notes. Le sélecteur système ne transmet que la sélection. La caméra demande son autorisation à la première utilisation. Le brouillon conserve une pièce jointe en mémoire, jusqu’à 25 Mo. La croix la retire avant envoi.

Sur le Mac, activer **Autoriser le dépôt de fichiers** dans Pénélope → Accès iPhone pour l’iPhone associé. Face ID valide chaque nouveau transfert. Le dépôt reste indépendant des réglages et des consultations. Le fichier circule entre les deux applications via WebRTC et le Mac le conserve sous `~/Library/Application Support/PenelopeSync/attachments/<fil>`. La limite est de 512 Mio par fil. Supprimer une conversation ne supprime pas les fichiers déposés. Les transferts incomplets de plus d’une heure sont nettoyés au prochain dépôt du fil.

Le Mac doit être actif à l’envoi. Le journal partagé contient le nom et la référence du fichier, ainsi que la conversation, y compris les réponses susceptibles de citer ses extraits. Le VPS n’a pas le fichier original. Le worker Mac appelle `penelope-inspect`, installé par `tools/macos.sh` ou séparément par `tools/inspect.sh`. Le traitement extrait au plus 18 000 octets de texte, jusqu’à 20 pages PDF avec OCR des quatre premières si nécessaire. Pour une photo, Vision fournit le texte détecté et des indices de classification. Pour une vidéo, l’analyse porte sur quatre images sans la bande sonore.

**MCP** affiche les serveurs prêts et ceux en veille dont les outils restent disponibles à la demande. Sur iPhone, ouvrir MCP utilise la session de lecture. Sur Mac, elle est aussi actualisée toutes les trente secondes.

Sous les nouvelles réponses, toucher la durée et le total de tokens pour consulter le détail. Les tokens en cache font partie de l’entrée. La durée inclut les outils et exclut l’attente de synchronisation. Seule la durée est affichée si le moteur ne fournit pas les compteurs du tour.

## Approbations sur iPhone

Dans **Pénélope → Accès iPhone** sur le Mac, activer **Approbations avec Face ID**. Les réglages, les consultations et le dépôt restent indépendants.

Quand le Mac est disponible, la sonde de présence actualise le nombre de demandes actives des fils associés. **Voir** au-dessus du message ou `/approvals` ouvre les cartes de tous ces fils, y compris celles apparues après une première décision. Une carte dans l’historique peut déjà être expirée. Seul le moteur connaît son état actuel.

La consultation des cartes utilise la session de lecture. Chaque confirmation exige Face ID. Le Mac vérifie à nouveau la session, la demande et les choix permis avant de transmettre la décision au moteur. Après une coupure, actualiser la liste pour vérifier le résultat. Aucune décision n’est rejouée automatiquement.
