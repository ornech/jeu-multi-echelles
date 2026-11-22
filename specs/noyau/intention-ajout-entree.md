# Chemin d'intention : ajout d'une entrée de personnage au journal (proposé, non validé)

Sources : `docs/decisions/2026-11-22-entrees-structurees-du-journal.md`, `2026-11-22-auteurs-du-journal.md`, `2026-11-21-acces-interfaces-topologie.md`, `schemas/intents/envelope.schema.json`. Règles 2 et 2 bis de `journal_de_bord.feature` (`@wip`). Aucun code.

## 1. Intention

Nom : `logbook.entry.add`, version de type 1. Aucun acteur n'émet de fait : le joueur émet cette intention, le validateur d'intentions émet le fait ou le rejet.

## 2. Enveloppe (v1)

| Champ | Valeur |
| --- | --- |
| `envelope_version` | 1 |
| `intent_id` | identifiant de l'intention |
| `origin` | `player` (`npc` pour un PNJ ; `arbiter` non prévu ici) |
| `character` | le personnage auteur (Alma) |
| `type`, `type_version` | `logbook.entry.add`, 1 |
| `auth` | `session`, `proof` (requis si `origin` = `player`) |
| `payload` | `logbook` (identifiant du journal), `category`, `claim` : `type` (type de fait affirmé) et `params` (paramètres du type) |

L'auteur de l'entrée est `character` ; le `payload` n'en porte pas d'autre (un personnage ou un robot, exactement l'un des deux).

## 3. Validation, dans cet ordre

1. Enveloppe et authentification conformes au schéma ; `character` est le personnage du joueur de la session.
2. Le journal existe ; sinon rejet (`UnknownLogbook` du code existant).
3. `character` est le détenteur des droits du journal ; sinon rejet `logbook.author_not_rights_holder`.
4. `character` est dans le lieu d'une interface reliée au journal (original à bord ou interface qui en dérive), même condition que la lecture ; sinon rejet `logbook.original_unreachable`.
5. La catégorie est connue (`ENTRY_CATEGORIES`) et le type affirmé y est affirmable ; sinon rejet `logbook.claim_not_claimable`.
6. Le moteur ne vérifie pas que l'affirmation est vraie : une affirmation fausse est enregistrée (décision `entrees-structurees-du-journal`).

## 4. Résultat

- Succès : un fait `logbook.entry.recorded`, forme personnage (`claim`), émis par `intent-validator`, `produced_by` = l'intention, auteur = `character`.
- Échec : un fait de refus significatif portant le motif, sans entrée. Les motifs sont provisoires, listés dans `docs/glossaire.md`.

## 5. Questions ouvertes

- Ordre des contrôles 3 et 4 quand les deux échouent (Boris hors du vaisseau) : proposé, détenteur d'abord.
- Les paramètres de `claim` sont-ils validés contre le schéma du type affirmé ? Proposé : oui pour la forme, jamais pour la vérité.
