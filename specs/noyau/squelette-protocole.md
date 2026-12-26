# Composant : protocole du squelette (messages, connexion, forme canonique, rejeu, vues)

- Statut : validée par JF le 2026-11-22, après ses corrections (répétition de l'offre dans la preuve ; refus identiques sans oracle d'existence ; vue « où suis-je » sans lieu englobant) ; préfixe de signature passé de `jdme` à `sillage` à sa demande le 2026-11-27 (`docs/decisions/2026-11-27-nom-du-jeu-sillage.md`)
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 ; `docs/decisions/2026-11-22-transport-et-format-du-protocole.md` (proposée) ; suite de `specs/noyau/squelette.md`

## 1. Principes

- Transport : WebSocket (rfc6455) sur TLS 1.3 (rfc8446), un message par trame texte. Le serveur n'accepte que TLS 1.3. Le client épingle le certificat auto-signé du serveur (fichier DER donné par `--trust`, celui qu'écrit `server run --cert-out`) ; il n'accepte aucun autre certificat.
- Les messages sont des types Rust du crate `protocol`, indépendants du format ; leur forme JSON est décrite par `schemas/protocol/*.schema.json`, `additionalProperties: false`. Les vues sont décrites par `schemas/views/*.schema.json`.
- Un message est un objet JSON avec un champ `type` (grammaire `^[a-z]+(\.[a-z_]+)+$`, comme les types d'intention) et les champs propres au type. Aucun texte affichable : des identifiants et des paramètres seulement (A12).
- Le client n'envoie que des intentions et des requêtes ; il ne reçoit que des vues et des refus (A15). Il ne voit jamais un fait, un identifiant de fait ni une causalité interne.

## 2. Déroulé de la connexion

| Étape | Sens | Message | Effet |
| --- | --- | --- | --- |
| 1 | C → S | `hello` : `versions` (liste d'entiers), `formats` (liste, ici `["json"]`), `device` (clé publique de l'appareil, base64url) | Premier message, toujours en JSON (format d'amorçage). |
| 2 | S → C | `hello.accepted` : `version`, `format`, `session` (identifiant tiré par le serveur, 128 bits, base64url), `challenge` (256 bits, base64url, à usage unique) | Le serveur retient la plus grande version commune et le premier format commun. La version est tirée des messages compilés dans chaque programme : un serveur d'avant une mise à jour est refusé, le jeu demande de le relancer. S'il n'y en a pas : `refusal` avec `protocol.unsupported_version` ou `protocol.unsupported_format`, et fermeture. Si la clé n'est inscrite pour aucun compte : `auth.unknown_device`. |
| 3 | C → S | `auth.response` : `session`, `signature` | La signature porte sur la forme canonique (section 4) de `{v, session, counter: 0, type: "auth.response", body: {challenge, device, versions, formats}}`. `versions` et `formats` répètent l'offre du `hello` (protection contre le repli de version : un intermédiaire qui aurait modifié l'offre ne peut pas signer à la place du client). |
| 4 | S → C | `auth.accepted` ou `refusal` | Défi inconnu, déjà consommé ou périmé : `auth.bad_challenge`. Signature fausse : `auth.bad_proof`. Offre répétée différente de celle du `hello` reçu : `auth.offer_mismatch` (vérifiée après la signature). Compte sans personnage : `auth.no_character`. Le défi est consommé dans tous les cas. |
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
- `intent_id` : identifiant choisi par le client (grammaire `^[A-Za-z0-9_-]{1,64}$`), dans l'objet signé ; le client tire 128 bits aléatoires par intention (base64url, 22 caractères), `--id` ne servant qu'à démontrer l'idempotence. Voir l'idempotence ci-dessous. Le renvoi après une coupure réseau garde le même identifiant.
- `intent` : l'intention telle que le schéma `schemas/intents/logbook.entry.add.v1.schema.json` la décrit (charge utile `logbook` facultatif, `category`, `claim` ; sans `logbook`, le journal détenu par le personnage). Aucun champ `character`, `origin`, `auth` : le serveur les remplit (personnage du compte, `origin: player`, `auth` reprise de l'enveloppe). Le `intent_id` de l'enveloppe d'intention est celui du client préfixé par le personnage (`<personnage>:<identifiant>`) : voir « Préfixe » ci-dessous. L'enveloppe d'intention validée (`envelope.schema.json`) n'est pas modifiée. Un champ en trop est refusé (`protocol.malformed`).

**Idempotence** (décision de JF du 2026-11-22). La mémoire des intentions traitées est le journal de faits, pas la session. Un fait produit par une intention porte son identifiant (`produced_by`) ; le renvoi d'un identifiant, dans n'importe quelle session (après une coupure, par exemple), est reconnu dans le journal. Le serveur ne garde aucune mémoire d'intentions.

*Où se compare le contenu.* Le fait enregistré contient déjà tout ce que l'intention a demandé : pour `logbook.entry.add`, `logbook`, `category`, `claim` et l'auteur (le personnage) sont ceux du fait `logbook.entry.recorded`. Aucune empreinte n'est stockée ni ajoutée au format des faits (`2026-11-20-format-des-faits.md` reste intact). La comparaison dérive de `produced_by` : le noyau cherche le fait dont `produced_by` est l'identifiant, traduit l'intention reçue en la charge utile qu'elle produirait (la même traduction que pour l'enregistrer), et compare cette charge utile et l'auteur à ceux du fait. Une intention renvoyée est donc « de même contenu » si elle produirait le même fait. Règle pour les types d'intention futurs : un type dont le fait ne porte pas tout le contenu de l'intention doit, dans sa spécification, dire où le reste est conservé ; sinon il ne peut pas être idempotent.

*Consultation du noyau (à écrire à l'étape de code, avec sa spécification).* `intent_status(&Intent) -> IntentStatus`, pure, sans écriture : `Unknown` (aucun fait ne porte cet identifiant), `Same(fait)` ou `Different(fait)`. Le noyau ne connaît ni comptes ni sessions et ne produit aucun motif `protocol.*` : le serveur décide.

*Traitement par le serveur*, après vérification de la preuve et du compteur (section 4) :
- `Unknown` : le serveur soumet l'intention au noyau. La consultation et la soumission se font sous le même verrou du noyau, pour que deux sessions qui envoient le même identifiant en même temps n'écrivent pas deux entrées.
- `Same` : le serveur répond `{request, outcome: "accepted"}`, reconstruit depuis le fait existant, sans appeler la soumission et sans écrire. Le renvoi est une trame neuve : il porte un compteur neuf, vérifié comme les autres, et la réponse porte le `request` de la trame courante.
- `Different` : `refusal` `protocol.intent_id_reused`, sans écriture. Le fait existant n'est pas touché.

*Refus : seul un refus significatif devient un fait* (`2026-11-20-format-des-faits.md`, section 3 : « y compris un refus significatif (une tentative de vol échouée) »). Un refus sans conséquence dans le monde n'est pas inscrit, y compris tout refus de `logbook.entry.add` (droits, lieu) et tout refus d'authentification ou de forme. Conséquence voulue : un renvoi après un tel refus n'est pas reconnu, il est réexaminé comme une intention neuve, sans risque d'effet double puisque rien n'a été écrit, et son résultat peut différer si le monde a changé. Un identifiant refusé sans conséquence peut donc être réutilisé avec un contenu différent. Aucune intention du squelette ne produit de refus significatif. La première qui en produira un devra aussi dire comment la réponse `rejected` est reconstruite depuis le fait (le motif y sera conservé) ; la même règle d'idempotence s'appliquera alors.

*Préfixe de l'identifiant transmis au noyau : le personnage, pas le compte.* L'identifiant du noyau est `<personnage>:<identifiant du client>`. Raisons : (1) l'identifiant est inscrit dans le journal du monde, et le personnage est l'entité du monde, stable, auteur du fait, alors que le compte est une notion du serveur que le noyau ignore ; (2) si le contrôle du personnage passe à un autre compte (succession, transmission), les identifiants déjà inscrits restent reconnus et ne se heurtent pas à ceux du nouveau contrôleur ; (3) un préfixe par compte rendrait le renvoi d'une intention antérieure au transfert « inconnu » et ferait écrire une seconde entrée. Conséquence acceptée : le nouveau compte qui renvoie un identifiant du précédent avec le même contenu reçoit « accepté » (information minimale, déjà vraie du personnage qu'il contrôle) ; avec un contenu différent, `protocol.intent_id_reused`. Le transfert est hors du squelette ; ce choix est testé avec un double de test de `controlled_character` (S11 f).

Réponses du serveur :

- `intent.result` : `{request, outcome: "accepted"}` ou `{request, outcome: "rejected", reason}`. `reason` est l'identifiant du motif du noyau (`IntentRejection::reason()`), jamais un texte ni un détail.
- `view` : `{request, view: "<nom>", …champs de la vue}`, conforme à `schemas/views/<nom>.schema.json`.
- `refusal` : `{request?, reason}`. Motifs de protocole et d'authentification (liste fermée) : `protocol.unsupported_version`, `protocol.unsupported_format`, `protocol.malformed`, `auth.unknown_device`, `auth.bad_challenge`, `auth.bad_proof`, `auth.replayed_counter`, `auth.no_character`, `auth.offer_mismatch`, `protocol.intent_id_reused`. Un refus d'une requête (lecture refusée par le noyau) porte le motif du noyau, par exemple `logbook.original_unreachable`.

Un refus ne porte que son motif : ni le champ fautif, ni la valeur attendue, ni le compteur courant (pour ne rien révéler à celui qui sonde).

## 4. Forme canonique et preuve de possession

**Forme canonique.** JSON Canonicalization Scheme (rfc8785, `a-verifier`) appliqué à l'objet signé :

```
{ "v": <version négociée>, "session": "...", "counter": <entier>,
  "type": "intent.submit" | "query" | "auth.response", "body": { ... } }
```

`proof` et tout champ de transport hors de cet objet n'y figurent pas. Corps de `query` (décision de JF) : une énumération sur `view`, avec `request` ; `{ view: "position" }`, ou `{ view: "logbook", logbook? }` : sans numéro, le journal dont le personnage détient les droits ; avec numéro, un journal désigné, soumis à la règle de lecture. Tout autre champ ou valeur est refusé (`protocol.malformed`). La forme canonique est une fonction du crate `protocol` sur le type Rust du message : elle ne lit pas les octets reçus et ne dépend ni de la trame WebSocket, ni de la mise en page du JSON, ni du format négocié. Si le format devient binaire, la forme canonique reste celle-là (le binaire se reconvertit vers la valeur de l'objet signé avant canonisation).

**Signature.** Ed25519 (rfc8032, `a-verifier`) sur les octets `"sillage/1/frame\n"` suivis de la forme canonique. Le préfixe sépare le domaine : une signature faite pour ce protocole ne vaut pour aucun autre usage de la clé.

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
| `position` | `place` (entier : lieu du personnage) ; `name` (texte, nom propre du lieu, toujours présent) | tout autre personnage, tout fait, type de lieu, établissement, quartier, lieu englobant, occupants |
| `logbook` | `entries` : liste ordonnée de `{index, category, tick, author, content}` ; `author` = `{character: entier, name: texte}` ou `"robot"` ; `content` = `{claim: {type, params}}` ou `{message_id, params}` | identifiant de fait, cause du fait, droits sur le journal, entrées d'autres journaux |

`index` est le rang de l'entrée dans le journal, pas un identifiant de fait. Le serveur construit la vue à partir des consultations du noyau (`location_of`, `logbook_entries`) ; il n'ajoute rien et ne relaie aucun fait.

Cas de la lecture du journal : la requête vise le journal dont le compte tient les droits par son personnage. Sa condition est celle de la règle de lecture proposée (feature `lecture_et_position.feature`). Une lecture refusée donne un `refusal` avec le motif du noyau. Pour un personnage qui n'est pas le détenteur, le refus est identique que le journal existe ou non (`logbook.reader_not_rights_holder`) : aucun oracle d'existence ; de même l'écriture (`logbook.author_not_rights_holder`).

Textes : le client traduit chaque `message_id`, motif et nom de vue par `locale/fr.po` (msgid en anglais, A12). Un identifiant sans traduction s'affiche tel quel avec un avertissement sur la sortie d'erreur ; le test de bout en bout, lui, échoue si le refus attendu n'est pas traduit.

Aucune vue ni aucun refus ne contient l'identifiant de compte, opaque et jamais une donnée personnelle (squelette.md, section 4 ; test S10).

## 7. Réponses de JF et point restant

Intégrées : identifiant d'intention choisi par le client et signé, avec idempotence portée par le journal de faits (section 3) ; défi de 30 s réglable (section 2).

Point restant, pour le code de l'étape suivante : le noyau doit offrir `controlled_character(account)`, `intent_status(intent)` et une lecture de journal par personnage, avec le fait `character.control.assigned`. Chacune aura sa spécification avant son code.

## 8. Clé d'appareil (décision de JF, 2026-11-22)

`client keygen` crée le fichier en mode 0600 (jamais plus large, même un instant) et refuse d'écraser un fichier existant. Au chargement, le client refuse de démarrer si le fichier est lisible ou modifiable par quelqu'un d'autre que son propriétaire ; le message est traduit (`client.key.permissions_too_open`) et montre la commande `chmod 600`. Le chiffrement par phrase de passe est une dette visible : un test ignoré (`#[ignore]`) la porte, et elle est obligatoire avant l'ouverture du jeu à d'autres joueurs. Tests : création en 0600 puis rechargement ; refus des modes 640, 604, 660, 602, 644 ; mutation M22.

## 9. Démonstration et catalogue

`vessel.arrival.occurred` est modelé sur le départ : paramètres `vessel` (`entity:vessel`) et `base` (texte), catégorie `navigation`, désignation `fact.vessel.arrival.occurred`, traduction dans `locale/fr.po`. Aucune règle de consignation pour le robot : c'est une affirmation d'Alma. Aucun `.feature` validé n'est modifié. Tests : le chargeur lit le type et ses deux paramètres ; Alma l'affirme de bout en bout ; mutation M23.

## 10. Nom du lieu

Le MCD de la vue 3 reçoit l'attribut `nom` de LIEU (accord explicite de JF, 2026-11-22) : nom propre, donnée du monde, non traduit. Le lieu que constitue un vaisseau porte le nom du vaisseau, lu à son enregistrement ; le chargeur refuse un lieu constitué par un vaisseau qui aurait son propre `nom` (une seule source). Tout autre lieu a un nom : le chargeur refuse un lieu sans nom (`world.place_without_name`), donc `name` est obligatoire dans la vue ; un journal de faits écrit par un autre moyen, qui contiendrait un lieu sans nom, reçoit le refus `place.unnamed` (jamais une vue vide). Le nom du lieu B1 (« Relais des Quais ») est validé par JF (2026-11-22), mais reste une fiction provisoire R5, marquée comme telle dans `monde-de-reference.md`. Le texte de la règle validée « où suis-je » ne change pas. Tests : le nom figure dans la vue ; lieu sans nom refusé ; mutation M24 (le nom du lieu) et M25 (lieu sans nom accepté). Le MLD et les schémas de table sont régénérés.

## 11. Noms dans la vue du journal et journal implicite

Décisions de JF du 2026-11-22. La vue du journal porte le nom à côté de chaque identifiant (auteur personnage `{character, name}` ; paramètres `entity:*` `{id, name}` ; texte inchangé) ; les noms sont des données du monde, non traduites (A12). Le chargeur refuse un personnage sans nom ; `entity.unnamed` répond à un journal de faits qui en contiendrait un. Le fait `character.creation.completed` porte `name` (obligatoire). L'écriture sans `logbook` vise le journal détenu par le personnage ; sans journal détenu, rejet `logbook.author_not_rights_holder`. Schémas, exemples et MLD mis à jour ; texte des règles validées inchangé. Mutations M31 à M34 : `client-commandes.md`.

## 12. Commandes du client et démonstration

Voir `specs/noyau/client-commandes.md` (découpé pour tenir sous le plafond de mots).

## 13. Risque accepté : appareil non enrôlé

Le refus distinct `auth.unknown_device` (« appareil non enrôlé ») permet à qui connaît une clé publique de savoir si elle est inscrite auprès du serveur. Risque accepté par JF (2026-11-22) : une clé publique n'est pas secrète. Aucun test ne cherche à masquer ce motif ; il reste traduit par `locale/fr.po`.
