# Décision : le plan du vaisseau remplace la fiche à l'écran

- **Date** : 2026-11-30
- **Statut** : acceptée (JF, 2026-11-30, questions fermées : le plan remplace la fiche ; marche locale au client ; agencement dans la fiche de classe ; modules par ordre d'identifiant), modifiée par `2026-12-06-fonctions-et-objets-installes.md` et, pour IJ4, par `2026-12-13-plan-de-pont-source-unique-client.md` ; rédaction par Claude
- **Modifie** : `2026-11-29-vue-du-vaisseau.md` (VV1 et VV2 : la vue `vessel` devient l'écran du vaisseau, un plan de dessus ; la fiche devenue l'écran DATA du plan), `2026-11-29-vue-de-dessus.md` (déclencheur de la vue de dessus fixé)
- **Concerne** : `2026-11-29-mfd-de-base.md` (MB5 conservée, provisoire), `2026-11-29-mfd-et-installations-de-bord.md` (IB1, IB4, IB5), `2026-11-20-interface-visualisation.md` (§2 et §4 restent entiers), `2026-11-26-client-godot.md` (C3 : dérogation, la vue existe déjà)
- **Origine** : message de JF du 2026-11-30 (« Reprend le travail sur la vue vaisseau intérieur ») et réponses aux questions fermées du même jour ; la maquette jetable `tools/panel_test/` a servi de référence visuelle

## 1. Problème

La vue `vessel` montre la fiche du vaisseau en texte. La décision `2026-11-29-vue-de-dessus.md` a choisi de voir l'intérieur d'un vaisseau en plan de dessus, mais aucun écran ne l'affiche : la maquette jetable le fait en lisant directement les fiches du catalogue, ce que le client réel n'a pas le droit de faire (A15, il ne reçoit que des vues). La fiche texte et le plan ne peuvent pas occuper tous deux l'écran du vaisseau.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| IJ1 | Le **plan de dessus remplace la fiche** à l'écran : la vue `vessel` devient l'écran du vaisseau, avec les pièces du pont, les écrans consultables et le personnage. |
| IJ2 | La fiche ne disparaît pas : elle devient l'**écran DATA**, consulté dans le plan, à la passerelle (MB4). |
| IJ3 | Le déplacement du personnage à bord est **local au client** pour ce premier incrément : le monde ne sait pas dans quelle pièce il se trouve. La simplification MB5 reste en vigueur : tout personnage à bord consulte les écrans de base. |
| IJ4 | L'agencement du pont est une **donnée du monde** : la **fiche de classe** déclare les pièces, leurs rectangles, les portes et les places de module. Deux vaisseaux d'une même classe ont le même plan (celle de VV2, complétée). |
| IJ5 | Les modules installés remplissent les places de module **par ordre d'identifiant de module**, dans les places prises par ordre d'identifiant de place ; une place non remplie reste vide et visible. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée. IJ3 est une **simplification provisoire** : elle sera remplacée par la présence du personnage dans le monde (IB5), avec une action de déplacement et un temps de trajet. Les rectangles du plan sont des **valeurs de catalogue** ; leur statut est obligatoire, leur source facultative.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| agencement | la disposition des pièces est **déclarée par la classe** (IJ4) et transmise par la vue ; le client ne possède aucun agencement propre. VD3 garde son sens : ce que décrit la recette du client est l'apparence — sols, couleurs, lumière —, pas la disposition |
| cadre du plan | le cadre est la coque de la classe, `dimensions_m.largeur` × `dimensions_m.longueur` ; les pièces sont des rectangles en mètres entiers dans ce cadre ; la fiche ne répète pas les dimensions |
| données du monde | deux champs ajoutés à la vue : `screens`, l'écran déclaré par chaque système embarqué et par chaque module, et `plan`, l'agencement de la classe avec les places de module remplies (IJ5) ; tous deux sont déjà dans les faits de définition ; aucun équipage, aucun état |
| lieu d'un écran | les écrans des systèmes embarqués se consultent à la **passerelle** (IB1) ; l'écran d'un module se consulte **à son emplacement** (IB4, IB5) |
| écran DATA | commun à tous les vaisseaux (MB4), ajouté par le client comme `system_category.<code>`, avec la clé `screen.data` |
| nom de la vue | `vessel` inchangé : c'est le même écran qui change de forme, aucune nouvelle vue (C3 non sollicitée) |
| pièces sans donnée | les pièces de structure (passerelle, coursives, quartiers, carré) sont déclarées par la classe ; elles ne portent aucune valeur du monde, aucun nombre tiré d'une fiche |
| écrans sans contenu | seuls des emplacements : seul DATA s'ouvre ; NAV, PROP, COMM et cargo attendent leur contenu |
| état des composants | non montré, inchangé |

## 4. Ce que cette décision ne dit pas

Le contenu exact de la vue : `specs/noyau/vue-du-vaisseau.md`, révisé. Le format du plan dans la fiche de classe et ses contrôles : `specs/noyau/classes-et-prereglages.md`, révisé. Le plan du cargo léger, le comportement du panneau et les tests : `specs/noyau/interieur-du-vaisseau.md`. Le contenu des autres écrans, l'état perçu et la présence réelle du personnage restent hors périmètre.

## 5. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/README.md` | index | ligne ajoutée |
| `docs/decisions/2026-11-29-vue-du-vaisseau.md` | VV1, VV2 | statut seul : « modifiée par » cette décision ; le texte daté n'est pas réécrit |
| `docs/decisions/2026-11-29-vue-de-dessus.md` | déclencheur | statut seul : déclencheur fixé |
| `docs/decisions/2026-11-29-mfd-de-base.md` | MB5 | aucune : la simplification reste, nommée provisoire |
| `specs/noyau/vue-du-vaisseau.md` | champs `screens` et `plan` | réviser, à valider par JF |
| `specs/noyau/classes-et-prereglages.md` | fiche de classe, fait `vessel.class.defined` | réviser : `plan` déclaré et contrôlé par le chargeur |
| `specs/noyau/interieur-du-vaisseau.md` | nouvelle | écrire et valider avant le code |
| `schemas/views/vessel.schema.json` | champs `screens` et `plan` | ajouter |
| `schemas/fiches/classe-de-vaisseau.schema.json` | `plan` | ajouter |
| `data/catalogue/vaisseaux/light_freighter.json` | plan du cargo léger | ajouter, statut DÉCISION DE CONCEPTION, provisoire |
| `client/examples/vessel.json`, `tests/protocol_examples/examples.json` | exemple | mettre à jour |
| `crates/world`, `crates/kernel`, `crates/protocol`, `crates/server` | écrans et plan | extraire des faits et transmettre |
| `client/panels/vessel_panel.gd` | plan | dessiner le plan reçu ; aucun agencement côté client |
| `client/locale/fr.po`, `locale/fr.po` | `screen.data` et noms de pièces | ajouter, traductions identiques (PN-I5) |
| `docs/feuille-de-route.md` | ligne « Vue de dessus de l'intérieur d'un vaisseau » | déclencheur fixé |

## 6. Questions ouvertes

| Sujet | Question |
| --- | --- |
| autres écrans | NAV, PROP, COMM et cargo demandent leur contenu (`2026-11-29-mfd-de-base.md`) |
| présence | la salle du personnage comme fait du monde, l'action de déplacement et son temps de trajet (IB5) |
| assets | les sprites et le son viendront avec la fiche de provenance (VD4) ; le premier incrément dessine sans fichier d'image |
| ponts | un seul pont par classe pour l'instant ; les ponts multiples et leur changement restent à spécifier |
