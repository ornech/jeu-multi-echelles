# Composant du noyau : conteneurs et mise à disposition (B4)

- Statut : validée par JF le 2026-12-11
- Date : 2026-12-11
- Code : `crates/kernel/src/cargo.rs`, `crates/kernel/src/delivery.rs`, `crates/kernel/src/kernel.rs`, vue du bord du client
- Porte visée : jalon Commerce, bloc B4 (`docs/decisions/2026-12-10-jalon-commerce.md`, ordre A9)
- Suppose : `specs/noyau/cargaison.md`, `specs/noyau/contractualisation.md` (B3), `specs/noyau/comptoir-et-terminal-commercial.md` (B1+B2)
- Source des règles : référentiel du jalon Commerce (session du 2026-12-10), bloc B4 ; arbitrages de JF du 2026-12-11 (section 9)

## 1. Objet

Le contrat, la marchandise et le conteneur sont trois choses distinctes. Le contrat est un engagement. La marchandise est une quantité d'un bien. Le conteneur est le contenant physique que le joueur manipule ; il porte des lignes numériques qui disent quels biens il contient et pour quels contrats.

Après une acceptation au terminal, le noyau remplit seul les conteneurs. La logistique de la station les prépare puis les dépose sur la zone de dépôt du tarmac. Le joueur reçoit alors une notification.

## 2. Périmètre

Dans le périmètre :
- le format standard du conteneur ;
- le remplissage et la règle de partage ;
- la propriété et l'identifiant des conteneurs ;
- la préparation et le dépôt sur le tarmac ;
- la notification ;
- le retour au stockage après un départ sans les conteneurs, et la nouvelle demande au terminal ;
- les lignes inactives d'un conteneur partagé.

Hors périmètre :
- manutention, rampe, arrimage et chargement dans la soute (B5) ;
- livraison et contrôle à destination (B7) ;
- abandon volontaire et affichage du Datapad (B6, B8) ;
- reconditionnement, qui ne sera pas simulé (B4.8).

## 3. Règles

### 3.1 Un seul objet : le caisson devient le conteneur

- R1. Le caisson de `specs/noyau/cargaison.md` devient le **conteneur**. C'est le même objet (`CargoContainer`) et le même identifiant. Il n'existe pas de second objet.
- R2. Un conteneur se trouve en un seul lieu :
  - le stockage d'une station ;
  - la zone de dépôt d'une station ;
  - une soute.

  Avant B4, il était toujours dans une soute. La zone de dépôt est un lieu par station. Sa place sur le tarmac relève de l'affichage (client).
- R3. Le **format standard** est unique (B4.2). Il est donné par une fiche de catalogue `data/catalogue/conteneur.json` :
  - capacité : 10 000 kg ;
  - unité de la capacité ;
  - durée de préparation par conteneur : 30 ticks, soit 30 minutes.

  La capacité de 10 000 kg vient de la propriété `container_capacity` de la soute, qui disparaît avec la propriété de convention qui la nommait. La soute ne déclare plus que son nombre de conteneurs (`container_slots`).

  Statuts : capacité en DÉCISION DE CONCEPTION, durée en CHOIX FICTIF. Les deux sont provisoires.
- R4. Il n'y a aucun conteneur spécialisé. Ce jalon ne prévoit aucune incompatibilité entre biens. Seule l'unité compte : un bien dont l'unité diffère de celle du format ne peut pas être mis en conteneur (`cargo_unit_mismatch`).

### 3.2 Contenu : les lignes du conteneur

- R5. Le contenu d'un conteneur est une liste de **lignes**. Chaque ligne porte :
  - un bien ;
  - une quantité entière positive ;
  - la part de contrat qu'elle sert, ou aucune.

  Le conteneur porte aussi son **propriétaire** et son **comptoir destinataire**.
- R6. La somme des quantités des lignes ne dépasse pas la capacité du format.
- R7. Les achats du service de ravitaillement (`cargo.container.purchased`, `loaded`, `unloaded`) restent valables. Ils forment une ligne unique sans part de contrat, dont le propriétaire est la station acheteuse comme aujourd'hui. Ils n'ont pas de comptoir destinataire.
- R8. Les lignes de conteneur ne sont pas les papiers de B3 : le `Manifest` reste le document présenté à destination. Leur rapprochement relève de B7.

### 3.3 Propriété et identifiant

- R9. Le propriétaire d'un conteneur de contrat est le donneur d'ordre, c'est-à-dire la station destinataire (B4.4). Dans B3, c'est elle qui paie le contrat et elle est la seule contrepartie.
- R10. L'identifiant d'un conteneur est tiré du compteur d'identifiants générés du noyau. Il reste le même jusqu'à la fin du transport :
  - quand le conteneur change de lieu ou de vaisseau ;
  - à la sauvegarde et au rechargement ;
  - au changement de scène du client ;
  - après une interruption.

  Un conteneur n'est jamais recréé pour la même marchandise.

### 3.4 Remplissage et partage

- R11. L'acceptation d'une part de contrat (B3) retire la quantité du stock de la station d'offre et la met en lignes de conteneurs, au même tick. Si le stock ne suffit pas, l'acceptation est refusée avec `cargo_stock_insufficient`. Le panier de B1+B2 reçoit ce motif.
- R12. Un conteneur peut recevoir une nouvelle ligne seulement si toutes ces conditions sont réunies :
  - le conteneur se trouve au stockage, ou en préparation, de la même station d'offre ;
  - il a le même propriétaire (donneur d'ordre) et le même comptoir destinataire ;
  - il est confié au même personnage transporteur ;
  - il lui reste de la place.

  Un conteneur ne contient donc jamais deux destinations (B4.3). La condition sur le même transporteur est ajoutée par Claude (section 9) : deux transporteurs différents ne peuvent pas emporter le même conteneur.
- R13. Le remplissage suit cet ordre :
  1. compléter le conteneur admissible créé le plus récemment ;
  2. ouvrir de nouveaux conteneurs pleins ;
  3. mettre le reste dans un dernier conteneur partiel.

  Le nombre de conteneurs ouverts est donc le plus petit possible (B4.3). Un conteneur déjà sur la zone de dépôt n'est pas complété.
- R14. Chaque couple (conteneur, part) donne une seule ligne. Les lignes d'un conteneur permettent de retrouver les biens et les quantités de chaque contrat.

### 3.5 Préparation, dépôt et notification

- R15. La logistique de chaque station prépare ensemble les conteneurs d'une même part de contrat. Tous les conteneurs demandés par une acceptation au tick t sont prêts à max(t, prêt du lot précédent à cette station) + durée de préparation. Exemple : trois conteneurs demandés par la même acceptation sont tous prêts à t+30.
- R16. Un conteneur ouvert ou complété par une acceptation alors qu'il est au stockage sans préparation entre en préparation. Un conteneur complété pendant sa préparation garde son tick de fin de préparation.
- R17. Quand sa préparation se termine, le conteneur passe du stockage à la zone de dépôt (fait `cargo.container.staged`). Le client montre le conteneur sur la zone de dépôt dès ce fait, et seulement d'après ce fait (B4.5). Un cavalier-porteur automatique l'apporte à sa place et vient chercher les conteneurs livrés ou retournés au stockage. Il n'est qu'une représentation du client : aucun fait ne le décrit et il ne retarde rien dans le noyau.
- R17 bis. Le client calcule l'aire de chargement à partir de l'écoutille du vaisseau et de ce qui l'entoure au quai : une place par conteneur, une aire de livraison pour ceux qui sortent de la soute, et le sol où le personnage marche autour de chacun. Un conteneur posé au sol est toujours à portée du personnage, quels que soient le vaisseau et le quai. Un conteneur garde sa place tant qu'il reste au sol. Sont exclus de la prise les conteneurs encore sur le cavalier-porteur et ceux qu'il vient chercher.
- R18. La notification `logistics.containers.available` est émise pour le transporteur quand le dernier de ses conteneurs en préparation à cette station arrive sur la zone de dépôt. Elle porte le nombre de ses conteneurs présents sur cette zone. Elle est destinée au Datapad. Son affichage attend B8 ; d'ici là, le client l'affiche dans sa ligne d'état.

### 3.6 Départ sans les conteneurs et nouvelle demande

- R19. Si le transporteur quitte la station alors que certains de ses conteneurs sont sur la zone de dépôt, ces conteneurs retournent au stockage (fait `cargo.container.stored`, B4.7). Le vaisseau dans lequel il part n'importe pas. Dans le noyau, un personnage ne change pas de lieu : il quitte la station quand le vaisseau à bord duquel il se trouve en part (fait `vessel.departure.occurred`). Le client retire les conteneurs de la zone de dépôt.
- R20. Les contrats restent actifs. Les échéances de B3 continuent de courir.
- R21. Au terminal d'un comptoir de la station, l'intention **remettre à disposition** relance la préparation de tous les conteneurs du personnage qui se trouvent au stockage de cette station, selon R15.

  Cette intention est refusée dans trois cas :
  - hors comptoir : `delivery_not_at_counter` ;
  - aucun conteneur du personnage n'est au stockage : `cargo_nothing_stored` ;
  - le vaisseau n'est pas amarré : `cargo_not_docked`.

  Rien ne se fait automatiquement au retour du vaisseau.

### 3.7 Lignes inactives

- R22. Une ligne est **active** si elle n'a pas de part de contrat, ou si sa part est acceptée ou en retard. Elle devient inactive quand sa part est défaillante, soldée ou abandonnée (B6).
- R23. Un conteneur dont une ligne devient inactive reste livrable. Ses lignes inactives restent lisibles avec leur part. La validation et la rémunération (B7) ne comptent que les lignes actives (B4.8). Rien n'est reconditionné.

## 4. Faits proposés

Genre `world`, émetteur : moteur du monde. Les champs sont des entiers à plat, sauf les textes de définition.

| Type | Version | Champs | Effet |
| --- | --- | --- | --- |
| `cargo.container.format.defined` (définition) | 1 | capacité, unité, durée de préparation | définit le format standard ; une seule fois |
| `cargo.convention.defined` (définition) | 2 | propriété du nombre de conteneurs, motif de création | la propriété de capacité disparaît (R3) |
| `delivery.contract.part.accepted` | 2 | comme en version 1, sans `container` | B3 sans réservation de caisson |
| `cargo.container.packed` | 1 | conteneur, station, part, bien, quantité, propriétaire, comptoir destinataire, transporteur | ouvre le conteneur au stockage s'il n'existe pas, ajoute une ligne, retire la quantité du stock |
| `cargo.container.preparation.started` | 1 | conteneur, station, prêt au tick | met le conteneur en préparation |
| `cargo.container.staged` | 1 | conteneur, station | stockage → zone de dépôt ; échéance du tick de fin de préparation |
| `logistics.containers.available` | 1 | personnage, station, nombre | notification (R18) |
| `cargo.container.stored` | 1 | conteneur, station | zone de dépôt → stockage (R19) |

Le fait `packed` suit `part.accepted` au même tick, comme conséquence calculée par le moteur. Il y en a un par ligne. Le fait `preparation.started` suit, un par conteneur concerné.

Une ligne devient active ou inactive sans fait propre : son état se lit sur la part de B3.

Codes de refus nouveaux :
- `cargo_format_exists` : second format ;
- `cargo_nothing_stored` : R21 ;
- `cargo_not_in_storage` : `staged` ou `preparation.started` sur un conteneur absent du stockage ;
- `cargo_not_on_drop_zone` : `stored` sur un conteneur absent de la zone de dépôt ;
- `cargo_container_full` : ligne au-delà de la capacité ;
- `cargo_mixed_destination` : ligne d'un autre propriétaire, d'un autre comptoir destinataire ou d'un autre transporteur.

## 5. Invariants

- **CT-I1** (remplace CG-I1 sans le changer) Pour chaque bien, la somme des stocks des stations et des quantités des lignes de tous les conteneurs ne varie que par les motifs de création et de destruction du marché.
- **CT-I2** (remplace CG-I2) Un conteneur est vide, ou la somme des quantités de ses lignes est comprise entre 1 et la capacité du format. Toutes ses lignes ont l'unité du format.
- **CT-I3** Un conteneur de contrat n'a qu'un propriétaire, un comptoir destinataire et un transporteur.
- **CT-I4** Un conteneur est en un seul lieu. Il n'est en préparation que s'il se trouve au stockage.
- **CT-I5** L'identifiant d'un conteneur ne change pas entre son ouverture et sa livraison. Il est le même au rejeu complet et depuis un instantané.
- **CT-I6** Pour une part, la somme de ses lignes égale la quantité acceptée.
- **CT-I7** Une ligne inactive n'est jamais retirée de son conteneur.
- **CT-I8** Aucune valeur du format n'est écrite dans le code : la fiche du catalogue les donne.

## 6. Critères d'acceptation

`.feature` validé : `crates/kernel/tests/features/conteneurs.feature`. Les scénarios portent sur le monde de départ, le seul monde, et son offre de sucre.

| Id | Règle | Garantie | Nature |
| --- | --- | --- | --- |
| CT-T01 | R11, R13 | L'acceptation des 10 000 kg de l'offre ouvre un seul conteneur plein au stockage et baisse le stock de 10 000 kg. | acceptation |
| CT-T02 | R12, R14 | Deux parts de 5 000 kg acceptées par le même personnage partagent un conteneur à deux lignes. | acceptation |
| CT-T03 | R12 | Deux parts acceptées par deux personnages occupent deux conteneurs. | acceptation |
| CT-T04 | R15, R17, R18 | 30 ticks après l'acceptation, le conteneur est sur la zone de dépôt et la notification est émise. | acceptation |
| CT-T05 | R19, R20 | Le départ du transporteur avec des conteneurs sur la zone de dépôt les ramène au stockage, et la part reste acceptée. | acceptation |
| CT-T06 | R21 | La remise à disposition au terminal les ramène sur la zone de dépôt 30 ticks plus tard ; chaque code de refus est obtenu. | acceptation, négatif |
| CT-T07 | R22, R23 | Une part défaillante rend sa ligne inactive ; le conteneur et l'autre ligne restent. | acceptation |
| CT-T08 | CT-I1, CT-I2, CT-I6 | Sur des suites tirées au hasard d'acceptations, d'échéances et de départs, le bilan de chaque bien est nul, et chaque conteneur et chaque part restent dans leurs bornes. | propriété |
| CT-T09 | R13 | Pour une suite de parts d'un même groupe, le nombre de conteneurs ouverts égale la somme des quantités divisée par la capacité, arrondie au supérieur. | propriété |
| CT-T10 | CT-I5, R10 | Rejeu complet et rejeu depuis un instantané donnent les mêmes conteneurs, avec les mêmes identifiants et les mêmes lignes. | métamorphique |
| CT-T11 | R11 | Une acceptation au-delà du stock est refusée avec `cargo_stock_insufficient`, sans changer l'état ni le FactLog. | négatif |
| CT-T12 | CT-I8 | La garde des identifiants de catalogue ne trouve aucune valeur du format dans le noyau. | négatif |
| CT-T13 | R17 | Le client montre sur la zone de dépôt, au sol ou sur le cavalier-porteur, autant de conteneurs que l'état qu'il reçoit, ni plus ni moins. | client |
| CT-T15 | R17 bis | Pour chaque vaisseau à rampe, le personnage marche de la soute à chaque conteneur du quai et peut le prendre. | client |
| CT-T16 | R17 | Un conteneur nouvellement déposé arrive sur le cavalier-porteur, puis se prend au sol. | client |
| CT-T17 | R17 | Un conteneur livré est emporté par le cavalier-porteur ; il ne se prend plus. | client |

Les tests de cargaison existants (CG-T05, CG-T11, CG-T12) sont adaptés à R2, R3 et CT-I2. Les empreintes de référence qui contiennent la convention de cargaison sont mises à jour une fois, avec la fiche du format.

## 7. Simplifications provisoires

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| une seule équipe abstraite par station, qui traite un lot de contrat à la fois | des équipes, des véhicules et des PNJ en nombre fini, en parallèle |
| durée fixe de 30 ticks par lot de conteneurs d'une même part | durée qui dépend de la distance du stockage, de l'équipe et du véhicule |
| cavalier-porteur montré par le client seul, un par quai, sans place ni durée dans le noyau | véhicules et PNJ de manutention en nombre fini, suivant l'état réel (B4.5, avec B5) |
| zone de dépôt sans limite de place | surface du tarmac et emplacements numérotés |
| stockage de la station sans capacité ni position | entrepôt de la station modélisé |
| notification affichée dans la ligne d'état | Datapad (B8) |
| conteneur sans masse propre | masse à vide du conteneur (déjà prévue par `cargaison.md`) |

## 8. Termes ajoutés au glossaire

| Terme | Code |
| --- | --- |
| conteneur (anciennement caisson ; contenant au format standard, en un seul lieu) | `CargoContainer` |
| format standard de conteneur | `ContainerFormat` |
| ligne de conteneur (bien, quantité, part de contrat éventuelle) | `ContainerLine` |
| lieu d'un conteneur (stockage, zone de dépôt, soute) | `ContainerPlace` |
| zone de dépôt (lieu du tarmac où la logistique dépose les conteneurs) | `DropZone` |
| préparation (travail de la logistique avant la zone de dépôt) | `Preparation` |
| cavalier-porteur (véhicule automatique du quai) | `StraddleCarrier` |
| aire de chargement (places, aire de livraison et sol libre au pied de la rampe) | `LoadingGround` |
| transporteur (personnage qui a accepté la part) | `carrier` |
| remettre à disposition (intention) | `restage` |

## 9. Choix validés et choix de Claude

Arbitrages de JF du 2026-12-11 :
- le caisson devient le conteneur ;
- préparation de 30 minutes par conteneur ;
- nouvelle demande au terminal après un départ sans les conteneurs ;
- sortie du stock à l'acceptation ;
- retour au stockage déclenché par le départ du personnage transporteur, quel que soit son vaisseau (R19) ;
- validation de l'ensemble de la spécification.

Choix de Claude, confirmés par la validation :
- condition du même transporteur dans le partage (R12) ;
- équipe unique par station (R15) ;
- conteneur sur la zone de dépôt non complété (R13) ;
- notification par fait noyau, affichée provisoirement dans la ligne d'état (R18).
