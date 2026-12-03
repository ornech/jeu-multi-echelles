# Composant : personnages des organisations du monde de départ

- Statut : cadrage, garanties, affectation provisoire des lieux, listes de noms et principe de conservation validés par JF le 2026-12-02 ; les autres points techniques de la section 5 restent à préciser
- Date : 2026-12-02
- Porte visée : G3
- Origine : demande de JF de créer les PNJ nécessaires au monde, avec des noms aléatoires sans chiffre et des métiers cohérents ; choix de traiter toutes les organisations et répartitions proposées le 2026-12-02
- Références : `specs/noyau/etats-marines-et-attitudes-de-depart.md`, `specs/noyau/chargeur-du-monde-de-depart.md`, `specs/noyau/cohortes.md`, `specs/noyau/vue-equipage.md`

La multi-résolution relève de l'exigence A3 de `docs/architecture.md`, qui cite [@davis1998multiresolution] (source à vérifier, page à préciser). La source n'a pas été consultée pour ce composant. Les autres garanties ci-dessous sont des exigences techniques et de données ; elles ne définissent pas de règle de comportement des personnages.

## 1. Objet

Créer les personnages correspondant aux membres des organisations du monde de départ, leur donner un nom et un métier et les relier à leur organisation. Les effectifs et les métiers proviennent des données de départ ; ils ne sont pas codés dans le noyau.

La répartition actuelle représente 166 958 membres et laisse 133 042 autres habitants, pour un total de 300 000. Ces nombres sont des **CHOIX FICTIFS** de départ : ils se recalculent depuis les données, et non depuis des constantes du moteur. Les habitants sous l'autorité d'un État ne sont pas des membres supplémentaires de cet État.

La simulation respecte la multi-résolution : les personnages éloignés peuvent être représentés à un niveau agrégé. Une même personne ne compte jamais à la fois comme individu et comme membre d'un effectif agrégé.

## 2. Données et génération

- Les effectifs et les métiers sont ceux de `data/monde-depart/peuplement.toml` et `data/monde-depart/etats.toml`, statut **CHOIX FICTIF**. Chaque profil de métiers totalise l'effectif de l'organisation concernée.
- Les noms sont des données de départ ; leur génération est déterministe pour une même racine et un même ensemble de données. Le nom affiché ne contient aucun chiffre. Les identifiants restent distincts même si deux personnages ont le même nom.
- JF a validé le 2026-12-02 deux listes modifiables de prénoms et de noms réalistes de diverses origines, en TOML pour ce seul monde de départ, sans décision sur le format général des catalogues. Les listes sont dans `data/monde-depart/noms-pnj.toml` ; leurs valeurs sont des **CHOIX FICTIFS**, sans source.
- La génération emploie le hasard à compteur ; elle n'emploie aucun générateur à état global.
- JF a validé le 2026-12-02 le tirage d'un prénom et d'un nom par personnage avec Philox ; des homonymes sont permis.
- Chaque personnage créé reçoit exactement un métier du profil et un lien à son organisation. Les métiers sont des données, pas des règles de comportement.
- Un fichier illisible, un profil absent ou dont le total diffère de l'effectif, ou des données de noms inutilisables provoque un refus explicite ; aucun monde partiellement chargé n'est présenté comme valide.
- JF a validé le 2026-12-02 le principe suivant : un PNJ individualisé est retiré de son effectif agrégé d'origine. Les modalités et les faits de ce passage restent à spécifier avant le code.

### Affectation provisoire des lieux

JF a validé le 2026-12-02 une affectation initiale provisoire : les six membres d'un équipage indépendant se trouvent à bord de son vaisseau ; les autres membres sont rattachés au lieu agrégé du siège de leur organisation, sans présumer une position précise. La répartition des marins entre les vaisseaux reste à définir.

Cette entrée est déclarée dans `data/monde-depart/peuplement.toml`, avec `provisoire` et `remplace_par` : elle sera remplacée par les affectations individuelles et les déplacements détaillés. Le noyau applique les mêmes règles de localisation aux faits reçus, quelle que soit leur source. Cette affectation conserve les populations par lieu et ne crée aucun habitant supplémentaire.

## 3. Raccordement

Les personnages et leurs liens doivent être acceptés par le noyau sous forme de faits. Le fait existant `character.creation.completed` crée un personnage nommé dans un lieu ; `vessel.crew.member.assigned` affecte un personnage à l'équipage d'un vaisseau avec un rôle facultatif. Ces faits ne suffisent pas à eux seuls à enregistrer le métier et l'organisation de chaque personnage.

JF a validé le 2026-12-02 l'enregistrement du métier et de l'organisation par des faits du noyau. Pour l'affiliation initiale, le fait `character.initial_affiliation.assigned` porte le personnage, l'organisation, le code du métier et le motif de création. Il est émis par le moteur du monde. Le personnage et l'organisation doivent déjà exister, le métier doit être non vide et le motif admis ; une seconde affiliation initiale du même personnage est refusée. Le lien est reconstruit par rejeu et consultable depuis le noyau. La correspondance du métier avec le profil de l'organisation est contrôlée par le chargeur.

JF a validé le 2026-12-02 la répartition à la genèse entre personnages individualisés et effectifs agrégés résiduels. Le contrôle porte sur le total par lieu comme sur le total du monde ; le traitement ultérieur des changements de résolution reste à spécifier.

Le chargeur actuel contrôle les profils de métiers, les listes de noms et la présence d'un vaisseau par équipage quand l'affectation le demande. Il conserve les effectifs dans ses propres faits et n'a pas encore créé ces personnages dans le noyau.

## 4. Garanties à traduire en scénarios et tests

| Repère | Garantie |
| --- | --- |
| PNJ-T01 | Chaque profil de métiers totalise l'effectif prévu ; un total différent est refusé. |
| PNJ-T02 | Les mêmes données et la même racine produisent les mêmes identifiants, noms et métiers. |
| PNJ-T03 | Chaque nom produit est non vide et ne contient aucun chiffre ; les identifiants des personnages sont distincts. |
| PNJ-T04 | Chaque personnage créé possède un métier prévu pour son organisation et un lien à celle-ci. |
| PNJ-T05 | Le total des habitants reste conservé, sans compter deux fois un personnage et son effectif agrégé. |
| PNJ-T06 | Les faits soumis sont acceptés par le noyau ; un chargement refusé ne laisse pas de monde partiellement accepté. |

## 5. À préciser avant le code concerné

- Règles de composition et tirages à partir des listes de noms.
- Ordre de chargement complet et contrôles du métier par rapport au profil de l'organisation.
- Passage du lieu agrégé à une position détaillée : le siège d'une organisation ne détermine pas les positions individuelles réelles.
- Classes et équipements des vaisseaux, puis répartition des équipages à bord, notamment pour les quatre marines.
- Conservation des effectifs au passage entre représentation individuelle et agrégée, et mode de simulation des personnages éloignés.
- Scénarios exécutables : `affectation_initiale_pnj.feature`, validé par JF le 2026-12-02, est retiré avec son accord le 2026-12-03 : seuls les équipages sont des personnages au premier palier (`docs/decisions/2026-12-03-etat-zero-du-monde.md`) ; ses cas utiles sont repris dans `crates/kernel/tests/features/genese_du_monde.feature`.
