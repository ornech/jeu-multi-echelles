# Décision : langue et conventions de nommage (noyau Rust)

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Remplace** : `2026-11-20-langue-et-conventions.md`
- **Concerne** : tout le dépôt ; `CLAUDE.md`

## Raison du changement

Le langage du noyau est Rust (`2026-11-21-langage-du-noyau.md`, acceptée). La convention C#/.NET (`.editorconfig`, `dotnet format`) ne s'applique plus.

## Décision

Seule la ligne C# change. Le reste de la décision remplacée est repris à l'identique.

| Élément | Langue |
| --- | --- |
| Code : identifiants, noms de fichiers sources, commentaires | anglais |
| Messages de commit | anglais |
| Chaînes sources gettext (`msgid`) | anglais ; le français est la première traduction |
| Documents (`docs/`, `specs/`, `regles/`) | français |
| Échanges avec JF | français |

- **Rust** : conventions standard (rustfmt, clippy). Elles seront rendues vérifiables par `cargo fmt --check` et `cargo clippy` en phase 1 (garde-fous du noyau : `2026-11-21-langage-du-noyau.md`).
- **Dossiers de code** : noms anglais (par exemple `src/Core`, `src/Server`, `client/`). Les dossiers de documentation existants restent en français. La casse des noms de crates et de dossiers Rust n'est pas tranchée ici.
- **Termes du domaine** : toujours selon le glossaire (`docs/glossaire.md`, `2026-11-20-glossaire.md`). Un terme nouveau est ajouté au glossaire avant d'être utilisé dans le code. La section « Glossaire du domaine » de l'ancienne décision ne fait plus foi (`2026-11-20-glossaire.md`).

## Conséquences

- Tranche le point ouvert de `2026-11-20-internationalisation.md` sur la langue des `msgid` : anglais (inchangé).
- `CLAUDE.md` est déjà à jour (ligne Rust) et renvoie à ce fichier pour les conventions.
