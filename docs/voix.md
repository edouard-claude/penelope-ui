# Dialogue vocal V2

Le micro démarre sur demande. Le Mac exécute le tour dans le fil choisi, via le même
profil V2, la même file et la même mémoire que le texte. Un appareil vocal par profil.
La voix ne prouve aucune identité. Les appels d’outil automatiques deviennent des
demandes d’approbation, y compris après reprise. Les refus restent des refus.

## Utilisation

Lancer le daemon local avec son profil V2 marqué. Définir `PENELOPE_V2_HOME` pour
l’application Mac et son auxiliaire Voix. Le compagnon texte doit utiliser la même
racine (`PENELOPE_HOME` côté compagnon). Dans le terminal vocal, retirer cette dernière
variable et préciser `--home`. Valider le profil et les modèles avant le premier appel.
Les deux dépôts sont voisins ou le constructeur reçoit `PENELOPE_SOURCE`.

Sur Mac, cliquer sur le micro du fil puis sur **Parler sur ce Mac**. Autoriser le micro.
Sur iPhone, ouvrir **Voix** dans le fil, choisir l’appel associé ou coller le code
Wi-Fi éphémère. Le Mac garde son micro fermé pendant le relais. L’accès iPhone peut
être lancé sans capture. Après déconnexion, changement de route ou appel système,
relancer explicitement. Arrêter avant verrouillage. Fermer la fiche iOS peut laisser
l’appel actif, utiliser **Arrêter**.

Pour le Web local, exécuter
`penelope --home "$PENELOPE_V2_HOME" voice --web http://localhost:8080`
avec l’origine exacte du site. Ouvrir Voix, saisir le code unique valable deux
minutes et cliquer sur **Parler**. WebSocket sur 127.0.0.1, hôte et origine vérifiés.
Le navigateur doit accepter Web Audio à 16 kHz, AudioWorklet et le micro.
Un changement de fil, la fermeture du volet ou un onglet masqué coupe la liaison.
Le client Web distant n’ouvre aucun pont vers le Mac.

**Couper le micro** arrête la capture. **Couper le son** purge la lecture et garde le
texte. **Interrompre** abandonne aussi le flux de génération. « Tais-toi » ne lance
aucun tour d’agent. « Lance une mission, analyser Noula » propose un brouillon
dans Missions pendant cinq minutes, jusqu’au prochain message. Vérifier l’objectif,
ajouter soi-même la commande de contrôle et confirmer. « Arrête la mission » renvoie
à la carte du fil, où l’arrêt vérifie l’identité de mission. Une interruption ne
révoque aucun effet transmis et ne suspend pas l’autonomie.

## Traitement

Les rôles de dialogue, de transcription et de synthèse restent interchangeables.
Le dialogue exige `local_only` ou `offline`. Les serveurs compatibles OpenAI
doivent écouter sur IP de boucle locale. Voir `docs/install-headless.md` du cœur.
L’admission du dialogue et le créneau audio séparé utilisent les seuils configurés.
Ils ne garantissent pas la préemption d’un GPU déjà occupé. Le serveur de modèles
gère sa propre résidence mémoire. Fermer le client ne décharge pas ses poids.

AVFoundation convertit hors du callback, avec quatre emplacements préalloués.
Le Web utilise huit crédits de capture. Le VAD Rust traite des trames de 20 ms
en PCM16 LE, 16 kHz mono pour Whisper. Seuil RMS 650, quatre trames fortes,
préroulage inclus dans les 240 dernières ms, seuil de sortie réduit de moitié.
Une pause de 500 ms termine le segment. La limite de 30 s inclut les marges.
Une hypothèse incomplète attend 1,6 s de plus. Les finales seules rejoignent le fil.
Les pauses et corrections sont heuristiques. Les préfixes sont retranscrits
toutes les 800 ms de parole sur les dix premières secondes, une requête à la fois.
Mettre `partial_ms = 0` sur machine chargée. Whisper Small MLX utilise
`/audio/transcriptions` par requête multipart. Voxtral 4B TTS 4 bits renvoie un
WAV entier par segment sur `/audio/speech`. Aucun streaming natif revendiqué.
La langue vient de `owner.language`, la voix de `voice.tts_voice`, le débit du
lecteur de `speed_percent`. Vérifier la disponibilité locale du processeur Whisper.

Le texte diffusé par `chat.stream` alimente la synthèse dès une phrase complète.
Les contenus techniques sont filtrés de façon déterministe. Le texte complet reste
dans l’historique. Une hypothèse orale déjà jouée ne peut être corrigée rétroactivement.
Le délai maximal est de 20 s par appel audio et 180 s par réponse. Une coupure
abandonne la requête, ferme le flux RPC et invalide les générations antérieures.
Le serveur peut finir son calcul. La protection d’écho associe le traitement vocal
natif ou Web et une comparaison avec huit segments récents sur 45 s. Elle peut
rejeter une répétition volontaire. Préférer le casque en milieu réverbérant.

## Protocole et conservation

Le client natif utilise `voice --stdio --duplex`. Trames de longueur u32 big-endian,
type inclus. Q sollicite le fil U, limité à ui-main ou ui-UUID. Sur Web, U vient
directement après la poignée de main. R, I, Z annoncent disponibilité, session et
débit. P transporte le PCM montant, M et O activent micro et lecture, C interrompt,
A acquitte une fin de segment pour la génération u64. En descente G encapsule
génération u64 big-endian et sous-type. S coupe, T transcrit, P et F remplacent
l’hypothèse, B et K signalent génération et premier token, W livre le WAV, Y l’aperçu,
H le repli, E ou L l’erreur et D la fin. Les files ordonnées sont bornées, le surplus
est abandonné ou la session fermée. Une reconnexion crée un décodeur vierge.

Le journal distingue la provenance vocale. La file conserve le moteur et le tour.
`voice.progress` associe compteurs et temps relatifs depuis la détection, sans son
ni hypothèse. Un acquittement signifie fin de lecture signalée, sans preuve d’écoute.
Le profil ne conserve pas le PCM. Vérifier les réglages de traces des serveurs
locaux. Les règles des notes Telegram figurent dans le guide du cœur.

## Appairage Wi-Fi et 5G

Installer le service indépendant [penelope-relay](https://github.com/edouard-claude/penelope-relay) sur un VPS avec une IPv4 publique et un domaine. Les sources du serveur ne sont pas incluses ici. La construction des deux clients récupère la version 159.0.0 du framework WebRTC et vérifie son empreinte.

Sur le Mac, ouvrir **Accès iPhone → Accès distant**, saisir le domaine et le jeton d’administration, puis afficher le QR code. Sur l’iPhone, ouvrir **Chat → Voix → Scanner le QR du Mac** et vérifier le domaine. Comparer les six chiffres affichés sur les deux appareils. Confirmer sur le Mac uniquement s’ils correspondent. Sinon, arrêter et générer un nouveau QR. Seul ce téléphone pourra se reconnecter. Pour migrer une association antérieure aux QR v2, mettre à jour les deux applications, révoquer l’iPhone sur le Mac puis oublier le Mac sur l’iPhone et recommencer l’association. Le trousseau local conserve les clés. **Révoquer l’iPhone** coupe immédiatement l’accès au Mac. Une révocation en attente bloque toute nouvelle association. Voix réessaie tant que l’application est ouverte et reprend au lancement suivant. L’accès à la passerelle peut subsister jusqu’à la confirmation distante. **Oublier ce Mac** sur le téléphone efface son association locale.

L’accès associé se relance avec l’interface Mac. L’icône iPhone de la barre supérieure de Pénélope ouvre les autorisations dans le même menu que le P de Pénélope dans la barre des menus macOS. Un clic ailleurs ferme le menu et conserve la liaison WebRTC avec le téléphone associé. **Suspendre l’accès iPhone** coupe la liaison. Les autorisations sont conservées dans le trousseau pour cet appareil, sauf les réglages temporaires. **Quitter le module d’accès** arrête la liaison jusqu’à la prochaine ouverture. **Révoquer l’iPhone** efface ses autorisations. Garder le Mac éveillé et le daemon actif.

Pour `/context`, activer **Autoriser les consultations** sur le Mac et valider la lecture avec Face ID sur l’iPhone. Les réglages d’administration peuvent rester désactivés. « Mac actif » désigne le traitement du chat. La liaison de consultation peut être interrompue indépendamment du journal partagé.

Autoriser la voix sur le Mac. Chaque nouvel appel associé demande une authentification
biométrique sur l’iPhone. Le relais Wi-Fi direct utilise une clé TLS-PSK éphémère
pour une connexion sur TCP 48725. Garder le code privé, y compris dans le
presse-papiers. L’écoute réseau s’arrête après appairage.

## Vérification

`python3 tools/voice-test/check.py` exerce le transport local, le CLI et des doublures
HTTP et RPC. `node tools/voice-test/web.mjs` simule les périphériques du navigateur.
Sur appareil, contrôler l’indicateur micro, l’écho, la coupure en milieu de réponse,
le casque, la perte de réseau, le refus de permission et la reprise manuelle.
Aucune garantie de capture en arrière-plan ou écran verrouillé.
