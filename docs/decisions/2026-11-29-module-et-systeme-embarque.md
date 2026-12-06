# Décision : « module » désigne un espace installé à bord, « système embarqué » l'équipement fonctionnel

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29, question fermée), modifiée par `2026-12-06-fonctions-et-objets-installes.md`
- **Modifie** : `2026-11-29-fiches-de-modules.md` (FM1, FM3), `2026-11-29-prereglages-et-emplacements.md` (PR5, PR7), `2026-11-29-mfd-et-installations-de-bord.md` (IB2 à IB6), `2026-11-29-classe-de-vaisseau.md` (CV2, CV3), `2026-11-29-mfd-de-base.md` (MB2, MB3, proposée)
- **Concerne** : `specs/noyau/fiches-de-catalogue.md`, `specs/noyau/classes-et-prereglages.md`, `specs/noyau/cargaison.md`, `docs/glossaire.md`, `data/catalogue/`, `crates/kernel`, `crates/world`, `crates/world_db`, `schemas/`
- **Origine** : réponse de JF du 2026-11-29 à une question fermée ; rédaction de Claude

## 1. Problème

Les décisions du 2026-11-29 appellent « module de vaisseau » l'équipement interchangeable (réacteur, propulseur, antenne) et « installation de bord » l'équipement matérialisé à un endroit du vaisseau (infirmerie, soute). JF emploie les mots dans l'autre sens.

- **Module** : ce qui est installé à bord et occupe un lieu (module médical, lieu de vie, cabine équipage, soute).
- **Système embarqué** : l'équipement fonctionnel interchangeable (radar, TCAS, transpondeur, liaison de données, réacteur de fusion, propulseur).

Deux vocabulaires pour les mêmes objets rendent les données, le glossaire et le code ambigus.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| MS1 | Un **module** est un espace installé à bord, qui occupe un lieu : module médical, lieu de vie, cabine équipage, soute. C'est l'objet appelé « installation de bord » par les décisions antérieures. |
| MS2 | Un **système embarqué** est un équipement fonctionnel interchangeable, rangé par catégorie et compté par emplacement : réacteur de fusion, propulseur, radar, TCAS, transpondeur, liaison de données. C'est l'objet appelé « module de vaisseau » par les décisions antérieures. |
| MS3 | Les dix fonctions (propulsion, énergie, chaleur, support vie, structure, capteurs et communications, navigation, cargo, médical, sécurité) restent les **catégories** ; elles classent les systèmes embarqués. |
| MS4 | Les **emplacements** d'une classe comptent des systèmes embarqués, par sorte. Les modules (espaces) occupent des **places de module**, dont le nombre sera fixé avec l'espace de vie. |
| MS5 | Les **MFD de base** (navigation, propulsion, communications) appartiennent aux systèmes embarqués et se consultent à la passerelle. Un module (espace) porte son propre MFD, consulté sur place. |
| MS6 | Chaque système embarqué et chaque module déclare, dans sa fiche, s'il a un écran et lequel ; le registre des panneaux du client associe ce nom à la scène Godot, jamais les données du monde. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| noms anglais | `Module` (espace installé), `OnboardSystem` (système embarqué), `SystemCategory` (catégorie), `ModuleSort`, `SystemSort`, `ModuleSlot` (place de module), `SystemSlot` (emplacement de système embarqué) |
| fichiers courts | `data/catalogue/modules/` (une fiche par module), `data/catalogue/equipements/` (une fiche par système embarqué), `data/catalogue/vaisseaux/` (classes), `data/catalogue/prereglages/` ; tables `sortes.json` (sortes de système embarqué) et `systemes.json` (les dix catégories). Choix de JF du 2026-11-29 : `equipements/` et `systemes.json` |
| fiches | une fiche par module, une fiche par système embarqué, une fiche par classe, une fiche par préréglage |
| faits | `vessel.system.defined` et `vessel.system.property.declared` décrivent les systèmes embarqués ; `vessel.module.defined` décrit désormais les modules (espaces) ; `vessel.preset.defined` et `vessel.class.defined` sont adaptés |
| champs | `vessel_module` devient `onboard_system` dans les faits ; `planned_systems[].equipment` devient `onboard_systems` ; `systemes` d'une classe devient `categories` |
| écran | champ `ecran` facultatif dans chaque fiche : un nom d'écran et une clé de libellé, aucun chemin Godot |
| préréglage | cite les systèmes embarqués montés, avec leur quantité, et les modules installés |

## 4. Ce que cette décision ne dit pas

Les champs exacts des fiches, les noms exacts des faits et des colonnes, le contenu de chaque écran, le nombre de modules et de places de module d'un vaisseau, la disposition de l'espace de vie : dans la spécification. Le détail de la migration des faits et des tables sera écrit avec le code.

## 5. Ce que cette décision modifie

| Décision | Ce qui change |
| --- | --- |
| `2026-11-29-fiches-de-modules.md` | FM1 : un fichier par module (espace) **et** par système embarqué ; FM3 : « module » seul nom devient deux noms, « module » (espace) et « système embarqué » (équipement) |
| `2026-11-29-prereglages-et-emplacements.md` | PR5 : les emplacements comptent des systèmes embarqués ; PR7 : soute et infirmerie sont des modules (espaces), hors décompte des emplacements |
| `2026-11-29-mfd-et-installations-de-bord.md` | IB2 à IB6 : « module de vaisseau » devient « système embarqué » ; « installation de bord » devient « module » ; IB6 compte des places de module |
| `2026-11-29-classe-de-vaisseau.md` | CV2, CV3 : la coque reste portée par la classe ; les systèmes présents deviennent des catégories présentes |
| `2026-11-29-mfd-de-base.md` (proposée) | MB2, MB3 : les MFD de base se déduisent des systèmes embarqués montés, non d'une liste de la classe |

## 6. Conséquences

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| décisions citées en « Modifie » | texte et repères | statut seul : « modifiée par » cette décision, à l'acceptation |
| `docs/glossaire.md` | module, système embarqué, installation de bord, catégorie, emplacement, place de module | réviser avant tout code |
| `specs/noyau/fiches-de-catalogue.md`, `specs/noyau/classes-et-prereglages.md` | fiches, sortes, catégories, emplacements, écrans | réviser avec le code |
| `data/catalogue/` | `modules/` (équipement) devient `equipements/` ; `modules/` reçoit les espaces | adapter |
| `crates/kernel`, `crates/world`, `crates/world_db`, `schemas/` | faits, tables, import | adapter |
| `tools/system_map/translations/fr.po` | clés de libellé | ajouter les clés des modules (espaces) |
| fichiers `.feature` validés | catalogue d'essai propre à chaque scénario | aucun changement d'attendu ; vérifier les noms d'étapes à l'emploi |

## 7. Pièges

- Le mot « système » désigne déjà le groupe fonctionnel d'un vaisseau (`VesselSystem`, tableau `systems` du fait d'immatriculation). Sous le nouveau vocabulaire, ce groupe est la **catégorie** et ses membres sont les **systèmes embarqués** : la spécification doit renommer pour éviter la collision.
- Le renommage touche des faits déjà produits. Aucun monde sauvegardé n'est à conserver (JF, 2026-11-29) : pas de convertisseur, les bases d'essai sont recréées.
- Une soute reste un module (espace) : ses propriétés (capacité, caissons) restent portées par la fiche de ce module.
- Les scénarios d'essai gardent leur propre catalogue ; le module `hull` y reste une fixture, sans effet sur le catalogue du monde.
- Cette décision retarde l'étape 1 : la spécification `classes-et-prereglages.md` et le code de création doivent être réécrits avec les nouveaux noms avant d'ajouter les écrans.

## 8. Questions ouvertes

Aucune pour le principe. Le détail (champs, faits, contenu des écrans) est tranché dans la spécification, par questions fermées.

## 9. Sources

Aucune : vocabulaire et choix de conception, non sourcés.
