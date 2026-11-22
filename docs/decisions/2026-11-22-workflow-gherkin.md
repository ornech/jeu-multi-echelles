# Décision : workflow de spécification exécutable (Gherkin + cucumber-rs)

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-22-methode-juste-a-temps.md` (section 6, F1 à F7) ; `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md` ; `docs/decisions/2026-11-20-format-des-faits.md`
- **Origine** : mission de JF du 2026-11-22

## 1. Emplacement et commande

- Crate : `crates/kernel`.
- Scénarios : `crates/kernel/tests/features/*.feature`, première ligne `# language: fr`. Un fichier par fonctionnalité.
- Définitions d'étapes : `crates/kernel/tests/acceptance.rs` (cible de test `acceptance`, `harness = false`).
- Commande : `cargo test -p kernel --test acceptance`. Sans option `--tags`, le harnais exclut `@wip` (équivalent de `-- --tags 'not @wip'`), de sorte que `cargo test --workspace` est vert quand la suite bloquante l'est. `-- --tags '@wip'` mesure l'avancement ; toute option `--tags` explicite remplace le défaut (option `--tags`, forme courte `-t`, d'après `cli.rs` de cucumber 0.23.0). Le défaut est posé dans `main()` de `acceptance.rs` (`Opts::parsed()`, puis `with_cli`).

## 2. Correspondance avec le moteur

| Mot-clé | Sens dans le moteur | Contrainte |
|---|---|---|
| `Étant donné` | Faits déjà présents dans le journal de faits | Pas d'état injecté hors faits |
| `Quand` | Une seule intention, une seule requête soumise au moteur, ou un seul fait enregistré (`Quand le fait « type » est enregistré…` : réaction du moteur à un fait, par exemple la mort d'un personnage) | Une seule étape `Quand` par exemple. Un acteur n'émet jamais de fait : un `Quand` de ce dernier cas ne vaut que pour les faits que le moteur ou le système émet (kind `world` du moteur, `system`) |
| `Alors` | Faits émis, rejet avec son motif, ou résultat d'une requête | Un rejet est lui-même un fait observable (`2026-11-20-format-des-faits.md`). Une requête (consultation) n'émet aucun fait ; le résultat se vérifie dans `Alors` |

Les définitions d'étapes ne contiennent aucune logique de jeu : elles appellent l'API publique du noyau et comparent. Le canal transporte des faits, jamais des coefficients.

## 3. Écriture

- `Fonctionnalité` > `Règle` > `Exemple`. Chaque règle a au moins un exemple accepté et un exemple refusé.
- Style déclaratif (le quoi, pas les gestes). Aucun texte d'étape en double.
- Chaque ligne d'exemple d'une règle de jeu cite sa source (R1, R4 de la constitution).
- Si un schéma existe dans `schemas/facts/` pour un fait cité, le fait du scénario s'y conforme. Le harnais le vérifie : tout fait lu dans un `Alors` est sérialisé (serde, noyau `no_std` + `alloc`) puis validé contre `schemas/facts/<type>.v<version>.schema.json` (crate `jsonschema` 0.62.0, JSON Schema 2020-12, dev-dépendance sans les fonctions HTTP et fichier par défaut : aucun accès réseau). Un fait non conforme fait échouer le scénario ; sans schéma, aucune vérification.

## 4. Workflow

1. Rédiger le `.feature` depuis les décisions existantes ; une règle par décision, document source indiqué ; les ambiguïtés sont listées en questions, pas supposées.
2. JF valide le `.feature`.
3. Rouge : toutes les étapes sont constatées en échec ou non définies.
4. Une règle à la fois : définitions d'étapes, code du noyau, vert.
5. Mutation (étape obligatoire avant la validation d'une règle ; **proposée**, demandée par JF le 2026-11-22) : pour chaque exemple de la règle, une mutation du code le fait échouer ; la sortie de l'échec est recopiée dans le compte rendu, puis la mutation est annulée et le vert est constaté. Un exemple qu'aucune mutation ne fait échouer ne teste rien et est corrigé avant validation. Origine : règle 1 de `journal_de_bord`, où cette étape a révélé que les faits de création ne passaient pas par `react`.
6. Correction de la spécification d'après ce que le code a révélé (D1 de la méthode).

## 5. Règle anti-conflit (non négociable)

- Un `.feature` validé par JF n'est jamais modifié sans son accord explicite.
- Un nouveau scénario qui contredit un scénario existant : arrêt et signalement (les deux scénarios, la règle en cause, les options). Jamais de réparation en modifiant l'ancien ni en le marquant ignoré.

## 6. Mesure d'avancement

- Sortie de Cucumber, par fonctionnalité : scénarios réussis, échoués, sautés. Une étape sans définition est comptée « sautée » par cucumber-rs ; `fail_on_skipped()` la fait échouer : « non défini » est donc un échec.
- Avancement d'un module (F6) : binaire, vert ou non. Aucun pourcentage global.
- Étiquette `@wip` : règle en cours d'implémentation, exclue de la suite bloquante, par défaut (sans `--tags`) ou par `--tags 'not @wip'`. Elle se place sur chaque `Règle`, jamais sur la `Fonctionnalité` : cucumber 0.23.0 fusionne les étiquettes de la fonctionnalité, de la règle et de l'exemple (`runner/basic.rs`) ; une étiquette de fonctionnalité s'applique donc à tous les exemples et la retirer d'une seule règle ne change rien (vérifié à l'exécution sur un `.feature` temporaire). On la retire de la `Règle` quand ses scénarios passent. Elle ne s'applique jamais à une règle d'un module déclaré terminé.

## 7. Vérifications de F7

| Vérification | État |
|---|---|
| `# language: fr` | Vérifiée : les quatre `.feature` (`journal_de_bord`, `succession`, `personnage`, `memoire_robot`) commencent par `# language: fr` et cucumber-rs les analyse (mots-clés `Fonctionnalité`, `Règle`, `Exemple`, `Étant donné`, `Quand`, `Alors`). |
| Parallélisme et isolation de la graine par scénario | Non vérifiée. Un `World` neuf par scénario est fourni par cucumber ; l'isolation de la graine se constate au premier scénario de hasard. |
| Compatibilité avec le noyau `no_std` | Cucumber et tokio sont des dev-dépendances, donc hors du crate compilé pour la cible ; `acceptance.rs` utilise `std`. À confirmer par `SD-T17` quand `kernel` devient le noyau. |

Constat (2026-11-22) : le harnais est en place. `cargo test -p kernel --test acceptance` (hors `@wip`) : 1 fonctionnalité, 1 règle, 1 scénario réussi, 3 étapes réussies. Avec `-- --tags @wip` : 22 scénarios en échec (avancement, non bloquant).

## 8. Vérification complète

`bash tools/verifier.sh` exécute, par crate : les tests unitaires (`--lib`), puis la suite d'acceptation hors `@wip`, sans `--tags` (un échec, y compris une étape sans définition, fait échouer la vérification), puis la suite `@wip` (avancement affiché, jamais bloquant). Les scénarios sont comptés à part des tests unitaires. Un crate sans test unitaire ni scénario hors `@wip` fait échouer la vérification : des scénarios `@wip`, même nombreux, ne la satisfont pas ; tant qu'aucun scénario n'est au vert, la vérification complète échoue. `tools/verifier.sh` charge `$HOME/.cargo/env` s'il existe.

## 9. Conventions d'écriture des `.feature`

Elles vivent ici et nulle part ailleurs ; chaque `.feature` renvoie à cette section.

- **Étiquettes** : `@wip` sur chaque `Règle`, jamais sur la `Fonctionnalité` (section 6). Une règle ou un exemple qui dépend d'une question ouverte porte un commentaire « Dépend de Q-x » et la question figure dans l'en-tête du fichier concerné.
- **Précédence** : le texte le plus récent prévaut (arbitrage de JF du 2026-11-22, cité dans `2026-11-21-journal-original-copie-acces.md` et `2026-11-21-succession-et-captivite.md`).
- **Nommage** : faits en `domaine.objet.verbe_au_passé`, motifs de rejet en `domaine.cause`, en anglais (glossaire, section « Faits et motifs du journal de bord »). Les noms des faits d'une règle sont figés au moment où elle est codée. L'auteur d'une entrée est une identité (« R1 », « Alma »).
- **Étant donné** : uniquement des faits du monde, jamais la conclusion de la règle ; uniquement les faits utiles à la règle ; étapes courtes et combinables. Jeu d'étapes proposé : `crates/kernel/tests/features/etapes.md`.
- **Refus** : une consultation refusée se dit « la requête est refusée avec le motif » ; une intention refusée, « l'intention est rejetée avec le motif ».
- **Portée** : les scénarios du journal de bord portent sur le journal de bord du joueur (Logbook), pas sur le journal de faits (FactLog).
- **Découpage** : un fichier par fonctionnalité (`journal_de_bord`, `succession`, `personnage`, `memoire_robot`). Chaque fichier ne porte que ses propres sources et ses propres questions ouvertes, sans doublon d'un fichier à l'autre.
- **Marque de validation (acceptée)** : une règle validée par JF porte, sur la ligne qui suit immédiatement son titre `Règle:`, le commentaire `# Validée par JF le AAAA-MM-JJ`. Ce n'est pas une étiquette : le filtrage (`@wip`, section 6) n'en dépend pas. Seul JF ajoute cette ligne, après relecture ; une règle qui la porte ne se modifie plus sans son accord explicite (section 5). `tools/check_docs.py` vérifie qu'une règle qui la porte n'a pas l'étiquette `@wip`. Tant que JF n'a pas validé une règle, elle ne porte pas la marque.
