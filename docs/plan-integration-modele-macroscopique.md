# Plan d'intégration du modèle macroscopique

- **Statut** : accepté par JF le 2026-12-08
- **Date** : 2026-12-08
- **Périmètre** : intégration progressive dans le noyau et le serveur existants
- **Guerre et transformations institutionnelles** : hors premier incrément

## 1. Clôture du laboratoire

Les campagnes Python ont établi :

- qu'un petit nombre de variables macroscopiques produit des trajectoires
  persistantes et diversifiées ;
- que les états locaux et les relations entre organisations doivent être
  séparés ;
- que les relations initiales peuvent produire coopération, concurrence,
  négociation, restriction, escalade et désescalade ;
- que le monde continue d'évoluer sans quota de crises ni simulation de chaque
  membre d'une organisation ;
- que les situations exploitables doivent conserver un lieu, une organisation,
  un objectif, des actions, des contraintes et des conséquences.

Le prototype Python est désormais un **laboratoire**. Il sert à comparer des
paramètres et des formes de lois avant leur spécification, mais ne devient pas
un second moteur, une dépendance du serveur ou une source de vérité.

Les fichiers du laboratoire restent reproductibles et archivables. Toute valeur
retenue pour le jeu devra entrer dans les données et les règles validées, pas
être copiée implicitement depuis Python.

## 2. Décisions d'intégration consolidées

1. Le serveur reste autoritaire : le client transmet des intentions et reçoit
   des projections filtrées.
2. Le noyau reste déterministe, sans interface et sans accès aux fichiers du
   monde.
3. Le canal transporte des faits horodatés ; il ne transporte pas de
   coefficients calculés par le client ou par le laboratoire.
4. Les agrégats macroscopiques sont des états dérivés ou persistants définis en
   données, selon leur régime temporel. Ils ne remplacent pas les faits
   individuels déjà nécessaires à une interaction engagée.
5. Les relations entre organisations sont distinctes des propriétés locales.
   Plusieurs relations peuvent produire des conséquences au même intervalle.
6. Une manifestation de tension peut se résorber sans supprimer sa cause.
7. Une guerre future sera une transformation structurelle et institutionnelle :
   elle ne sera jamais un mécanisme de remplissage de l'activité.
8. Les transformations institutionnelles et la guerre ne sont pas incluses dans
   le premier raccordement.

## 3. Mécanismes Rust réutilisables

| Besoin macroscopique | Mécanisme existant | Réutilisation prévue |
|---|---|---|
| avancer le monde et traiter les échéances | `Kernel::advance_to`, `reach` | déclencher les périodes économiques et sociales dans l'ordre logique ; aucun ordonnanceur parallèle |
| conserver et rejouer les conséquences | `FactLog`, `LiveLog`, causation et producer | enregistrer les manifestations et réponses comme faits versionnés |
| restaurer un état cohérent | `KernelSnapshot`, `snapshot`, `restore`, vérification de chaîne | instantanés régionaux des états macroscopiques, sans perdre les invariants |
| hasard conditionnel | `rng::DrawKey`, `counter_random`, ordre de tick | tirages par région, relation, implantation, tick et type de manifestation |
| dissipation et accumulation | `regimes::DecayState`, accumulation entière | représenter les régimes sans écrire une valeur à chaque tick |
| stocks, production, consommation, prix | `market::Market`, `MarketLine`, faits `market.*` | réutiliser le marché de station ; ne pas recopier le bilan Python |
| effectifs, cohortes et privation | `population::Population`, `demography` | alimenter la demande et les départs par les cohortes existantes |
| livraison et conservation | `supply`, `cargo`, `credit`, `ledger` | faire passer les flux macroscopiques par les mêmes contrôles de marchandises et de comptes |
| import du monde initial | `world::starting`, `zero_state` | partir de l'état zéro existant ; aucune création rétroactive d'acteurs |
| règles et données | `catalog`, `rule`, `ports` | transmettre définitions, paramètres et règles au noyau sans chemin de fichier |
| interactions du joueur | `intent`, délégation et primitives existantes | transformer une situation en intention ; le noyau calcule les conséquences |

## 4. Ce qui ne doit pas être réutilisé comme tel

- le dictionnaire Python de tensions : il devient une projection ou une règle
  spécifiée, jamais un champ opaque du noyau ;
- les scénarios Python : ils deviennent des faits ou des configurations de
  test, jamais des branches codées dans le moteur ;
- les coefficients du profil expérimental : ils restent paramètres à valider ;
- les chaînes d'opportunités Python : le noyau produit des identifiants et
  paramètres, le serveur ou le client traduit ;
- les organisations agrégées du prototype : les organisations du monde restent
  les entités et faits chargés par le monde de départ.

## 5. Ordre d'intégration progressif

### Incrément 0 — clôture et garde-fou du laboratoire

**But :** figer la frontière Python/Rust.

- conserver les profils, rapports, trajectoires et graines comme matériel
  expérimental ;
- documenter qu'aucun résultat Python n'est une règle du jeu ;
- ne pas appeler Python depuis le serveur.

**Sortie :** reproductibilité indépendante et aucun changement Rust.

### Incrément 1 — projection macroscopique en lecture seule

**But :** exposer les premiers indicateurs depuis l'état Rust existant, sans
ajouter de loi d'évolution.

- lire stocks, flux, prix, effectifs et disponibilité depuis `Market`,
  `Population` et les composants de transport ;
- produire une projection par implantation et par organisation ;
- ne produire aucun fait de crise ;
- vérifier que la projection est identique après rejeu et restauration.

**Test bloquant :** la projection ne peut pas contredire le bilan des composants
existants et ne révèle au client que ce que la perception autorise.

### Incrément 2 — périodes de flux déjà existantes

**But :** raccorder les régimes macroscopiques aux échéances du noyau.

- utiliser `Kernel::advance_to` et les échéances du marché ;
- conserver la production locale, les importations, les exportations, la
  consommation effective et les pertes dans le même invariant ;
- traiter les arrondis par les mécanismes entiers existants ;
- ne pas créer un agent économique générique.

**Test bloquant :** conservation, rejeu identique et résultat indépendant du
nombre de sauts d'avance.

### Incrément 3 — relations entre organisations

**But :** raccorder les attitudes et relations existantes aux conséquences
macroscopiques.

- importer les relations de départ comme données ;
- produire des faits de coopération, concurrence, négociation, restriction,
  escalade ou désescalade seulement sous conditions ;
- distinguer l'organisation source, l'organisation cible et l'implantation
  concernée ;
- permettre plusieurs relations actives au même tick.

**Test bloquant :** les relations Tycho–Serenitatis, Tharsis–Hellas et
pirates–marines sont rejouables, séparées des propriétés locales et ne
déclenchent aucune guerre automatiquement.

### Incrément 4 — situations et intentions du joueur

**But :** rendre une manifestation exploitable sans inventer une mission.

- produire un identifiant de situation, un lieu, des parties, un besoin, des
  actions primitives, des contraintes et les conséquences possibles ;
- relier l'action du joueur au canal d'intentions ;
- laisser le moteur recalculer la trajectoire après l'action ;
- distinguer situation connue du personnage et vérité du monde.

**Test bloquant :** une action individuelle modifie un état par ses faits
réels ; aucune situation ne suppose un résultat favorable.

### Incrément 5 — projections sociales et institutionnelles ciblées

**But :** ajouter seulement les transformations demandées par une situation
jouable validée.

Les organisations, statuts, légitimité et changements de pouvoir sont traités
un cas d'usage à la fois. Aucun modèle institutionnel exhaustif n'est créé
avant qu'un scénario l'exige.

### Incrément 6 — guerre et transformations structurelles

**But :** ultérieur, seulement lorsqu'un cas de gameplay le justifie.

La guerre devra être spécifiée séparément : déclenchement relationnel,
transformation des institutions, disparition ou création d'organisations,
conséquences persistantes, paix et trajectoire d'après-guerre. La décision
proposée correspondante est
`docs/decisions/2026-12-08-guerre-transformation-structurelle.md`.

## 6. Premier travail à ouvrir

Le premier incrément de code est la **projection macroscopique en lecture
seule**. Avant toute modification de `crates/kernel`, il faut produire et faire
valider sa spécification, son schéma de projection et ses scénarios
d'acceptation. Le prototype Python ne sera pas porté ligne à ligne : les
composants Rust existants restent la source de vérité.

Chaque incrément suivant est arrêté si sa spécification révèle une nouvelle
variable, une nouvelle règle de jeu ou une décision institutionnelle non
acceptée. Il est alors traité séparément, sans rouvrir la campagne générale.
