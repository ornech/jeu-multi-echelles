# Composant : graphe de pont (source unique dans la scène du client)

- **Statut** : validée (JF, 2026-12-13 : « validé » ; choix PG-C1 à PG-C3 tranchés le même jour)
- **Date** : 2026-12-13
- **Porte visée** : travaux du client sous dérogation (`C3`) ; modification du noyau après validation
- **Décision servie** : `docs/decisions/2026-12-13-plan-de-pont-source-unique-client.md` (acceptée)
- **Suppose** : `specs/noyau/plan-et-amenagement-de-classe.md`, `specs/noyau/classes-et-prereglages.md`, `specs/noyau/porte-exterieure.md`, `docs/decisions/2026-12-04-presence-a-bord.md` (PB2)
- **Modifie** : `specs/noyau/vue-du-vaisseau.md` (champ `plan`), `specs/noyau/plan-et-amenagement-de-classe.md` (invariant PA-I3 : « le plan reçu du serveur est la géométrie utilisée en jeu » est remplacé par PG-I1)
- **Source des règles** : aucune ; données et affichage de conception

## 1. Objet

Le noyau ne connaît de l'intérieur d'un vaisseau que ce dont le monde a besoin : quelles pièces existent, de quel genre, quelles pièces communiquent, et combien de temps dure un franchissement. Le dessin (rectangles, coque, nez, meubles) appartient au client. Cette spécification définit le **graphe de pont**, ce que le noyau en fait, comment il est généré depuis la scène du client, et ce que les messages cessent de porter.

## 2. Périmètre

### Inclus

- le contenu du graphe de pont d'une classe ;
- son remplacement du plan à rectangles dans les faits, la vue du noyau et le protocole ;
- la commande qui le génère depuis la scène et le test de cohérence ;
- le rendu par défaut d'une classe sans scène.

### Exclu

- le dessin, l'aménagement et les objets installés (`plan-et-amenagement-de-classe.md`, sections 4 à 6, inchangées) ;
- le déplacement visuel du personnage à bord, local au client (IJ3) ;
- les règles de présence à bord (PB1 à PB5), inchangées sauf la source de la distance.

## 3. Le graphe de pont

### 3.1 Contenu

| Élément | Champs | Remarque |
| --- | --- | --- |
| pièce | `piece` (identifiant), `kind` (genre), `category` (si pièce de système) | identiques à aujourd'hui, sans `rect` |
| porte intérieure | `between` (deux pièces), `cost_mm` | `cost_mm` : entier, millimètres de marche pour franchir la porte d'une pièce à l'autre |
| porte extérieure | `piece` | aucun coût : aucune marche ne la traverse |

Le cadre (`hull`) disparaît du plan : il appartient à la fiche de classe (`dimensions_m`), qui le porte déjà.

### 3.2 Coût d'une porte

`cost_mm` est la valeur que `presence.rs` calcule aujourd'hui pour un pas : distance de Manhattan du centre de la pièce de départ au centre de la porte, plus celle du centre de la porte au centre de la pièce d'arrivée. Elle est **calculée à la génération** (section 4), jamais par le noyau. La somme de deux distances de Manhattan est la même dans les deux sens : une porte porte **un seul** `cost_mm`. Exception transitoire (PG-C3, étape 1) : tant qu'une classe n'a pas de section `graphe`, le chargeur du monde calcule ce coût depuis les rectangles de son `plan`, avec cette même formule ; le noyau, lui, ne reçoit que le coût.

### 3.3 Ce que le noyau en fait

- la recherche du plus court chemin (`route`) additionne les `cost_mm` des portes franchies ; le départage à longueur égale (premier par les identifiants de pièces) et l'exclusion des genres fermés sont inchangés ;
- le retrait d'une pièce de système dont la catégorie n'a aucun système à bord, et de ses portes, reste fait par le noyau (`vue-du-vaisseau.md`, section 3.2), sur le graphe ;
- les places de module restent rattachées à des identifiants de pièce.

## 4. Génération depuis la scène

| Repère | Règle |
| --- | --- |
| PG1 | Une commande explicite lit les scènes `client/interieurs/<classe>.tscn` et écrit le graphe de chaque classe. Elle ne s'exécute jamais au démarrage du jeu. |
| PG2 | Le fichier produit porte l'en-tête « généré depuis la scène, ne pas éditer à la main » et un condensé de la scène source. |
| PG3 | Une scène incohérente (porte entre deux pièces non adjacentes, pièce sans porte, identifiant en double) fait échouer la commande sans rien écrire. |
| PG4 | Les coûts sont calculés en entiers, en millimètres, sans arrondi flottant. |

Le fichier généré est la section `graphe` de la fiche de classe (PG-C1).

## 5. Messages

- `vessel` et `aboard` portent l'**identifiant de la classe** et, pour chaque pièce de système ou place de module, ce qui dépend de l'état du monde (catégorie présente, module installé, par identifiant de pièce). Ils ne portent ni `hull`, ni rectangle, ni porte.
- Le client charge la scène de la classe. Une pièce présente dans le message et absente de la scène est signalée à l'écran (état d'erreur d'affichage), jamais inventée.
- Une classe sans scène reçoit le **rendu par défaut** : le client dispose les pièces du graphe en grille déterministe (ordre des identifiants, disposition par genre) et dessine les portes entre voisines. Ce rendu n'a aucune valeur de monde.

## 6. Invariants

- **PG-I1.** Le noyau et le protocole ne contiennent aucune coordonnée de pièce ni de porte.
- **PG-I2.** Le graphe d'une classe est dérivé de sa scène ; il n'est jamais édité à la main.
- **PG-I3.** Le temps de trajet entre deux pièces ne dépend que du graphe.
- **PG-I4.** Deux générations d'une même scène donnent le même graphe, octet pour octet.
- **PG-I5.** Les coûts sont des entiers ; aucune valeur flottante n'entre dans le noyau.

## 7. Critères d'acceptation

| Id | Exigence | Test |
| --- | --- | --- |
| PG-T01 | PG-I1 | Un message `vessel` ou `aboard` sérialisé ne contient aucune clé `rect` ni `hull`. |
| PG-T02 | PG-I3 | Sur le monde de départ, le temps de trajet entre deux pièces du Polo est la somme des `cost_mm` des portes franchies, en millimètres (la durée qui en découle reste celle de PB2). |
| PG-T03 | 3.3 | À distances égales, le départage par identifiants de pièces est celui d'aujourd'hui. |
| PG-T04 | PG-I4 | La commande lancée deux fois sur la même scène donne le même fichier. |
| PG-T05 | PG3 | Une scène avec une porte entre deux pièces non adjacentes est refusée et le fichier existant reste inchangé. |
| PG-T06 | PG-I2 | La vérification échoue si le graphe du catalogue diffère de celui régénéré depuis la scène. |
| PG-T07 | 3.2 | Les coûts du Polo générés depuis `polo.tscn` égalent ceux que `route()` donnait avec les rectangles de l'ancien plan. (Test de non-régression, supprimé après la migration.) |
| PG-T08 | 5 | Une classe sans scène s'affiche avec le rendu par défaut, toutes ses pièces présentes. |
| PG-T09 | 5 | Une pièce du message absente de la scène est signalée, non dessinée. |

## 8. Choix de JF (2026-12-13, questions fermées)

| Repère | Choix |
| --- | --- |
| PG-C1 | Le graphe est une section `graphe` de la fiche de classe `data/catalogue/vaisseaux/<classe>.json` : un seul fichier par classe. La section générée porte l'en-tête de PG2 ; la fiche garde ses autres parties écrites à la main. |
| PG-C2 | La commande est le binaire Rust `plans` étendu (`crates/world/src/bin/plans.rs`), qui lit les scènes `.tscn` directement, sans dépendance à Godot. |
| PG-C3 | Migration : le Polo d'abord. Étape 1 : son graphe est dérivé de ses rectangles actuels (`plan`), ce qui fixe la référence ; étape 2 : il est régénéré depuis `polo.tscn` et PG-T07 vérifie l'égalité des deux ; puis les autres classes. L'ancien chemin et le test transitoire PG-T07 sont supprimés à la fin. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 9. Statut

Cette spécification est validée par JF le 2026-12-13, avec le `.feature` `crates/kernel/tests/features/graphe_de_pont.feature` (règles `@wip` jusqu'à leur implémentation).
