# Décision : le plan de pont a pour source la scène du client ; le noyau ne garde qu'un graphe

- **Date** : 2026-12-13
- **Statut** : acceptée (JF, 2026-12-13 : « accepté » ; rédaction par Claude, choix B parmi quatre propositions)
- **Remplace en partie** : `2026-11-30-plan-du-vaisseau-a-l-ecran.md`, repère IJ4 et la ligne « agencement » de la section 3 (« le client ne possède aucun agencement propre »). Le reste de cette décision (IJ1, IJ2, IJ3, IJ5) n'est pas touché. L'ancien fichier garde son statut tant que celle-ci n'est pas acceptée.
- **Conserve** : `2026-12-04-presence-a-bord.md` (PB2 : le trajet prend du temps, selon la distance parcourue par les portes)
- **Origine** : constat du 2026-12-13 : le serveur envoie au client la forme géométrique du vaisseau (rectangles, coque, portes) dans les messages `vessel` et `aboard`. JF : le client gère la vue graphique, le serveur la réalité du monde.

## 1. Problème

Les rectangles du plan sont écrits dans la fiche de classe, convertis en faits, renvoyés par la requête du noyau et transportés par le protocole, pour que le client les dessine. Le noyau n'en utilise qu'une conséquence : la longueur d'un trajet entre pièces (`presence.rs`). La forme dessinée (coque, nez, meubles) n'est pas une réalité du monde, et la faire transiter par le serveur oblige à modifier quatre couches (données, noyau, protocole, client) pour un changement de dessin.

## 2. Décision proposée

| Repère | Choix |
| --- | --- |
| PS1 | La **source unique** d'un plan de pont est la **scène du client** (`client/interieurs/<classe>.tscn`). C'est le seul endroit où le plan est édité. |
| PS2 | Le **noyau ne reçoit qu'un graphe** : pièces (identifiant, genre), portes (entre deux pièces) et, pour chaque porte, la longueur en millimètres entiers de son franchissement. Aucun rectangle, aucune coque, aucune position. |
| PS3 | Le graphe est **généré** depuis la scène par une commande explicite, qui calcule les longueurs avec la même distance que le noyau utilisait (Manhattan, centre de pièce, centre de porte). Le fichier produit est marqué « généré, ne pas éditer à la main ». |
| PS4 | Les messages `vessel` et `aboard` **ne portent plus de plan** : ils donnent l'identifiant de la classe, et le client charge sa scène. Les pièces dont le contenu dépend du monde (module installé, catégorie présente) restent désignées par identifiant de pièce, sans forme. |
| PS5 | Un **test de cohérence** régénère le graphe depuis les scènes et le compare au catalogue : un écart fait échouer la vérification. |
| PS6 | Une classe sans scène (vaisseau de PNJ, classe future) reçoit un **rendu par défaut** calculé par le client à partir du graphe. Une scène n'est jamais obligatoire. |
| PS7 | PB2 est conservée : le temps de trajet dépend de la distance, lue dans le graphe. |

PS6 et PS7 ont été tranchés par Claude (délégation de JF sur les questions de conception : cohérence de l'expérience, pas de perte d'une décision acceptée). Statut des choix : DÉCISION DE CONCEPTION, non sourcée. Les longueurs de franchissement sont des **valeurs de catalogue** (statut obligatoire, source facultative).

## 3. Conséquences

- Le client possède désormais la disposition visuelle : ceci **inverse** la phrase « le client ne possède aucun agencement propre » de la décision du 2026-11-30. L'exigence A15 n'est pas touchée : le plan de son propre vaisseau n'est pas une croyance sur le monde.
- Le noyau garde la réalité qu'il lui faut : qui est dans quelle pièce, quelles pièces communiquent, combien de temps dure un trajet.
- Un changement de dessin ne touche plus ni le noyau, ni le protocole, ni les données du monde ; il suffit de régénérer le graphe si une pièce ou une porte change.
- Le catalogue contient une partie **dérivée**. Son format et son emplacement exacts (section de la fiche de classe ou fichier voisin) ne sont pas fixés ici : à décider dans la spécification, avec JF.

## 4. Pièges

- Une scène modifiée sans régénération rend le catalogue périmé : c'est le rôle de PS5.
- Deux clients de versions différentes pourraient dessiner un même vaisseau différemment : acceptable (affichage), tant que le graphe du monde ne change pas.
- La spécification `specs/noyau/plan-et-amenagement-de-classe.md` décrit déjà « export d'une proposition de plan vers le chargeur Rust » ; elle devient le point de départ de l'outil de PS3, sans le contraire (renvoi du plan au client).

## 5. Dépendances à revoir après acceptation (aucune modifiée pour l'instant)

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| `specs/noyau/vue-du-vaisseau.md` | champ `plan` (`hull`, `pieces`, `doors`, tests VV-T12) | retirer le plan de la vue ; ne garder que l'identifiant de classe |
| `specs/noyau/interieur-du-vaisseau.md`, `tuiles-du-pont.md`, `bord-du-vaisseau.md`, `classes-et-prereglages.md`, `amenagement-des-classes.md` | rectangles dans la fiche de classe | remplacer par le graphe généré |
| `specs/noyau/outil-plans.md`, `plan-et-amenagement-de-classe.md` | outil et export | y définir la commande de PS3 et le test de PS5 |
| `crates/protocol/src/message.rs`, `crates/server/src/service.rs`, `crates/kernel/src/query.rs` | `VesselPlan`, `vessel_plan` | supprimés après spécification et scénarios validés |
| `crates/kernel/src/presence.rs`, `crates/world/src/facts.rs`, `crates/world/src/sheets.rs` | rectangles | graphe avec longueurs en entiers |
| `data/catalogue/vaisseaux/*.json` | `plan` à rectangles | graphe généré |
| `crates/server/tests/aboard.rs`, `crates/client/tests/end_to_end.rs`, `crates/world/tests/catalog_sheets.rs`, `client/tests/run_tests.gd` | plan transporté | adapter aux nouveaux messages |
| `docs/glossaire.md` | termes « plan », « pièce » | ajouter « graphe de pont » avant tout usage dans le code |
