# Suivi de travail — économie décentralisée

## 2026-12-08

### Décisions déjà validées par JF

- Économie décentralisée, sans optimiseur central.
- Invariants techniques séparés des politiques économiques.
- Organisations, acteurs, fonctions et règles de décision existants réutilisés ;
  aucune entité `EconomicAgent`.
- Architecture actuelle des décisions des PNJ conservée.
- Connaissances accessibles obligatoires pour les règles de décision des PNJ.
- Rémunération fixe des contrats de transport dès la première boucle commerciale.
- Concurrence avancée, faillite, investissement complet, démographie réactive,
  flotte globale et catalogue exhaustif différés.

### Décisions prises dans la délégation

- Formaliser ces points dans `docs/decisions/2026-12-08-economie-decentralisee.md`.
- Valider par délégation la spécification `specs/noyau/entreprise-agricole.md`.
- Utiliser le vocabulaire `AgriculturalEnterprise`, `MinimumReserve`,
  `ProductionCycle` et `FixedTransportPayment` si le code les introduit.
- Garder la première spécification sous le plafond documentaire et ne pas
  introduire de recette ou valeur mondiale codée en dur.

### Fichiers modifiés

- `docs/decisions/2026-12-08-economie-decentralisee.md`
- `docs/decisions/README.md`
- `docs/glossaire.md`
- `specs/noyau/entreprise-agricole.md`
- `specs/noyau/entreprise-agricole.feature`
- `docs/suivi-travail-economie.md`

### Tests et vérifications

- À exécuter après la présente formalisation : `python3 tools/check_docs.py`.
- Les tests du noyau et la correction des violations d'invariants restent à
  effectuer avant toute implémentation de la boucle agricole.
- Correction effectuée : le rejeu d'un contrat livré recrédite désormais la
  rémunération fixe ; test unitaire ajouté dans `crates/kernel/src/delivery.rs`.
- Résultats obtenus : 12 tests unitaires du composant livraison,
  `cargo fmt --all --check` et `python3 tools/check_docs.py` passent.

### Décisions reportées

- Format exact des données de l'entreprise agricole.
- Types de faits de décision, réservation, production, publication et vente.
- Compte bénéficiaire de la rémunération fixe et intégration précise au contrat
  existant.
- Classification automatique de toutes les pénuries de la simulation complète.

### Clôture de l'expérimentation temporaire

L'expérimentation économique temporaire est close : ses scripts et sorties
restent dans `/tmp` comme artefacts vérifiés, et aucune donnée de ces scripts
n'est importée dans le dépôt. Les valeurs expérimentales, notamment les
capacités de production, restent des paramètres à calibrer ; elles ne sont pas
promues en règles du noyau.

## Anomalies préexistantes, vérifiées hors incrément

Les sept cibles suivantes appartiennent aux modifications présentes avant cet
incrément. Elles sont documentées ici sans correction :

- `observer --test prehistory` : libellés absents pour
  `fact.delivery.contract.declared` et `fact_category.delivery` ;
- `server --test aboard` : attente de changement de pièce non satisfaite ;
- `world --test acceptance` : scénarios d'acceptation en échec ;
- `world --test catalog_sheets` : incohérences de fiches de catalogue ;
- `world --test data_checks` : incohérences de données ;
- `world --test market_at_start` : doubles définitions et ligne incomplète ;
- `world --test prereglages` : soute du Polo saturée.

Ces anomalies ne sont pas incluses dans le commit économique.

La reproduction a été faite dans `/tmp/sillage-reference-pre-economie`, copie
des fichiers de travail avant retrait des deux libellés ajoutés pendant cet
incrément. Les résultats exacts sont :

| Cible | Résultat de référence |
|---|---|
| `cargo test -p observer --test prehistory` | 10 réussis, `ph_t13` échoue |
| `cargo test -p server --test aboard` | 2 réussis, `mq_t01` échoue |
| `cargo test -p world --test acceptance` | 40 réussis, 2 étapes échouent |
| `cargo test -p world --test catalog_sheets` | 20 réussis, `cp_t13` échoue |
| `cargo test -p world --test data_checks` | 13 réussis, 2 tests échouent |
| `cargo test -p world --test market_at_start` | 11 réussis, 2 tests échouent |
| `cargo test -p world --test prereglages` | 13 réussis, `cp_t02` échoue |

La comparaison confirme que ces sept cibles étaient déjà défaillantes avant
les modifications économiques. Le fichier `delivery.rs` préexistant ne peut
pas être isolé dans un commit sans embarquer l'intégralité de son ajout
étranger ; sa correction de rejeu est donc conservée dans l'arbre de travail
et signalée séparément, sans être incluse dans le commit documentaire.
