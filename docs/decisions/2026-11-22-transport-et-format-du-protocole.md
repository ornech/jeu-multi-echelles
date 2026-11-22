# Décision : transport et format du protocole client–serveur

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Ferme** : le point ouvert « Transport et format de sérialisation des messages » de `2026-11-20-frontiere-client.md` (sans réécrire cette décision)
- **Concerne** : `2026-11-20-authentification.md` (section 5) ; `2026-11-20-frontiere-client.md` (section 1) ; exigences A12, A15
- **Origine** : décisions de JF du 2026-11-22 (squelette client–serveur–noyau, points 1 à 3)
- **Révision** : 2026-11-22, après les réponses de JF aux six questions de la spécification, puis après sa décision sur l'idempotence, puis après ses corrections (offre répétée dans la preuve, refus identiques) ; acceptée par JF le 2026-11-22, avec la validation de la spécification
- **Spécification** : `specs/noyau/squelette.md` et `specs/noyau/squelette-protocole.md`

## 1. Décisions de JF, reprises telles quelles

1. Transport : WebSocket (rfc6455) sur TLS 1.3 (rfc8446) dès le départ ; certificat local auto-signé pour le squelette.
2. Format : JSON. Le passage ultérieur au binaire est garanti par trois conditions :
   - les messages sont des types Rust d'un crate `protocol`, indépendants du format, décrits par des schémas JSON dans `schemas/` ;
   - une version de protocole et un format sont négociés à la connexion ;
   - la preuve de possession signe une forme canonique du message, définie indépendamment du transport.
3. Authentification : clé d'appareil (signature), défi-réponse, preuve de possession sur chaque intention et chaque requête, protection contre le rejeu.

## 2. Propositions de Claude (à valider par JF)

- **Forme canonique** : JSON Canonicalization Scheme (rfc8785, `a-verifier` dans `docs/sources.bib`). Le message signé est un objet de huit champs au plus (voir la spécification du protocole, section 4) ; la signature porte sur les octets de la forme canonique précédés d'un préfixe de séparation de domaine. Raison : une forme canonique normalisée et implémentée par des bibliothèques existantes évite d'inventer une sérialisation ; elle ne dépend ni du transport ni de la mise en page du JSON reçu.
- **Signature** : Ed25519 (rfc8032, `a-verifier`), par la bibliothèque `ed25519-dalek`.
- **Rejeu** : valeur de défi à usage unique à la connexion, identifiant de session tiré par le serveur, compteur strictement croissant par session, tous trois inclus dans ce qui est signé. Le compteur est la protection ; le défi lie la session à la preuve de possession de la clé.
- **Négociation** : le premier message (`hello`) est toujours en JSON, format d'amorçage ; le serveur répond avec la version et le format retenus.
- **Identifiant d'intention** (décisions de JF) : choisi par le client, couvert par la signature. La mémoire des intentions traitées est le journal de faits, pas la session : un fait produit par une intention porte son identifiant (`produced_by`), et un renvoi, dans n'importe quelle session, est reconnu dans le journal. Même contenu : réponse reconstruite depuis le fait, sans rappel de la soumission et sans seconde entrée. Contenu différent : `protocol.intent_id_reused`. Le contenu se compare sans empreinte stockée : le noyau traduit l'intention reçue en la charge utile qu'elle produirait et la compare à celle du fait lié par `produced_by` (le format des faits n'est pas modifié).
- **Repli de version** (correction de JF) : le corps signé de `auth.response` répète l'offre du `hello` (versions, formats) ; le serveur la compare à celle qu'il a reçue, sinon `auth.offer_mismatch`.
- **Pas d'oracle d'existence** (correction de JF) : pour un personnage qui n'est pas détenteur, le refus est identique que le journal existe ou non (`logbook.author_not_rights_holder` à l'écriture, `logbook.reader_not_rights_holder` à la lecture) ; `logbook.unknown_logbook` n'est plus rendu au joueur.
- **Refus** : seul un refus significatif devient un fait (`2026-11-20-format-des-faits.md`) ; un refus sans conséquence n'est pas inscrit, un renvoi est réexaminé sans risque d'effet double.
- **Préfixe de l'identifiant transmis au noyau** (proposition de Claude, acceptée avec la spécification) : le personnage, pas le compte, pour rester stable si le contrôle change de compte.
- **Inscription des appareils** (réponse de JF) : la commande d'inscription écrit la clé publique dans un fichier lu par le serveur au démarrage ; pas de socket d'administration.
- **Fournisseur cryptographique** (réponse de JF) : `aws-lc-rs`.
- **Défi** : valable 30 s, réglable.
- **Identifiant de compte** (réponse de JF) : opaque, jamais une donnée personnelle, absent de toute vue envoyée au client.
- **Personnage lié à la session** : le client ne désigne jamais de personnage. Le serveur le déduit du compte (fait d'attribution du contrôle) et le met dans l'intention ; le noyau vérifie la concordance (`intent.character_session_mismatch`).
- **Vues** : le client ne reçoit que des messages de `schemas/views/` ; un refus ne porte que son motif (A15). Le client traduit identifiants de message et de motif par un fichier `.po` français (A12).
- **Fait CONTRÔLER** : `character.control.assigned`, chargé à la genèse depuis le monde de référence. Le compte (clés, sessions) reste côté serveur, hors du monde.
- **Hors noyau** : le noyau ne fait aucune cryptographie, ne lit aucune horloge, ne dépend ni de `protocol`, ni de `server`, ni de `client`.

## 3. Dettes assumées

- WebAuthn (`webauthn2021`) et récupération de compte : tests ignorés, visibles dans la suite.
- Certificat auto-signé : remplacé avant toute exposition hors de la machine locale.
- Aucune persistance du monde ni des sessions (l'idempotence suit le journal, qui n'est pas persisté dans le squelette : elle ne survit pas à un redémarrage du serveur) ; seul subsiste le fichier d'inscriptions (clés publiques).
- Un refus sans conséquence n'étant pas un fait, il n'est pas reconnu au renvoi ; le squelette n'a pas d'intention qui produise un refus significatif.

## 4. Conséquences

- Nouveaux crates : `protocol`, `server`, `client`.
- Nouveau dossier `schemas/views/` ; nouveaux schémas de messages sous `schemas/protocol/`.
- Nouveau type de fait `character.control.assigned` (schéma à écrire à l'étape de code, après validation).
- Nouvelle consultation pure du noyau, `intent_status`, à spécifier avant son code ; le motif `protocol.intent_id_reused` est décidé par le serveur, pas par le noyau.
