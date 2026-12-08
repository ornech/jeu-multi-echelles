# Audit de couverture de l'état initial T0

- **Statut** : référentiel accepté par JF ; suivi évolutif
- **Date** : 2026-12-08
- **Références** : `docs/decisions/2026-12-03-etat-zero-du-monde.md`,
  `docs/feuille-de-route.md`
- **Objet** : mesurer ce qui constitue effectivement le monde de départ au tick 0

## 1. Légende

- **Intégré** : données présentes, importées dans l'état Rust et utilisées par un
  mécanisme opérationnel.
- **Partiel** : une partie du domaine est présente, ou le mécanisme existe sans
  les données de conception correspondantes.
- **Absent** : aucune donnée initiale ou aucun mécanisme utilisable n'a été
  identifié.
- **Dérivé** : calculé par le noyau à partir de l'état, sans copie nécessaire.

Les 16 domaines constituent le périmètre permanent de constitution du monde
initial. Leur niveau de complétude évolue par incréments ; l'absence actuelle
d'une donnée ne retire pas le domaine du référentiel.

Cet audit ne crée ni catalogue parallèle, ni registre Python, ni générateur
concurrent. Il ne transforme pas une hypothèse non documentée en donnée
autorisée.

## 2. Matrice de couverture

| Domaine | Spécifications ou décisions | Données de conception présentes | Import T0 Rust | Évolution opérationnelle | Observatoire | État |
|---|---|---|---|---|---|---|
| Géographie | `genese-du-monde-de-depart.md`, `positions-des-etablissements.md`, carte | `lieux.toml`, `corps.json`, données astronomiques | lieux, positions, astres, docks et autorités sont importés | positions orbitales, amarrage et vol | liste des 50 stations/bases et détail local | Partiel |
| Démographie | `cohortes.md`, `demographie.md`, `genese-du-monde-de-depart.md` | `lieux.toml`, `peuplement.toml`, `familles.toml` | effectifs agrégés et cohortes ; équipages individualisés au premier palier | cohortes, départ pour privation, évolution démographique | effectifs agrégés d'une implantation | Partiel |
| Individus | `pnj-du-monde-de-depart.md`, `presence-a-bord.md` | `noms-pnj.toml`, `partie.toml`, données d'équipage | personnages et équipages selon le palier du monde de départ | présence, routine, ordres et paroles selon les modules | aucune projection privilégiée générale | Partiel |
| Organisations | décisions de gouvernance et `relations-entre-organisations.md` | `etats.toml`, `peuplement.toml`, tables de peuplement | organisations et certaines affiliations sont importées | relations et statuts déjà présents ; décision autonome non complète | aucune projection globale | Partiel |
| Politique | décisions sur les lieux, autorités et engagements | `etats.toml`, autorités des lieux, règles d'engagement | souveraineté et autorité locale importées lorsque définies | application des règles et relations existantes | rattachement de l'implantation | Partiel |
| Diplomatie | `relations-entre-organisations.md`, attitudes | `attitudes.toml` | attitudes et relations initiales présentes selon les tables chargées | relations et manifestations ; diplomatie complète non spécifiée | indisponible | Partiel |
| Société | `cohortes.md`, démographie, rapports macroscopiques | effectifs, catégories et quelques indicateurs de cohorte | cohortes et variables de population | privation et démographie ; cohésion, inégalités et revendications absentes | population seulement | Partiel |
| Économie | `marche-de-station.md`, `ravitaillement-du-monde-de-depart.md`, cartographie T0 | `ravitaillement.toml`, `cartographie-economique-t0.json`, `economie-quantification-t0.json`, `bien.json` | 22 marchandises ; lignes historiques conservées et lignes générées pour les 50 implantations | `Market`, stocks, production initiale, consommation, prix, échéances et contrats autonomes | marché local et population ; vues globales encore partielles | Partiel |
| Industrie | `entreprise-agricole.md`, décision `2026-12-08-economie-decentralisee.md` | capacités 0–4 et recettes provisoires dans `economie-quantification-t0.json` ; cartographie des implantations | capacité utilisée pour quantifier la production initiale des lignes de marché ; capacité nominale/effective non encore projetée comme état distinct | aucune réservation générique d'intrants ni réduction/reprise automatique de production | indisponible | Partiel |
| Finance | `credits-et-achats.md`, `comptes-des-proprietaires.md` | caisses initiales du ravitaillement, données de comptes selon le monde | comptes et achats couverts sur le périmètre existant | achats, transferts et dettes selon les modules | aucune vue financière globale | Partiel |
| Commerce | `contrats-de-livraison-et-stations-provisoires.md`, ravitaillement | un contrat dans `contrat_de_livraison.json` | contrat Kourou vers Tycho importé | acceptation, manifeste, inspection et livraison | contrats locaux de la projection | Partiel |
| Transport | `cargaison.md`, `vol-et-carburant.md`, service de ravitaillement | classes, vaisseaux, équipages, amarrages et cargo | vaisseaux du monde de départ et équipages importés | vol, carburant, amarrage, cargaison et livraison | aucun tableau de flotte global | Partiel |
| Sécurité | appels de détresse, règles d'engagement, attitudes | règles et attitudes ; pas de catalogue complet de forces | une partie des règles et organisations est importée | détresse, secours et restrictions selon les modules | indisponible | Partiel |
| Technologie | `classes-et-prereglages.md`, cargaison, systèmes embarqués | catalogues de classes, modules, équipements et préréglages | définitions au tick 0, installations des vaisseaux | fonctionnement des systèmes couverts par les règles | aucune vue technologique globale | Partiel |
| Information | phase 3, croyances et provenance, décisions de perception | aucune population de connaissances initiales complète identifiée | pas de modèle complet des croyances T0 identifié | perception et FactLog, mais connaissances des acteurs incomplètes | FactLog privilégié partiel ; croyances absentes | Partiel |
| Temporalité | `temps-logique-et-ticks.md`, `avance-du-monde.md` | échéances du ravitaillement et routines existantes | tick 0, état zéro et échéances chargés | avance serveur, routines, deadlines et vols | tick courant et actualisation | Intégré sur le périmètre existant |

## 3. Constat économique précis

La cartographie économique fournie n'est pas encore une source du monde de
départ.

### Présent dans le dépôt

- les 50 identifiants d'implantation de la cartographie sont présents dans
  `data/monde-depart/lieux.toml` ;
- le catalogue contient désormais les 22 marchandises ; les codes historiques
  `textile` (1), `sugar` (2) et `metal` (3) sont conservés ;
- `data/monde-depart/cartographie-economique-t0.json` est la source qualitative
  des capacités et des relations P/C/I/E ;
- `data/monde-depart/economie-quantification-t0.json` porte les unités, les
  niveaux de capacité, les demandes, les prix et les recettes provisoires ;
- `data/monde-depart/ravitaillement.toml` contient 7 lignes de marché ;
- ces lignes historiques concernent Kourou et Tycho seulement ; le chargeur
  ajoute les lignes absentes de la cartographie sans les dupliquer ;
- `data/monde-depart/contrat_de_livraison.json` contient un contrat ;
- le noyau calcule effectivement l'évolution des lignes de marché et des
  contrats importés ou autonomes.

### Absent

- les matrices implantation × activité et implantation × marchandise ;
- les quantités de production, consommation, importation et exportation pour
  les 50 implantations ;
- une projection Rust distincte des capacités nominales et effectives ;
- la consommation automatique des intrants par cycle ;
- la réduction, suspension et reprise de production en fonction des intrants ;
- les flux historiques complets dans l'observatoire.

Les complémentarités P/C/I/E sont désormais importées comme données de départ
et utilisées pour ouvrir les lignes de marché. Elles ne constituent pas encore
des routes imposées.

Le bilan `production - consommation` ne peut pas encore être vérifié à partir
de la cartographie : ses matrices sont qualitatives et ne fournissent pas les
unités ni les quantités nécessaires.

## 4. Correspondances et incohérences à traiter avant intégration

1. Les noms d'implantations correspondent globalement aux identifiants actuels,
   mais le noyau utilise ensuite des identifiants numériques d'entités. Le
   mapping nom → entité doit rester fourni par le chargeur.
2. `TX`, `SU` et `M` ont des correspondances sémantiques possibles avec
   `textile`, `sugar` et `metal`, mais aucun mapping accepté ne les relie.
3. `AL` désigne une activité alimentaire et l'aluminium dans la légende des
   marchandises : les deux espaces de noms doivent être séparés.
4. Les chaînes citent parfois un regroupement (`Vesta`, « Terre orbitale »,
   « stations orbitales ») plutôt qu'un identifiant d'implantation.
5. Les capacités et les matrices ne donnent pas de quantités, périodes, unités,
   rendements, réserves ou priorités ; elles ne permettent donc pas de produire
   un bilan déterministe.
6. La présence d'un fournisseur et d'un débouché ne définit ni une route, ni un
   contrat, ni une disponibilité de transport. Ces éléments devront être
   produits par les règles et l'état T0, pas codés comme routes imposées.

## 5. Constitution T0 : séparation des catégories

Le mécanisme accepté par `2026-12-03-etat-zero-du-monde.md` fournit déjà la
frontière correcte :

- **conception** : fichiers du monde de départ et catalogues de définition ;
- **import direct T0** : lieux, organisations, vaisseaux, effectifs agrégés,
  équipages du palier, attitudes, règles et états initiaux ;
- **faits après T0** : tout changement ultérieur ;
- **dérivé** : projections, bilans et vues calculés par le noyau à partir de
  l'état.

La constitution déterministe des contrats, cargaisons, échéances et activités
en cours n'est pas encore générale. Elle existe seulement sur les périmètres
déjà spécifiés, notamment le ravitaillement Kourou–Tycho.

## 6. Hypothèses de quantification du premier incrément

Les valeurs de `economie-quantification-t0.json` sont des **CHOIX FICTIFS**
provisoires, séparés du moteur :

- unité des marchandises : kilogramme ;
- niveaux de capacité par période : `0`, `1 000`, `5 000`, `20 000`,
  `100 000` unités ;
- demande : coefficient par habitant et par période, propre à chaque
  marchandise ;
- stock initial : demande de référence multipliée par la couverture ;
- prix initial : 15 000 millièmes de crédit par kilogramme, sauf donnée
  ultérieure ;
- la production générée pour une marchandise est la capacité de l'activité
  productrice provisoirement associée à cette marchandise ;
- le coefficient d'intrant par cycle est porté par chaque recette ; il vaut
  provisoirement `1` dans la cartographie quantifiée ;
- les recettes sont consommées par le composant industriel agrégé, qui réduit
  la capacité effective lorsque le stock est insuffisant.

Ces hypothèses sont révisables dans les données sans modifier le noyau. La
production actuellement importée est donc une production initiale effective ;
les cycles suivants distinguent la capacité nominale de la capacité effective.

## 7. Méthode de réalisation acceptée

L'audit est un référentiel de suivi, pas une porte à franchir avant chaque
développement. La complétude de T0 et la complétude fonctionnelle du moteur
sont suivies séparément :

- **présence** : la donnée de conception existe et est identifiée ;
- **importation** : elle entre dans l'état zéro par la chaîne `crates/world` ;
- **exploitation** : un composant Rust l'utilise dans une règle ou une
  projection ;
- **évolution** : le monde peut la modifier par ses mécanismes de faits,
  d'échéances et de règles.

Chaque incrément met à jour ces quatre niveaux pour les domaines concernés,
sans attendre que les quinze autres domaines soient complets. Un domaine peut
donc avoir des données T0 importées sans que toutes ses fonctions d'évolution
soient disponibles, ou disposer d'un mécanisme d'évolution testé avant que
toutes les données de conception soient peuplées.

La méthode est la suivante :

1. intégrer directement la cartographie économique existante dans la chaîne
   de l'état zéro, en réutilisant les catalogues, le chargeur et les composants
   `Market`, population, crédits, cargaison et livraison déjà présents ;
2. quantifier les capacités, productions, consommations et stocks avec des
   unités explicites et documenter chaque hypothèse ;
3. vérifier les correspondances avec les identifiants actuels avant chaque
   import, sans créer de catalogue parallèle ;
4. contrôler les invariants entre géographie, démographie, industrie,
   finance, commerce et transport ;
5. poursuivre en parallèle les développements déjà engagés sur les contrats
   autonomes ; leur couverture est mise à jour dans cette matrice ;
6. faire évoluer l'observatoire uniquement par les projections Rust réellement
   disponibles ;
7. mettre à jour ce document après chaque incrément réalisé et vérifié.

Les chaînes commerciales décrivent des complémentarités de données. Elles ne
deviennent pas des routes imposées : les besoins, ordres, contrats et
transports sont produits par les mécanismes du monde lorsqu'ils sont
spécifiés et opérationnels.

La délégation reste active. Une validation humaine est demandée uniquement
pour un arbitrage qui modifie significativement les règles, les valeurs du
monde, les identifiants, les unités ou l'architecture. Les choix locaux
réversibles sont documentés dans l'incrément.

Ce référentiel autorise la poursuite de l'intégration économique et des
contrats autonomes, mais n'autorise pas l'invention silencieuse d'une valeur,
d'une unité ou d'une relation absente de la cartographie et des décisions.
