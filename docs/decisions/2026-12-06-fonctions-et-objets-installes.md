# Décision proposée : fonctions portées par des objets installés

- **Date** : 2026-12-06
- **Statut** : acceptée (JF, 2026-12-06)
- **Modifie** : `2026-11-29-prereglages-et-emplacements.md`, `2026-11-29-module-et-systeme-embarque.md`, `2026-11-30-plan-du-vaisseau-a-l-ecran.md`
- **Concerne** : classes de vaisseau, plans, aménagements, systèmes embarqués et écrans
- **Origine** : correction de conception demandée par JF le 2026-12-06

## 1. Problème

Le modèle actuel transforme chaque catégorie fonctionnelle vraie d'une classe en
une pièce `system_room`. Il produit des vaisseaux remplis de petites salles
techniques et lie une fonction du vaisseau à un espace au lieu de la lier à
l'objet qui l'assure.

Ce modèle ne permet pas de représenter correctement un petit vaisseau :
plusieurs fonctions peuvent être réunies dans une salle des machines, un
équipement peut être placé près d'une autre fonction, et une salle de vie
peut contenir des objets sans devenir une salle technique.

## 2. Décision proposée

| Repère | Choix |
| --- | --- |
| FO1 | Une catégorie fonctionnelle décrit une capacité ou une fonction disponible de la classe ; elle ne crée pas automatiquement une pièce. |
| FO2 | Un système embarqué ou un module est l'objet qui porte la fonction réelle. |
| FO3 | L'aménagement d'une classe rattache chaque objet affiché à une pièce précise. |
| FO4 | Un écran est dérivé de la fiche de l'objet installé qui le déclare, jamais du genre de la pièce. |
| FO5 | Une pièce peut contenir plusieurs fonctions et plusieurs objets. |
| FO6 | Un objet compact peut représenter médical ou sécurité dans une pièce de vie ou une coursive ; aucune salle dédiée n'est obligatoire. |
| FO7 | Le comportement du bus électrique, de la batterie de secours et de la répartition de l'électricité fera l'objet d'une spécification distincte. |
| FO8 | Les plans sont édités directement dans Godot ; le format ASCII et le générateur automatique ne font pas partie du flux principal. |
| FO9 | Le chargeur Rust reste le seul juge du plan ; l'éditeur produit une proposition et affiche le refus ou l'acceptation. |

Statut des choix : **DÉCISION DE CONCEPTION**, à confirmer par JF.

## 3. Polo, première calibration

Les valeurs d'aménagement du `polo` sont provisoires :

- coque compacte proposée : 37 × 13 m ;
- cockpit centré à l'avant ;
- salle commune derrière le cockpit ;
- deux cabines individuelles, une de chaque côté de la salle commune ;
- une seule soute centrale contenant deux caissons ;
- salle des machines à l'arrière ;
- systèmes électriques, de propulsion, de support de vie, de chaleur, de
  capteurs, de communications et de navigation placés comme objets ;
- médical et sécurité représentés par de petits objets ou placards, sans salle
  dédiée ;
- symétrie transversale autour de l'axe du vaisseau ; asymétrie longitudinale
  volontaire entre l'avant et l'arrière.

Ces valeurs portent le statut `CHOIX FICTIF` et `provisoire` tant que la
calibration visuelle et les contraintes techniques ne sont pas confirmées.

## 4. Conséquences

- `categories` reste une information de classe, mais ne détermine plus la
  liste des pièces.
- `plan.pieces` décrit les espaces et la circulation, non les fonctions
  disponibles.
- Les pièces visuelles `cargo_hold` et `engine_room` peuvent être distinctes
  des catégories `cargo` et `propulsion`.
- Les installations et les objets de décor sont décrits par l'aménagement de
  la classe ; leur comportement relève de spécifications propres.
- Le registre des MFD associe une clé d'écran à l'objet qui la déclare.
- Le client reçoit toujours le plan autoritatif du serveur. Une scène Godot
  d'aménagement ne peut pas remplacer le plan reçu.
- `tools/plan.py` et `tools/build_deck_plan.py` sont retirés du flux principal
  après migration de leur couverture vers l'éditeur et le chargeur Rust. Ils
  ne sont pas supprimés avant validation de la spécification de remplacement.

## 5. Questions restantes

Le comportement de l'électricité, les connexions entre objets, les états de
panne et les actions interactives restent hors de cette décision. Ils seront
traités dans la spécification de l'architecture électrique.
