# Décision : l'intérieur d'un vaisseau vu en trois quarts, en sprites pré-rendus

- **Date** : 2026-11-30
- **Statut** : acceptée (JF, 2026-11-30, réponse « accepté » aux questions fermées du même jour), modifiée par `2026-12-02-prototype-visuel-godot.md` (le point de vue en trois quarts est remplacé par la vue de dessus)
- **Modifie** : `2026-11-29-vue-de-dessus.md`, **VD1 seulement** : le point de vue n'est plus le plan de dessus, mais une vue en trois quarts. VD2 (2D en couches, aucun moteur 3D à l'exécution), VD3 (apparence par recette côté client), VD4 (assets CC0 avec provenance) et VD5 (kit Quaternius) restent entiers.
- **Concerne** : `2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ1 : l'écran du vaisseau reste le même, seule la façon de le dessiner change) ; `2026-11-20-interface-visualisation.md` §1 (point de vue, déjà modifié par vue-de-dessus) ; `2026-11-29-mfd-et-installations-de-bord.md` (IB4, IB5) ; `docs/experience-joueur.md` (question 3.1)
- **Origine** : message de JF du 2026-11-30 (« Retrouve cette discussion ») et réponses aux questions fermées du même jour : sprites pré-rendus ; trois quarts ; coque visible ; caméra qui suit et zoome ; tous les modules ouvrent leur écran en plein écran ; kit Quaternius retouché ; ambiance plus tard ; première image sur la passerelle et la coursive.
- **Raison du changement** : la vue de dessus, dessinée en rectangles, est lue comme un plan et non comme un lieu (JF, 2026-11-29 et 2026-11-30) ; la 3D temps réel a été rejetée comme « bon marché » et son étude annulée (`e753c10`) ; les sprites pré-rendus en trois quarts donnent le volume sans moteur 3D à l'exécution.

## 1. Problème

`2026-11-29-vue-de-dessus.md`, VD1, a choisi un plan de dessus. Mis en œuvre, ce plan est un schéma : rectangles gris, cloisons en trait, noms écrits à même le sol. JF l'a refusé deux fois (« pas juste des traits », 2026-11-29 ; « pas des plans de merde », 2026-11-30). La 3D temps réel, essayée entre-temps, a été rejetée à son tour et son étude annulée.

Il manque donc un point de vue qui donne du volume au lieu sans rendre la 3D en temps réel. La 2D en couches l'autorise déjà : VD2 et la note de VD5 prévoient que les modèles 3D soient rendus en sprites **hors du jeu**.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| TQ1 | L'intérieur d'un vaisseau se voit en **trois quarts** : on voit le dessus et la face avant des cloisons et du mobilier, à la manière de Fallout ou Diablo. |
| TQ2 | Le rendu reste **2D en couches** (VD2) : des **sprites pré-rendus hors du jeu** à partir des modèles du kit Quaternius ; aucun moteur 3D à l'exécution. |
| TQ3 | Les sprites sont **retouchés** : ombres portées peintes, lumière rasante, contours légers, traces d'usure — pour ne pas reproduire l'image de la 3D temps réel rejetée. |
| TQ4 | La **coque** du vaisseau est visible autour des pièces, puis le vide. Le pont n'est plus un dessin posé sur un fond. |
| TQ5 | La caméra **suit le personnage et zoome** sur la pièce où il se tient et sur ses voisines. Le nom de la pièce est au HUD, plus peint sur le sol. |
| TQ6 | Tout module installé **ouvre son écran en plein écran** : DATA montre la fiche ; un écran sans contenu spécifié montre son nom et une mention d'attente, sans aucune valeur inventée. La soute ne montre aucune quantité (MB1). |
| TQ7 | Le **son et la lumière dynamique** viennent **après** ce premier résultat. |
| TQ8 | Premier résultat : **passerelle et coursive** du cargo léger. L'extension à tout le pont et à la navette suit la validation de l'image. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| plan | le plan de la fiche de classe (IJ4) ne change pas : rectangles en mètres, portes, places de module. Le client choisit seulement l'image de chaque genre de pièce (VD3) ; il ne possède aucun agencement. |
| sprites | un rendu orthographique à angle fixe, une image par élément et par orientation ; les éléments du kit sont sur une trame de 2 m, comme dans l'étude 3D. |
| fabrication | un outil hors du jeu rend les modèles en images et les range avec leur fiche de provenance (VD4) ; le jeu ne charge aucun modèle 3D. |
| coque | le cadre vient de `plan.hull`, les dimensions de la classe ; l'apparence de la coque est une constante du client. |
| caméra | le suivi et le zoom sont des constantes d'affichage, pas des données du monde ; aucun fait n'est produit par le déplacement. |
| écrans | les écrans restent ceux que la vue déclare (`screens`) ; l'ouverture est un affichage local, comme aujourd'hui (IJ3). |
| état | aucun état de composant n'est montré : la vue n'en porte pas et IT-I3 interdit d'en inventer. |
| son et lumière | hors de cet incrément ; l'étude `tools/ambiance/` reste la référence. |
| portée | seule la vue de l'intérieur d'un vaisseau change ; la coupe des stations et les autres vues restent en l'état. |

## 4. Ce que cette décision ne dit pas

Le contenu exact du rendu, la liste des images à produire, la fabrication des retouches, le format du HUD, le comportement des portes et les tests : à écrire dans `specs/noyau/interieur-du-vaisseau.md`, révisée et validée avant tout code. Le contenu des écrans autres que DATA reste hors périmètre.

## 5. Points ouverts

| Sujet | Question |
| --- | --- |
| personnage | source du sprite du personnage (aucun personnage dans le kit Quaternius) ; pack CC0 à choisir avec sa provenance |
| portes | ouverture automatique à l'approche ou commande ; choix d'affichage à trancher dans la spécification |
| ponts | un seul pont par classe pour l'instant ; ponts multiples et changement de pont inchangés |
| accessibilité | lisibilité du trois quarts à petite taille d'écran |

## 6. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/README.md` | index | ligne ajoutée, statut proposée |
| `2026-11-29-vue-de-dessus.md` | VD1 | statut seul : « acceptée, modifiée par » cette décision, à l'acceptation ; le texte daté n'est pas réécrit |
| `2026-11-30-plan-du-vaisseau-a-l-ecran.md` | IJ1 | aucune : l'écran reste l'écran du vaisseau ; seule sa forme change |
| `docs/experience-joueur.md` | question 3.1, statut | renvoi à cette décision, à l'acceptation |
| `docs/feuille-de-route.md` | ligne « Technologie du client » | la 2D en couches reste ; ajouter le renvoi aux sprites pré-rendus, à l'acceptation |
| `docs/glossaire.md` | « sprite pré-rendu », « vue en trois quarts » | ajouter avant le code |
| `specs/noyau/interieur-du-vaisseau.md` | rendu, caméra, écrans, coque | réviser, à valider par JF |
| `client/panels/vessel_plan.gd` | dessin vectoriel | remplacé par un rendu à sprites ; le plan reçu et la marche restent |
| `client/assets/` | sprites et provenance | nouveau dossier, fiche de provenance (VD4) |
| `tools/` | rendu des modèles en sprites | nouvel outil hors du jeu |
| `crates/`, `schemas/`, `data/` | aucune | aucun changement : la vue, le plan et les écrans ne changent pas |

## 7. Modification des documents (à appliquer après acceptation)

1. `docs/decisions/2026-11-29-vue-de-dessus.md` : statut « acceptée, modifiée par 2026-11-30-vue-trois-quarts-du-vaisseau.md ».
2. `docs/experience-joueur.md`, question 3.1 : remplacer « vue de dessus » par le renvoi à la présente décision.
3. `docs/feuille-de-route.md`, ligne « Technologie du client » : ajouter la vue en trois quarts pré-rendue comme forme retenue de l'intérieur d'un vaisseau.
