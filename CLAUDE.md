# Jeu de stratégie multi-échelles

## Contexte
Jeu de stratégie géopolitique avec dimension tactique, multijoueur massif.
Les échelles (individu, équipage, station, faction, géopolitique) agissent les unes sur les autres.
Les règles de jeu viennent de sources réelles.
Architecture complète : `docs/architecture.md`. La lire avant toute proposition de conception.

## Statut
Phase 1 (noyau minimal). AUCUN code sans spécification validée par JF dans `specs/`.
Méthode : spécification juste à temps, un module à la fois (`docs/decisions/2026-11-22-methode-juste-a-temps.md`).
Plafond : environ 3 000 mots par spécification de module ; au-delà, découper.
Formats : Markdown = le pourquoi, Gherkin (`.feature`) = ce qui est attendu, tests Rust = garanties techniques ; un fait à un seul endroit (`docs/decisions/2026-11-22-methode-juste-a-temps.md`, section 6).
L'outil d'état est abandonné (`specs/outils/etat-du-projet.md`, statut abandonnée) : aucun travail dessus.

## Règles non négociables
- Règles de jeu : constitution et frontière `regles/` / `.feature` / décision dans `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`. Aucune règle sans source ; seule exception : la fiction documentée, provisoire (voir « Portée du réalisme »).
- Ne jamais inventer une référence. Une source non vérifiée est marquée « à vérifier ».
- Le canal transporte des faits horodatés, jamais des coefficients. Seul le moteur du monde calcule les conséquences.
- Le noyau est déterministe : hasard à compteur (graine, entité, région ou bulle, tick local, type de tirage), jamais de générateur à état global.
- Ce qui se compte (monnaie, effectifs, stocks) est en entiers ou virgule fixe ; les lois de conservation sont testées.
- La logique est séparée de l'affichage ; le noyau tourne sans interface.
- Les actions sont des combinaisons de primitives (voir l'architecture), jamais des actions scriptées.
- Chaque exigence devient un test.
- Ambiguïté dans une spécification : poser la question, ne pas supposer.

## Organisation du dépôt
- `docs/` : architecture ; `docs/decisions/` : une décision par fichier
- `specs/regles/` : une spécification par règle, selon `specs/_gabarit-regle.md`
- `specs/cas-usage/` : cas d'usage de référence (tests d'acceptation)
- `specs/noyau/` : une spécification par composant du noyau
- `specs/outils/` : spécifications des outils de pilotage
- `regles/` : données des règles sourcées
- `src/`, `tests/` : code et tests

## Façon de travailler
- Proposer un plan et attendre la validation de JF avant d'écrire du code.
- Commandes explicites à copier-coller, pas de scripts opaques.
- Réponses en français, ton sérieux.

## Spécification exécutable
- Workflow Gherkin + cucumber-rs, règle anti-conflit, commande : `docs/decisions/2026-11-22-workflow-gherkin.md`. Un `.feature` validé par JF ne se modifie jamais sans son accord explicite.

## Feuille de route
- Phase en cours et critères de passage : `docs/feuille-de-route.md`.
- Ne jamais commencer une phase avant que la porte précédente soit franchie.

## Décisions complémentaires
- Expérience du joueur : `docs/experience-joueur.md`.
- Délégation : `docs/decisions/2026-11-20-delegation-ordres.md` (exigence A11, cas C5).
- Internationalisation : `docs/decisions/2026-11-20-internationalisation.md` (exigence A12). Aucune chaîne affichable dans le noyau ni le serveur.

## Langue et conventions
- Code (identifiants, fichiers sources, commentaires, commits) : anglais.
- Documents (`docs/`, `specs/`, `regles/`) et échanges avec JF : français.
- Rust : conventions standard (rustfmt, clippy).
- Termes du domaine : toujours selon le glossaire de `docs/glossaire.md`. Ajouter un terme au glossaire avant de l'utiliser dans le code.

## Sources
- Bibliographie unique : `docs/sources.bib`. Ajouter une entrée avec le statut a-verifier avant toute nouvelle citation.
- Ne jamais attribuer le statut verifiee : seul JF le fait.

## Décisions
- Seules les décisions au statut acceptée font foi : voir `docs/decisions/README.md`.
- Toute décision créée ou modifiée par Claude est au statut « proposée » ; seul JF la passe à « acceptée ».
- Pour changer une décision : commande `/changer-decision <fichier>`. Ne jamais effacer ni réécrire une ancienne décision.

## Portée du réalisme
- Les comportements (social, économique, militaire, politique) sont fondés sur des sources.
- La physique du cadre peut comporter des exceptions fictives, uniquement celles consignées dans `docs/decisions/`. Ne jamais en introduire d'autre.
- Les hypothèses technologiques consignées (propulsion par fusion, longévité, matériaux durables) ne sont pas des exceptions à la physique ; elles se limitent à ce que leurs décisions décrivent.
- Exception encadrée (fiction documentée, provisoire) : R5 de `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`.

## Vérification
- Avant chaque commit : `bash tools/verifier.sh`. Pour chaque crate Rust : `cargo fmt --check`, `cargo clippy -D warnings`, puis tous les tests, comptés et affichés par catégorie : unitaires (`--lib`), intégration (chaque `tests/*.rs` sauf `acceptance`), acceptation hors `@wip` (bloquante ; la suite `@wip` mesure l'avancement sans bloquer). Puis tests Python, `tools/check_docs.py`, Mocodo, MLD, schémas de table. Les tests de documentation (doc-tests) ne sont pas lancés. Le script n'ignore jamais un échec ; 0 crate est accepté, ensuite un crate sans test unitaire, sans test d'intégration et sans scénario hors `@wip` le fait échouer.
- Après toute modification de `docs/`, `specs/` ou `schemas/`, lancer `python3 tools/check_docs.py` et corriger les erreurs avant de rendre la main.
