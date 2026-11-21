# Décision : langue et conventions de nommage

- **Date** : 2026-11-20
- **Statut** : remplacée par `2026-11-21-conventions-rust.md` (auparavant : acceptée, modifiée par 2026-11-20-glossaire.md)
- **Concerne** : tout le dépôt ; `CLAUDE.md`

## Contexte

Sans règle explicite, l'agent mélange l'anglais et le français d'une session à l'autre, et traduit différemment les mêmes notions du domaine. Il faut fixer la règle avant la première ligne de code.

## Décision

| Élément | Langue |
| --- | --- |
| Code : identifiants, noms de fichiers sources, commentaires | anglais |
| Messages de commit | anglais |
| Chaînes sources gettext (`msgid`) | anglais ; le français est la première traduction |
| Documents (`docs/`, `specs/`, `regles/`) | français |
| Échanges avec JF | français |

- **C#** : conventions de nommage .NET standard. Elles seront rendues vérifiables par un fichier `.editorconfig` et `dotnet format` en phase 1.
- **Dossiers de code** : noms anglais (par exemple `src/Core`, `src/Server`, `client/`). Les dossiers de documentation existants restent en français.
- **Termes du domaine** : toujours traduits selon le glossaire ci-dessous. Un terme nouveau est ajouté au glossaire avant d'être utilisé dans le code.

## Glossaire du domaine

| Français (documents) | Anglais (code) |
| --- | --- |
| fait | `Fact` |
| canal de faits | `FactChannel` |
| journal de faits | `FactLog` |
| instantané | `Snapshot` |
| tick | `Tick` |
| temps du monde | `WorldTime` |
| régime temporel | `TemporalRegime` |
| dissipation / accumulation / amplification | `Decay` / `Accumulation` / `Amplification` |
| cohorte | `Cohort` |
| croyance | `Belief` |
| assertion | `Assertion` |
| graphe d'assertions | `AssertionGraph` |
| provenance | `Provenance` |
| primitive d'action | `ActionPrimitive` |
| ordre | `Order` |
| intention (d'un ordre) | `Intent` |
| compte rendu | `Report` |
| bulle tactique | `TacticalBubble` |
| lookahead | `Lookahead` |
| faction | `Faction` |
| règle de jeu | `GameRule` |
| source | `SourceReference` |

## Conséquences

- Tranche le point ouvert de `2026-11-20-internationalisation.md` sur la langue des `msgid` : anglais.
- `CLAUDE.md` renvoie à ce fichier pour le glossaire.
