# Décision : MFD, installations de bord et emplacements par type de vaisseau

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29), modifiée par `2026-11-29-classe-de-vaisseau.md`, `2026-11-29-prereglages-et-emplacements.md`, `2026-11-29-module-et-systeme-embarque.md`
- **Modifie** : `2026-11-25-standardisation-des-modules.md` (M1 : « ni emplacement typé » ; M3 : quantité prévue)
- **Concerne** : `2026-11-20-interface-visualisation.md` (vue en coupe, panneaux) ; `2026-11-21-acces-interfaces-topologie.md` ; `2026-11-20-systemes-vaisseau.md` (systèmes « soute » et « médical ») ; `specs/noyau/catalogue-des-vaisseaux.md`
- **Origine** : message et réponses de JF du 2026-11-29 à des questions fermées ; rédaction de Claude

## 1. Problème

Le catalogue décrit des équipements montés sur un vaisseau, sans emplacement à bord ni écran associé. Avant de modéliser l'espace de vie d'un vaisseau, il faut dire ce qui donne accès à un MFD (écran multifonction) et d'où on le consulte.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| IB1 | Un type de vaisseau donne des **MFD de base** (exemples : navigation, propulsion). Ils se consultent **à la passerelle seulement**. |
| IB2 | Un **module de vaisseau** (exemple : un réacteur) occupe un emplacement compté du type de vaisseau. Exemple : quatre emplacements de réacteur, dont deux occupés ; en acheter deux augmente la puissance. |
| IB3 | Tout module d'une sorte est compatible avec tout emplacement de cette sorte, sur tout vaisseau. |
| IB4 | Une **installation de bord** (exemples : médical, soute) porte son propre MFD. Elle est matérialisée à un endroit du vaisseau. |
| IB5 | Le MFD d'une installation se consulte **à son emplacement seulement** : le personnage quitte la passerelle ou l'espace de vie pour s'y rendre. |
| IB6 | Le type de vaisseau fixe le **nombre de places d'installation**. Toute place accepte toute installation. |
| IB7 | Une **alarme** se déclenche partout à bord. |
| IB8 | L'**intercom** est une interface, disponible à peu près partout à bord. Il permet d'appeler et de consulter certaines données, sous autorisation. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée. Le nombre d'emplacements et de places de chaque type est une valeur du monde, avec son statut ; aucune n'est fixée ici.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| « classe de vaisseau » (message de JF) | le terme existant « type de vaisseau » est conservé |
| noms anglais | `Facility` (installation de bord), `ModuleSlot`, `FacilitySlot`, `Intercom` (glossaire) |
| intercom et MFD | la consultation par intercom ne remplace pas le MFD d'une installation (IB5) |
| proposition à confirmer dans la spécification | l'endroit d'une installation est un lieu contenu dans le lieu que constitue le vaisseau ; s'y trouver est une présence ordinaire |

## 4. Ce que la décision modifie

Dans `2026-11-25-standardisation-des-modules.md` :

- **M1** : la compatibilité universelle reste ; le catalogue contient désormais des emplacements comptés par sorte de module, toujours sans table de compatibilité ;
- **M3** : un type de vaisseau distingue le nombre maximal d'emplacements et les modules montés.

M2 et la section 3 sont inchangés : les limites de masse, de puissance et de chaleur restent des propriétés calculées, et l'accélération reste plafonnée (`2026-11-25-acceleration-des-vaisseaux.md`).

## 5. Questions ouvertes

| Sujet | Question |
| --- | --- |
| intercom : utilisateurs | commandant seul, second pour certaines actions, autres membres ; autorisation selon le poste (à définir, JF) |
| intercom : contenu | liste des données consultables ; actions possibles à part l'appel |
| alarmes | ce que l'alarme annonce (installation, gravité) ; niveaux qui sonnent partout ; panne de la chaîne d'alarme |
| robot | ce que sa prise d'interface lui ouvre à distance d'une installation |
| présence à bord | où se trouve le personnage tant que l'espace de vie n'est pas modélisé, et accès aux installations pendant ce temps |
| sortes de modules | ce que compte un emplacement (modèle d'équipement ou sorte plus large) |
| systèmes | lien entre les dix catégories de systèmes et les installations |
| liste | MFD de base de chaque type ; installations du premier incrément |

## 6. Conséquences

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| `docs/decisions/2026-11-25-standardisation-des-modules.md` | M1, M3 | statut seul : « acceptée, modifiée par » cette décision |
| `specs/noyau/catalogue-des-vaisseaux.md` | §4 « Pas d'emplacement typé » ; deux niveaux vaisseau, système, module | à réviser avec la spécification des installations |
| `specs/noyau/mcd/7-catalogue.mcd` | modèles emportés par un système prévu, avec quantité | emplacements, places et installations ; accord de JF requis |
| `docs/feuille-de-route.md` | ligne « MFD d'un vaisseau » | y citer cette décision ; le déclencheur reste |
| `tools/panel_test/` | la page DATA montre la cargaison | aucune : maquette jetable |

Étape suivante : une spécification des installations de bord, dans `specs/noyau/`, validée par JF avant tout code.
