# Consultation du statut d'une intention : `intent_status` (proposé, non validé)

Sources : `specs/noyau/squelette-protocole.md` (identifiant d'intention, idempotence), `specs/noyau/squelette.md` (S11), `specs/noyau/intention-ajout-entree.md`. Décision de JF du 2026-11-22 : l'idempotence a pour mémoire le journal de faits ; le serveur ne tient aucune table d'intentions.

## 1. Pourquoi

Un client qui n'a pas reçu la réponse renvoie la même intention, parfois dans une autre session. Le monde ne doit pas la subir deux fois, et la réponse doit être la même. La seule mémoire qui survit à la déconnexion et au redémarrage est le journal de faits : le fait produit porte `produced_by`, l'identifiant de l'intention.

## 2. Fonction

`Kernel::intent_status(&self, intent: &Intent) -> IntentStatus<'_>`, avec `IntentStatus` : `Unknown`, `Same(&Fact)`, `Different(&Fact)`.

- Consultation pure : `&self`, aucun fait écrit, résultat reproductible.
- `Unknown` : aucun fait du journal n'a `produced_by` égal à `intent.intent_id`.
- `Same(fait)` : un tel fait existe et ce que l'intention produirait aujourd'hui est identique à ce que le fait enregistre : même journal, même catégorie, même auteur, même affirmation. Le tick et l'identifiant du fait ne sont pas comparés.
- `Different(fait)` : un tel fait existe et le contenu diffère (un seul champ suffit).
- Le comparateur ne valide pas l'intention (pas de droits, pas de lieu) : c'est la tâche de `submit_intent`. Un fait déjà écrit répond pour lui-même.
- Un refus n'est jamais écrit comme fait : un identifiant refusé reste `Unknown`, et la même intention est réexaminée au renvoi.

## 3. Usage par le serveur

Le serveur forme l'identifiant `<personnage>:<identifiant du client>`. La consultation et la soumission se font sous le même verrou du noyau : deux sessions qui envoient le même identifiant en même temps n'écrivent qu'un fait. Limite du test `s11g_the_world_lock_is_taken_once_per_message` : il compte les prises de verrou dans `service.rs` ; c'est une garde de structure, pas une preuve de comportement (aucun crochet de test dans le serveur). `Same` rend `accepted` reconstruit depuis le fait, sans écriture. `Different` rend `protocol.intent_id_reused`.

## 4. Tests (`crates/kernel/tests/intent_status.rs`)

1. Aucun fait : `Unknown`.
2. Après acceptation, la même intention : `Same`, et le fait rendu est celui qui a été écrit.
3. Même identifiant, journal, catégorie, auteur ou affirmation différent (un test par champ) : `Different`.
4. Même contenu à un autre tick : `Same`.
5. Intention refusée : `Unknown` ensuite, journal inchangé.
6. La consultation n'écrit rien et se reproduit à l'identique.
7. Un identifiant voisin (préfixe, suffixe) n'est pas reconnu : `Unknown`.

## Rattachement d'un compte à un personnage (ajout S2)

Fait `character.control.assigned` (`character`, `account`, `reason`) : type de création, kind `world`, émetteur `world-engine`, admis à la genèse avec une raison admise. Garanties, testées dans `crates/kernel/tests/control.rs` : un compte contrôle au plus un personnage (`AccountAlreadyControls`), un personnage a au plus un compte (`CharacterAlreadyControlled`), le personnage existe et est un personnage, le compte n'est pas vide (`EmptyAccount`), la raison est définie. `Kernel::controlled_character(compte)` est une consultation pure. L'identifiant de compte est opaque et ne figure dans aucune vue ni aucun refus (S10).

Le lien compte → personnage est la colonne `controler` de `personnage`, produite par le schéma de table généré à partir de l'association CONTRÔLER (JF, 2026-11-22). `squelette.md` (section 4 et récapitulatif) est aligné ; aucune colonne `id_compte`.

## Temps du monde et préfixe (décisions JF du 2026-11-22)

- k (24) et la durée du tick de région (60 000 ms) sont des données du monde : `data/monde-reference/parametres/temps.json`, validé par `schemas/parametres/temps.schema.json` (écrit à la main : ce n'est pas une table du MCD). Le serveur n'a plus d'option `--k` ni `--region-tick-ms`. Test : une autre valeur dans la donnée change le tick ; une valeur écrite en dur dans le code fait échouer ce test.
- Le préfixe `<personnage>:` empêche qu'un personnage apprenne qu'un autre a utilisé un identifiant (`intent_id_reused` serait un oracle entre joueurs). Test `s11i` : Alma soumet « a1 », Gabriel soumet « a1 » et reçoit son propre résultat (`logbook.author_not_rights_holder`).
