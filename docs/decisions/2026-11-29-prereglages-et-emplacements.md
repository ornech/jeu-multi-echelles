# Décision : classe décrite en entier, préréglages de vaisseau et emplacements par sorte de module

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29, questions fermées), modifiée par `2026-11-29-module-et-systeme-embarque.md`, `2026-12-06-fonctions-et-objets-installes.md`
- **Modifie** : `2026-11-29-fiches-de-modules.md` (FM1 : le préréglage a aussi sa fiche) ; `2026-11-29-mfd-et-installations-de-bord.md` (questions des sortes de modules ; soute et infirmerie comptées provisoirement comme des modules) ; `2026-11-25-standardisation-des-modules.md` (M3 : les modules montés se lisent dans les données de chaque vaisseau, le préréglage décrit une configuration)
- **Concerne** : `2026-11-29-classe-de-vaisseau.md` (CV2) ; `2026-11-20-systemes-vaisseau.md` ; `2026-11-20-internationalisation.md` ; `specs/noyau/classes-et-prereglages.md`
- **Origine** : message et réponses de JF du 2026-11-29 à des questions fermées ; rédaction de Claude

## 1. Problème

La fiche d'une classe de vaisseau ne contient qu'une désignation, des systèmes et des modules. Elle ne décrit pas le vaisseau (dimensions, masse, soute, informations) et ne permet qu'un seul équipement par classe.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| PR1 | La fiche d'une classe donne : désignation, description, informations générales (rôle, équipage prévu), dimensions, masse à vide, systèmes présents à bord, nombre de caissons de la soute, nombre d'emplacements par sorte de module. |
| PR2 | La coque appartient à la classe : sa masse est la masse à vide ; le module « coque » disparaît. La masse d'un vaisseau est la masse à vide plus celle de ses modules. |
| PR3 | « Système présent à bord » : la classe écrit vrai ou faux pour chaque catégorie de système. Cela ne dit rien des écrans. |
| PR4 | La classe fixe le nombre de caissons ; la capacité d'un caisson reste dans le module de soute. |
| PR5 | Les emplacements se comptent par sorte de module. Cargo léger : quatre de propulseur, deux de réservoir, un pour chaque autre sorte. |
| PR6 | Une classe admet plusieurs **préréglages**, chacun avec ses modules. Les performances (poussée, vitesse d'éjection, réservoir, plus tard capteurs et armes) sont écrites dans la fiche du module, jamais dans la classe ni dans le préréglage. |
| PR7 | Soute et infirmerie occupent des emplacements de module jusqu'à la spécification des installations de bord (provisoire). |
| PR8 | La description est un texte traduit : la fiche porte sa clé. |
| PR9 | Cargo léger : 60 × 18 × 14 m ; équipage prévu de 1 à 4. |
| PR10 | Capteurs et armes se paramètrent eux aussi par des fiches. |
| PR11 | Modèle libre : le préréglage est un point de départ ; chaque vaisseau liste ses propres modules, dans la limite des emplacements de sa classe. |
| PR12 | La description, le rôle, les dimensions et l'équipage prévu entrent dans la base de données dès maintenant. |
| PR13 | Cargo léger : rôle « Transport de fret » ; description « Cargo de petite taille qui transporte des caissons entre les stations. Un équipage réduit suffit à le mener. » |

Statut des choix et des valeurs : DÉCISION DE CONCEPTION, non sourcée ; les valeurs de classe sont provisoires.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| noms anglais | `VesselPreset`, `ModuleSort`, fait `vessel.preset.defined` |
| fichiers | une fiche par préréglage ; les sortes de modules et les catégories de système sont deux tables du catalogue |
| catégorie d'un module | déduite de sa sorte : elle n'est plus écrite dans le module |
| vaisseau du monde | cite sa classe, comme aujourd'hui ; il ne cite aucun préréglage, qui ne garantirait rien sur ses modules (PR11) |
| emploi des préréglages | définitions du catalogue, contrôlées ; la création ou l'achat d'un vaisseau à partir d'un préréglage sera spécifié avec cette action |
| armes | aucune catégorie « armement » n'est ajoutée : ce sera une modification de `2026-11-20-systemes-vaisseau.md`, avec la première arme |
| masses | le cargo léger standard pèse toujours 60 000 kg : 15 000 à vide et 45 000 de modules |

## 4. Ce que cette décision ne dit pas

Le changement d'un module en cours de jeu, l'achat d'un vaisseau, les places d'installation, les écrans, les caractéristiques d'un capteur ou d'une arme.

## 5. Conséquences

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| décisions citées en « Modifie » | FM1, sortes de modules, M3 | à l'acceptation, statut seul |
| `specs/noyau/fiches-de-catalogue.md` | sections 3.1 à 3.3 | renvoyer à la nouvelle spécification |
| `specs/noyau/cargaison.md` | caissons admis par la soute | comptés par vaisseau |
| `specs/noyau/catalogue-des-vaisseaux.md`, `monde-de-reference.md`, `calibrage-du-cargo-temoin.md` | recette de classe, module « coque » | à réviser avec le code |
| `specs/noyau/mcd/7-catalogue.mcd` | recette, description de la classe | préréglage, sortes, catégories, emplacements ; accord de JF du 2026-11-29 |
| `data/catalogue/`, `data/monde-reference/` | module « coque », composants des deux vaisseaux | adapter |
| `crates/kernel`, `crates/world`, `crates/world_db`, `schemas/` | faits de définition, immatriculation, tables | adapter avec la spécification |
| `tools/system_map/translations/fr.po` | clés nouvelles | ajouter |
| fichiers `.feature` validés | le catalogue d'essai des scénarios reste valable | aucune ; un fichier de scénarios nouveau |

## 6. Pièges

- La coque n'est plus un composant : un dégât de coque demandera un état propre à la structure.
- Compter la soute et l'infirmerie comme des modules devra être repris avec les installations de bord.
