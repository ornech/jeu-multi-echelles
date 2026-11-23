# Décision : garde-fous contre le code fantôme et la dérive vers le legacy ; recommandations publiées sur les mondes massifs traduites en tests

- **Date** : 2026-11-23
- **Statut** : proposée
- **Concerne** : `CLAUDE.md` (Règles non négociables, Vérification) ; `tools/verifier.sh` ; `docs/feuille-de-route.md` (porte G1) ; `docs/architecture.md` (B3, synchronisation, autorité du serveur)
- **Origine** : session claude.ai du 2026-11-23 ; exigences de JF (garde-fous ; recommandations scientifiques sous forme de tests), mesures proposées

## 1. Problème

Un agent IA ne suit pas toutes ses consignes, même écrites dans des fichiers [@bockeler2025sdd]. Une règle qui n'existe que dans `CLAUDE.md` ne protège donc pas le dépôt. Deux dérives sont à empêcher :

- **le code fantôme** : du code qu'aucune spécification n'exige et qu'aucun test ne vérifie (code anticipé « pour plus tard », fonctions publiques inutilisées, dépendances inutiles) ;
- **la dérive vers le legacy** : au sens de [@feathers2004legacy], du code sans tests, qu'on ne peut plus modifier sans risque.

Principe retenu : chaque garde-fou est une **fonction d'adaptation** (fitness function), c'est-à-dire une vérification automatique et objective d'une caractéristique de l'architecture [@ford2017evolutionary]. Elle s'exécute dans `tools/verifier.sh` ou au banc G1, pas dans une consigne.

## 2. Ce qui existe déjà

- `cargo clippy -D warnings` refuse le code mort **privé** (lint `dead_code` de rustc).
- `tools/verifier.sh` refuse un crate sans test unitaire, sans test d'intégration et sans scénario hors `@wip`.

Limite : le lint `dead_code` ne signale pas les éléments `pub` d'un crate bibliothèque, même si aucun autre crate ne les utilise.

## 3. Garde-fous proposés

| # | Garde-fou | Mécanisme | Quand |
| --- | --- | --- | --- |
| GF-1 | Aucune dépendance inutile | `cargo machete` dans `tools/verifier.sh` ; code de sortie 1 = échec | chaque commit |
| GF-2 | Aucun reste de chantier | lints de l'espace de travail refusés : `todo`, `unimplemented`, `dbg_macro`, `allow_attributes_without_reason` (tout `#[allow]` doit porter sa raison) | chaque commit |
| GF-3 | Aucun code non exigé par un test | test de mutation `cargo mutants` sur le module : un mutant survivant impose d'ajouter le test manquant ou de supprimer le code | avant de déclarer un module terminé |
| GF-4 | Sens des dépendances entre crates | test qui lit `cargo metadata` : le noyau ne dépend ni du serveur, ni du protocole, ni du client, ni du chargement des données, ni d'aucun crate d'entrée-sortie. Si les règles du squelette contiennent déjà ce test, s'y relier sans le dupliquer | chaque commit |
| GF-5 | Pas de code anticipé | consigne dans `CLAUDE.md` : n'écrire que le code exigé par un test ou un scénario existant ; pas de code « pour plus tard » ; du code supprimé n'est jamais laissé en commentaire. GF-3 le contrôle mécaniquement | toujours |

Lints de GF-2, dans le `Cargo.toml` racine, chaque crate déclarant `[lints] workspace = true` :

```toml
[workspace.lints.clippy]
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
allow_attributes_without_reason = "deny"
```

Coût de GF-3 : chaque mutant demande une compilation incrémentale. On le lance donc module par module, pas à chaque commit.

## 4. Recommandations publiées sur les mondes massifs, traduites en tests

Chaque ligne devient une exigence `MM-n`, avec un test ou une mesure. Le moment indiqué suit la feuille de route ; aucune phase n'est créée. Une formulation **dérivée** est une traduction en test proposée ici, pas une phrase de la source : elle est à valider par JF.

| # | Recommandation | Source | Test ou mesure | Quand |
| --- | --- | --- | --- | --- |
| MM-1 | Diffuser chaque changement d'état à tous les joueurs n'est pas viable ; il faut une gestion de la zone d'intérêt (B3) | [@boulanger2006comparing] | Propriété : un client ne reçoit aucun fait hors de sa zone d'intérêt. Mesure (dérivée) : le nombre de messages par client croît avec le nombre de voisins, pas avec le nombre total de joueurs | création du serveur de régions (propriété) ; G1 (mesure) |
| MM-2 | Des joueurs simulés aux actions aléatoires peuvent approcher les mesures obtenues avec des humains, si leurs positions de départ sont bien choisies | [@boulanger2006comparing] | Le banc G1 utilise des joueurs simulés ; la distribution des positions de départ est un paramètre déclaré du banc | G1 |
| MM-3 | Pour un monde en ligne, la latence compte plus que le débit total | [@waldo2008scaling] | Le banc G1 mesure la latence par intention (percentiles), pas seulement le nombre de faits par seconde | G1 |
| MM-4 | Le serveur est l'arbitre des interactions entre joueurs, contre la triche | [@waldo2008scaling] | Mutation : un client qui envoie un fait (et non une intention) est refusé, sans fait émis | squelette |
| MM-5 | Synchronisation conservatrice : un processus ne traite jamais un événement antérieur à un événement déjà traité (contrainte de causalité locale) | [@chandy1979distributed], [@fujimoto2000parallel] | Propriété (`proptest`) : dans une région, les faits sont appliqués dans l'ordre non décroissant de leur horodatage | maintenant (noyau) |
| MM-6 | Une bulle déclare un lookahead : elle n'émet aucun fait avant son temps courant plus ce délai | [@fujimoto1996hlatm] | Propriété : tout fait émis par une bulle porte un horodatage ≥ temps de la bulle + lookahead | à la création des bulles |

Les exigences MM-7 à MM-13 viennent de la revue de littérature du 2026-11-23 : `docs/revue-litterature-mondes-massifs.md` (protocole daté, limites, sources, décision par source, section 4). La revue est l'endroit où l'on retrouve le problème, la recommandation et la raison d'un rejet ; cette table ne garde que les exigences MM-1 à MM-6.

## 5. Entrées à ajouter à `docs/sources.bib`

Toutes au statut a-verifier : les métadonnées viennent de pages consultées par l'assistant, les ouvrages n'ont pas été relus.

```bibtex
@book{ford2017evolutionary,
  author    = {Ford, Neal and Parsons, Rebecca and Kua, Patrick},
  title     = {Building Evolutionary Architectures: Support Constant Change},
  publisher = {O'Reilly},
  year      = {2017},
  note      = {Chapitre 2, Fitness Functions},
  status    = {a-verifier}
}

@book{feathers2004legacy,
  author    = {Feathers, Michael C.},
  title     = {Working Effectively with Legacy Code},
  publisher = {Prentice Hall},
  year      = {2004},
  status    = {a-verifier}
}

@inproceedings{boulanger2006comparing,
  author    = {Boulanger, Jean-S{\'e}bastien and Kienzle, J{\"o}rg and Verbrugge, Clark},
  title     = {Comparing Interest Management Algorithms for Massively Multiplayer Games},
  booktitle = {Proceedings of the 5th Workshop on Network and System Support for Games (NetGames 2006)},
  publisher = {ACM},
  year      = {2006},
  doi       = {10.1145/1230040.1230069},
  status    = {a-verifier}
}

@article{waldo2008scaling,
  author  = {Waldo, Jim},
  title   = {Scaling in Games and Virtual Worlds},
  journal = {Communications of the ACM},
  volume  = {51},
  number  = {8},
  year    = {2008},
  status  = {a-verifier}
}
```

`chandy1979distributed`, `fujimoto2000parallel` et `fujimoto1996hlatm` existent déjà. Si `bockeler2025sdd` n'existe pas encore, l'ajouter avec le statut a-verifier.

## 6. Conséquences

- `tools/verifier.sh` gagne GF-1, GF-2 et GF-4 ; GF-3 devient une condition pour qu'un module soit « terminé ».
- `CLAUDE.md` gagne la consigne GF-5 et un renvoi vers cette décision.
- Les exigences MM-1 à MM-6 (ici) et MM-7 à MM-13 (revue de littérature) entrent dans les spécifications des modules concernés au moment indiqué (méthode juste à temps).

## 7. Points ouverts

- Seuil de GF-3 : tranché par JF le 2026-11-23 : un mutant survivant bloque dans le noyau seulement ; hors noyau, GF-3 ne bloque pas.
- Formulations dérivées de MM-1 et de MM-7 à MM-13 : validées par JF le 2026-11-23. Échéances de MM-1 (propriété) et de MM-10 reportées à la création du serveur de régions par JF le 2026-11-23 : le squelette n'a ni zone d'intérêt ni taxonomie de triches.
- Recherche dédiée sur les mondes massifs : faite le 2026-11-23, avant G1 (`docs/revue-litterature-mondes-massifs.md`). Elle ne lit que des résumés ; une lecture des textes intégraux des sources retenues reste à faire avant de passer des sources au statut « vérifiée ».
- Contrôle mécanique de la traçabilité (revue ↔ MM-n ↔ tests) : spécifié dans la section 5 de la revue, validé par JF le 2026-11-23 ; à coder dans `tools/check_docs.py`.
