# Composant : chargement et déchargement d'un caisson à bord

- **Statut** : validée par JF (2026-12-06)
- **Date** : 2026-12-06
- **Porte visée** : travaux du client sous dérogation (`C3`)
- **Origine** : validation de JF du 2026-12-06
- **Suppose** : `specs/noyau/cargaison.md`, `specs/noyau/ordres-a-l-equipage.md`,
  `specs/noyau/presence-a-bord.md`, `specs/noyau/plan-et-amenagement-de-classe.md`
- **Source des règles** : aucune ; raccord technique à des faits de cargaison
  déjà spécifiés

## 1. Objet

Permettre au joueur, depuis l'objet caisson installé dans la soute d'un
vaisseau amarré, de charger un bien disponible dans une ligne de marché de la
station ou de décharger le contenu du caisson dans cette station.

La première version est instantanée. Elle ne modifie ni les règles de prix, ni
la capacité, ni la conservation définies par `cargaison.md`. Elle ajoute le
raccord entre une intention du joueur, l'objet affiché et les faits existants
`cargo.container.loaded` et `cargo.container.unloaded`.

L'action peut être exécutée directement par le joueur ou par n'importe quel
membre d'équipage à bord sur ordre du joueur. L'exécutant et l'ordonnateur
sont distincts dans l'intention et dans la trace produite.

## 2. Périmètre

### Inclus

- les deux objets `container_1` et `container_2` du Polo ;
- l'identification d'un caisson par son identifiant d'entité ;
- l'affichage de son état : vide, bien, quantité et capacité ;
- la liste des biens des lignes de marché de la station d'amarrage ;
- le chargement d'un caisson vide ;
- le déchargement d'un caisson non vide ;
- le contrôle serveur de l'amarrage, de la station, du bien et de la quantité ;
- l'exécution directe ou déléguée.

### Exclu

- durée et progression d'une opération ;
- déplacement automatique du personnage vers la soute ;
- réservation de stock ou de caisson ;
- achat, prix et propriété des marchandises ;
- provenance des marchandises ;
- saisie, destruction ou déplacement d'un caisson ;
- panne, énergie et autorisations de rôle ;
- connaissance imparfaite des marchés ;
- chargement depuis une station différente de celle où le vaisseau est amarré.

## 3. État visible et objet installé

Chaque caisson du plan de l'aménagement porte :

- `interaction_id` : identifiant de l'interaction cargo ;
- `screen` : clé de l'écran cargo, si l'objet ouvre un écran ;
- `entity` : identifiant du caisson fourni par la vue du vaisseau ;
- `capacity_kg` ;
- `quantity_kg` ;
- `good`, présent seulement si le caisson n'est pas vide ;
- `station`, présente seulement pour la station d'amarrage connue de la vue.

Le genre `cargo_hold` ne crée pas d'interaction. L'objet installé est la seule
source de l'interaction. Un caisson absent de l'aménagement ne peut pas être
sélectionné par le client.

La vue `pilot` contient déjà les caissons du vaisseau pour l'affichage MFD.
Cette spécification ajoute une vue d'interaction locale à la soute ; elle ne
duplique pas les quantités et ne devient jamais une source de vérité.

## 4. Intentions

Les deux intentions proposées sont versionnées et transportées par le canal
normal des intentions.

### 4.1 `cargo.container.load` v1

| Champ | Contenu |
| --- | --- |
| `container` | identifiant du caisson |
| `good` | identifiant de la ligne de marché |
| `quantity_kg` | entier strictement positif |
| `executor` | joueur ou membre d'équipage qui exécute |
| `ordered_by` | joueur ; absent seulement pour une action directe du joueur |

Une action directe porte le personnage de session comme `executor` et omet
`ordered_by`. Un ordre porte le personnage de session comme `ordered_by` et le
membre d'équipage choisi comme `executor`.

### 4.2 `cargo.container.unload` v1

| Champ | Contenu |
| --- | --- |
| `container` | identifiant du caisson |
| `quantity_kg` | quantité entière, au plus le contenu actuel |
| `executor` | joueur ou membre d'équipage qui exécute |
| `ordered_by` | joueur ; absent seulement pour une action directe du joueur |

Le bien et la station sont pris dans l'état du noyau ; le client ne les
transmet pas. Le client ne transmet jamais une quantité calculée à partir d'un
coefficient : il transmet l'entier choisi par l'acteur.

## 5. Validation serveur

Le serveur avance le monde jusqu'au tick de l'intention, puis le noyau vérifie,
dans cet ordre :

1. l'identité de l'ordonnateur et de l'exécutant ;
2. l'existence du caisson et son appartenance au vaisseau de l'ordonnateur ;
3. l'amarrage du vaisseau à une station ;
4. l'existence d'une ligne de marché pour le bien demandé ;
5. pour un chargement, que le caisson est vide, que la quantité est positive,
   qu'elle respecte la capacité et que le stock est suffisant ;
6. pour un déchargement, que le caisson contient le bien et la quantité
   demandés ;
7. la validité des règles de cargaison existantes.

Le premier refus est renvoyé sans modification d'état ni ajout au FactLog.
Les refus existants de `cargaison.md` restent les codes de référence :

- `cargo_unknown_container` ;
- `cargo_not_docked` ;
- `market_unknown_line` ;
- `cargo_container_not_empty` ;
- `cargo_bad_quantity` ;
- `cargo_stock_insufficient` ;
- `cargo_content_mismatch`.

Une intention acceptée produit exactement le fait de cargaison correspondant,
avec l'exécutant comme auteur et l'ordonnateur conservé dans l'enveloppe de
l'intention. Le transfert reste celui défini par `cargaison.md` : aucune
marchandise n'est créée ni détruite.

## 6. Interface client

À proximité d'un caisson, le joueur ouvre son écran d'interaction. L'écran
présente :

- l'identifiant local du caisson et sa capacité ;
- son état courant ;
- pour un caisson vide, les lignes de marché disponibles ;
- pour un caisson plein, le bien et la quantité déchargeable ;
- la quantité entière choisie ;
- une action `CHARGER` ou `DÉCHARGER` ;
- le résultat ou le refus reçu du serveur.

Le client désactive l'action lorsqu'il sait déjà que la quantité est
impossible, mais le serveur reste l'autorité. Une désynchronisation ou une
intention rejouée est traitée par le serveur et son résultat est affiché.

Pour la délégation, l'écran ajoute le choix d'un membre d'équipage présent à
bord. Le joueur confirme l'ordre ; le client n'exécute pas lui-même le fait.
Le compte rendu du PNJ relève du système général des ordres et n'est pas
simulé localement par cette interface.

## 7. Polo

Dans `client/interieurs/polo.tscn` :

- `container_1` et `container_2` sont les deux objets installés ;
- chacun est attaché à `cargo_hold` ;
- chacun porte `interaction_id = "cargo_container"` ;
- chacun porte `screen = "cargo"`.

Les deux objets restent symétriques dans la soute. Leur apparence ne déduit
pas leur contenu : le contenu vient de la vue serveur.

## 8. Invariants

- **IC-I1.** Une interaction cargo provient d'un objet caisson installé, jamais
  du seul genre `cargo_hold`.
- **IC-I2.** Un chargement ou un déchargement accepté produit exactement un
  fait de cargaison existant.
- **IC-I3.** Un refus ne modifie ni l'état ni le FactLog.
- **IC-I4.** L'exécutant et l'ordonnateur sont distincts quand l'action est
  déléguée.
- **IC-I5.** Les quantités affichées et les biens viennent de la vue serveur.
- **IC-I6.** Les invariants `CG-I1` à `CG-I8` restent vrais.
- **IC-I7.** Les deux caissons du Polo sont symétriques dans le plan.

## 9. Critères d'acceptation

| Id | Exigence | Test |
| --- | --- | --- |
| IC-T01 | IC-I1 | Un caisson installé ouvre l'interaction cargo ; une pièce seule ne l'ouvre pas. |
| IC-T02 | IC-I2 | Un chargement accepté écrit un fait `cargo.container.loaded`. |
| IC-T03 | IC-I2 | Un déchargement accepté écrit un fait `cargo.container.unloaded`. |
| IC-T04 | IC-I3 | Chaque refus conserve l'état et le FactLog. |
| IC-T05 | IC-I4 | Une action directe et une action ordonnée portent des exécutants et ordonnateurs corrects. |
| IC-T06 | IC-I5 | La vue cargo reprend le bien, la quantité et la capacité du serveur. |
| IC-T07 | IC-I6 | Une suite chargement/déchargement conserve les stocks et contenus. |
| IC-T08 | IC-I7 | Les deux objets du Polo sont en miroir et rattachés à la soute. |

## 10. Scénarios

Les scénarios exécutables seront ajoutés dans
`crates/kernel/tests/features/interaction_cargo_a_bord.feature` avant le code
de l'intention.
