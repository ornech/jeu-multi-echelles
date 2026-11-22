# Composant : squelette client–serveur–noyau (architecture, vérification)

- Statut : proposée, à valider par JF (aucun code avant validation)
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
- Chargé à la genèse depuis le monde de référence : nouvelle colonne optionnelle `id_compte` (texte opaque) de `data/monde-reference/personnage.json` ; le compte de test, `compte-test`, contrôle Alma (personnage 3). Le MLD ne contient pas de table JOUEUR (note M2) ; `id_compte` est donc une colonne de personnage, pas une entité. Le schéma de table `personnage.schema.json` est regénéré, jamais modifié à la main.
- Le noyau expose une consultation `controlled_character(account) -> Option<character>`. Un compte sans personnage reçoit `auth.no_character` à l'ouverture de session, jamais plus loin.
- Un compte contrôle au plus un personnage à la fois (décision `personnage-unique-et-journal-transmis`). Deux faits d'attribution pour le même compte, ou pour le même personnage, sont rejetés à la genèse (motif propre, à nommer au code).
- Le transfert du contrôle (mort, succession) est hors du squelette.

## 5. Inscription d'un appareil

Commande locale du serveur, sans réseau : `server enroll --account <id> --public-key <clé>`. Sans persistance, le serveur en marche détient les clés en mémoire ; la commande lui parle donc par une socket Unix (`--control-socket`, droits 0600, dans un dossier appartenant à l'utilisateur). La commande enregistre la clé publique pour le compte et rien d'autre. Le compte doit exister dans le monde chargé (un fait d'attribution le cite) ; sinon refus `auth.unknown_account` (localement, sur la sortie d'erreur de la commande).

Question 1 pour JF : une alternative sans socket est un fichier d'inscriptions lu au démarrage (le serveur n'est pas modifié en marche, mais une inscription exige un redémarrage et un fichier de clés publiques à garder). Proposition retenue : la socket, car elle ne crée aucun fichier de comptes et reste cohérente avec « aucune persistance ».

## 6. Choix de bibliothèques

Versions vérifiées sur crates.io le 2026-11-22 (versions stables les plus récentes). Aucune cryptographie maison.

| Besoin | Bibliothèque | Version | Raison |
| --- | --- | --- | --- |
| Exécution asynchrone | `tokio` | 1.54.1 | Standard de fait ; requis par les deux suivantes. |
| WebSocket | `tokio-tungstenite` | 0.30.0 | Implémentation de rfc6455 au-dessus de tokio, avec adaptation TLS. |
| TLS | `rustls` | 0.23.46 | Pure Rust pour le protocole ; version 1.3 seule imposée (`with_protocol_versions`). La 0.24.0-dev.3 est une préversion : écartée. |
| Adaptateur tokio de TLS | `tokio-rustls` | 0.26.6 | Lien rustls–tokio. |
| Fournisseur cryptographique de rustls | `aws-lc-rs` | 1.19.0 | Fournisseur par défaut de rustls, entretenu. Compile du C : outils de compilation à confirmer sur la machine de JF (question 2). `ring` 0.17.14 (dernière mise à jour 2025-03-11) écarté. |
| Types de certificats | `rustls-pki-types` | 1.16.0 | Lecture PEM, sans crate tiers. |
| Certificat auto-signé | `rcgen` | 0.14.10 | Génère le certificat local en mémoire ; le serveur écrit le PEM public pour que le client l'épingle. |
| Signature | `ed25519-dalek` | 3.0.0 | Ed25519 (rfc8032), bibliothèque de référence de l'écosystème Rust. |
| Aléa de l'appareil et du serveur (clés, défi, session) | `getrandom` 0.4.3, `rand_core` 0.10.1 | | Aléa du système d'exploitation, côté serveur et client uniquement ; jamais dans le noyau. |
| Forme canonique | `serde_json_canonicalizer` | 0.4.1 | Implémente JCS (rfc8785) sur serde. Alternative : `serde_jcs` 0.4.0. Voir risque ci-dessous. |
| Encodage base64 (URL, sans remplissage) | `base64` | 0.23.1 | Clés, signatures, défis. |
| Ligne de commande | `clap` | 4.6.9 | Standard. |
| Fichiers `.po` | `polib` | 0.3.0 | Pur Rust. `gettext-rs` 0.8.0 écarté (liaison C). |

Risque 1 : la conformité d'une bibliothèque JCS aux vecteurs de test de rfc8785 n'est pas vérifiée. Le crate `protocol` embarque donc les vecteurs de l'annexe de la RFC (à recopier de la source, statut `a-verifier`) comme tests ; si la bibliothèque échoue, on la change, on n'adapte pas la RFC.

Risque 2 : `tokio-tungstenite` 0.30.0 et `rustls` 0.23.46 s'accordent-ils sur les mêmes versions de `tokio-rustls` ? À vérifier à la première compilation ; sinon on fige la combinaison compatible.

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
- S9. Dettes visibles, tests `#[ignore]` : WebAuthn (`webauthn2021`) ; récupération de compte après perte de l'appareil. Leur raison d'être est citée dans l'attribut `ignore`.

### 7.3 Test de bout en bout (point 11)

Un test d'intégration du crate `server` (cible `end_to_end`) lance le serveur de la tranche verticale sur un port libre de 127.0.0.1, dans un dossier temporaire, puis exécute le vrai client (binaire compilé) dans l'ordre :

1. génération de la clé d'appareil ; inscription par `server enroll` pour `compte-test` ;
2. connexion (négociation, défi-réponse) ;
3. « où suis-je » : la vue cite le lieu 2, dans lequel se trouve le personnage 3 (Alma) ;
4. écriture : `logbook.entry.add` sur le journal 6, catégorie `navigation`, affirmation `vessel.departure.occurred`, paramètres `vessel` = 5, `base` = « B1 » : acceptée ;
5. lecture du journal : la vue contient exactement l'entrée écrite, sans identifiant de fait ;
6. refus : écriture sur le journal 999 (inexistant) : refusé avec le motif `logbook.unknown_logbook`, affiché en français par le `.po` (« Ce journal n'existe pas. », texte à valider) ;
7. un rejeu volontaire du message de l'étape 4 est refusé avec `auth.replayed_counter`.

Le test échoue si le client affiche un identifiant brut à la place du texte traduit, ou si un identifiant de fait apparaît dans une sortie.

### 7.4 Règles Gherkin

Deux règles proposées, en `@wip`, dans `crates/kernel/tests/features/lecture_et_position.feature` : lecture du journal (réécriture proposée de la règle 4 de `journal_de_bord.feature`, qui reste inchangée) et « où suis-je ». Elles ne passent en bloquantes qu'après validation de JF.

### 7.5 Mutations prévues

À confirmer avec les outils de mutation de la phase 1 ; chacune doit faire échouer au moins un test :

- M1. Accepter un compteur égal au dernier. M2. Ne pas inclure la session dans la forme signée. M3. Ne pas inclure le compteur. M4. Ne pas vérifier la signature (accepter toujours). M5. Prendre le personnage dans le message du client. M6. Passer le tick de l'horloge réelle sans le rapport k (k = 1). M7. Laisser l'identifiant de fait dans la vue du journal. M8. Laisser passer un refus sans motif traduit (afficher l'identifiant). M9. Négocier une version non prise en charge. M10. Soumettre l'intention au noyau avant la vérification de la preuve.

## 8. Commandes pour voir tourner le squelette (après le code)

À copier-coller depuis la racine du dépôt, dans deux terminaux. Ces commandes seront exactes une fois le code écrit ; elles sont figées ici pour qu'elles fassent partie de ce que JF valide.

Terminal 1 (serveur) :

```bash
export PATH=$HOME/.cargo/bin:$PATH
export DEMO=$(mktemp -d)
echo "$DEMO"
cargo build -p server -p client
./target/debug/server run --data . --listen 127.0.0.1:8443 \
  --control-socket "$DEMO/control.sock" --cert-out "$DEMO/cert.pem"
```

Terminal 2 (client ; remplacer le dossier par celui affiché par `echo "$DEMO"`) :

```bash
export DEMO=/tmp/tmp.XXXXXXXXXX
C="./target/debug/client --server wss://localhost:8443 --trust $DEMO/cert.pem --key $DEMO/device.key --locale locale/fr.po"
./target/debug/client keygen --out "$DEMO/device.key"          # affiche la clé publique
./target/debug/server enroll --control-socket "$DEMO/control.sock" --account compte-test --public-key <clé affichée>
$C where
$C logbook-add --logbook 6 --category navigation --claim vessel.departure.occurred --param vessel=5 --param base=B1
$C logbook-read
$C logbook-add --logbook 999 --category navigation --claim vessel.departure.occurred --param vessel=5 --param base=B1   # refus traduit
```

## 9. Hors périmètre

Persistance ; plusieurs personnages ; plusieurs clients simultanés au-delà de ce que le test exige ; WebAuthn ; récupération ; limitation de débit ; transfert du contrôle ; client graphique ; certificat de confiance publique ; compression ; reprise de session après coupure.

## 10. Questions pour JF

1. Inscription par socket Unix (proposé) ou par fichier lu au démarrage (section 5) ?
2. `aws-lc-rs` compile du C : acceptable, ou préférer `ring` malgré son entretien plus lent (section 6) ?
3. Le texte français du refus de l'étape 6 : « Ce journal n'existe pas. » ?
4. Le compte de test s'appelle `compte-test` et figure dans les données du monde de référence : acceptable (le compte lui-même, avec ses clés, n'y est pas) ?
