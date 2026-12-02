# Décision : le prototype Godot `tools/deck` est la référence visuelle du vaisseau

- **Date** : 2026-12-02
- **Statut** : acceptée (JF, 2026-12-02, validation explicite)
- **Modifie** : [2026-11-30-vue-trois-quarts-du-vaisseau.md](./2026-11-30-vue-trois-quarts-du-vaisseau.md), pour remplacer le point de vue en trois quarts par celui du prototype
- **Concerne** : [2026-11-30-plan-du-vaisseau-a-l-ecran.md](./2026-11-30-plan-du-vaisseau-a-l-ecran.md), [tools/deck/](../../tools/deck/)
- **Origine** : validation par JF du design client réalisé dans le prototype Godot `tools/deck` ; choix que sa vue de dessus remplace la vue en trois quarts.

## 1. Décision

| Repère | Choix |
| --- | --- |
| PG1 | L'intérieur d'un vaisseau est vu **de dessus**, comme dans le prototype `tools/deck`, et non en trois quarts. |
| PG2 | Le prototype Godot de `tools/deck/` est la référence visuelle pour la première représentation jouable de l'intérieur du vaisseau. |
| PG3 | La géométrie d'une pièce est distincte de sa fonction ; les pièces rondes sont autorisées. La première pièce ronde envisagée est la salle commune de l'équipage, destinée aux repas et au repos. |
| PG4 | Les axes de circulation du vaisseau et leurs accès doivent tenir compte de la géométrie des pièces rondes. Le tracé précis reste à spécifier. |

Statut des choix : **DÉCISION DE CONCEPTION**, sans source requise par JF.

## 2. Portée

Cette décision remplace le choix de point de vue de la décision du 2026-11-30. Les choix non tranchés ici ne sont pas fixés par le seul fait qu'ils apparaissent dans le prototype. Le plan du vaisseau reçu du serveur et les règles qui séparent l'affichage de l'état du monde restent en vigueur.

La spécification actuelle des classes décrit des pièces rectangulaires et des portes sur leurs cloisons communes. Elle n'est pas modifiée par cette décision : une spécification devra définir la géométrie des pièces rondes et l'adaptation des axes de circulation avant tout code de production.

Le détail du rendu et des interactions sera spécifié juste à temps, puis validé par JF avant tout code de production. Cette décision ne valide pas les valeurs électriques du prototype.

## 3. Conséquences

- Le statut de la décision du 2026-11-30 a été mis à jour, sans réécrire son contenu daté.
- [tools/deck/DECISION.md](../../tools/deck/DECISION.md) renvoie vers cette décision canonique.
- Aucune spécification ni aucun code de production n'est autorisé par cette décision seule.
