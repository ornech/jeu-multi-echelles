# Composant : l'intérieur d'un vaisseau à l'écran

- Statut : validée par Claude sur délégation de JF le 2026-11-30, à confirmer par JF ; complétée le 2026-11-30 (visite d'un second pont engendré, `IT-T10`)
- Date : 2026-11-30
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3), hors porte G2 ; déclencheur fixé par `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md`
- Décisions servies : `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ1 à IJ5), `docs/decisions/2026-11-29-vue-de-dessus.md` (VD1 à VD4), `docs/decisions/2026-11-29-mfd-et-installations-de-bord.md` (IB1, IB4, IB5), `docs/decisions/2026-11-29-mfd-de-base.md` (MB1, MB4, MB5), `docs/decisions/2026-11-20-interface-visualisation.md` (§2, §4)
- Suppose : `specs/noyau/vue-du-vaisseau.md` (révisée), `specs/noyau/classes-et-prereglages.md` (section 3.4, plan de la classe), `specs/noyau/client-panneaux.md`

## 1. Objet

Le panneau de la vue `vessel` affiche le **pont du vaisseau du personnage vu de dessus** : les pièces, les portes, les postes où l'on consulte un écran, et le personnage lui-même. **Tout ce qui est dessiné vient de la vue** : le plan du pont est une donnée de la fiche de classe (IJ4), que le noyau transmet déjà calculé — places de module remplies, pièces sans système retirées. Le client ne possède aucun agencement propre ; il ne garde que l'apparence (VD3) et ne lit aucun fichier de `data/` (A15).

Le personnage marche dans le plan ; c'est un **affichage local et provisoire** (IJ3) : rien n'est écrit, aucun fait n'est produit, le monde ignore dans quelle pièce il se trouve.

Un second pont engendré, celui de la navette de ceinture, se visite de la même façon : c'est le premier pas de la visite des vaisseaux engendrés, pièce par pièce (`IT-T10`).

Hors périmètre : le contenu des écrans autres que DATA ; l'état perçu des composants ; l'accès réel aux écrans (IB5) ; les ponts multiples ; les actions ; l'accès en jeu aux autres vaisseaux (la visite d'un second pont passe par une vue d'exemple) ; les sprites et le son.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A15 : le client ne reçoit que des croyances | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-frontiere-client.md` |
| A12 : aucune chaîne affichable hors des catalogues | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |
| `IJ1` à `IJ5` | plan à l'écran, marche locale, plan de la classe, places par ordre | `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` |
| `VD1` à `VD4` | vue de dessus, 2D en couches, apparence, assets | `docs/decisions/2026-11-29-vue-de-dessus.md` |
| `IB1`, `IB4`, `IB5` | écrans de la passerelle et des modules | `docs/decisions/2026-11-29-mfd-et-installations-de-bord.md` |
| `MB1`, `MB4`, `MB5` | DATA commun, aucune donnée de soute | `docs/decisions/2026-11-29-mfd-de-base.md` |
| structure toujours visible, tout visible est un objet du monde | `docs/decisions/2026-11-20-interface-visualisation.md` §2 et §4 | idem |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | vue `vessel` | le message conforme à `schemas/views/vessel.schema.json`, champs `screens` et `plan` compris |
| entrée | `client/locale/fr.po` | les textes des pièces fixes, des places de module et des écrans |
| sortie | écran | le plan dans la zone d'écran |
| sortie | refus | `panel.error.invalid_view` (vue non conforme) |

### 3.1 Le plan reçu

- **Cadre** : `plan.hull`, `[longueur, largeur]` en mètres, celui de la classe. Le client met à l'échelle ; l'échelle est une constante d'affichage.
- **Pièces fixes** : `bridge`, `airlock`, `corridor`, `quarters`, `mess` — toujours dessinées. La passerelle est celle de `kind` `bridge` ; c'est là que se consulte l'écran DATA (MB4).
- **Pièce de système** : porte `category` ; dessinée comme la vue la donne, nommée `system_category.<category>`, traduite.
- **Place de module** : porte `module` quand elle est occupée ; son nom est alors la désignation du module, traduite. Une place vide n'a pas de `module` : elle est dessinée et nommée `interior.place_libre`. Le remplissage est calculé par le noyau, jamais par le panneau (IJ5).
- **Portes** : dessinées telles que `plan.doors` les donne ; le panneau n'en crée ni n'en retire.
- **Postes** : la passerelle porte toujours un poste (DATA). Une place de module porte un poste si la vue déclare un écran dont `where` est l'identifiant de ce module. Aucune autre pièce n'a de poste. Le poste est au centre de la pièce ; le personnage s'y tient pour consulter.
- **Personnage** : au départ, au centre de la passerelle. Il se déplace au clavier, arrêté par les cloisons, dans les limites du cadre ; aucun déplacement ne sort du plan. Rien n'est écrit (IJ3).
- **Poste ouvert** : seul DATA s'ouvre ; il affiche la fiche de la vue, ligne par ligne, comme la fiche texte d'avant. Un poste d'un autre écran se reconnaît mais ne s'ouvre pas : son contenu n'est pas spécifié.
- **Cadre affiché** : le nom de la pièce où se tient le personnage est affiché ; aucun nombre n'est inventé (ni couchette, ni effectif, ni charge).

### 3.2 Apparence

Le premier incrément dessine le pont à la main : sol, cloisons, portes, halo des postes, ombres et lumière peints par le panneau, sans fichier d'image. Le plan reçu ne dit que des rectangles ; les couleurs, les effets et l'échelle sont des constantes du client (VD3). Les sprites du pack CC0 (VD4, VD5) et sa fiche de provenance viendront ensuite, sans changer le plan.

### 3.3 Refus

| Motif | Cas |
| --- | --- |
| `panel.error.invalid_view` | la vue n'est pas conforme à son schéma — plan absent, pièce sans `rect`, catégorie hors de la liste (comportement des panneaux) |

Un refus remplace le contenu de la zone ; jamais un plan partiel, ni le restant de la vue précédente. Un plan inapplicable n'existe pas : ses contrôles appartiennent au chargeur (`classes-et-prereglages.md`, section 3.9) et à la vue.

## 4. Invariants

- `IT-I1` Le plan ne montre que le vaisseau du personnage ; aucun autre vaisseau, aucun autre personnage.
- `IT-I2` Rien n'est écrit : marcher, ouvrir un écran, changer de pièce ne produisent ni fait, ni requête, ni empreinte d'état modifiée (IJ3).
- `IT-I3` Aucune valeur du monde n'est inventée : les pièces et les portes viennent de la vue, les postes de la vue, les noms des désignations et des catégories ; aucun nombre tiré d'une fiche n'est affiché.
- `IT-I4` Aucun texte affichable hors de `client/locale/` ; aucun accès aux fichiers de `data/` (A15, A12).
- `IT-I5` Le plan affiché est exactement celui de la vue : le client n'ajoute, ne retire ni ne déplace aucune pièce ni aucune porte.
- `IT-I6` Aucune donnée de soute n'est montrée (MB1) : le poste de la place de la soute se reconnaît, son contenu ne s'ouvre pas.

## 5. Critères d'acceptation

Tests dans `client/tests/`, lancés par `tools/verifier.sh` ; `IT-T06` en Python.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `IT-T01` | section 3.1 | Sur l'exemple, les pièces et les portes de la vue sont dessinées ; une pièce de système que la vue ne donne pas n'apparaît pas ; le nom de chaque pièce est traduit. | exemple |
| `IT-T02` | section 3.1, `IT-I6` | La passerelle porte un poste qui ouvre DATA ; la place d'un module dont la vue déclare l'écran porte un poste qui ne s'ouvre pas ; une place vide n'a pas de poste. | exemple |
| `IT-T03` | `IT-I5` | Deux vues de la même classe dont l'une a un plan modifié donnent deux dessins différents, aux pièces de la vue. | métamorphique |
| `IT-T04` | section 3.3 | Une vue sans `plan`, une pièce sans `rect` et une catégorie inconnue donnent `panel.error.invalid_view`, sans reste de l'affichage précédent. | négatif |
| `IT-T05` | `IT-I4` | Le panneau dessine à partir de la seule vue : sans fichier de `data/` ni d'agencement côté client, il produit le plan (test par absence : le dossier de test ne fournit aucun fichier au-delà de la vue). | propriété |
| `IT-T06` | `IT-I4` | Les noms des cinq genres de pièce fixe, `interior.place_libre`, `screen.data` et, pour chaque catégorie de `data/catalogue/systemes.json`, `system_category.<id>` existent dans `client/locale/fr.po` et dans `locale/fr.po`, avec la même traduction. | propriété |
| `IT-T07` | section 3.1 | Les cloisons arrêtent le personnage ; il ne sort pas du cadre. | propriété |
| `IT-T08` | `IT-I2` | Marcher, ouvrir et fermer un écran n'envoie aucune requête ni aucun fait. | propriété |
| `IT-T09` | section 3.1 | Deux modules du même modèle occupent deux places, chacune avec son poste ; aucune quantité n'est affichée. | exemple |
| `IT-T10` | section 3.1 | Sur l'exemple de la navette de ceinture, les dix pièces sont dessinées et nommées, chaque salle et la place vide se rejoignent par leur porte, et le poste de la passerelle ouvre DATA. | exemple |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| le personnage n'est pas à bord | la vue le refuse déjà ; le panneau affiche le refus, comme aujourd'hui |
| place de module vide | dessinée, nommée `interior.place_libre`, sans poste |
| deux modules du même modèle | deux places, deux postes ; aucune quantité affichée |
| plusieurs écrans à la passerelle | un seul poste ; seule DATA s'ouvre |
| catégorie de la classe sans système à bord | le noyau retire sa pièce de la vue ; le panneau ne la voit pas |
| aucun module à bord | toutes les places sont vides, aucune n'a de poste |

## 7. Choix techniques (tranchés par Claude, signalés)

- Étiquettes composées par le client — `interior.piece.<genre>`, `interior.place_libre`, `screen.data`, `system_category.<code>` — comme `category.<code>` au journal de bord ; convention à remplacer quand un fait portera ces clés (question ouverte de la vue du vaisseau).
- Le poste de la passerelle ouvre DATA, seul écran au contenu spécifié ; les écrans de base (navigation, propulsion, communications) ne sont pas dessinés séparément tant que leur contenu n'existe pas.
- **Ancrages** : faute d'ancre dans le plan, les postes et le départ du personnage sont au centre de leur pièce. C'est une constante d'affichage, pas une donnée ; un champ d'ancre viendra quand le mobilier sera spécifié.
- **Échelle** : les mètres de la vue sont multipliés par une constante du panneau pour tenir dans la zone d'écran. La largeur et la longueur de la vue ne sont jamais affichées comme des nombres.
- **Cloisons** : la collision se lit sur les rectangles des pièces ; une porte est un passage ouvert dans la cloison, pas un objet.
- Le personnage part de la passerelle ; ce point de départ est un affichage, pas un état du monde.
- **Commandes** : les flèches (`ui_left`, `ui_right`, `ui_up`, `ui_down`) font marcher le personnage ; `ui_accept` (Entrée) ouvre ou ferme l'écran du poste où il se tient. Un poste se consulte à moins de deux mètres de son centre. Ces valeurs sont des constantes du panneau, pas des données.
- L'écran DATA ouvert montre son titre `screen.data`, puis la fiche ligne par ligne comme avant ; le plan est alors masqué, et le nom de la pièce courante revient à la fermeture.
- **Conformité** : en plus du schéma, une pièce `system_room` exige une `categorie` présente dans `categories`, une place de module un `module` présent dans `modules`, un écran un `where` valant `bridge` ou un module à bord, et une porte deux pièces dessinées. Le panneau refuse ce qu'un noyau conforme ne produit pas (section 3.3, « catégorie hors de la liste »).
- Aucun fichier d'image ni de son dans cet incrément ; le son et la lumière de la maquette restent à intégrer avec la fiche de provenance (VD4).

## 8. Questions ouvertes

- Contenu des autres écrans (NAV, PROP, COMM, cargo) : `docs/decisions/2026-11-29-mfd-de-base.md`.
- Présence réelle du personnage dans une pièce et temps de trajet : l'action de déplacement, phase 3 (IB5, IJ3).
- Mobilier, ancres et orientation des pièces dans le plan.
- Ponts multiples et changement de pont.
- Apparence définitive, sprites CC0 et fiche de provenance.

## 9. Sources

Aucune : composant d'affichage. Les valeurs du plan gardent le statut de la fiche de classe (DÉCISION DE CONCEPTION, provisoire) ; les couleurs et l'échelle sont des constantes du client, sans portée sur le monde.
