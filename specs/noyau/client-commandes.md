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
| `logbook-add --logbook N --category C --type T --param nom=valeur… [--id X]` | demande l'ajout d'une affirmation ; un paramètre fait de chiffres seuls est une entité, sinon un texte ; `--id` fixe l'identifiant d'intention (démonstration de l'idempotence), sinon 128 bits aléatoires |
| `logbook-read [--logbook N]` | affiche les entrées du journal |

Tout texte affiché passe par `locale/fr.po` (section 6) ; un motif de refus n'est jamais affiché brut, et un identifiant sans traduction est signalé sur la sortie d'erreur. Une erreur de connexion (dont un certificat qui n'est pas celui épinglé) est traduite (`client.connection_failed`). Le code de sortie est non nul pour un refus.

Séquence de démonstration (deux terminaux, à la racine du dépôt) :

```
cargo build -p server -p client
mkdir -p /tmp/demo
target/debug/client --key /tmp/demo/alma.key keygen
target/debug/server enroll --account compte-test --public-key <clé affichée> --enrolments /tmp/demo/enrol.jsonl
```

Terminal 1 : `target/debug/server run --data . --enrolments /tmp/demo/enrol.jsonl --cert-out /tmp/demo/cert.der`

Terminal 2 (`C="target/debug/client --key /tmp/demo/alma.key"`, `L="--trust /tmp/demo/cert.der"`) :

```
$C where $L
$C logbook-add $L --logbook 6 --category navigation --type vessel.departure.occurred --param vessel=5 --param base=B1 --id demo-1
$C logbook-add $L --logbook 6 --category navigation --type vessel.arrival.occurred --param vessel=5 --param base=B1 --id demo-2
$C logbook-add $L --logbook 6 --category navigation --type vessel.arrival.occurred --param vessel=5 --param base=B1 --id demo-2
$C logbook-read $L
```

Sortie attendue : « Vous êtes à Aube. », trois fois « Intention acceptée. », puis deux entrées (départ, arrivée) : le renvoi avec le même `--id` n'ajoute rien.

Tests : `crates/client/tests/end_to_end.rs` (serveur en processus sur port éphémère, Alma puis Gabriel), `translation.rs` (chaque motif traduit), tests unitaires de `render`, `catalog`, `params` ; mutations M26 à M30.
