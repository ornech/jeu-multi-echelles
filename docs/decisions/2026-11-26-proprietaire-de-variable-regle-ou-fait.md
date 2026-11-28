# Décision : le propriétaire d'une variable est une règle ou un type de fait source (A2 de la décision d'admission)

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par `2026-11-28-series-des-regles.md` (A2 : les noms d'une série sont locaux à la règle)
- **Remplace** : `2026-11-25-admission-des-regles.md`, A2 seulement (A1, A3, A4 et A5 inchangées)
- **Origine** : réponse de JF du 2026-11-26 (« Règle ou fait source »)
- **Raison du changement** : certaines variables lues ne sont calculées par aucune règle. La masse d'un flux arrive avec le fait d'arrivée, un tarif avec le décret. A2, tel qu'écrit, refuse la règle des droits de douane et la règle des licences, validées.

## Décision

**A2 (nouvelle).** Chaque variable du monde a exactement un propriétaire, déclaré : soit une règle, qui seule l'écrit, soit un type de fait du noyau ou du validateur d'intentions, qui l'apporte. Zéro ou deux propriétaires : le moteur refuse de démarrer. Les autres règles émettent des faits que la règle propriétaire lit. Il n'existe pas de priorité entre règles.

Précisions :

- une variable du monde est une propriété lue ou écrite par une règle qui n'appartient pas à une fiche de catalogue ; les propriétés de catalogue relèvent de A1 ;
- chaque schéma de type de fait déclare les variables qu'il apporte ;
- une même grandeur apportée par deux faits différents porte deux noms.

## Conséquences

Piège accepté : une variable apportée par un type de fait ne peut pas, en plus, être écrite par une règle. Le jour où une règle doit produire ce qui arrivait jusque-là de l'extérieur (PNJ qui demande une licence ou décrète un tarif, règle de transport qui produit l'arrivée d'un flux), il faudra déplacer la propriété vers la règle, ou réviser cette décision.

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/2026-11-25-admission-des-regles.md` | A2 exige une règle propriétaire | statut seul : « acceptée, modifiée par » cette décision |
| `docs/decisions/README.md` | index | ligne ajoutée ; statut de l'ancienne mis à jour |
| `specs/noyau/definition-des-regles.md` (sections 4, 5 et 8) | contrôle « propriété écrite » | propriétaire unique : règle ou type de fait ; déclaration dans le schéma |
| `crates/kernel/tests/features/definition_des_regles.feature` (non validé) | exemples de la règle A2 | exemples adaptés |
| `regles/import_duty.toml`, `regles/licence_decision.toml` | noms des variables lues | renommage après validation de `specs/noyau/application-des-regles.md` |

## Ce que cette décision ne dit pas

La manière de faire passer une variable d'un type de fait source à une règle propriétaire en cours de partie (nouvelle version du type, rejeu) sera spécifiée quand le cas se présentera.
