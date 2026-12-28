# Dialogue vocal sur Mac et iPhone

Le dialogue agit dans la session courante du daemon. Il peut déclencher de vraies actions, y compris quand l’iPhone est verrouillé. La voix ne vérifie pas l’identité de la personne qui parle. Utiliser un casque et arrêter la session avant de laisser l’appareil sans surveillance. Les demandes d’autorisation restent dans le circuit habituel de Pénélope.

## Appairage Wi-Fi et 5G

Installer le service indépendant [penelope-relay](https://github.com/edouard-claude/penelope-relay) sur un VPS avec une IPv4 publique et un domaine. Les sources du serveur ne sont pas incluses ici. La construction des deux clients récupère la version 159.0.0 du framework WebRTC et vérifie son empreinte.

Sur le Mac, ouvrir **Accès iPhone → Accès distant**, saisir le domaine et le jeton d’administration, puis afficher le QR code. Sur l’iPhone, ouvrir **Chat → Voix → Scanner le QR du Mac** et vérifier le domaine. Comparer les six chiffres affichés sur les deux appareils. Confirmer sur le Mac uniquement s’ils correspondent. Sinon, arrêter et générer un nouveau QR. Seul ce téléphone pourra se reconnecter. Pour migrer une association antérieure aux QR v2, mettre à jour les deux applications, révoquer l’iPhone sur le Mac puis oublier le Mac sur l’iPhone et recommencer l’association. Le trousseau local conserve les clés. **Révoquer l’iPhone** coupe immédiatement l’accès au Mac. Une révocation en attente bloque toute nouvelle association. Voix réessaie tant que l’application est ouverte et reprend au lancement suivant. L’accès à la passerelle peut subsister jusqu’à la confirmation distante. **Oublier ce Mac** sur le téléphone efface son association locale.

L’accès associé se relance avec l’interface Mac. L’icône iPhone de la barre supérieure de Pénélope ouvre les autorisations dans le même menu que le P de Pénélope dans la barre des menus macOS. Un clic ailleurs ferme le menu et conserve la liaison WebRTC avec le téléphone associé. **Suspendre l’accès iPhone** coupe la liaison. Les autorisations sont conservées dans le trousseau pour cet appareil, sauf les réglages temporaires. **Quitter le module d’accès** arrête la liaison jusqu’à la prochaine ouverture. **Révoquer l’iPhone** efface ses autorisations. Garder le Mac éveillé et le daemon actif.

Pour `/context`, activer **Autoriser les consultations** sur le Mac et valider la lecture avec Face ID sur l’iPhone. Les réglages d’administration peuvent rester désactivés. « Mac actif » désigne le traitement du chat. La liaison de consultation peut être interrompue indépendamment du journal partagé.

La voix est désactivée par défaut. Après association, cocher **Autoriser la voix** sur le Mac puis toucher **Parler à Pénélope** sur l’iPhone. Chaque nouvel appel exige Face ID ou Touch ID. Une reconnexion de ce même appel ne déclenche pas de second défi. Décoche la case sur le Mac pour arrêter le moteur de l’appel distant. Aucun micro ne s’ouvre au lancement automatique du Mac. Lors d’un changement de réseau, le client rétablit le canal sans demander de nouveau QR. Une phrase en cours peut être perdue. L’audio hors connexion est abandonné et le micro est coupé si la reconnexion échoue. Le serveur prend en charge TURN UDP sur IPv4. La voix utilise le fil ui-main sur une installation configurée avec PenelopeSync. Les consultations du Mac utilisent le canal WebRTC de réglages. Les échanges du chat partagé passent par la passerelle HTTPS séparée.

Le script `tools/relay-test/check.sh` utilise le relais et le moteur voisins. Les variables PENELOPE_RELAY et PENELOPE_SOURCE permettent de définir d’autres chemins.

## Démarrage local

1. Sur le Mac, préparer le même profil que pour `penelope voice`, avec le daemon lancé et les modèles de transcription et de synthèse accessibles en boucle locale. Vérifier les chemins via `penelope paths`. Le modèle conversationnel dépend de la configuration du daemon. Les clients natifs utilisent AVFoundation pour la capture et la lecture.
2. Placer les deux dépôts côte à côte, ou définir `PENELOPE_SOURCE` vers la racine du moteur. Construire avec `./tools/macos.sh`, puis lancer `open target/Penelope.app`. Dans la barre supérieure, choisir l’icône iPhone puis **Parler sur ce Mac**. Autoriser le micro.
3. Pour utiliser le téléphone, arrêter la session locale. Sur le Mac, choisir **Accès iPhone** puis **Autoriser un appel Wi-Fi sans serveur** et copier le code. Installer l’app iOS signée depuis Xcode. Les deux appareils doivent partager le Wi-Fi avec résolution .local et accès au port TCP 48725. Dans **Chat → Voix**, coller le code du Mac et démarrer. Autoriser l’accès réseau et le micro. Le Mac reste allumé et traite le flux. Son micro reste coupé.
4. Attendre « À l’écoute » avant de verrouiller l’iPhone. Parler pendant une réponse arrête sa lecture et commence une nouvelle prise. Une pause de 500 ms termine la prise. Au-delà de 30 secondes continues, elle est ignorée. Interrompre une réponse ne revient pas sur un effet déjà produit.
5. Fermer la fiche Voix laisse le dialogue actif. **Arrêter** sur l’un des deux appareils le coupe. La commande de pause système est aussi reliée à l’arrêt sur iOS. Après une perte réseau, un changement de configuration audio ou un appel téléphonique, relancer manuellement si la session s’est terminée.

## Transport et confidentialité

Le relais Wi-Fi temporaire écoute uniquement après une demande sur le Mac. La clé aléatoire de 256 bits est valable pour une connexion TLS-PSK pendant deux minutes. Le code donne accès à l’agent et doit rester privé. Le bouton de copie utilise le presse-papiers système, potentiellement synchronisé via Continuité. Le relais ferme son écoute après appairage. Il n’expose ni les secrets des fournisseurs ni la socket RPC. Le téléphone transmet le flux micro continu au Mac. Le client vocal n’écrit aucun fichier audio. Le daemon conserve sa politique habituelle d’historique.

Le CLI embarqué accepte `voice --stdio`. Entrée PCM s16le mono 16 kHz. En sortie, chaque paquet commence par une longueur big-endian sur quatre octets, type inclus, puis un octet ASCII et les données. R indique que le moteur est prêt, S interrompt la lecture et vide la file, T indique le traitement, W transporte un WAV, D clôt la génération, E signale un échec et L une prise trop longue. La détection, la transcription, l’appel de conversation et la synthèse restent dans le moteur Rust.

## Vérification

Après compilation, lancer `python3 tools/voice-test/check.py`. Le test utilise une clé incorrecte, puis une clé valide, le vrai CLI et des doublures locales de transcription, RPC et synthèse. Il ne sollicite aucun micro.

Sur iPhone physique, vérifier le haut-parleur et le casque, l’interruption au milieu d’une réponse longue, deux tours après verrouillage, l’arrêt depuis le système, la perte du Wi-Fi et l’extinction de l’indicateur micro. La session repose sur [AVAudioSession playAndRecord](https://developer.apple.com/documentation/avfaudio/avaudiosession/category-swift.struct/playandrecord) avec le mode d’arrière-plan audio.
