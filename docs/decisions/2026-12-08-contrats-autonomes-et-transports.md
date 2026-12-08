# Décision : contrats autonomes et transports persistants

- **Date** : 2026-12-08
- **Statut** : acceptée par délégation explicite de JF
- **Référentiel T0** : `docs/audit-couverture-t0.md`
- **Concerne** : `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`,
  `crates/kernel/src/delivery.rs`, `crates/kernel/src/kernel.rs`
- **Complète** : `docs/decisions/2026-11-28-choix-du-transport.md`

## 1. Objet

Un contrat publié dans le monde est une offre temporaire. Il peut être accepté
par le joueur ou attribué à un PNJ ; il ne reste jamais disponible
indéfiniment. L'attribution réutilise les composants existants du contrat, de
la cargaison, du vol, de la trajectoire et des échéances du noyau.

## 2. Cycle du contrat

Un contrat porte les instants suivants :

- publication ;
- limite d'acceptation ;
- expiration.

La limite d'acceptation et l'expiration sont deux échéances distinctes. À la
limite d'acceptation, le noyau traite une seule échéance pour ce contrat.
Un tirage déterministe décide si un prestataire PNJ candidat l'accepte. En cas
d'échec du tirage, le contrat reste disponible jusqu'à son expiration. À
l'expiration, un contrat non attribué devient expiré et ne peut plus être
accepté.

Un contrat attribué est exclusif : il désigne un seul personnage, un seul
vaisseau et un seul caisson.

## 3. Réutilisation des transports

L'attribution ne crée pas de vaisseau. Elle sélectionne un vaisseau et un
équipier déjà présents dans l'état du monde, à quai à la station d'offre, avec
un caisson compatible et non engagé.

Après attribution, le transport suit les faits existants :

```text
delivery.contract.accepted
→ cargo.container.loaded
→ vessel.destination.programmed
→ vessel.flight.arrived
→ cargo.container.unloaded
→ delivery.contract.completed
```

La trajectoire et les heures de départ et d'arrivée restent celles du
composant `Flight`. Aucune simulation permanente supplémentaire n'est créée.

## 4. Résolution variable

Un transport sans interaction individuelle est représenté par son état et ses
échéances. Lorsqu'une interaction autorisée concerne son vaisseau ou sa
cargaison, le noyau reprend les faits de vol et de cargaison existants. Une
cargaison absente ou saisie ne peut pas être comptée comme livrée.

La piraterie, l'abordage et le combat ne sont pas implémentés par cette
décision.

## 5. Invariants

- un contrat ne possède qu'une attribution active ;
- un caisson et un vaisseau ne sont engagés que par un contrat à la fois ;
- une marchandise réservée n'est pas disponible pour une seconde réservation ;
- les transferts de cargaison restent ceux du composant `Cargo` ;
- les trajectoires restent celles du composant `Flight` ;
- l'observation ne modifie aucun état, tirage ou échéance ;
- le rejeu reproduit les échéances, tirages, attributions et états ;
- aucun contrat n'est créé dans l'observatoire.

Les contrats T0 restent des engagements déclarés dans les données. Les contrats
postérieurs doivent être produits par les décisions économiques des
organisations ; cette décision ne remplace pas cette génération par une règle
omnisciente.

## 6. Interface avec la constitution de T0

La constitution de T0 est l'unique propriétaire des données et des identifiants
des implantations, organisations, marchés, caisses, vaisseaux et cargaisons
initiales. Le moteur des contrats ne crée aucun catalogue parallèle et ne
recalcule pas ces identités.

L'interface consommée par le moteur est constituée de références d'entités et
de faits déjà chargés :

- implantation, organisation responsable et ligne de marché ;
- stock, flux, réservations et livraisons attendues ;
- caisse et moyens de transport disponibles ;
- origine, destination et état du vaisseau.

Une réservation est un engagement d'une ressource, distinct du fait qui
transfère effectivement une marchandise ou un crédit. Elle est libérée par
expiration, annulation, échec ou achèvement du contrat. Les politiques
d'anticipation, de report, de renoncement et de choix entre ordre interne et
contrat externe sont des données de l'organisation ; les invariants de
disponibilité, d'exclusivité, de conservation et de rejeu restent ceux du
noyau.

La publication d'un contrat ne dépend pas de la disponibilité immédiate d'un
vaisseau, d'un équipage ou d'un caisson. Ces moyens sont recherchés et
réservés lors de l'attribution, éventuellement depuis une autre implantation ;
leur absence produit une observation d'attribution différée, pas une
suppression de la publication.

Les interfaces concrètes du chargeur T0 sont celles recensées par
`docs/audit-couverture-t0.md`, section 5. À ce stade :

- implantations : `data/monde-depart/lieux.toml` et entités numériques produites
  par `world::build_zero_state` ;
- organisations et autorités : `peuplement.toml`, `etats.toml`,
  `Population`, `Relations` ;
- marchés : `ravitaillement.toml`, `Market` et `MarketLine` ;
- comptes : `Credit`, alimenté par les caisses T0 ;
- vaisseaux : `starting_world::fleet`, puis `Entities` et `Flight`.

Le mapping des identifiants textuels T0 vers les `EntityId` reste dans le
chargeur. Le noyau des contrats ne relit pas les fichiers T0, ne reprend pas
les structures Python de `tools/simulations/` et ne crée pas de flotte,
catalogue de biens ou compte parallèle.

La cartographie économique des 50 implantations n'est pas encore une source
T0 opérationnelle. Tant que ses capacités, unités et quantités ne sont pas
importées selon l'audit, le moteur ne doit ni les déduire des rapports
expérimentaux ni les remplacer par des valeurs de catalogue inventées.
