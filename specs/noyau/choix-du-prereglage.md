# Composant : choix du préréglage d'un vaisseau du monde de départ

- Statut : **validée par JF le 2026-12-17** (part : un sur quatre ; statut : CHOIX FICTIF provisoire)
- Date : 2026-12-17
- Porte visée : aucune en propre ; dérogation de phase « Portée des vaisseaux » de `docs/feuille-de-route.md`
- Origine : choix de JF du 2026-12-17 (« Règle de choix de préréglage ») : flotte mixte, une part des Polo en longue portée (`specs/noyau/propulsion-longue-portee.md`, section 4)
- Modifie : `specs/noyau/genese-du-monde-de-depart.md` (section 3, « Vaisseaux » ; section 5) et `specs/noyau/classes-et-prereglages.md` (section 3.5)
- Suppose : `specs/noyau/hasard-a-compteur.md` (validé)
- Source des règles : `aucune` ; règle de construction du monde de départ, DÉCISION DE CONCEPTION. La part de chaque préréglage est une valeur du monde (section 4).

## 1. Objet

Une classe admet plusieurs préréglages (`classes-et-prereglages.md`, section 1), mais la genèse ne sait en appliquer qu'un : une classe qui en a deux est aujourd'hui refusée (`genesis.preset_missing`) dès qu'une organisation peut la posséder. Le préréglage « longue portée » du Polo ne peut donc pas entrer au catalogue.

Cette spécification dit comment la genèse choisit le préréglage d'un vaisseau quand sa classe en a plusieurs. Elle ne change ni le tirage des classes, ni les équipages, ni les positions.

## 2. Règle

1. Une fiche de préréglage peut porter un champ `part`, entier strictement positif. Absent, il vaut 1.
2. La genèse tire d'abord la classe du vaisseau (inchangé), puis son préréglage parmi ceux de la classe : chaque préréglage a une chance proportionnelle à sa `part`.
3. Le tirage est au hasard à compteur : racine du monde, vaisseau, type de tirage `vessel_preset`, compteur 0. Les préréglages sont parcourus par ordre d'identifiant, pour que le résultat ne dépende pas de l'ordre de lecture des fichiers.
4. Une classe qui n'a qu'un préréglage ne consomme aucun tirage : son préréglage s'applique comme aujourd'hui.
5. Le préréglage tiré fixe les systèmes, les modules, le réservoir plein et la cale du vaisseau, comme le préréglage unique aujourd'hui.

Exemple : le Polo a `polo.standard` (part 3) et `polo.longue_portee` (part 1). Sur un grand nombre de Polo, environ un sur quatre part avec deux propulseurs longue portée ; un Polo donné reçoit toujours le même préréglage pour la même racine.

## 3. Contrôles et refus

| Cas | Résultat |
| --- | --- |
| classe sans préréglage, possédable | `genesis.preset_missing` (inchangé) |
| classe à plusieurs préréglages | permis (le refus actuel disparaît) |
| `part` nulle, négative ou non entière | `genesis.invalid_preset_share` |

## 4. Valeurs du monde

| Préréglage | `part` | Statut |
| --- | ---: | --- |
| `polo.standard` | 3 | CHOIX FICTIF, provisoire `polo_preset_calibration` (celui de la fiche existante) |
| `polo.longue_portee` | 1 | CHOIX FICTIF, provisoire `propulsion_range_calibration` |

Les autres préréglages restent sans `part` : seuls dans leur classe, ils ne sont pas tirés.

## 5. Effets sur l'existant

- Tant qu'aucune classe n'a plusieurs préréglages, l'état zéro est identique, empreintes comprises (règle 4).
- L'entrée du préréglage `polo.longue_portee` change l'état zéro : une part des Polo change de propulseurs et donc de plafond d'accélération. Les empreintes de référence du monde de départ sont recalculées une fois. `propulsion-longue-portee.md` (sections 4 et 6) le dit désormais.

## 6. Garanties à traduire en tests

| Repère | Garantie | Nature |
| --- | --- | --- |
| CH-T01 | Même racine, mêmes fichiers : chaque vaisseau reçoit le même préréglage. | reproductibilité |
| CH-T02 | Classe à deux préréglages de parts 3 et 1 : sur la flotte, la proportion tirée est proche de trois quarts / un quart. | exemple |
| CH-T03 | Classe à un seul préréglage : aucun tirage `vessel_preset`, état zéro inchangé. | non-régression |
| CH-T04 | Une `part` nulle ou négative refuse l'import avec `genesis.invalid_preset_share`. | négatif |
| CH-T05 | Un vaisseau tiré en longue portée a les systèmes, le réservoir et le plafond d'accélération de ce préréglage. | exemple |

Ces garanties sont des tests Rust du paquet `starting_world` ; aucune nouvelle `.feature` (règle de construction du monde, pas règle de jeu).
