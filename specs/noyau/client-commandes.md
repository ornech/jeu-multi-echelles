# Composant : commandes du client du squelette et démonstration

- Statut : proposée (à valider par JF)
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 ; suite de `specs/noyau/squelette-protocole.md` (sections 6 et 8)

## 1. Commandes et démonstration

Options communes : `--key <fichier>` (clé d'appareil). Les commandes qui se connectent prennent `--server <hôte:port>` (défaut `127.0.0.1:8443`) et `--trust <certificat DER>`.

| Commande | Effet |
|---|---|
| `keygen` | crée la clé (section 8) et affiche la clé publique à enrôler côté serveur |
| `where` | « où suis-je » : affiche « Vous êtes à <nom>. » |
| `logbook-add [--logbook N] --category C --type T --param nom=valeur… [--id X]` | demande l'ajout d'une affirmation ; sans `--logbook`, le journal dont le personnage détient les droits (même déduction que la lecture ; s'il n'en détient aucun, refus `logbook.author_not_rights_holder`, celui d'un journal étranger : aucun oracle) ; un paramètre fait de chiffres seuls est une entité, sinon un texte ; `--id` fixe l'identifiant d'intention (démonstration de l'idempotence), sinon 128 bits aléatoires |
| `logbook-read [--logbook N]` | affiche les entrées du journal |
| `view <position\|logbook\|vessel> [--logbook N]` | agent de vues du client Godot : la réponse du serveur, une ligne JSON sur la sortie standard (`specs/noyau/client-connexion.md`) |

Limites du squelette, gardées par JF (2026-11-22) : le client est un outil jetable, remplacé par le vrai client en phase 5 ; son ergonomie n'est pas corrigée (aide et erreurs d'arguments en anglais, pas de dossier par défaut pour la clé et le certificat : dettes de la feuille de route). Un paramètre fait de chiffres seuls est pris pour une entité : une base nommée « 42 » serait prise pour une entité. Le vrai client connaîtra la nature des paramètres par le catalogue.

Tout texte affiché passe par `locale/fr.po` (section 6) ; un motif de refus n'est jamais affiché brut, et un identifiant sans traduction est signalé sur la sortie d'erreur. Une erreur de connexion (dont un certificat qui n'est pas celui épinglé) reçoit le message traduit `client.connection_failed`, mais le détail brut de rustls (ex. « invalid peer certificate: UnknownIssuer ») est encore affiché : dette, voir la feuille de route (« Client du squelette »). Le code de sortie est non nul pour un refus.

Séquence de démonstration (deux terminaux, à la racine du dépôt) :

```
cargo build -p server -p client
mkdir /tmp/demo
PUB=$(target/debug/client --key /tmp/demo/alma.key keygen | awk '{print $NF}')
target/debug/server enroll --account compte-test --public-key "$PUB" --enrolments /tmp/demo/enrol.jsonl
```

Il faut un dossier neuf : `keygen` n'écrase jamais une clé existante (si `/tmp/demo` existe déjà, le supprimer ou en choisir un autre).

Terminal 1 : `target/debug/server run --data . --enrolments /tmp/demo/enrol.jsonl --cert-out /tmp/demo/cert.der` (depuis le 2026-12-03, `server run` lit le monde de départ dans les fichiers, sans `--from-files` : `specs/noyau/serveur-sur-le-monde-de-depart.md`)

Terminal 2 (`C="target/debug/client --key /tmp/demo/alma.key"`, `L="--trust /tmp/demo/cert.der"`) :

```
$C where $L
$C logbook-add $L --category navigation --type vessel.departure.occurred --param vessel=5 --param base=B1 --id demo-1
$C logbook-add $L --category navigation --type vessel.arrival.occurred --param vessel=5 --param base=B1 --id demo-2
$C logbook-add $L --category navigation --type vessel.arrival.occurred --param vessel=5 --param base=B1 --id demo-2
$C logbook-read $L
```

Sortie attendue : « Vous êtes à Aube. », trois fois « Intention acceptée. », puis deux entrées (départ, arrivée) : le renvoi avec le même `--id` n'ajoute rien. Les entrées s'affichent avec les noms (données du monde, non traduites) :

```
0. [navigation, tick N] Alma : Le vaisseau Aube a quitté la base B1.
1. [navigation, tick N] Alma : Le vaisseau Aube est arrivé à la base B1.
```

Noms (décision de JF, 2026-11-22) : la vue du journal porte, à côté de chaque identifiant, le nom de l'entité : l'auteur personnage `{character, name}` (le robot garde son marqueur), les paramètres `entity:*` `{id, name}` ; les paramètres texte restent du texte. Le chargeur refuse un personnage sans nom (`world.character_without_name`) ; un journal de faits écrit autrement reçoit `entity.unnamed`. Les autres paramètres restent des identifiants dans le squelette.

Lecteur de `.po` maison accepté, avec tests de cas limites : guillemets et barres obliques inverses échappés, `msgstr` sur plusieurs lignes, commentaires, `msgstr` vide traité comme absent, `msgid` en double refusé.

Tests : `crates/client/tests/end_to_end.rs` (serveur en processus sur port éphémère, Alma puis Gabriel), `translation.rs` (chaque motif traduit), tests unitaires de `render`, `catalog`, `params` ; mutations M26 à M30 et M31 à M34 : M31 le nom retiré de la vue du journal (test unitaire du noyau), M32 le journal par défaut ignoré à l'écriture (test du serveur), M33 un `msgid` en double accepté (test du `.po`), M34 la barre oblique inverse non traitée dans le `.po`.
