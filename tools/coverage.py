"""Compare les méthodes RPC du moteur aux points d'entrée du client."""
import re
from pathlib import Path

root = Path(__file__).resolve().parents[1]
src = root.parent / 'penelope/crates/penelope-companion/src'
api = (root.parent / 'penelope/crates/penelope-kernel/src/api.rs').read_text()
methods = re.findall(r'pub const \w+: &str = "([^"]+)"', api.split('pub mod method {')[1].split('\n}')[0])
registry = (src/'tools.rs').read_text()
groups = {}
for group, entries in re.findall(r'"([^"]+)"\s*=>\s*\[(.*?)\],', registry.split('tools! {')[1].split('\n}')[0], re.S):
    for title, method in re.findall(r'\(\s*"([^"]+)",\s*"([^"]+)"', entries):
        groups[method] = f'{group} › {title}'
local = set(re.findall(r'"([\w.]+)"', registry.split('pub fn desktop_only')[1].split('pub fn prepare')[0]))
settings = '\n'.join(p.read_text() for p in [src/'settings/mod.rs',src/'settings/forms.rs',src/'settings/mcp.rs',src/'settings/models.rs'])
dispatch = (src/'settings/dispatch.rs').read_text()
commands = set(re.findall(r'\bc\(\s*"([^"]+)"', (src.parent.parent/'penelope-commands/src/lib.rs').read_text()))
special = {
    'session.compact':'Commande /compact',
    'mem.show':'Commande /pratique',
    'mem.dream':'Commande /dream',
    'mem.audit':'Commande /audit',
    'session.fork':'Commande /fork',
    'mem.forget':'Commande /oublie',
    'restart':'Commande /restart',
    'chat.voice':'État local et reçus du dialogue vocal sur le Mac',
    'chat.send':'Chat via la sync et le CLI du Mac',
    'chat.stream':'Flux du CLI. Le chat partagé affiche les états puis la réponse.',
    'session.new':'Création différée par la sync au premier envoi',
    'session.switch':'Conversation › Utiliser ce fil dans le terminal',
    'tail':'Flux continu du terminal uniquement',
    'eval.run':'Exécution dans le dépôt source uniquement',
    'restore':'Restauration hors ligne avec le daemon arrêté',
    'onboard.answer':'Configuration › Personnaliser Pénélope › Suivant',
    'onboard.write':'Configuration › Personnaliser Pénélope › Enregistrer',
    'mem.note':'Commande /note › Journal du jour',
    'mem.remember':'Commande /retiens',
    'mem.forget_session':'Commande /forget avec confirmation',
    'mem.document':'Commande /mien avec confirmation de l’auteur',
    'mcp.prompt':'Commande /p › Préparer un brouillon',
    'mcp.prompts':'Commande /p › Choisir un serveur',
    'approval.decide':'Carte d’approbation ou /approvals',
    'approve':'Commande /approvals',
    'deny':'Commande /approvals',
    'mission.start':'Commande /mission',
    'mission.status':'Missions, conversation sélectionnée ou /mission',
    'mission.stop':'Missions ou /mission stop avec confirmation de l’identifiant',
    'session.budget':'Commande /budget',
    'session.project':'Commande /projet',
    'skill.rollback':'Skills ou /skill rollback',
    'session.mode':'Commande /mode',
    'session.export':'Commande /export',
    'session.title':'Commande /title',
    'mem.learned':'Commande /appris',
    'mcp.logs':'Commande /logs',
    'session.rewind':'Commande /rewind',
    'session.close':'Commande /close',
    'session.purge':'Commande /purge',
}
def location(m):
    if m in special:
        return special[m]
    if m in groups:
        return groups[m]
    if f'"{m}"' in settings:
        return 'Réglages › '+dict(config='Configuration',secret='Secrets',model='Modèles',mcp='Serveurs MCP',skill='Skills',hooks='Hooks',vault='Vault de notes',status='Moteur',usage='Consommation').get(m.split('.')[0],m)
    for line in dispatch.splitlines():
        if f'"{m}"' in line:
            name = re.search(r'"([a-z_]+)"',line)
            if name and name[1] in commands:
                return 'Commande /'+name[1]
    return 'À vérifier'
assert len(methods)==len(set(methods)) and methods
assert set(groups)<=set(methods)
out = ['# Correspondance entre le moteur et l’interface','',
       'Inventaire statique produit par `python3 tools/coverage.py`. Les entrées indiquent où chercher chaque fonction. Elles ne garantissent ni la couverture de chaque paramètre ni un test sur appareil. Les contrôles distants exigent un Mac associé, joignable et autorisé.','',
       '| Méthode | Accès |','| --- | --- |']
for m in methods:
    where = location(m)
    out.append(f'| `{m}` | {where}'+(' (desktop)' if m in local else '')+' |')
(root/'docs/moteur.md').write_text('\n'.join(out)+'\n')
print(len(methods),'méthodes,',len(groups),'actions contextuelles')
print([m for m in methods if location(m)=='À vérifier'])
