# Composant : vue du vaisseau (écran DATA)

- Statut : validée pour le premier essai ; révision commandement-équipage acceptée par JF le 2026-12-02
- Date : 2026-11-29
- Porte visée : hors porte G2, sous la dérogation de `docs/decisions/2026-11-26-client-godot.md` (C3), étendue à cette vue par `docs/decisions/2026-11-29-vue-du-vaisseau.md` (acceptée)
- Décisions servies : `docs/decisions/2026-11-29-vue-du-vaisseau.md` (acceptée, modifiée), `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` (acceptée), `docs/decisions/2026-12-02-commandement-equipage-embarquement.md` (acceptée)
- Suppose : `specs/noyau/squelette-protocole.md` (section 6, vues), `specs/noyau/classes-et-prereglages.md` (section 3.7, valeurs d'un vaisseau), `specs/noyau/cargaison.md`, `specs/noyau/client-panneaux.md`, `specs/noyau/client-connexion.md`

## 1. Objet

Une troisième vue, `vessel`, alimente l'**écran du vaisseau** : d'une part la **fiche du vaisseau** du personnage, qui devient l'écran DATA consulté dans le plan, d'autre part les **écrans consultables** à bord, et le **plan du pont** de sa classe, que le client dessine. Elle traverse toute la chaîne : les fiches du catalogue entrent dans le journal comme faits de définition, le noyau calcule la vue à chaque lecture, le serveur la sert, l'agent de vues la transmet en une ligne et le panneau l'affiche.

Hors périmètre : le dessin du plan et son comportement (`specs/noyau/interieur-du-vaisseau.md`), le contenu des autres MFD (NAV, PROP, COMM, cargo), les règles détaillées d'embarquement et de débarquement, l'état perçu des composants, toute action depuis l'écran, l'actualisation automatique.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A15 : le client ne reçoit que des croyances | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-frontiere-client.md` |
| A12 : aucune chaîne affichable hors des catalogues | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |
| VV1 à VV4 | décision de la vue | `docs/decisions/2026-11-29-vue-du-vaisseau.md` |
| MB4 : écran commun DATA, sans données de soute | décision des MFD | `docs/decisions/2026-11-29-mfd-de-base.md` |
| calcul des valeurs d'un vaisseau | section 3.7 des classes | `specs/noyau/classes-et-prereglages.md` |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | requête | `{"request": N, "view": "vessel"}` sur la session (`QueryBody::Vessel`) |
| entrée | faits | définition des classes, systèmes embarqués, modules et propriétés ; lieu actuel du personnage ; équipage et présence de ses membres |
| sortie | vue | un message `view` conforme à `schemas/views/vessel.schema.json` |
| sortie | refus | `vessel.not_aboard` ou `vessel.incomplete` (section 3.3) |
| sortie | agent | `client --key <clé> view vessel --server <hôte:port> --trust <DER>` : la réponse du serveur, une ligne JSON sur la sortie standard |
| sortie | écran | l'entrée `client.view.vessel` dans la liste et le panneau `vessel` dans la zone d'écran |

### 3.1 Contenu de la vue

| Champ | Type | Contenu |
| --- | --- | --- |
| `type` | constante | `"view"` |
| `request` | entier | la requête à laquelle la vue répond |
| `view` | constante | `"vessel"` |
| `vessel` | entier ≥ 0 | identifiant du vaisseau, comme `place` pour la vue `position` |
| `name` | texte non vide | nom propre du vaisseau (donnée du monde, non traduite) |
| `vessel_class` | texte non vide | identifiant de la classe |
| `class_designation` | texte non vide | clé de libellé de la classe (`vessel_class.light_freighter`) |
| `module_places` | entier ≥ 0 | places de module de la classe |
| `crew` | liste | membres de l'équipage affecté au vaisseau et présents à bord, commandant compris s'il est présent |
| `properties` | liste | une entrée par propriété définie, par ordre d'identifiant de propriété (section 3.2) |
| `categories` | liste | les catégories où le vaisseau a au moins un système embarqué, dans l'ordre des catégories de la classe ; chaque entrée porte `category` et `systems` |
| `modules` | liste | une entrée par modèle de module à bord, par ordre d'identifiant de module ; chaque entrée porte `module`, `designation` et `count` |
| `screens` | liste | une entrée par écran consultable, avec le lieu où il se consulte (section 3.2) |
| `plan` | objet | le plan du pont de la classe, places de module remplies (section 3.2) |

Entrée de `properties` : `{property, designation, unit, value}` et, quand la classe déclare une valeur, `class_value`. `value` est la valeur calculée du vaisseau (section 3.7 des classes). Entrée de `systems` : `{onboard_system, designation, count}`. Entrée de `screens` : `{screen, designation, where}` ; `where` vaut `"bridge"` pour un écran de la passerelle, ou l'identifiant du module pour l'écran d'un module.

Entrée de `crew` : `{id, name}` et, si un rôle est déclaré, `role`. La liste ne contient que les membres d'équipage présents à bord ; passagers et visiteurs n'y figurent pas.

`plan` : `{hull, pieces, doors}`. `hull` est `[longueur, largeur]`, le cadre du plan en mètres, repris du fait de la classe. Entrée de `pieces` : `{piece, kind, rect}` et, pour une place de module occupée, `module` ; pour une pièce de système, `category`. `rect` est `[x, y, largeur, hauteur]`. Entrée de `doors` : `{between, rect}` ; `between` nomme deux identifiants de pièce.

Aucun champ n'est facultatif, hors `class_value` et, dans une pièce, `module` ou `category`. Aucun autre champ n'est admis.

### 3.2 Calculs

Le personnage est celui de la session. Le vaisseau est celui dont le personnage occupe actuellement le lieu ; le lien de commandement ne détermine pas la vue. Un joueur en visite voit donc le vaisseau visité. Aucun autre vaisseau n'est consulté. Cette résolution exige les faits de position `character.place.entered/left`, prévus pour la phase 4 ; le noyau actuel utilise encore le lieu de création.

- **Propriétés** : pour chaque propriété définie par le catalogue, le noyau donne la désignation, l'unité, la valeur déclarée par la classe si elle existe et la valeur du vaisseau. Une propriété absente de la classe et de toutes ses parties est omise.
- **Systèmes embarqués** : chaque composant installé est compté par modèle de système embarqué. La catégorie d'un modèle est celle de sa sorte dans la classe. Une catégorie sans système n'apparaît pas ; dans une catégorie, les modèles sont par ordre d'identifiant.
- **Modules** : chaque module installé est compté par modèle ; les modèles sont par ordre d'identifiant.
- **Équipage** : le noyau donne les membres de l'équipage unique du vaisseau qui sont présents à bord, par ordre d'identifiant. Le personnage commandant appartient à l'équipage de son vaisseau ; un PNJ embauché n'appartient qu'à un seul équipage. Les personnes embarquées comme passagers ou visiteurs ne sont pas membres de l'équipage et ne sont pas exposées par cette vue.
- **Écrans** : un système embarqué qui déclare un écran le fait consulter à la passerelle (IB1) ; un module qui déclare un écran le fait consulter à son emplacement (IB4, IB5). Un même écran déclaré par plusieurs systèmes ne donne qu'une entrée à la passerelle. Ordre : la passerelle d'abord, puis les modules par ordre d'identifiant ; dans un même lieu, par ordre de nom d'écran. Le nom d'écran et sa clé de libellé viennent du fait de définition ; l'écran DATA commun (MB4) n'en fait pas partie : le client l'ajoute.
- **Plan** : le noyau reprend le plan de la classe. Une pièce de système dont la catégorie n'a aucun système à bord est retirée ; une porte dont une pièce est retirée l'est aussi. Les places de module sont remplies par les modules à bord, une unité par place, par ordre d'identifiant de module, dans les places par ordre d'identifiant de pièce (IJ5) ; une place non remplie reste dans le plan, sans `module`. Les pièces sont par ordre d'identifiant de pièce.

Rien n'est écrit : la vue est recalculée à chaque lecture, jamais conservée (`classes-et-prereglages.md`, section 3.7).

### 3.3 Refus

| Motif | Cas |
| --- | --- |
| `vessel.not_aboard` | la place du personnage n'est pas celle d'un vaisseau : il n'est pas à bord |
| `vessel.incomplete` | une donnée du vaisseau manque (modèle, sorte, catégorie absents du catalogue ; propriété exigée incomplète). Le chargeur l'interdit ; ce motif ne répond qu'à un journal écrit par d'autres moyens |

Un refus remplace la vue ; aucune partie n'est affichée.

## 4. Invariants

- `VV-I1` La vue montre le vaisseau du lieu actuellement occupé par le personnage et les membres de son équipage présents à bord ; elle ne montre ni autre vaisseau, ni passager, ni visiteur.
- `VV-I2` Aucune donnée de la soute : ni contenu de caisson, ni cargaison (MB1 et VV3).
- `VV-I3` La requête ne change rien : aucun fait, aucune empreinte d'état modifiée (A15).
- `VV-I4` Tout identifiant, clé de libellé et valeur de la vue vient des faits ; le panneau n'écrit aucune donnée du monde.
- `VV-I5` Aucun texte traduit ne traverse le protocole : la vue porte des clés, le client les traduit (A12).
- `VV-I6` Une donnée illisible donne un refus, jamais une vue partielle (VV4).

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Emplacement |
| --- | --- | --- | --- |
| VV-T01 | section 3.2 | Sur le monde de référence, l'Aube donne sa classe, quatre places de module, les six propriétés avec leurs valeurs (masse déclarée 15 000 kg, masse 60 000 kg, poussée 1 216 440 N, vitesse d'éjection 1 000 000 m/s, capacité 24 000 kg, quatre caissons, capacité d'un caisson 10 000 kg), ses systèmes par catégorie, ses modules et ses écrans : communications, navigation et propulsion à la passerelle, cargo à la soute ; son plan de 60 × 18 m avec ses pièces fixes, ses sept pièces de système à bord et ses quatre places de module, dont la première porte la soute et la deuxième l'infirmerie. | `crates/world/tests/` |
| VV-T02 | section 3.3 | Un personnage sur une station reçoit `vessel.not_aboard`. | `crates/world/tests/` |
| VV-T03 | `VV-I3` | La requête laisse l'empreinte d'état inchangée. | `crates/kernel/tests/` |
| VV-T04 | section 3.1 | La requête `{"request":1,"view":"vessel"}` se lit ; un champ en trop est refusé. | `crates/protocol/tests/messages.rs` |
| VV-T05 | section 3.1 | La vue s'écrit sous la forme du schéma et l'exemple de `tests/protocol_examples` y est conforme. | `crates/protocol/tests/messages.rs`, `tools/check_protocol_examples.py` |
| VV-T06 | section 3.1 | Le serveur traduit la requête en vue du noyau et les refus en motifs. | `crates/server/tests/` |
| VV-T07 | section 3 | L'agent de vues écrit la vue en une ligne et sort avec 0. | `crates/client/tests/end_to_end.rs` |
| VV-T08 | section 3.1 | Le panneau affiche l'exemple attendu et refuse toute vue non conforme, à chaque niveau. | `client/tests/run_tests.gd` |
| VV-T09 | `VV-I5` | Chaque identifiant affiché par le panneau et l'agent est traduit dans `client/locale/fr.po`, avec la traduction de `locale/fr.po` (PN-I5). | `tests/tools/test_client_panels.py` |
| VV-T10 | section 7 | Chaque catégorie de `data/catalogue/systemes.json` a sa clé `system_category.<id>` dans les deux catalogues. | `tests/tools/test_client_panels.py` |
| VV-T11 | section 3.2 | Deux systèmes qui déclarent le même écran ne donnent qu'une entrée à la passerelle ; un module sans écran n'en ajoute aucune ; l'ordre est la passerelle, puis les modules par identifiant, et le nom d'écran dans un même lieu. | `crates/world/tests/` |
| VV-T12 | section 3.2 | Le plan de l'Aube a le cadre de sa classe, toutes ses pièces fixes, une pièce par catégorie à bord et aucune pour les catégories sans système ; ses portes ne nomment que des pièces présentes. | `crates/world/tests/` |
| VV-T13 | section 3.2 | Avec deux modules à bord, les deux premières places portent `hold` puis `infirmary` ; avec un module de plus, la troisième reçoit le suivant ; une place vide n'a pas de `module`. | `crates/world/tests/` |
| VV-T14 | `VV-I1` | Un joueur commandant le vaisseau A, mais en visite autorisée à bord du vaisseau B, reçoit la vue de B ; son lien de commandement avec A ne change pas la sélection. | `crates/world/tests/` |
| VV-T15 | `VV-I1` | La liste `crew` contient les membres de l'équipage présents à bord, y compris le commandant s'il est présent, et exclut passagers, visiteurs et membres de l'équipage absents. | `crates/world/tests/` |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| le personnage n'est pas à bord | `vessel.not_aboard` |
| une propriété n'a de valeur ni dans la classe ni dans les parties | la propriété est omise |
| une propriété exigée manque à une partie | `vessel.incomplete` |
| une catégorie de la classe sans système à bord | elle n'apparaît pas |
| deux modules du même modèle | une entrée, `count` à deux |
| vaisseau sans système ni module | listes vides, propriétés de la classe seule |
| un système sans écran | il n'ajoute aucun écran |
| deux systèmes qui déclarent le même écran | une seule entrée, à la passerelle |
| un module sans écran | aucun écran ajouté |
| une catégorie de la classe sans système à bord | sa pièce et ses portes sont retirées du plan |
| aucune place de module | le plan garde ses pièces fixes et ses pièces de système |
| autant de modules que de places | chaque place porte un module, aucune n'est vide |

## 7. Choix techniques (tranchés par Claude, signalés)

- Le vaisseau est trouvé en parcourant les places constituées par les immatriculations : aucun index inverse n'est conservé (une seule source, le fait).
- La liste des propriétés vient du catalogue, pas du code : ajouter une propriété à une fiche suffit à la faire apparaître.
- Aucune clé de libellé de catégorie n'entre dans le journal ; le panneau la compose `system_category.<code>`, comme `category.<code>` au journal de bord. `VV-T10` fixe la convention jusqu'à ce qu'un fait porte ces clés (question ouverte de la décision).
- L'identifiant du vaisseau traverse le protocole comme celui du lieu : ce n'est pas un fait, seulement un numéro d'entité (A15).
- Le panneau affiche une ligne par propriété : la valeur déclarée par la classe quand elle existe, puis la valeur du vaisseau quand elle en diffère ou qu'aucune valeur de classe n'existe.
- Termes ajoutés au glossaire : vue du vaisseau (`VesselView`).
- Les écrans sont déjà dans les faits de définition (`vessel.system.defined`, `vessel.module.defined` ; `specs/noyau/classes-et-prereglages.md`, section 3.6) : le catalogue du noyau les conserve et la vue les rend. Aucun fait n'est ajouté.
- Le plan entre dans le fait `vessel.class.defined`, qui le portait déjà en partie (places de module) ; le format des faits reste en version 1 et aucun convertisseur n'est écrit, les bases d'essai étant recréées (`classes-et-prereglages.md`, section 3.8).
- Le remplissage des places et le retrait des pièces se calculent dans le noyau, pas dans le client : la vue est déjà dessinable telle quelle, et le panneau n'a aucune règle du monde.
- Exemples : `client/examples/vessel.json` et une entrée de `tests/protocol_examples/examples.json`.

## 8. Questions ouvertes

- Q1 : les clés de libellé des catégories de système n'entrent pas dans le journal ; le client les compose. À remplacer quand un fait les portera.
- Q2 : l'actualisation de la vue attend l'agent durable (CG4, provisoire).
- Q3 : l'état perçu d'un système embarqué ou d'un module, et les autres MFD, demandent une spécification à part.

## 9. Sources

Aucune : composant technique. Les valeurs affichées sont celles des fiches du catalogue et gardent leur statut.
