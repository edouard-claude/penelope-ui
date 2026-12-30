# Correspondance entre le moteur et l’interface

Inventaire statique produit par `python3 tools/coverage.py`. Les entrées indiquent où chercher chaque fonction. Elles ne garantissent ni la couverture de chaque paramètre ni un test sur appareil. Les contrôles distants exigent un Mac associé, joignable et autorisé.

| Méthode | Accès |
| --- | --- |
| `status` | Réglages › Moteur |
| `doctor` | Moteur › Diagnostic du Mac |
| `shutdown` | Moteur › Arrêter le moteur (desktop) |
| `restart` | Commande /restart |
| `paths` | Moteur › Emplacements du Mac (desktop) |
| `chat.send` | Chat via la sync et le CLI du Mac |
| `chat.stream` | Flux du CLI. Le chat partagé affiche les états puis la réponse. |
| `chat.stop` | Conversation › Arrêter les traitements du fil |
| `hooks.list` | Réglages › Hooks |
| `hooks.show` | Hooks › Détails du hook |
| `hooks.test` | Hooks › Exécuter un test du hook (desktop) |
| `hooks.edit` | Réglages › Hooks |
| `mission.start` | Commande /mission |
| `mission.status` | Commande /mission ou contexte du fil |
| `mission.stop` | Commande /mission stop |
| `session.list` | Moteur › Sessions du Mac |
| `session.new` | Création différée par la sync au premier envoi |
| `session.switch` | Conversation › Utiliser ce fil dans le terminal |
| `session.close` | Commande /close |
| `session.title` | Commande /title |
| `session.fork` | Commande /fork |
| `session.rewind` | Commande /rewind |
| `session.compact` | À vérifier |
| `session.export` | Commande /export |
| `session.purge` | Commande /purge |
| `session.purge_preview` | Conversation › Estimer la purge du fil |
| `session.model` | Conversation › Modèle du fil |
| `session.mode` | Commande /mode |
| `session.project` | Commande /projet |
| `session.budget` | Commande /budget |
| `config.get` | Réglages › Configuration |
| `config.set` | Réglages › Configuration |
| `config.status` | Moteur › État de la configuration |
| `config.reload` | Réglages › Configuration |
| `secret.set` | Réglages › Secrets |
| `secret.list` | Réglages › Secrets |
| `secret.rm` | Réglages › Secrets |
| `secret.backend` | Réglages › Secrets |
| `model.list` | Réglages › Modèles |
| `model.set` | Réglages › Modèles |
| `model.route_test` | Modèles › Simuler le routage |
| `model.unset` | Modèles › Rétablir le rôle par défaut |
| `model.profile` | Modèles › Activer un profil |
| `model.auth` | Modèles › État de la connexion Codex |
| `mcp.list` | Réglages › Serveurs MCP |
| `mcp.show` | Réglages › Serveurs MCP |
| `mcp.add` | Réglages › Serveurs MCP |
| `mcp.edit` | Réglages › Serveurs MCP |
| `mcp.rm` | Réglages › Serveurs MCP |
| `mcp.enable` | Réglages › Serveurs MCP |
| `mcp.disable` | Réglages › Serveurs MCP |
| `mcp.restart` | Réglages › Serveurs MCP |
| `mcp.test` | Réglages › Serveurs MCP |
| `mcp.auth` | Réglages › Serveurs MCP |
| `mcp.logs` | Commande /logs |
| `skill.list` | Réglages › Skills |
| `skill.show` | Skills › Détails d’une skill |
| `skill.rollback` | Skills ou /skill rollback |
| `skill.reload` | Réglages › Skills |
| `skill.install` | Skills › Installer une skill (desktop) |
| `wf.list` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.show` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.validate` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.run` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.runs` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.trace` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.control` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.worktrees` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.plan.show` | Retiré de la surface V2 pendant la transition du compagnon |
| `wf.plan.go` | Retiré de la surface V2 pendant la transition du compagnon |
| `schedule.list` | Automatisations › Planifications du Mac |
| `schedule.add` | Retiré de la surface V2 pendant la transition du compagnon |
| `schedule.rm` | Automatisations › Supprimer la planification |
| `schedule.pause` | Automatisations › Mettre en pause |
| `schedule.resume` | Automatisations › Reprendre la planification |
| `schedule.run_now` | Automatisations › Exécuter maintenant |
| `schedule.move` | Automatisations › Rediriger vers le propriétaire |
| `approvals` | Missions › Demandes à valider |
| `approve` | Commande /approvals |
| `deny` | Commande /approvals |
| `policies` | Missions › Autorisations permanentes |
| `policy.revoke` | Missions › Révoquer une autorisation |
| `quiet` | Commande /quiet |
| `mem.search` | Mémoire › Rechercher un souvenir |
| `mem.show` | À vérifier |
| `mem.history` | Mémoire › Historique d’une note |
| `mem.restore` | Mémoire › Restaurer une version |
| `mem.reindex` | Mémoire › Réindexer la mémoire |
| `mem.note` | Commande /note › Journal du jour |
| `mem.remember` | Commande /retiens |
| `mem.forget_session` | Commande /forget avec confirmation |
| `mem.document` | Commande /mien avec confirmation de l’auteur |
| `mcp.prompt` | Commande /p › Préparer un brouillon |
| `mcp.prompts` | Commande /p › Choisir un serveur |
| `approval.decide` | Carte d’approbation ou /approvals |
| `mem.forget` | Commande /oublie |
| `mem.candidates` | Mémoire › Souvenirs proposés |
| `mem.split` | Mémoire › Proposer de scinder un souvenir |
| `mem.dream` | À vérifier |
| `mem.learned` | Commande /appris |
| `mem.signals` | Mémoire › Signaux d’un souvenir |
| `mem.audit` | À vérifier |
| `mem.retry_rejected` | Mémoire › Retraiter les entrées rejetées |
| `mem.reclaim` | Mémoire › Examiner les doublons |
| `mem.diff` | Mémoire › Changements de mémoire |
| `intent.list` | Missions › Intentions en attente |
| `intent.cancel` | Missions › Annuler une intention |
| `vault.sync` | Vault de notes › Synchroniser le coffre |
| `vault.check` | Réglages › Vault de notes |
| `vault.lint` | Vault de notes › Vérifier les liens |
| `onboard.next` | Configuration › Personnaliser Pénélope |
| `onboard.answer` | Configuration › Personnaliser Pénélope › Suivant |
| `onboard.write` | Configuration › Personnaliser Pénélope › Enregistrer |
| `import.hermes` | Moteur › Aperçu de l’import Hermes (desktop) |
| `export` | Conversation › Exporter le fil sur le Mac |
| `backup` | Moteur › Créer une sauvegarde locale (desktop) |
| `restore` | Restauration hors ligne avec le daemon arrêté |
| `audit.verify` | Moteur › Vérifier le journal d’audit |
| `audit.show` | Conversation › Détail du dernier tour (desktop) |
| `history.verify` | Moteur › Vérifier l’historique |
| `history.reindex` | Moteur › Réindexer l’historique (desktop) |
| `store.rebuild` | Moteur › Reconstruire les vues du journal (desktop) |
| `usage` | Réglages › Consommation |
| `context` | Conversation › Contexte du fil |
| `tail` | Flux continu du terminal uniquement |
| `eval.run` | Exécution dans le dépôt source uniquement |
| `upgrade` | Commande /upgrade |
| `metrics` | Moteur › Métriques du moteur |
| `jobs` | Missions › Tâches du Mac |
