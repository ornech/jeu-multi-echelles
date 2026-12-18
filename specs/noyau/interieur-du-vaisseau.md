# Composant : l'intérieur d'un vaisseau à l'écran

- Statut : retirée sur ordre de JF du 2026-12-04, code supprimé ; remplacée par `specs/noyau/bord-du-vaisseau.md`
- Date : 2026-11-30
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3), hors porte G2 ; déclencheur fixé par `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md`
- Décisions servies : `docs/decisions/2026-11-30-vue-trois-quarts-du-vaisseau.md` (TQ1 à TQ8), qui modifie VD1 de `docs/decisions/2026-11-29-vue-de-dessus.md` ; `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ1 à IJ5) ; `docs/decisions/2026-11-29-mfd-et-installations-de-bord.md` (IB1, IB4, IB5) ; `docs/decisions/2026-11-29-mfd-de-base.md` (MB1, MB4, MB5) ; `docs/decisions/2026-11-20-interface-visualisation.md` (§2, §4)
- Suppose : `specs/noyau/vue-du-vaisseau.md` (révisée), `specs/noyau/classes-et-prereglages.md` (section 3.4, plan de la classe), `specs/noyau/client-panneaux.md`

## 1. Objet

Le panneau de la vue `vessel` montre le **pont du vaisseau du personnage en vue trois quarts** : le dessus du sol, le dessus et la face avant des cloisons et du mobilier, la coque autour des pièces, puis le vide. Le personnage s'y déplace ; la caméra le suit et cadre la pièce où il se tient et ses voisines. **Tout ce qui est dessiné vient de la vue** : le plan du pont est une donnée de la fiche de classe (IJ4), transmise déjà calculée — places de module remplies, pièces sans système retirées. Le client ne possède aucun agencement, ne garde que l'apparence (VD3, TQ2, TQ3) et ne lit aucun fichier de `data/` (A15).

L'apparence est faite de **sprites pré-rendus** (TQ2) : cloisons, portes et pupitre photographiés hors du jeu depuis le pack CC0, sol, bords bas et personnage engendrés par le même outil, tous retouchés et posés en 2D (section 3.2). Aucun moteur 3D ne tourne à l'exécution.

La marche dans le plan est un **affichage local et provisoire** (IJ3) : rien n'est écrit, aucun fait n'est produit, le monde ignore dans quelle pièce se tient le personnage.

Le premier résultat (TQ8) est la **passerelle et la coursive** du cargo léger : ce sont les pièces de référence pour juger l'image. Tout le pont est dallé avec le même jeu, mais seules ces deux pièces reçoivent leur mobilier ; les autres restent nues jusqu'à validation. Restriction provisoire, marquée `@simplification`, que l'incrément suivant lève. Un second pont engendré, celui de la navette de ceinture, se visite de la même façon (`IT-T10`).

Hors périmètre : le contenu des écrans autres que DATA et l'attente ; l'état perçu des composants ; l'accès réel aux écrans (IB5) ; les ponts multiples, les actions, l'accès en jeu aux autres vaisseaux ; le son et la lumière dynamique (TQ7).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| A15 : le client ne reçoit que des croyances | `docs/architecture.md` §12 |
| A12 : aucune chaîne affichable hors des catalogues | `docs/architecture.md` §12 |
| `IJ1` à `IJ5` | plan à l'écran, marche locale, plan de la classe, places par ordre |
| `TQ1` à `TQ8` | trois quarts, sprites pré-rendus, retouche, coque, caméra, écrans, son plus tard, premier résultat |
| `VD2` à `VD5` | 2D en couches, apparence côté client, assets CC0 et provenance |
| `IB1`, `IB4`, `IB5` | écrans de la passerelle et des modules |
| `MB1`, `MB4`, `MB5` | DATA commun, aucune donnée de soute |
| structure toujours visible, tout visible est un objet du monde | `docs/decisions/2026-11-20-interface-visualisation.md` §2 et §4 |

Les décisions qui portent ces exigences sont celles de l'en-tête.

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | vue `vessel` | le message conforme à `schemas/views/vessel.schema.json`, champs `screens` et `plan` compris |
| entrée | `client/locale/fr.po` | les textes des pièces fixes, des places de module, des écrans et de l'attente |
| entrée | `client/assets/deck/` | les sprites pré-rendus et leur fiche de provenance |
| sortie | écran | le pont en trois quarts dans la zone d'écran ; un écran plein cadre à l'ouverture d'un poste |
| sortie | refus | `panel.error.invalid_view` (vue non conforme) |

### 3.1 Le plan reçu et ce qui en est montré

- **Cadre** : celui de la scène du client (`client/interieurs/<classe>.tscn`) ; le serveur n'envoie plus `plan.hull` (PS4, 2026-12-13). La coque est dessinée autour des pièces ; au-delà, le vide. Le client ne redimensionne ni ne déplace le cadre.
- **Pièces fixes** : `bridge`, `airlock`, `corridor`, `quarters`, `mess` — toujours dessinées. La passerelle est celle de `kind` `bridge` ; c'est là que se consulte DATA (MB4).
- **Pièce de système** : porte `category` ; dessinée comme la vue la donne, nommée `system_category.<category>`, traduite.
- **Place de module** : porte `module` quand elle est occupée ; son nom est alors la désignation du module, traduite. Une place vide n'a pas de `module` : elle est dessinée et nommée `interior.place_libre`. Le remplissage est calculé par le noyau, jamais par le panneau (IJ5).
- **Portes** : celles de la scène du client (ou du rendu par défaut d'une classe sans scène), jamais d'autre ; le serveur n'envoie plus `plan.doors`. Une porte coulisse quand le personnage approche à moins de deux mètres ; son ouverture est le rectangle de la porte, la cloison s'interrompt sur cette largeur.
- **Coupe** : une cloison haute placée entre la caméra et la pièce du personnage la cacherait ; elle est alors abaissée à son bord bas, et la porte qu'elle porte disparaît avec elle. Cloisons et portes reprennent leur hauteur dès que le personnage quitte la pièce cachée. La coupe ne change ni le plan, ni la marche, ni la vue (section 3.2).
- **Postes** : la passerelle porte un poste, DATA. Une place de module porte un poste si la vue déclare un écran dont `where` est l'identifiant de ce module. Aucune autre pièce n'a de poste. Le poste est un pupitre au centre de la pièce, jamais une étiquette au sol.
- **Écrans** : DATA affiche la fiche de la vue, ligne par ligne. L'écran d'un module affiche son nom traduit et `interior.screen_waiting` ; aucune valeur n'est inventée (IT-I3), aucune quantité de soute n'est montrée (MB1). Tout écran ouvert occupe le plein cadre (TQ6).
- **Personnage** : au départ, au centre de la passerelle. Il se déplace au clavier, arrêté par les cloisons, dans les limites du cadre ; aucun déplacement ne sort du plan. Son sprite regarde dans la direction du déplacement et s'anime en marchant. Rien n'est écrit (IJ3).
- **Caméra** : elle suit le personnage et zoome sur la pièce courante et ses voisines ; le zoom se règle à la molette dans des bornes fixes. Le nom de la pièce est affiché à l'écran, jamais peint sur le sol (TQ5).

### 3.2 Projection et sprites

**Projection.** Les mètres du plan sont projetés en unités projetées par des constantes du client (VD3, TQ1) :

- `sx = (x − z) / √2`
- `sy = (x + z) / (2√2) − (√3/2) · h`

Un carreau de 2 m se dessine en losange 2:1 ; `h` vaut zéro au sol et la hauteur de la cloison à son sommet. Ces formules sont l'identité du panneau, pas une donnée du monde.

**Sprites.** Un outil hors du jeu (`tools/sprites/`) rend sous une caméra orthographique fixe — lacet 45°, site 30° — dans une image 512 × 512, à 128 pixels par unité projetée, ancre au pixel (256, 384), fond transparent, puis retouche chaque image (ombre peinte, lumière de contour, trait sombre, usure légère) pour ne pas reproduire le rendu 3D temps réel refusé (TQ3). Il écrit les PNG et `PROVENANCE.md` dans `client/assets/deck/` ; les modèles ne sont pas versionnés. Le client ne charge que des PNG : aucun `.glb`, aucun `.gltf`, aucun moteur 3D à l'exécution (TQ2, IT-I7).

Les cloisons, les portes et le pupitre viennent des modèles du pack Quaternius, lus par un chemin passé en argument. **Le sol et les bords bas sont engendrés** par le même outil à partir de primitives, comme le personnage : les dalles du kit laissent une fente et un listel peint à chaque joint et ne pavent pas sans trou (constat de JF, 2026-11-30). La plaque engendrée couvre exactement son carreau, son joint fait 2 cm et ses boulons sont aux quatre coins ; le bord bas est un muret de 0,35 m (0,4 m pour la coque). Les deux restent des sprites pré-rendus par la même caméra (TQ2) ; cet écart d'image est signalé et à confirmer par JF.

| Sprite | Emploi |
| --- | --- |
| `floor_2m`, `floor_1m` | plaque de pont engendrée, 2 m ou bande de 1 m |
| `wall_x_2m`, `wall_x_1m`, `wall_z_2m`, `wall_z_1m` | cloison pleine de 2,2 m, le long de x (nord) ou de z (ouest) |
| `hull_floor_2m`, `hull_floor_1m` | plancher de coque autour des pièces |
| `hull_wall_x_2m`, `hull_wall_z_2m` | muraille de coque, haute de 2,4 m |
| `door_x_1m`, `door_x_2m`, `door_z_1m`, `door_z_2m` | panneau coulissant |
| `console` | pupitre d'un poste |
| `character_<direction>_<frame>` | personnage, quatre directions, deux images de marche |
| `trim_x_2m`, `trim_x_1m`, `trim_z_2m`, `trim_z_1m` | bord bas engendré des côtés sud et est, et d'une cloison coupée |

**Ordre de dessin.** Sol et coque, puis bords bas, puis cloisons hautes et portes, puis mobilier et personnage triés par profondeur projetée ; le panneau de porte passe sous la cloison qui le reçoit. L'ombre de contact est peinte dans le sprite. L'ensemble est dessiné au-dessus du vide du panneau.

### 3.3 Refus

| Motif | Cas |
| --- | --- |
| `panel.error.invalid_view` | la vue n'est pas conforme à son schéma — plan absent, catégorie hors de la liste (comportement des panneaux) |

Un refus remplace le contenu de la zone ; jamais un plan partiel, ni le restant de la vue précédente. Un plan inapplicable n'existe pas : ses contrôles appartiennent au chargeur (`classes-et-prereglages.md`, section 3.9) et à la vue.

## 4. Invariants

- `IT-I1` Le plan ne montre que le vaisseau du personnage ; aucun autre vaisseau, aucun autre personnage.
- `IT-I2` Rien n'est écrit : marcher, ouvrir un écran, changer de pièce ne produisent ni fait, ni requête, ni empreinte d'état modifiée (IJ3).
- `IT-I3` Aucune valeur du monde n'est inventée : les pièces et les portes viennent de la vue, les postes de la vue, les noms des désignations et des catégories ; aucun nombre tiré d'une fiche n'est affiché.
- `IT-I4` Aucun texte affichable hors de `client/locale/` ; aucun accès aux fichiers de `data/` (A15, A12).
- `IT-I5` Le plan affiché est exactement celui de la vue : le client n'ajoute, ne retire ni ne déplace aucune pièce ni aucune porte. Le premier incrément ne meuble que la passerelle et la coursive (TQ8) ; cette restriction est provisoire et ne touche ni les pièces ni les portes.
- `IT-I6` Aucune donnée de soute n'est montrée (MB1) : le poste de la place de la soute s'ouvre sur le nom de l'écran et l'attente, jamais sur une quantité.
- `IT-I7` Aucun modèle 3D n'est chargé à l'exécution : le client ne contient ni `.glb`, ni `.gltf`, ni appel à un nœud 3D (TQ2).
- `IT-I8` L'écran d'un module déclaré par la vue s'ouvre plein cadre ; DATA montre la fiche, les autres montrent leur nom et l'attente. La passerelle n'a qu'un poste, DATA.
- `IT-I9` La caméra suit le personnage et le garde dans la zone visible ; son zoom reste dans les bornes.
- `IT-I10` La coque est visible autour des pièces, le vide au-delà ; chaque image vient de `client/assets/deck/` et figure dans `PROVENANCE.md`.

## 5. Critères d'acceptation

Tests dans `client/tests/`, lancés par `tools/verifier.sh` ; `IT-T06` en Python.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `IT-T01` | section 3.1 | Les pièces et portes de la vue sont dessinées, les noms traduits, rien peint sur le sol ; une pièce que la vue ne donne pas n'apparaît pas. | exemple |
| `IT-T02` | section 3.1, `IT-I8` | La passerelle porte un poste qui ouvre DATA ; la place d'un module dont la vue déclare l'écran porte un poste qui ouvre cet écran ; une place vide n'a pas de poste. | exemple |
| `IT-T03` | `IT-I5` | Deux vues de la même classe dont l'une a un plan modifié donnent deux dessins différents, aux pièces de la vue. | métamorphique |
| `IT-T04` | section 3.3 | Une vue sans `plan` et une catégorie inconnue donnent `panel.error.invalid_view`, sans reste de l'affichage précédent. | négatif |
| `IT-T05` | `IT-I4` | Sans fichier de `data/` ni d'agencement côté client, le panneau produit le plan à partir de la seule vue (le dossier de test n'en fournit aucun autre). | propriété |
| `IT-T06` | `IT-I4` | Les noms des cinq genres de pièce fixe, `interior.place_libre`, `interior.screen_waiting`, `screen.data` et `system_category.<id>` pour chaque catégorie de `data/catalogue/systemes.json` existent dans les deux `fr.po`, avec la même traduction. | propriété |
| `IT-T07` | section 3.1 | Les cloisons arrêtent le personnage ; il ne sort pas du cadre. | propriété |
| `IT-T08` | `IT-I2` | Marcher, ouvrir et fermer un écran n'envoie aucune requête ni aucun fait. | propriété |
| `IT-T09` | section 3.1 | Deux modules du même modèle occupent deux places, chacune avec son poste ; aucune quantité n'est affichée. | exemple |
| `IT-T10` | section 3.1 | Sur l'exemple de la navette, les dix pièces sont dessinées et nommées, chaque salle et la place vide se rejoignent par leur porte, et le poste de la passerelle ouvre DATA. | exemple |
| `IT-T11` | section 3.2, `IT-I10` | Chaque pièce est dallée jusqu'à ses bords ; ses bords nord et ouest portent une cloison haute, sauf derrière la pièce du personnage (coupe) ; la coque, plus grande que les pièces, entoure l'ensemble. | propriété |
| `IT-T12` | section 3.2 | Un carreau de 2 m a un rapport 2:1 ; l'ancre du sprite du personnage tombe sur sa position projetée. | propriété |
| `IT-T13` | section 3.1, `IT-I9` | Après une marche, le centre de la caméra se rapproche du personnage projeté, le personnage reste dans la zone visible, et la molette change le zoom sans sortir des bornes. | propriété |
| `IT-T14` | section 3.1, `IT-I5` | Le premier incrément meuble la passerelle (pupitre) et la coursive (portes) ; une porte disparaît avec la cloison coupée ; les autres pièces sont dallées et closes, sans mobilier ; la restriction est marquée provisoire. | exemple |
| `IT-T15` | `IT-I10` | `client/assets/deck/PROVENANCE.md` nomme Quaternius, CC0 1.0, la source, le miroir et le statut `a-verifier` ; chaque PNG du dossier y figure. | propriété |
| `IT-T16` | `IT-I6`, `IT-I8` | L'écran de la soute montre son nom traduit et `interior.screen_waiting`, aucun chiffre ni aucune quantité ; DATA montre la fiche. | exemple |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| le personnage n'est pas à bord | la vue le refuse déjà ; le panneau affiche le refus, comme aujourd'hui |
| place de module vide | dessinée, nommée `interior.place_libre`, sans poste |
| deux modules du même modèle | deux places, deux postes ; aucune quantité affichée |
| plusieurs écrans à la passerelle | un seul poste, DATA ; les autres écrans de la passerelle restent sans poste dans cet incrément |
| catégorie de la classe sans système à bord | le noyau retire sa pièce de la vue ; le panneau ne la voit pas |
| caméra au bord du pont | le centre est retenu dans le cadre projeté ; le vide reste visible au-delà de la coque |
| sprite absent du dossier | défaut de fabrication, signalé par `IT-T11` ; la vue n'est pas refusée |

## 7. Choix techniques (tranchés par Claude, signalés)

- **Constantes de projection** : lacet 45°, site 30°, 128 pixels par unité, ancre (256, 384), zoom 110 pixels par unité par défaut (70 à 180), suivi amorti (facteur 8 par seconde), porte à 2 m. Constantes du panneau, pas des données.
- **Hauteurs** : cloison 2,2 m, muraille de coque 2,4 m, bord bas 0,35 m (0,4 m pour la coque), pupitre 1,1 m, personnage 1,7 m. Choix d'affichage signalés, à remplacer par le mobilier spécifié.
- **Postes et étiquettes** : faute d'ancre dans le plan, poste et départ du personnage sont au centre de leur pièce ; les noms sont les désignations de la vue — `interior.piece.<genre>`, `interior.place_libre`, `screen.*`, `system_category.<code>`.
- **Commandes** : les flèches font marcher le personnage ; `ui_accept` (Entrée) ouvre ou ferme l'écran du poste où il se tient ; la molette règle le zoom. Valeurs du panneau, pas des données.
- **Écrans** : DATA montre son titre, puis la fiche ligne par ligne ; un autre écran montre son titre et `interior.screen_waiting`, sans aucune valeur. Le pont est masqué tant que l'écran est ouvert.
- **Rendu hors du jeu** : `tools/sprites/` est un outil, pas un composant du client ; il prend le chemin du pack en argument et n'est pas lancé par `tools/verifier.sh`. Les PNG et `PROVENANCE.md` sont versionnés ; les modèles ne le sont pas. Retouche : ombre de contact peinte, lumière de contour, trait sombre d'un pixel, usure par bruit déterministe léger.
- Aucun son ni lumière dynamique dans cet incrément (TQ7).

## 8. Questions ouvertes

- Contenu des autres écrans (NAV, PROP, COMM, cargo) : `docs/decisions/2026-11-29-mfd-de-base.md`.
- Présence réelle du personnage dans une pièce et temps de trajet : l'action de déplacement, phase 3 (IB5, IJ3).
- Mobilier, ancres et orientation des pièces ; ponts multiples.
- Apparence définitive et retouche validée par JF (TQ3).

## 9. Sources

Les sprites viennent du pack « Ultimate Modular Sci-Fi » de Quaternius, CC0 1.0, cité en VD5 [@quaternius2021scifi] ; la fiche de provenance porte le statut `a-verifier` ; aucune valeur du monde n'est tirée des images. Les valeurs du plan gardent le statut de la fiche de classe (DÉCISION DE CONCEPTION, provisoire) ; les couleurs, hauteurs et échelles sont des constantes du client, sans portée sur le monde.
