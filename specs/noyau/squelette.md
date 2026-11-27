# Composant : squelette client–serveur–noyau (architecture, vérification)

- Statut : validée par JF le 2026-11-22, après ses corrections (offre répétée dans la preuve, refus identiques, vue sans lieu englobant) ; premier code limité au risque 8 (TLS)
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 (squelette, points 1 à 11) ; `docs/decisions/2026-11-22-transport-et-format-du-protocole.md` (proposée)
- Suite : `specs/noyau/squelette-protocole.md` (messages, déroulé de la connexion, forme canonique, rejeu, vues). Les deux fichiers se lisent ensemble ; la découpe tient au plafond de 3 000 mots.

## 1. Objet

Un aller-retour complet, de bout en bout, sur la tranche verticale : un client en ligne de commande s'authentifie auprès d'un serveur, demande où est son personnage, écrit une entrée dans son journal, la relit, et reçoit un refus traduit. Rien d'autre. Le squelette prouve la frontière (A15), l'authentification (`2026-11-20-authentification.md`) et le chemin d'intention de bout en bout ; il ne prouve ni la charge, ni la persistance.

## 2. Architecture

| Crate | Rôle | Dépend de |
| --- | --- | --- |
| `kernel` (existant) | Moteur déterministe, `no_std` + `alloc`. Aucune cryptographie, aucune horloge, aucune entrée-sortie. | aucun des autres |
| `world` (existant) | Charge le monde de référence, le soumet au noyau (`from_genesis`). | `kernel` |
| `protocol` (nouveau) | Types des messages, version, format, forme canonique, motifs de refus. Aucune entrée-sortie, aucun texte affichable. | `serde`, `serde_json` |
| `server` (nouveau) | WebSocket/TLS, comptes et sessions en mémoire, vérification des preuves, traduction message → intention ou requête, vues, horloge. | `kernel`, `world`, `protocol` |
| `client` (nouveau) | Ligne de commande : clé d'appareil, connexion, signature, affichage traduit par un `.po`. Aucune règle de jeu. | `protocol` seulement |

Contraintes :

- `kernel` ne dépend d'aucun des trois nouveaux crates (vérifié par un test sur les métadonnées du dépôt).
- `client` ne dépend ni de `kernel` ni de `world` : il ne peut donc pas lire un fait brut (A15).
- Les types de `protocol` sont indépendants du format (aucun attribut propre à JSON hors `serde`). Chaque type de message a son schéma dans `schemas/protocol/` ; chaque vue dans `schemas/views/`. Un test valide chaque message produit par le code contre son schéma (même outil que les faits : `jsonschema`, dev-dépendance).
- Le serveur est la seule couche qui connaît à la fois le compte et le noyau. Le compte (clés, sessions, compteurs) reste hors du monde.

## 3. Temps

Le noyau n'a pas d'horloge. Le serveur lit son horloge monotone, calcule les millisecondes du monde au rapport k (`temps-logique-et-ticks.md`, TL-T10 : k = 24, lu en données, jamais constante dans le noyau), en déduit le tick, et le passe à chaque appel du noyau (`submit_intent(tick, …)`, requêtes). Le calcul exact (conversion, arrondi) est celui de la spécification du temps ; le serveur ne l'invente pas. Les tests du serveur injectent une horloge fictive.

## 4. Rattachement du compte au personnage

- Fait `character.control.assigned`, charge `{character, account, reason}`. Genre `world`, émetteur `world-engine`, admis à la genèse (motif `reference_world`). Son schéma de fait (dossier `schemas/facts/`, version 1) est écrit à l'étape de code.
- Chargé à la genèse depuis le monde de référence : colonne optionnelle `controler` (texte opaque, compte) de `data/monde-reference/personnage.json`, produite par le schéma de table généré à partir de l'association CONTRÔLER du MCD ; le compte de test, `compte-test`, contrôle Alma (personnage 3). Le MLD ne contient pas de table JOUEUR (note M2) ; `controler` est donc une colonne de personnage, pas une entité. Le schéma `personnage.schema.json` est regénéré, jamais modifié à la main.
- Le noyau expose une consultation `controlled_character(account) -> Option<character>`. Un compte sans personnage reçoit `auth.no_character` à l'ouverture de session, jamais plus loin.
- Un compte contrôle au plus un personnage à la fois (décision `personnage-unique-et-journal-transmis`). Deux faits d'attribution pour le même compte, ou pour le même personnage, sont rejetés à la genèse (motif propre, à nommer au code).
- L'identifiant de compte est opaque : jamais une donnée personnelle (ni adresse, ni nom réel), et il n'apparaît dans aucune vue ni aucun refus envoyé au client (test S10).
- Le transfert du contrôle (mort, succession) est hors du squelette.

## 5. Inscription d'un appareil

Décision de JF : pas de socket d'administration. La commande locale `server enroll --account <id> --public-key <clé> --enrolments <fichier>` ajoute au fichier une ligne JSON `{"account": …, "public_key": …}` et ne fait rien d'autre ; elle ne lit ni ne modifie le monde. Le serveur lit ce fichier au démarrage (`server run --enrolments <fichier>`) ; une inscription prend donc effet au redémarrage suivant.

- Le fichier ne contient que des clés publiques et des identifiants de compte opaques : aucun secret. C'est la seule trace durable du squelette ; elle ne contredit pas « aucune persistance » du monde, des sessions ni des journaux.
- Au démarrage, le serveur refuse de démarrer si une ligne est mal formée, ou si un compte cité n'a aucun fait d'attribution dans le monde chargé (`auth.unknown_account`, message d'erreur local nommant le numéro de ligne, sans clé). Une même clé pour deux comptes est refusée de la même façon.
- Un fichier absent équivaut à aucune inscription : toute connexion reçoit `auth.unknown_device`.

## 6. Choix de bibliothèques

Versions vérifiées sur crates.io le 2026-11-22 (versions stables les plus récentes). Aucune cryptographie maison.

| Besoin | Bibliothèque | Version | Raison |
| --- | --- | --- | --- |
| Exécution asynchrone | `tokio` | 1.54.1 | Standard de fait ; requis par les deux suivantes. |
| WebSocket | `tokio-tungstenite` | 0.30.0 | Implémentation de rfc6455 au-dessus de tokio, avec adaptation TLS. |
| TLS | `rustls` | 0.23.46 | Pure Rust pour le protocole ; version 1.3 seule imposée (`with_protocol_versions`). La 0.24.0-dev.3 est une préversion : écartée. |
| Adaptateur tokio de TLS | `tokio-rustls` | 0.26.6 | Lien rustls–tokio. |
| Fournisseur cryptographique de rustls | `aws-lc-rs` | 1.19.0 | Fournisseur par défaut de rustls, entretenu. Choix de JF. Compile du C : paquets système en section 6.1. `ring` 0.17.14 (dernière mise à jour 2025-03-11) écarté. |
| Types de certificats | `rustls-pki-types` | 1.16.0 | Lecture PEM, sans crate tiers. |
| Certificat auto-signé | `rcgen` | 0.14.10 | Génère le certificat local en mémoire ; le serveur écrit le PEM public pour que le client l'épingle. |
| Signature | `ed25519-dalek` | 3.0.0 | Ed25519 (rfc8032), bibliothèque de référence de l'écosystème Rust. |
| Aléa de l'appareil et du serveur (clés, défi, session) | `getrandom` 0.4.3, `rand_core` 0.10.1 | | Aléa du système d'exploitation, côté serveur et client uniquement ; jamais dans le noyau. |
| Forme canonique | `serde_json_canonicalizer` | 0.4.1 | Implémente JCS (rfc8785) sur serde. Alternative : `serde_jcs` 0.4.0. Voir risque ci-dessous. |
| Encodage base64 (URL, sans remplissage) | `base64` | 0.23.1 | Clés, signatures, défis. |
| Ligne de commande | `clap` | 4.6.9 | Standard. |
| Fichiers `.po` | `polib` | 0.3.0 | Pur Rust. `gettext-rs` 0.8.0 écarté (liaison C). |

Risque 1 (consigne de JF) : la conformité de la bibliothèque JCS aux vecteurs de test de rfc8785 n'est pas vérifiée. Le crate `protocol` embarque les vecteurs de la RFC (à recopier de la source, statut `a-verifier`) dans un test (P3). Si la bibliothèque échoue, on le signale à JF ; on ne la contourne pas.

Risque 2 (consigne de JF) : accord des versions de `tokio-tungstenite`, `rustls`, `tokio-rustls` et `aws-lc-rs`. Le premier commit de code (risque 8) se limite à les faire compiler ensemble, avec un test de connexion TLS 1.3 locale (certificat auto-signé épinglé, un échange de messages, refus de TLS 1.2 et d'un certificat non épinglé). Aucun autre code. Si les versions ne s'accordent pas, on fige la combinaison compatible et on la consigne ici.

### 6.1 Paquets système pour compiler `aws-lc-rs` (Debian/Ubuntu)

```bash
sudo apt update
sudo apt install build-essential
```

Essai du 2026-11-22 (Ubuntu 22.04, x86_64, gcc 11) : `target` neuf, `PATH` sans `cmake` ni `clang`, `cargo test -p server --test tls` compile `aws-lc-sys` 0.47.0 et passe. `build-essential` suffit ici. `pkg-config` n'a pas été retiré à l'essai (à vérifier). Autres plates-formes non essayées : `cmake` et `clang` peuvent y être demandés (à vérifier). Aucun compilateur Go.

Versions figées (risque 2), accord constaté à la première compilation, épinglées par `=` dans les manifestes : `rustls` 0.23.46, `tokio-rustls` 0.26.6, `tokio-tungstenite` 0.30.0, `tokio` 1.54.1, `aws-lc-rs` 1.19.0 (avec `aws-lc-sys` 0.47.0), `rustls-pki-types` 1.16.0, `rcgen` 0.14.10 (tests).

## 7. Vérification

### 7.1 Tests du crate `protocol` (garanties techniques)

- P1. Aller-retour : chaque type de message, sérialisé puis relu, est égal à lui-même.
- P2. Chaque message produit est conforme à son schéma ; les schémas refusent un champ inconnu.
- P3. Forme canonique : les vecteurs de rfc8785 passent ; deux sérialisations d'un même message avec champs dans un autre ordre donnent les mêmes octets signés.
- P4. La signature d'un message ne vaut pas pour un message dont un seul champ diffère (session, compteur, type, corps : un test par champ).
- P5. Aucun texte affichable : les motifs et identifiants de message sont des chaînes de la grammaire `^[a-z_]+(\.[a-z_]+)+$`.

### 7.2 Tests du crate `server` (sans réseau, horloge fictive)

- S1. Défi : une réponse signée d'une autre clé, d'un autre défi, ou d'une session différente est refusée (`auth.bad_proof`, `auth.bad_challenge`).
- S2. Rejeu : un message rejoué à l'identique, ou avec un compteur inférieur ou égal au dernier accepté, est refusé (`auth.replayed_counter`) et ne produit aucune intention.
- S3. Le même message présenté dans une autre session est refusé.
- S4. Le personnage de l'intention est celui du compte, jamais un champ du client ; un champ `character` fourni par le client est refusé (`protocol.malformed`).
- S5. Version ou format non pris en charge : refus à la négociation, avant tout défi.
- S6. Le tick passé au noyau vient de l'horloge injectée au rapport k lu en données.
- S7. Aucune vue ne contient d'identifiant de fait ni de causalité interne (test sur le JSON produit, comparé à une liste blanche de champs du schéma).
- S8. Le noyau n'est jamais appelé avant la vérification de la preuve (journal d'appels d'un noyau espion).
- S10. Opacité du compte : l'identifiant de compte (et le texte de la clé publique d'un autre appareil) n'apparaît dans aucun message envoyé au client : chaque vue, `intent.result`, `refusal`, `hello.accepted`, `auth.accepted` produits pendant les scénarios sont sérialisés et ne contiennent pas la chaîne `compte-test`. Le schéma de chaque vue n'a aucun champ de compte.
- S11. Identifiant d'intention et idempotence (la mémoire est le journal, pas la session) : (a) l'identifiant est dans l'objet signé, donc modifié il invalide la preuve ; (b) un renvoi de même identifiant et de même contenu **dans une autre session** (après déconnexion et reconnexion) reçoit `accepted` reconstruit depuis le fait existant, sans second fait dans le journal ; (c) même identifiant, contenu différent : `protocol.intent_id_reused`, journal inchangé ; (d) le renvoi consomme un compteur neuf et reste soumis au rejeu ; (e) un refus sans conséquence n'est pas inscrit : le renvoi du même identifiant après un refus est réexaminé, et accepté si le monde a changé entre-temps (journal créé entre les deux) ; (f) le préfixe est le personnage : avec un double de test de `controlled_character` qui fait passer le contrôle du compte A au compte B, le renvoi par B d'un identifiant écrit par A est reconnu (`Same`), pas écrit de nouveau ; (g) deux sessions envoyant le même identifiant en même temps n'écrivent qu'une entrée ; (h) le serveur ne tient aucune table d'intentions.
- S13. Repli de version : une réponse signée dont l'offre (versions, formats) diffère de celle du `hello` reçu est refusée (`auth.offer_mismatch`) ; une offre identique passe.
- S12. Fichier d'inscriptions : ligne mal formée, compte inconnu du monde, clé en double refusés au démarrage ; fichier absent accepté.
- S9. Dettes visibles, tests `#[ignore]` : WebAuthn (`webauthn2021`) ; récupération de compte après perte de l'appareil. Leur raison d'être est citée dans l'attribut `ignore`.

### 7.3 Test de bout en bout (point 11)

Un test d'intégration du crate `server` (cible `end_to_end`) lance le serveur de la tranche verticale sur un port libre de 127.0.0.1, dans un dossier temporaire, puis exécute le vrai client (binaire compilé) dans l'ordre :

1. génération de la clé d'appareil ; inscription par `server enroll` dans un fichier ; démarrage du serveur sur ce fichier ;
2. connexion (négociation, défi-réponse) ;
3. « où suis-je » : la vue cite le lieu 2, dans lequel se trouve le personnage 3 (Alma) ;
4. écriture : `logbook.entry.add` sur le journal 6, catégorie `navigation`, affirmation `vessel.departure.occurred`, paramètres `vessel` = 5, `base` = « B1 » : acceptée ;
5. lecture du journal : la vue contient exactement l'entrée écrite, sans identifiant de fait ;
6. refus : écriture sur le journal 999 (inexistant) : refusé avec le motif `logbook.author_not_rights_holder`, identique à celui d'un journal existant dont Alma n'est pas détentrice (aucun oracle d'existence), affiché en français par le `.po` (« Vous n'êtes pas détenteur de ce journal. ») ;
7. un rejeu volontaire de la trame exacte de l'étape 4 est refusé avec `auth.replayed_counter` ;
8. idempotence entre sessions : le client se déconnecte, se reconnecte (nouvelle session, nouveau défi), puis renvoie l'intention de l'étape 4 (même identifiant, même contenu) ; il reçoit `accepted` et la lecture du journal montre toujours une seule entrée, aucun second fait n'ayant été écrit ;
9. dans cette nouvelle session, le même identifiant avec un contenu différent : refus `protocol.intent_id_reused`, journal inchangé ;
10. refus sans conséquence réexaminé : l'écriture de l'étape 6, renvoyée avec le même identifiant sans changement du monde, est refusée pour le même motif ; le journal des faits ne contient aucun fait de refus.

Le test échoue si le client affiche un identifiant brut à la place du texte traduit, si un identifiant de fait apparaît dans une sortie, ou si `compte-test` apparaît dans une sortie du client ou dans un message reçu (S10). Texte français du refus de l'étape 6, décidé par JF : « Vous n'êtes pas détenteur de ce journal. ».

### 7.4 Règles Gherkin

Deux règles proposées, en `@wip`, dans `crates/kernel/tests/features/lecture_et_position.feature` : lecture du journal (réécriture proposée de la règle 4 de `journal_de_bord.feature`, qui reste inchangée) et « où suis-je ». Elles ne passent en bloquantes qu'après validation de JF.

### 7.5 Mutations prévues

À confirmer avec les outils de mutation de la phase 1 ; chacune doit faire échouer au moins un test :

- M1. Accepter un compteur égal au dernier. M2. Ne pas inclure la session dans la forme signée. M3. Ne pas inclure le compteur. M4. Ne pas vérifier la signature (accepter toujours). M5. Prendre le personnage dans le message du client. M6. Passer le tick de l'horloge réelle sans le rapport k (k = 1). M7. Laisser l'identifiant de fait dans la vue du journal. M8. Laisser passer un refus sans motif traduit (afficher l'identifiant). M9. Négocier une version non prise en charge. M10. Soumettre l'intention au noyau avant la vérification de la preuve. M11. Traiter un renvoi identique comme une nouvelle intention (seconde entrée écrite). M12. Accepter un identifiant déjà vu avec un contenu différent. M13. Exclure `intent_id` de l'objet signé. M14. Préfixer l'identifiant passé au noyau par le compte au lieu du personnage (S11 f échoue). M17. Limiter la mémoire d'idempotence à la session (table du serveur au lieu du journal) : l'étape 8 du test de bout en bout et S11 b doivent échouer. M18. Inscrire un fait pour un refus sans conséquence (S11 e et l'étape 10 échouent). M19. Séparer la consultation et la soumission sans verrou commun (S11 g échoue). M20. Ne pas comparer l'offre répétée à celle du `hello` (S13 échoue). M21. Rendre un motif distinct pour un journal inexistant (le test du noyau et l'étape 6 échouent). M15. Mettre l'identifiant de compte dans une vue ou un refus. M16. Accepter au démarrage un compte absent du monde.

## 8. Commandes pour voir tourner le squelette (après le code)

À copier-coller depuis la racine du dépôt, dans deux terminaux .

Terminal 1 (préparation, puis serveur) :

```bash
export PATH=$HOME/.cargo/bin:$PATH
export DEMO=$(mktemp -d)
echo "$DEMO"
cargo build -p server -p client
./target/debug/client keygen --out "$DEMO/device.key"          # affiche la clé publique
./target/debug/server enroll --enrolments "$DEMO/enrolments.jsonl" --account compte-test --public-key <clé affichée>
./target/debug/server run --data . --from-files --listen 127.0.0.1:8443 \
  --enrolments "$DEMO/enrolments.jsonl" --cert-out "$DEMO/cert.pem"
```

Terminal 2 (client ; remplacer le dossier par celui affiché par `echo "$DEMO"`) :

```bash
export DEMO=/tmp/tmp.XXXXXXXXXX
C="./target/debug/client --server wss://localhost:8443 --trust $DEMO/cert.pem --key $DEMO/device.key --locale locale/fr.po"
$C where
$C logbook-add --id e1 --logbook 6 --category navigation --claim vessel.departure.occurred --param vessel=5 --param base=B1
$C logbook-add --id e1 --logbook 6 --category navigation --claim vessel.departure.occurred --param vessel=5 --param base=B1   # nouvelle session : même réponse, pas de seconde entrée
$C logbook-read                                                                                                              # une seule entrée
$C logbook-add --id e1 --logbook 6 --category navigation --claim vessel.arrival.occurred --param vessel=5 --param base=B1    # même identifiant, autre contenu : refus protocol.intent_id_reused, traduit
$C logbook-add --id e2 --logbook 999 --category navigation --claim vessel.departure.occurred --param vessel=5 --param base=B1 # refus traduit
```

Chaque invocation ouvre sa propre session : le second `--id e1` est un renvoi dans une nouvelle session. `--id` est facultatif (idempotence).

## 9. Hors périmètre

Persistance ; plusieurs personnages ; plusieurs clients au-delà du test ; WebAuthn ; récupération ; limitation de débit ; transfert du contrôle ; client graphique ; certificat public ; compression ; reprise de session.

## 10. Décisions de JF (2026-11-22)

Intégrées : inscription par fichier (section 5) ; `aws-lc-rs` et paquets (6.1) ; offre répétée (S13) ; refus identiques ; compte opaque, colonne `controler` (S10) ; identifiant d'intention signé, mémoire = journal de faits ; défi de 30 s ; transport « acceptée ».

Décisions du 2026-11-22 (suite), mutations M22 à M25 : `squelette-protocole.md` §8 à §10.

Restant : le premier commit de code est limité au risque 8 (TLS) ; les autres risques (section 6) se vérifient aux commits suivants.
