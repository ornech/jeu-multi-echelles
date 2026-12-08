# Relations entre organisations

- **Statut** : accepté par JF le 2026-12-08
- **Date** : 2026-12-08
- **Incrément** : 3 du `docs/plan-integration-modele-macroscopique.md`
- **Périmètre** : attitudes initiales, manifestations relationnelles et
  conséquences déterministes
- **Guerre** : hors périmètre ; aucune manifestation ne crée automatiquement
  un conflit ouvert

## 1. Objet

Conserver dans l'état dérivé du noyau les relations asymétriques entre
organisations et les manifestations datées qui les font évoluer. Le composant
ne simule pas une organisation et ne décide pas à la place des PNJ : il
enregistre les faits admis et applique uniquement la transformation définie par
le fait.

Les faits initiaux sont produits par le chargeur du monde de départ à partir de
`data/monde-depart/attitudes.toml`, après résolution des organisations.

## 2. Faits

Tous les faits sont des faits `world`, entiers ou identifiants :

- `relation.attitude.declared` : `source`, `target`, `level` ;
- `relation.manifested` : `source`, `target`, `kind`, `place`, `intensity`.

Les niveaux sont ordonnés de l'alliance au conflit ouvert. Les manifestations
admises sont `cooperation`, `competition`, `negotiation`, `restriction`,
`escalation` et `deescalation`.

Une relation est dirigée. Plusieurs couples et plusieurs manifestations
peuvent coexister au même tick. Le FactLog conserve leur causalité et leur
ordre.

## 3. Conséquences

- coopération, négociation et désescalade déplacent l'attitude d'un niveau vers
  l'alliance ;
- concurrence et restriction la déplacent d'un niveau vers le conflit ;
- escalade la déplace de deux niveaux vers le conflit ;
- le déplacement reste borné entre alliance et hostilité ;
- le niveau `conflit_ouvert` n'est jamais produit par ce composant.

La manifestation reste conservée même si le niveau est déjà à sa borne. Les
états locaux ne sont pas convertis en relations et aucune relation ne remplace
les faits individuels.

## 4. Garanties

| Identifiant | Garantie |
|---|---|
| RO-T01 | les attitudes initiales du monde de départ sont rejouables |
| RO-T02 | une relation est dirigée et plusieurs relations coexistent |
| RO-T03 | les six manifestations sont conservées et produisent leur conséquence |
| RO-T04 | l'escalade est bornée avant le conflit ouvert |
| RO-T05 | deux exécutions identiques produisent le même état et les mêmes faits |
| RO-T06 | une restauration d'instantané restitue les relations |
| RO-T07 | aucune manifestation ne crée automatiquement une guerre |

## 5. Hors périmètre

Les règles d'engagement, les décisions autonomes des PNJ, les situations
exploitables et les intentions du joueur relèvent des incréments suivants.
L'incrément 4 lira les manifestations conservées pour produire des situations
contextualisées ; il ne modifiera pas la sémantique des faits relationnels.
