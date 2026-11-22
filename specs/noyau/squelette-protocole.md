# Composant : protocole du squelette (messages, connexion, forme canonique, rejeu, vues)

- Statut : proposée, à valider par JF (aucun code avant validation) ; révisée le 2026-11-22 après les réponses de JF
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 ; `docs/decisions/2026-11-22-transport-et-format-du-protocole.md` (proposée) ; suite de `specs/noyau/squelette.md`

## 1. Principes

- Transport : WebSocket (rfc6455) sur TLS 1.3 (rfc8446), un message par trame texte. Le serveur n'accepte que TLS 1.3. Le client épingle le certificat auto-signé du serveur (fichier PEM donné par `--trust`) ; il n'accepte aucun autre certificat.
- Les messages sont des types Rust du crate `protocol`, indépendants du format ; leur forme JSON est décrite par `schemas/protocol/*.schema.json`, `additionalProperties: false`. Les vues sont décrites par `schemas/views/*.schema.json`.
- Un message est un objet JSON avec un champ `type` (grammaire `^[a-z]+(\.[a-z_]+)+$`, comme les types d'intention) et les champs propres au type. Aucun texte affichable : des identifiants et des paramètres seulement (A12).
- Le client n'envoie que des intentions et des requêtes ; il ne reçoit que des vues et des refus (A15). Il ne voit jamais un fait, un identifiant de fait ni une causalité interne.

## 2. Déroulé de la connexion

| Étape | Sens | Message | Effet |
| --- | --- | --- | --- |
| 1 | C → S | `hello` : `versions` (liste d'entiers), `formats` (liste, ici `["json"]`), `device` (clé publique de l'appareil, base64url) | Premier message, toujours en JSON (format d'amorçage). |
| 2 | S → C | `hello.accepted` : `version`, `format`, `session` (identifiant tiré par le serveur, 128 bits, base64url), `challenge` (256 bits, base64url, à usage unique) | Le serveur retient la plus grande version commune et le premier format commun. S'il n'y en a pas : `refusal` avec `protocol.unsupported_version` ou `protocol.unsupported_format`, et fermeture. Si la clé n'est inscrite pour aucun compte : `auth.unknown_device`. |
| 3 | C → S | `auth.response` : `session`, `signature` | La signature porte sur la forme canonique (section 4) de `{v, session, counter: 0, type: "auth.response", body: {challenge, device}}`. |
| 4 | S → C | `auth.accepted` ou `refusal` | Défi inconnu, déjà consommé ou périmé : `auth.bad_challenge`. Signature fausse : `auth.bad_proof`. Compte sans personnage : `auth.no_character`. Le défi est consommé dans tous les cas. |
| 5 | C ⇄ S | `intent.submit`, `query` ; réponses `intent.result`, `view`, `refusal` | Toute la suite est signée (section 4), au format négocié. |

Un message reçu avant l'étape 4 autre que celui attendu est refusé (`protocol.malformed`) et la connexion fermée. Un défi expire après 30 secondes d'horloge du serveur (valeur de configuration, pas une règle de jeu). Une session meurt avec sa connexion : aucune reprise.

## 3. Messages après la connexion

Chaque message du client est une enveloppe de transport (`Frame`) :

| Champ | Valeur |
| --- | --- |
| `type` | `intent.submit` ou `query` |
| `session` | identifiant reçu à l'étape 2 |
| `counter` | entier ≥ 1, strictement croissant dans la session |
| `body` | selon le type (ci-dessous) |
| `proof` | signature (base64url) de la forme canonique de la section 4 |

**`intent.submit`** : `body` = `{request, intent_id, intent: {type, type_version, payload}}`.
- `request` : entier choisi par le client, répété dans la réponse, pour qu'il retrouve sa demande.
- `intent_id` : identifiant choisi par le client (grammaire `^[A-Za-z0-9_-]{1,64}$`), dans l'objet signé. Voir l'idempotence ci-dessous.
- `intent` : l'intention telle que le schéma `schemas/intents/logbook.entry.add.v1.schema.json` la décrit (charge utile `logbook`, `category`, `claim`). Aucun champ `character`, `origin`, `auth` : le serveur les remplit (personnage du compte, `origin: player`, `auth` reprise de l'enveloppe). Le `intent_id` de l'enveloppe d'intention est celui du client préfixé par le personnage (`<personnage>:<identifiant>`), de sorte qu'un client ne peut pas heurter les identifiants d'un autre. L'enveloppe d'intention validée (`envelope.schema.json`) n'est pas modifiée. Un champ en trop est refusé (`protocol.malformed`).

**Idempotence** (décision de JF ; l'enveloppe la prévoit). Le serveur garde, par session, pour chaque `intent_id` vu : la forme canonique de `intent` et la réponse donnée.
- Identifiant jamais vu : traitement normal, réponse mémorisée.
- Identifiant déjà vu, `intent` de même forme canonique : le serveur renvoie la réponse déjà donnée (avec le `request` de la trame courante), n'appelle pas le noyau, n'écrit rien. Le renvoi est une trame neuve : il porte un compteur neuf, vérifié comme les autres.
- Identifiant déjà vu, `intent` différente : `refusal` `protocol.intent_id_reused`, sans appel au noyau. La réponse mémorisée n'est pas changée.
- La mémoire dure autant que la session. Une intention renvoyée dans une autre session est une nouvelle intention (limite assumée : le squelette n'a pas de persistance).
- Seules les intentions qui ont atteint le noyau sont mémorisées ; un refus d'authentification ou de forme ne l'est pas.
- Le serveur ne passe l'intention au noyau qu'après vérification de la preuve et du compteur. Il fournit le tick (squelette.md, section 3).

**`query`** : `body` = `{request, query: "logbook.read" | "character.where"}`.

Réponses du serveur :

- `intent.result` : `{request, outcome: "accepted"}` ou `{request, outcome: "rejected", reason}`. `reason` est l'identifiant du motif du noyau (`IntentRejection::reason()`), jamais un texte ni un détail.
- `view` : `{request, view: "<nom>", …champs de la vue}`, conforme à `schemas/views/<nom>.schema.json`.
- `refusal` : `{request?, reason}`. Motifs de protocole et d'authentification (liste fermée) : `protocol.unsupported_version`, `protocol.unsupported_format`, `protocol.malformed`, `auth.unknown_device`, `auth.bad_challenge`, `auth.bad_proof`, `auth.replayed_counter`, `auth.no_character`, `protocol.intent_id_reused`. Un refus d'une requête (lecture refusée par le noyau) porte le motif du noyau, par exemple `logbook.original_unreachable`.

Un refus ne porte que son motif : ni le champ fautif, ni la valeur attendue, ni le compteur courant (pour ne rien révéler à celui qui sonde).

## 4. Forme canonique et preuve de possession

**Forme canonique.** JSON Canonicalization Scheme (rfc8785, `a-verifier`) appliqué à l'objet signé :

```
{ "v": <version négociée>, "session": "...", "counter": <entier>,
  "type": "intent.submit" | "query" | "auth.response", "body": { ... } }
```

`proof` et tout champ de transport hors de cet objet n'y figurent pas. La forme canonique est une fonction du crate `protocol` sur le type Rust du message : elle ne lit pas les octets reçus et ne dépend ni de la trame WebSocket, ni de la mise en page du JSON, ni du format négocié. Si le format devient binaire, la forme canonique reste celle-là (le binaire se reconvertit vers la valeur de l'objet signé avant canonisation).

**Signature.** Ed25519 (rfc8032, `a-verifier`) sur les octets `"jdme/1/frame\n"` suivis de la forme canonique. Le préfixe sépare le domaine : une signature faite pour ce protocole ne vaut pour aucun autre usage de la clé.

**Vérification par le serveur**, dans cet ordre, au premier échec le refus correspondant est renvoyé et rien d'autre n'a lieu :

1. le message est bien formé (`protocol.malformed`) et la session est celle de la connexion ;
2. le compteur est strictement supérieur au dernier compteur accepté de la session (`auth.replayed_counter`) ;
3. la signature est valide pour la clé de l'appareil de la session (`auth.bad_proof`) ;
4. seulement alors, le compteur devient le dernier accepté (jamais avant la signature : un message forgé ne peut pas faire avancer le compteur d'une session) ;
5. puis traduction vers le noyau.

Le noyau ne fait aucune cryptographie : il reçoit `Intent{intent_id, character, session_character, body}` où `character` et `session_character` sont tous deux le personnage du compte, fourni par le serveur ; il vérifie leur concordance (`intent.character_session_mismatch`, déjà en place).

## 5. Protection contre le rejeu

- Le compteur signé est strictement croissant par session ; un message rejoué ou réordonné est refusé.
- La session est tirée par le serveur et signée : un message capturé dans une session ne vaut pas dans une autre (test S3).
- Le défi, à usage unique et signé dans `auth.response`, lie la session à la possession de la clé : rejouer un `auth.response` capturé échoue (défi consommé).
- TLS protège déjà le canal ; la protection applicative reste nécessaire pour le jour où le transport changera, et parce que la décision d'authentification exige une preuve par message.
- Limite connue, assumée : une trame interceptée puis retenue peut être livrée plus tard dans la même session tant que le compteur n'a pas dépassé sa valeur. Le squelette ne l'adresse pas (WebSocket est ordonné et TLS authentifie le flux).

## 6. Vues (`schemas/views/`)

| Vue | Champs | Contenu exclu |
| --- | --- | --- |
| `position` | `place` (entier : lieu du personnage), `enclosing_place` (entier, facultatif) | tout autre personnage, tout fait |
| `logbook` | `entries` : liste ordonnée de `{index, category, tick, author, content}` ; `author` = `{character: entier}` ou `"robot"` ; `content` = `{claim: {type, params}}` ou `{message_id, params}` | identifiant de fait, cause du fait, droits sur le journal, entrées d'autres journaux |

`index` est le rang de l'entrée dans le journal, pas un identifiant de fait. Le serveur construit la vue à partir des consultations du noyau (`location_of`, `logbook_entries`) ; il n'ajoute rien et ne relaie aucun fait.

Cas de la lecture du journal : la requête vise le journal dont le compte tient les droits par son personnage. Sa condition est celle de la règle de lecture proposée (feature `lecture_et_position.feature`). Une lecture refusée donne un `refusal` avec le motif du noyau.

Textes : le client traduit chaque `message_id`, motif et nom de vue par `locale/fr.po` (msgid en anglais, A12). Un identifiant sans traduction s'affiche tel quel avec un avertissement sur la sortie d'erreur ; le test de bout en bout, lui, échoue si le refus attendu n'est pas traduit.

Aucune vue ni aucun refus ne contient l'identifiant de compte, opaque et jamais une donnée personnelle (squelette.md, section 4 ; test S10).

## 7. Réponses de JF et point restant

Intégrées : identifiant d'intention choisi par le client et signé, avec idempotence (section 3) ; défi de 30 s réglable (section 2).

Point restant, pour le code de l'étape suivante : le noyau doit offrir `controlled_character(account)` et une lecture de journal par personnage, avec le fait `character.control.assigned`.
