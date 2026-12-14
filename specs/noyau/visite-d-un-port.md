# Visite d'un port : parcourir à pied le plan d'un établissement

- Statut : demandée et validée par JF le 2026-12-14 (« je valide », sans relecture de ce texte) ; étendue le même jour aux stations et relais après le choix « anneau tournant » de JF (texte non relu) ; meubles ajoutés le même jour après le choix « meubler les salles » de JF, résultat validé par JF le 2026-12-14 (« OK je valide ») ; identité des lieux ajoutée le même jour après le choix « identité des lieux » de JF (texte non relu) ; bornes de plan demandées par JF le 2026-12-14 (texte non relu) ; identité et bornes : résultat validé par JF le 2026-12-14 sur captures (« Je valide ») ; entrée dans le port depuis le jeu à l'accostage demandée par JF le 2026-12-14 (texte non relu)
- Date : 2026-12-14
- Porte visée : aucune (autorisée par anticipation : `docs/decisions/2026-12-14-derogation-visite-d-un-port.md`)

## 1. Objet

JF choisit une base, une station ou un relais à quais, son plan s'affiche vu de dessus, et il s'y déplace au clavier : les murs et les meubles arrêtent, les portes laissent passer. Ni personnages ni actions dans le port, et aucun échange avec le serveur.

Depuis le jeu, à quai, la visite s'ouvre sur le port où se trouve le vaisseau.

## 2. Entrées

Le plan est assemblé par l'outil de `specs/noyau/plans-des-lieux.md`, qui l'écrit dans un fichier de données : `places layout <racine> <fichier.json>`. Pour chaque établissement à quais, et pour chaque module posé : nom de la scène, quarts de tour, fonction, rôle, rectangle en millimètres, raccords joints. Le premier module est le centre du port. Pour une station ou un relais, le fichier donne en plus les deux bords de l'anneau et les deux pièces de l'ascenseur.

Le client lit les pièces et les portes dans les scènes `client/lieux/*.tscn` : une seule source pour le dessin et pour la marche.

Une scène de module porte ses meubles : le même nœud que les intérieurs de vaisseaux (`client/deck/interior_prop.gd`), enfant de sa pièce, avec son genre et sa taille. La fiche du module n'en dit rien : l'assemblage ne dépend pas d'eux.

## 3. Comportement

- Les murs sont les côtés des pièces. Une porte intérieure les ouvre ; une porte extérieure ne les ouvre que si son raccord est joint à un autre module.
- Les meubles sont dessinés vus de dessus, d'après leur genre ; un meuble plein arrête le marcheur, un marquage au sol ou un tapis non. Ils laissent libres l'entrée de chaque porte et le centre du module. Boutiques, services et autorités sont meublés, ainsi que le hall, les aires de pose et le moyeu ; les circulations restent vides. Ce décor est une DÉCISION DE CONCEPTION provisoire : ni action ni occupant.
- Chaque port a son identité : un matériau (couleurs des murs et du sol), une couleur d'accent (portes, liseré des salles, enseigne) et une usure (taches au sol). L'outil les tire de `data/lieux/styles.json` avec la racine de hasard et les écrit dans le plan ; deux ports n'ont jamais à la fois le même matériau et le même accent. Une enseigne au centre du port donne son nom et l'organisation qui le contrôle. Ces valeurs sont des DÉCISIONS DE CONCEPTION provisoires, pour l'affichage seul.
- On part du centre du port. Déplacement : flèches ou ZQSD ; Maj pour aller quatre fois plus vite ; molette pour le zoom ; Échap pour revenir à la liste.
- Station ou relais : l'anneau boucle, un bord ramène à l'autre ; dans la pièce de l'ascenseur ou dans le moyeu, Entrée ou Espace mène à l'autre bout. Seule la zone où l'on est, anneau ou moyeu, est dessinée.
- Des bornes « vous êtes ici » sont placées au centre du port, au moyeu d'une station et aux carrefours des circulations (au moins trois raccords joints), à 30 m au moins les unes des autres. Près d'une borne, Entrée ou Espace ouvre le plan de tout le port : salles colorées par rôle, lieux d'autorité et services numérotés avec leur légende, quais, position du marcheur. On ne marche pas pendant la lecture ; Entrée ou Échap referme. Le marcheur passe à travers une borne.
- Depuis le jeu : à quai, passer du vaisseau dans la station ouvre le port ; le quai à ciel ouvert, où l'on manie le fret, ne l'ouvre pas. Après Échap, les salles de la station restent parcourables (guichets), et un marquage au sol du vestibule propose E pour rouvrir le port. Le port du poste d'amarrage s'ouvre sans liste, le marcheur au premier quai du plan ; Échap ramène à bord. On revient aussi à bord si le vaisseau quitte le quai. Un poste sans plan affiche « Aucun plan de ce port ». Dans la visite, E vaut Entrée.
- Vitesse de marche, rayon du marcheur et épaisseur des murs sont des réglages d'affichage, pas des valeurs du monde.

## 4. Critères d'acceptation

| Critère | Attendu | Vérification |
| --- | --- | --- |
| `VP-T01` | Le plan écrit nomme la scène et les quarts de tour de chaque module. | `crates/places/tests/ports.rs` |
| `VP-T02` | Dans chacun des établissements, aucun chemin parti du centre ne sort des pièces. | `client/tests/port_visit_test.gd` |
| `VP-T03` | Dans chacun des établissements, tous les modules sont atteints depuis le centre, ascenseur compris. | `client/tests/port_visit_test.gd` |
| `VP-T04` | L'établissement choisi s'ouvre, une touche fait marcher, Échap ramène à la liste. | `client/tests/port_visit_test.gd` |
| `VP-T05` | Dans chaque station et relais, on marche par-delà les bords de l'anneau. | `client/tests/port_visit_test.gd` |
| `VP-T06` | Dans une pièce de l'ascenseur, Entrée mène à l'autre bout, et inversement. | `client/tests/port_visit_test.gd` |
| `VP-T07` | Dans chaque scène, les meubles sont d'un genre dessiné, tiennent dans leur pièce et laissent libres les entrées et le centre. | `client/tests/port_visit_test.gd` |
| `VP-T08` | Chaque boutique, service et autorité est meublé ; un meuble plein arrête le marcheur. | `client/tests/port_visit_test.gd` |
| `VP-T09` | Le plan écrit donne à chaque port une identité tirée des données, la même à racine égale ; aucune paire matériau et accent n'est partagée. | `crates/places/tests/ports.rs` |
| `VP-T10` | La visite prend les couleurs du plan et son enseigne nomme le port et qui le contrôle. | `client/tests/port_visit_test.gd` |
| `VP-T11` | Chaque établissement a une borne à son centre, chaque station une au moyeu ; toutes sont libres et atteintes. | `client/tests/port_visit_test.gd` |
| `VP-T12` | Près d'une borne, Entrée ouvre le plan avec la position du marcheur ; on ne marche pas tant qu'il est ouvert ; Échap le referme sans quitter le port. Loin d'une borne, pas de plan. | `client/tests/port_visit_test.gd` |
| `VP-T13` | À quai, entrer dans la station annonce une fois l'ouverture du port ; le vestibule de la station propose l'entrée dans le port ; la visite s'ouvre sur le port du poste, le marcheur à un quai ; Échap demande le retour à bord. | `client/tests/run_tests.gd`, `client/tests/port_visit_test.gd` |

SIMPLIFICATION provisoire : le plan est assemblé sur le poste du joueur avec la racine 1, et non reçu du serveur ; on arrive au premier quai du plan, quel que soit le poste occupé. Les remplaceront : le plan envoyé par le serveur et le quai attribué à l'accostage.

## 5. Lancer

```bash
cargo run -q -p places -- layout 1 /tmp/ports.json
godot --path client res://visit/port_visit.tscn -- /tmp/ports.json
godot --headless --path client -s res://tests/port_visit_test.gd -- /tmp/ports.json
```

Pour l'entrée depuis le jeu, le plan doit être écrit dans le client (fichier ignoré par git) :

```bash
cargo run -q -p places -- layout 1 client/data/ports.json
```
