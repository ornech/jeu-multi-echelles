# Composant : attente près d'un établissement et docks comptés

- Statut : validée par JF le 2026-12-03
- Date : 2026-12-03
- Porte visée : G3
- Origine : `docs/decisions/2026-12-03-attente-et-docks.md` (acceptée) ; `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md` (acceptée, points 2 et 15)
- Suppose : `docs/decisions/2026-11-28-arrivee-et-amarrage.md` (acceptée, modifiée) ; `specs/noyau/genese-du-monde-de-depart.md` (validée) ; `specs/noyau/mcd-tranche-verticale.md` (MCD-8)

## 1. Objet

Donner au noyau les trois états de position d'un vaisseau (à quai, en attente près d'un établissement, en vol), le nombre de docks de chaque établissement et la donnée `amarrable` des classes, afin que la genèse puisse placer ses vaisseaux et qu'une arrivée respecte les docks.

Hors périmètre : la séquence d'approche, la file d'attente et les priorités du contrôle de station (`2026-11-28-approche-et-controle-de-station.md`, proposée) ; les transferts entre un vaisseau en attente et l'établissement (embarquement seulement à quai, décision, point 5) ; la position orbitale fine d'un vaisseau en attente (il est à la position de l'établissement).

## 2. Modèle (MCD)

| Élément | Vue | Changement |
| --- | --- | --- |
| `LIEU` | 3 | attribut **nombre de docks** (entier ≥ 1, statut, source, provisoire, remplacé par), obligatoire pour tout établissement, station, colonie ou autre (réponse de JF du 2026-12-03 : « tous les lieux ont au moins un dock ») |
| `AMARRER` | 2a | attribut **numéro de dock** ; un numéro est occupé par au plus un vaisseau dans un même lieu, et ne dépasse pas le nombre de docks |
| `ATTENDRE` | 2a | nouvelle association : `ATTENDRE, 01 VAISSEAU, 0N LIEU` (le lieu est un établissement) |
| `CLASSE_DE_VAISSEAU` | 7 | attribut **amarrable** (booléen, statut, source) |

Contrainte MCD-8 révisée : un vaisseau est dans exactement un des trois états AMARRER, ATTENDRE, EN_VOL.

## 3. Règles

1. **Arrivée.** À l'arrivée à un établissement, un vaisseau d'une classe amarrable prend le quai libre de plus petite emprise compatible avec sa coque (longueur et largeur), puis le plus petit numéro en cas d'égalité ; s'il n'y en a aucun, ou si sa classe n'est pas amarrable, il passe en attente près de l'établissement. Le moteur enregistre l'amarrage, avec son numéro de dock, ou le passage en attente (section 4).
2. **Départ.** Un vaisseau à quai ou en attente peut partir dans les mêmes conditions ; le départ libère son dock ou met fin à son attente.
3. **Libération d'un dock.** Quand un dock se libère, le vaisseau amarrable de taille compatible qui attend depuis le plus longtemps près de cet établissement s'y amarre automatiquement (réponse de JF du 2026-12-03, provisoire jusqu'à la séquence d'approche) ; à égalité, le plus petit identifiant. Le fait d'amarrage est enregistré par le moteur. Un vaisseau que l'état zéro place en attente stationne là : il n'est pas venu s'amarrer et ne demande pas de dock ; seul un vaisseau arrivé sans trouver de dock libre est dans la file (2026-12-23, provisoire).
4. **Embarquement et débarquement** : seulement à quai (simplification provisoire, décision, point 5).
5. **Genèse.** L'état zéro place chaque vaisseau à quai (avec son numéro de dock) ou en attente, selon le point 15 de `2026-12-03-lieux-et-classes-du-depart.md`, et satisfait les mêmes contraintes.

## 4. Faits

- `vessel.flight.arrived` v1 : inchangé.
- `vessel.docking.completed` **v2** (moteur) : ajoute `dock`, numéro du dock occupé ; il sert à l'arrivée comme à l'amarrage depuis l'attente. La v1 reste lisible au rejeu (dock non numéroté).
- `vessel.holding.started` **v1** (nouveau, moteur) : à l'arrivée, le vaisseau passe en attente près de la station, faute de dock libre ou parce que sa classe n'est pas amarrable ; il porte le motif (`no_free_dock`, `class_not_dockable`, transpondeur coupé ou contrôle de la marine : `specs/noyau/interception.md`, 3 bis).
- `vessel.departure.occurred` v1 : inchangé dans sa forme ; il vaut aussi pour un vaisseau en attente.

Les schémas sont écrits dans `schemas/facts/` avant le code.

## 5. Données

- Nombre de docks des 59 établissements : `data/monde-depart/lieux.toml`, avec statut CHOIX FICTIF (spécification des États, décision du 2026-12-03). Kourou a 20 quais et Lagrange 15 après réduction pour dégager les emprises réelles, soit 365 quais au total.
- Emprise de chaque quai : `[longueur, largeur]` en mètres dans le plan persistant du port. Les classes amarrables du catalogue fournissent les gabarits ; `data/lieux/port.json` désigne la classe de 60 × 18 m comme centre du tirage gaussien. La dispersion provient des longueurs distinctes du catalogue. Un vaisseau déjà à quai à l'état zéro impose à son poste une emprise au moins égale à sa coque.
- `amarrable` dans chaque fiche de classe de `data/catalogue/vaisseaux/` : vrai, sauf Copernic et Terechkova (CHOIX FICTIF).

## 6. Garanties à traduire en tests et scénarios

| Repère | Garantie |
| --- | --- |
| AD-T01 | Un vaisseau amarrable qui arrive à un établissement ayant un dock libre compatible est à quai, au plus petit gabarit compatible puis au plus petit numéro. |
| AD-T02 | Sans dock libre, il est en attente près de l'établissement ; il n'est ni à quai ni en vol. |
| AD-T03 | Un vaisseau d'une classe non amarrable est toujours en attente à l'arrivée, même avec des docks libres. |
| AD-T04 | Un vaisseau en attente peut partir ; son départ est accepté dans les mêmes conditions qu'à quai. |
| AD-T05 | Au départ d'un vaisseau à quai, le plus ancien vaisseau amarrable et compatible en attente près de cet établissement obtient un dock libre compatible ; un vaisseau stationné là depuis l'état zéro n'en demande pas. |
| AD-T06 | Aucun dock n'est occupé par deux vaisseaux ; aucun numéro ne dépasse le nombre de docks. |
| AD-T07 | Embarquer ou débarquer depuis un vaisseau en attente est refusé. |
| AD-T08 | Le rejeu et un instantané reproduisent à l'identique docks occupés et attentes. |
| AD-T09 | Un grand vaisseau reste en attente si seuls des petits quais sont libres ; son amarrage sur un tel quai est refusé. |

## 7. Réponses de JF (2026-12-03)

- Tout établissement a au moins un dock ; les établissements du monde de référence reçoivent donc aussi un nombre de docks (CHOIX FICTIF provisoire, jusqu'à leur migration vers le monde de départ).
- L'amarrage depuis l'attente est automatique, le plus ancien d'abord.
