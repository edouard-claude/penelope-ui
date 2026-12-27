# Organiser Pénélope autour des conversations

Le point de départ est la fréquence déclarée par le propriétaire. Neuf ouvertures sur dix servent à discuter. Cette proportion est une hypothèse de conception, sans mesure d’usage. Sur Mac, la barre latérale et les onglets permettent de travailler sur plusieurs conversations. Sur iPhone, trois destinations fixes permettent de discuter, de suivre le travail et de retrouver les outils.

[Suggestions de commandes](ios-commandes.png) · [Atelier sur iPhone](ios-atelier.png)

## Emplacement des actions

| Besoin | Mac | iPhone |
| --- | --- | --- |
| Retrouver un fil ou une commande | Barre de gauche et ⌘ K | Menu gauche puis Rechercher ou agir |
| Reprendre un fil | Onglet ou historique | Historique |
| Renommer ou supprimer localement | Clic droit ou bouton … | Appui long ou bouton … |
| Utiliser une commande | / puis début du nom | Même saisie, sélection tactile |
| Voir une note liée au fil | Inspecteur si le fil contient des notes | Bouton @ de l’en-tête si le fil contient des notes |
| Choisir le moteur local | Modèles du Mac sous le message | Réglages puis Piloter le Mac puis Modèles |
| Choisir le secours | Moteur actif sous le message | Même sélecteur |
| Suivre une exécution ou une approbation | Missions | Missions |
| Concevoir un workflow ou un widget | Déplier Atelier | Onglet Atelier |
| Planifier, suspendre ou reprendre un travail | Atelier puis Automatisations | Même hiérarchie |
| Gérer les souvenirs et les notes | Atelier puis Mémoire | Même hiérarchie |
| Gérer les MCP, skills, secrets et hooks | Réglages ou ⌘ , | Réglages puis Piloter le Mac |

La suppression locale retire le fil de la liste de cet appareil. Le journal synchronisé et l’historique du moteur ont une durée de vie indépendante. Les commandes du Mac ne sont disponibles depuis l’iPhone qu’après autorisation. Le panneau du modèle de secours conserve le dernier catalogue OpenRouter valide.

## Méthode et validation

Les [principes Apple](https://developer.apple.com/design/human-interface-guidelines/design-principles/) et la [divulgation progressive](https://www.nngroup.com/articles/progressive-disclosure/) guident la hiérarchie. On garde les actions quotidiennes visibles et on ouvre les détails à la demande. Les [travaux de Sears et Shneiderman](https://drum.lib.umd.edu/items/456aaf07-ad36-43a1-8f6d-99bf80dfce2f) motivent le classement par fréquence. Les [captures de Claude sur iPhone](https://www.01net.it/come-accedere-a-claude-lassistente-ai-di-anthropic-con-lapp-per-iphone/) servent de comparaison historique.

[Atomic Design](https://atomicdesign.bradfrost.com/outline/) fournit la méthode de composition. Une icône, un bouton ou un champ constitue un atome. Le champ avec ses suggestions constitue une molécule. Le compositeur et l’inspecteur assemblent ces éléments. Les gabarits répartissent les blocs selon la largeur. Les pages les lient aux données du fil et du Mac. La liste des actions est commune à la recherche et aux rubriques. Le contrat de chaque action est contrôlé sur le Mac.

Sur iPhone, la barre du bas suit les [règles Apple pour les onglets](https://developer.apple.com/design/human-interface-guidelines/tab-bars). Le bouton … rend les actions d’un [menu contextuel](https://developer.apple.com/design/human-interface-guidelines/context-menus) accessibles sans connaître le geste. Le [guide clavier UIKit](https://developer.apple.com/documentation/uikit/adjusting-your-layout-with-keyboard-layout-guide) pilote la hauteur de la zone de chat. Le lancement système est statique. La pulsation commence au chargement de la vue et respecte Réduire les animations.

Le [relevé du moteur](moteur.md) indique les entrées disponibles et les exceptions. Les tests automatiques vérifient les parcours techniques. Pour valider la compréhension, faire un test d’arborescence sans icônes puis faire retrouver un fil, une note, une autorisation MCP et une planification. Mesurer le premier choix, les retours en arrière et le succès sans aide. Aucun test utilisateur de ce type n’a encore été réalisé.
