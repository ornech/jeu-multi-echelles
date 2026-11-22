# Chemin d'intention : ajout d'une entrée de personnage au journal (proposé, non validé)

Sources : `docs/decisions/2026-11-22-entrees-structurees-du-journal.md`, `2026-11-22-auteurs-du-journal.md`, `2026-11-21-acces-interfaces-topologie.md`, `schemas/intents/envelope.schema.json`. Règles 2 et 2 bis de `journal_de_bord.feature` (`@wip`). Décisions de JF du 2026-11-22 intégrées.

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
| `auth` | `session`, `proof` (requis si `origin` = `player`) ; vérifiés par le serveur, pas par le noyau |
| `payload` | `logbook` (identifiant du journal), `category`, `claim` : `type` (type de fait affirmé) et `params` (paramètres du type : entier pour un identifiant d'entité, chaîne pour un texte) |

L'auteur de l'entrée est `character` ; le `payload` n'en porte pas d'autre (un personnage ou un robot, exactement l'un des deux).

## 3. Authentification (hors du noyau)

Le serveur vérifie la session et la preuve de possession (décision `authentification`). Le noyau reçoit une intention déjà authentifiée, accompagnée du personnage lié à la session. Il ne vérifie que la correspondance : `character` de l'intention = personnage lié à la session ; sinon rejet `intent.character_session_mismatch`.

## 4. Validation par le noyau, dans cet ordre

1. Correspondance entre `character` et le personnage lié à la session ; sinon `intent.character_session_mismatch`.
2. `character` est le détenteur des droits du journal ; sinon rejet `logbook.author_not_rights_holder`, y compris si le journal n'existe pas (le refus est identique : aucun oracle d'existence ; décision de JF du 2026-11-22). Ce contrôle précède celui du lieu : un personnage sans droits reçoit toujours ce motif, où qu'il soit, ce qui ne révèle rien de l'emplacement du journal.
3. `character` est dans le lieu d'une interface reliée au journal (original dans ce vaisseau ou interface qui en dérive), même condition que la lecture ; sinon rejet `logbook.original_unreachable`.
4. La catégorie est connue (`ENTRY_CATEGORIES`) et le type affirmé y est affirmable ; sinon rejet `logbook.claim_not_claimable`.
5. Les paramètres de `claim` sont conformes au schéma du type affirmé (noms exacts ; valeurs de la nature que le schéma déclare : un identifiant d'entité, du genre indiqué par `x-entity-kind`, ou un texte non vide ; l'entité désignée doit exister et être de ce genre) ; sinon rejet `logbook.claim_malformed`.
6. Le moteur ne vérifie jamais que l'affirmation est vraie : une affirmation fausse mais bien formée est enregistrée (décision `entrees-structurees-du-journal`).

Interface du vaisseau : le noyau ne crée aucun fait d'interface pour un vaisseau. Les interfaces d'un vaisseau sont celles du lieu qu'il constitue (MCD-16) ; l'original y étant placé (`logbook.creation.completed`), le lieu du vaisseau est le lieu d'une interface reliée au journal. Le contrôle 3 est donc : le lieu du personnage est celui du vaisseau où est l'original.

## 5. Résultat

- Succès : un fait `logbook.entry.recorded`, forme personnage (`claim`), émis par `intent-validator`, `produced_by` = l'intention, auteur = `character`.
- Échec : un rejet portant le motif, sans entrée. Les motifs sont provisoires, listés dans `docs/glossaire.md`.

## 6. Questions ouvertes

Aucune. Fermées par JF le 2026-11-22 : ordre des contrôles 3 et 4 (droits d'abord) ; validation des paramètres de `claim` (conformité au schéma du type affirmé, jamais la vérité).
