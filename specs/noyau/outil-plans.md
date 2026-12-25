# Composant : outil des plans (dessin ASCII et page HTML)

- Statut : validée sur délégation de JF le 2026-12-05 (demande de JF du même jour : une page HTML des plans de toutes les classes, et un outil pour dessiner un plan en ASCII et voir ce que le moteur en construit)
- Date : 2026-12-05
- Porte visée : hors porte, outillage des données du plan (aucun fait, aucune vue du jeu)
- Suppose : `specs/noyau/classes-et-prereglages.md` (3.4 et 3.9, plan et refus), `specs/noyau/porte-exterieure.md`
- Source des règles : aucune ; l'outil ne crée aucune valeur du monde

## 1. Objet

JF dessine un plan de pont dans un fichier texte, une lettre par mètre carré, et voit aussitôt ce que le moteur en construit : le plan accepté, redessiné en ASCII, ou le refus du chargeur. Une page HTML montre à l'échelle les plans de toutes les classes du catalogue.

Exemple : JF écrit `polo.txt`, lance `python3 tools/plan.py essayer polo polo.txt`, lit le plan reconstruit, corrige une porte, relance, puis ajoute `--ecrire` pour remplacer le plan de la fiche du Polo.

Hors périmètre : l'édition des autres champs de la fiche (catégories, places de module, dimensions) ; le dessin des pièces dans le client.

## 2. Format ASCII

```
# commentaire
SSNNCCCC
SSNNCoCC
sOOnOOOO
OOObOOOO
..BBBB..
..B**B..

S sensors_comms system_room sensors_comms
N navigation system_room navigation
C cabin_1 quarters
O corridor corridor
B bay_1 module_bay
```

- **Grille** : la première suite de lignes non vides hors commentaire. La colonne k est x = k, la ligne k est y = k, en mètres, origine au coin avant-bâbord comme dans la fiche. `.` ou une espace : hors pièce.
- **Pièce** : une lettre majuscule. Ses cases, portes comprises, forment un seul rectangle.
- **Porte** : dans une case d'une pièce, le long d'une cloison, la lettre **minuscule de la pièce où mène la porte** (dans l'exemple, `o` dans la cabine mène au couloir, `s`, `n` et `b` dans le couloir mènent aux pièces voisines). Une porte s'écrit d'un seul côté de la cloison. La case doit toucher cette pièce d'un seul côté. Des cases de porte contiguës, de même lettre, sur la même cloison, forment une seule porte.
- **Porte extérieure** : `*` dans une case d'une pièce qui touche l'extérieur d'un seul côté ; des `*` contigus sur la même cloison forment une seule porte. Dans un angle, ouvert de deux côtés, un `*` suit la cloison des `*` voisins.
- L'épaisseur d'une porte ne se dessine pas : relue, elle vaut 1 m. L'aller-retour (OP-I2) compare les portes sans leur épaisseur.
- **Légende** : après la grille, une ligne par lettre : `lettre id genre [catégorie] [private] `@x,y,largeur,hauteur``. Le rectangle explicite conserve les pièces dont chaque case porte une porte, et `private` conserve la cabine du capitaine. Une lettre sans légende est une erreur.
- Au plus 26 pièces : une classe qui en a plus ne se dessine pas en ASCII (`trop de pièces`), mais figure dans la page HTML.

Une erreur de format donne sa ligne et sa colonne dans le fichier ; rien n'est écrit.

## 3. Commandes

| Commande | Effet |
| --- | --- |
| `python3 tools/plan.py montrer <classe>` | Le plan de la classe tel que le moteur le construit, au format ASCII (grille et légende), prêt à être recopié et modifié. |
| `python3 tools/plan.py essayer <classe> <fichier>` | Traduit le fichier en plan, le place dans une copie du catalogue (la fiche de la classe seule change), charge le monde de référence avec le chargeur du moteur, puis montre le plan construit, ou le refus (code et champ). Le dépôt n'est pas modifié. |
| `… essayer <classe> <fichier> --ecrire` | Si le moteur accepte, remplace le champ `plan` de la fiche de la classe ; sinon, rien n'est écrit. |
| `python3 tools/plan.py html [<sortie>]` | Écrit une page HTML autonome (par défaut `tools/plans/plans.html`) avec le schéma à l'échelle et le code ASCII de chaque classe. |

Le moteur est le chargeur `world`, appelé par un exécutable `plans` : `cargo run -q -p world --bin plans -- <racine> [--catalogue <dossier>]` écrit sur la sortie standard, en JSON, le plan de chaque classe porté par son fait `vessel.class.defined`, ou le refus du chargement sur la sortie d'erreur, avec un code de sortie non nul.

Le même exécutable génère le graphe de pont (`specs/noyau/graphe-de-pont.md`) : `plans <racine> --graphe` écrit la section `graphe` de chaque fiche de classe dont la scène `client/interieurs/<classe>.tscn` existe, et n'écrit rien si une scène est refusée (message sur la sortie d'erreur, code non nul) ; `plans <racine> --graphe --check` n'écrit rien et échoue si une fiche diffère de ce que sa scène donne (PG-T06).

## 4. Invariants

- **OP-I1.** L'outil ne juge pas un plan : seul le chargeur l'accepte ou le refuse.
- **OP-I2.** `montrer` puis `essayer` sur sa propre sortie redonne le même plan (aller-retour).
- **OP-I3.** Sans `--ecrire`, aucun fichier du dépôt ne change.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| OP-T01 | 2 | Une grille de test donne les pièces, les portes intérieures et la porte extérieure attendues, en mètres de la fiche. | exemple |
| OP-T02 | 2 | Une pièce non rectangulaire, une lettre sans légende et une porte sans côté unique vers sa pièce sont refusées avec leur ligne et leur colonne. | négatif |
| OP-T03 | OP-I2 | Pour chaque classe d'au plus 26 pièces, le format ASCII de son plan, relu, redonne le plan de la fiche. | propriété |
| OP-T04 | 3, OP-I1 | `essayer` d'un plan sans passerelle rend le refus `world.vessel_class_plan_invalid` du chargeur. | négatif, avec moteur |
| OP-T05 | OP-I3 | `essayer` sans `--ecrire` laisse la fiche intacte ; avec `--ecrire` sur un plan accepté, la fiche porte le nouveau plan. | exemple, avec moteur |
| OP-T06 | 3 | La page HTML cite chaque classe du catalogue et chacune de ses pièces. | exemple |
| OP-T07 | 3 | L'exécutable `plans` sur le dépôt rend un plan par classe, égal au plan du fait de la classe. | exemple |

## 6. Choix techniques (tranchés par Claude, signalés)

- Une case par mètre, sans étirement : la grille se modifie à la main sans calcul. L'affichage paraît étiré en hauteur, les caractères étant plus hauts que larges.
- La porte écrite par la minuscule de la pièce où elle mène : la grille reste d'une case par mètre, la cloison n'a pas besoin de colonne propre, et une porte en coin de deux cloisons n'est pas ambiguë.
- `montrer` vérifie que son dessin, relu, redonne le plan ; sinon il le dit au lieu de rendre un dessin faux.
- L'exécutable plutôt qu'une copie des règles en Python : un seul juge du plan (OP-I1).
