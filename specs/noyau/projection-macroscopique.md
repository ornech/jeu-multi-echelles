# Projection macroscopique en lecture seule

- **Statut** : accepté par JF le 2026-12-08
- **Date** : 2026-12-08
- **Incrément** : 1 du `docs/plan-integration-modele-macroscopique.md`
- **Code** : incrément 1 engagé

## 1. Objet

Fournir au serveur une projection déterministe de l'état macroscopique déjà
présent dans le noyau. Cette projection est une vue de lecture : elle ne crée
ni état, ni fait, ni échéance, ni acteur.

Le prototype Python n'est pas appelé. Les composants Rust existants sont la
source de vérité.

## 2. Périmètre initial

La projection couvre une implantation et expose seulement les valeurs déjà
maintenues par les composants du noyau :

- stock et prix par ligne de marché ;
- production déclarée et consommation de référence ;
- flux effectivement appliqués ;
- effectifs agrégés et privation déjà calculée ;
- position et disponibilité des moyens de livraison déjà connus ;
- organisation au pouvoir lorsqu'elle est présente dans l'état chargé.

Elle n'expose pas encore :

- une tension calculée ;
- une crise ;
- une relation diplomatique calculée ;
- une opportunité ou une mission ;
- une valeur issue d'une formule Python ;
- la vérité d'une autre implantation que celle autorisée par la perception.

Les agrégations et indicateurs supplémentaires sont reportés à un incrément
spécifié séparément.

## 3. Propriété de lecture

Pour un même état, un même tick et une même règle de perception, deux lectures
produisent la même projection canonique. Lire la projection ne modifie :

- ni l'empreinte d'état ;
- ni le `FactLog` ;
- ni le compteur de tirages ;
- ni les échéances ;
- ni les croyances du personnage.

Une projection demandée avant l'avance du monde porte le tick atteint par le
noyau ; elle ne force pas `advance_to`.

## 4. Autorité et perception

Le serveur demande la projection au noyau après avoir avancé la région au tick
requis. Le client ne calcule aucun stock, prix, flux ou effectif à partir d'une
valeur reçue précédemment.

La projection est filtrée par la perception du personnage. Une donnée réelle
non autorisée devient absente ou est remplacée par la forme de croyance prévue
par le modèle des connaissances ; elle n'est jamais envoyée sous un autre nom.

Le schéma de vue doit utiliser des identifiants et des paramètres
internationalisables. Le noyau ne contient aucune chaîne affichable.

## 5. Réutilisation des composants

La lecture s'appuie sur :

- `Kernel::advance_to` pour le tick déjà atteint ;
- `Market` pour les lignes, stocks, prix et flux ;
- `Population` pour les cohortes et effectifs ;
- `Supply`, `Cargo` et `Credit` pour les éléments de livraison existants ;
- `KernelSnapshot` et `FactLog` pour les tests de rejeu et de restauration ;
- les requêtes existantes lorsque leur périmètre de perception est compatible.

Aucun composant ne doit être dupliqué dans une nouvelle structure de
simulation macroscopique.

## 6. Garanties attendues

| Identifiant | Garantie | Test prévu |
|---|---|---|
| PM-T01 | une projection contient le tick atteint et l'identifiant du lieu | test de vue |
| PM-T02 | une projection ne modifie pas l'empreinte de l'état | test avant/après lecture |
| PM-T03 | une projection reproduite après rejeu est identique | test de rejeu |
| PM-T04 | stocks et prix correspondent aux lignes du marché | comparaison avec `Market` |
| PM-T05 | les effectifs correspondent à `Population` | comparaison avec `Population` |
| PM-T06 | aucune donnée d'une implantation non autorisée n'est exposée | test de perception |
| PM-T07 | le noyau ne contient aucune chaîne affichable | garde-fou A12 |
| PM-T08 | la lecture ne consomme aucun tirage déterministe | empreinte et compteur de tirage |

## 7. Hors périmètre et passage suivant

Cette spécification ne définit aucune loi d'évolution macroscopique. Elle ne
modifie pas le FactLog et ne transforme pas encore une relation en événement.

Après validation et réussite de PM-T01 à PM-T08, l'incrément suivant pourra
spécifier le raccordement des périodes de flux aux échéances existantes du
marché. Toute relation entre organisations relève d'une spécification
ultérieure et ne doit pas être ajoutée dans cette projection par anticipation.
