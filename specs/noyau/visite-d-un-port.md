# Visite d'un port : parcourir à pied le plan d'une base au sol

- Statut : demandée et validée par JF le 2026-12-14 (« je valide », sans relecture de ce texte)
- Date : 2026-12-14
- Porte visée : aucune (autorisée par anticipation : `docs/decisions/2026-12-14-derogation-visite-d-un-port.md`)

## 1. Objet

JF choisit une base au sol, son plan s'affiche vu de dessus, et il s'y déplace au clavier : les murs arrêtent, les portes laissent passer. Ni personnages, ni actions, ni serveur.

## 2. Entrées

Le plan est assemblé par l'outil de `specs/noyau/plans-des-lieux.md`, qui l'écrit dans un fichier de données : `places layout <racine> <fichier.json>`. Pour chaque base au sol à quais, et pour chaque module posé : nom de la scène, quarts de tour, fonction, rôle, rectangle en millimètres, raccords joints. Le premier module est le centre du port.

Le client lit les pièces et les portes dans les scènes `client/lieux/*.tscn` : une seule source pour le dessin et pour la marche.

## 3. Comportement

- Les murs sont les côtés des pièces. Une porte intérieure les ouvre ; une porte extérieure ne les ouvre que si son raccord est joint à un autre module.
- On part du centre du port. Déplacement : flèches ou ZQSD ; Maj pour aller quatre fois plus vite ; molette pour le zoom ; Échap pour revenir à la liste.
- Vitesse de marche, rayon du marcheur et épaisseur des murs sont des réglages d'affichage, pas des valeurs du monde.

## 4. Critères d'acceptation

| Critère | Attendu | Vérification |
| --- | --- | --- |
| `VP-T01` | Le plan écrit nomme la scène et les quarts de tour de chaque module. | `crates/places/tests/ports.rs` |
| `VP-T02` | Dans chacune des bases, aucun chemin parti du centre ne sort des pièces. | `client/tests/port_visit_test.gd` |
| `VP-T03` | Dans chacune des bases, tous les modules sont atteints depuis le centre. | `client/tests/port_visit_test.gd` |
| `VP-T04` | La base choisie s'ouvre, une touche fait marcher, Échap ramène à la liste. | `client/tests/port_visit_test.gd` |

## 5. Lancer

```bash
cargo run -q -p places -- layout 1 /tmp/ports.json
godot --path client res://visit/port_visit.tscn -- /tmp/ports.json
godot --headless --path client -s res://tests/port_visit_test.gd -- /tmp/ports.json
```
