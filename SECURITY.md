# Signaler un problème de sécurité

Utiliser le [signalement privé de GitHub](https://github.com/edouard-claude/penelope-ui/security/advisories/new). Indiquer le commit, la plateforme, les conditions de reproduction et l’impact constaté. Employer un compte de test et retirer les données personnelles.

Ne jamais joindre de fichier de trousseau, jeton RPC, QR code d’association, clé APNs, certificat privé ou export de conversation. En cas d’exposition, révoquer l’accès concerné et remplacer le secret.

## Périmètre

Les composants Rust et les ponts Apple sont maintenus sur la branche `main`. Les services déployés, l’hébergement du relais et les fournisseurs d’inférence sont administrés séparément.

Le pilotage distant peut modifier les réglages du Mac. N’autoriser qu’un téléphone de confiance. La révocation n’efface pas les données déjà téléchargées. Le mode de secours peut transmettre l’historique et les notes partagées à un fournisseur tiers.

Le moteur valide les blocs et les arguments avant affichage. Le client ne lance plus les anciens scripts Rhai. Le chargement volontaire du fond OpenStreetMap communique la zone visible et l’adresse IP du client au fournisseur de tuiles.
