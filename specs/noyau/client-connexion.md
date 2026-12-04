# Composant : connexion du client Godot au serveur par un agent de vues

- Statut : validée par Claude sur délégation de JF le 2026-11-29 (choix de JF du 2026-11-29 : processus Rust local)
- Modifiée par : `specs/noyau/connexion-locale.md` (2026-12-04 : clé et certificat locaux par défaut, `server run --local`) ; `specs/noyau/bord-du-vaisseau.md` (2026-12-04 : après la connexion, la vue du bord, sans liste de vues ; les vues `position`, `logbook` et `vessel` s'ouvrent sur les écrans de la passerelle ; plus de mode `--examples` ; CX-T08 remplacé par BV-T10)
- Date : 2026-11-29
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3 et C4), hors porte G2
- Origine : demande de JF du 2026-11-29 ; `docs/decisions/2026-11-29-connexion-du-client-godot.md`
- Suppose : `specs/noyau/client-panneaux.md`, `specs/noyau/client-commandes.md`, `specs/noyau/squelette-protocole.md` (sections 6 et 11)

## 1. Objet

Le client Godot montre les vues existantes, `position`, `logbook` et `vessel` (cette dernière : `specs/noyau/vue-du-vaisseau.md`), non plus seulement par des fichiers d'exemple, mais par une session au serveur. Il ne détient pas la clé et n'ouvre pas la session : il lance l'**agent de vues**, binaire du crate `client`, qui ouvre la session, envoie la requête de la vue demandée et écrit la réponse du serveur sur sa sortie standard. Le client Godot lit cette réponse et l'affiche par la zone d'écran et les panneaux existants, inchangés.

Hors périmètre : actualisation automatique, agent durable, autres vues, intentions émises par l'écran (écriture), installation de l'agent, export navigateur.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) |
| --- | --- | --- |
| A15 le client ne reçoit que des croyances | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-frontiere-client.md` |
| A12 internationalisation | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | arguments du client Godot | `--agent`, `--key`, `--trust`, `--server` (facultatif), `--logbook` (facultatif), après `--` |
| entrée | ligne de l'agent | un objet JSON : une vue, ou un refus avec son motif |
| sortie | écran | la liste des vues et la zone d'écran |
| sortie | texte | les identifiants de `client/locale/fr.po` |

### 3.1 Agent de vues

La commande est ajoutée au client Rust (`specs/noyau/client-commandes.md`) :

```
client --key <clé> view <position|logbook|vessel> --server <hôte:port> --trust <certificat DER> [--logbook N]
```

L'agent reprend la session des autres commandes, sans en changer le code : chargement de la clé, certificat épinglé, TLS 1.3, WebSocket, `hello`, preuve signée, requête de la vue, réponse. Il écrit ensuite sur sa sortie standard **exactement une ligne** et se termine.

| Cas | Ligne écrite | Code de sortie |
| --- | --- | --- |
| réponse du serveur | le message du protocole tel que le serveur l'a donné, sérialisé une fois : `{"type":"view",…}` ou `{"type":"refusal","request":…,"reason":"…"}` | 0 |
| échec local (clé, certificat, connexion, réponse inattendue) | `{"type":"refusal","reason":"<identifiant>","params":{…}}`, `params` omis sans paramètre | non nul |
| arguments invalides | la ligne ci-dessus avec `client.feed_configure` | non nul |

Aucune autre écriture sur la sortie standard ; le détail réservé au développement va sur la sortie d'erreur, que le client Godot ne lit pas. Les identifiants des échecs locaux sont ceux du client déjà traduits : `client.key.io`, `client.key.malformed`, `client.key.permissions_too_open`, `client.certificate_unreadable`, `client.connection_failed`, `client.unexpected_reply`.

### 3.2 Lancement du client Godot

`godot --path client` sans argument ouvre le formulaire de connexion. Il demande l’adresse du serveur, le chemin de l’agent, le fichier de clé d’appareil et le certificat DER. Le bouton lance `position` via l’agent. En cas de succès, le formulaire disparaît, la liste des vues apparaît et la vue `position` du personnage authentifié s’ouvre automatiquement ; les champs sont mémorisés dans `client/connection.local.cfg`. Les refus s’affichent dans le formulaire. L'option `-- --examples` ouvre les fichiers d'exemple (PN, section 3.4). Les paramètres peuvent aussi être transmis à l’ouverture :

```
godot --path client -- --agent <chemin> --key <fichier> --trust <DER> [--server <hôte:port>] [--logbook N]
```

Avec les paramètres de connexion, le client ouvre aussi automatiquement `position` après authentification. La liste offre ensuite trois entrées, `client.view.position`, `client.view.logbook` et `client.view.vessel`, dans cet ordre. Choisir une entrée lance `<agent> --key <clé> view <nom> --trust <DER> [--server …] [--logbook …]`, attend la fin du processus, lit sa sortie standard et affiche la ligne par la zone d'écran.

Avec `--agent` mais sans `--key` ou sans `--trust`, la zone affiche `client.feed_configure` et aucun lancement n'a lieu.

### 3.3 Refus et erreurs

Un refus remplace le contenu de la zone : jamais de reste de la vue précédente (PN, section 3.2).

| Cas | Affichage |
| --- | --- |
| `{"type":"view",…}` | la vue, par le panneau de son nom ; une vue non conforme à son schéma est refusée par la zone (`panel.error.invalid_view`) |
| `{"type":"refusal","reason":R,"params":P}` | le texte de `R`, `P` fourni ; un identifiant sans traduction s'affiche tel quel, avec un avertissement (PN, section 3.3) |
| lancement impossible, code non nul sans ligne, plusieurs lignes | `client.feed_failed` |
| sortie qui n'est pas un objet JSON, ou d'un `type` autre que `view` ou `refusal` | `client.feed_unreadable` |

Les motifs du serveur que ces vues peuvent recevoir sont dans `client/locale/fr.po` avec la traduction de `locale/fr.po` (PN-I5) : `auth.unknown_device`, `auth.offer_mismatch`, `auth.replayed_counter`, `auth.bad_proof`, `auth.no_character`, `protocol.malformed`, `protocol.unsupported_version`, `protocol.unsupported_format`, `character.unknown`, `logbook.reader_not_rights_holder`, `entity.unnamed`, `place.unnamed`, `vessel.not_aboard`, `vessel.incomplete`, plus les identifiants locaux de la section 3.1.

## 4. Invariants

- `CX-I1` La clé et la signature restent dans l'agent : aucun GDScript ne lit la clé, ne signe ni ne sérialise un message du protocole.
- `CX-I2` Le client Godot n'affiche que ce que la ligne porte et ce que le catalogue traduit : aucune règle du jeu, aucune valeur du monde.
- `CX-I3` Aucune chaîne affichable hors de `client/locale/`.
- `CX-I4` La vue affichée est celle que le serveur a donnée : le client n'ajoute, ne retire ni ne corrige aucun champ.
- `CX-I5` Un refus ou une erreur ne laisse aucune part de la vue précédente.

## 5. Critères d'acceptation

Tests Rust dans `crates/client/tests/`, tests Godot dans `client/tests/` (lancés par `tools/verifier.sh`), agent factice en script pour les tests Godot.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `CX-T01` | section 3.1 | Contre un serveur en mémoire, `view position` écrit une seule ligne, un objet JSON de type `view` égal à la vue du serveur, et sort avec 0. | exemple |
| `CX-T02` | section 3.1 | Un appareil non enrôlé fait écrire une ligne de refus portant `auth.unknown_device`, sans autre ligne. | négatif |
| `CX-T03` | section 3.1 | Une clé illisible fait écrire une ligne de refus `client.key.io` avec son paramètre, et sort avec un code non nul. | négatif |
| `CX-T04` | section 3.2 | Avec un agent factice, choisir une entrée affiche le panneau attendu et ses phrases. | exemple |
| `CX-T05` | section 3.3, `CX-I5` | Chaque cas d'erreur (agent absent, sortie illisible, code non nul, refus du serveur) affiche son message traduit et rien de la vue précédente. | négatif |
| `CX-T06` | `CX-I3` | Toute clé nouvelle des deux vues et des erreurs est traduite ; aucun identifiant affichable n'est écrit dans un GDScript. | propriété |
| `CX-T07` | `CX-I1` | Aucun GDScript du client ne contient de signature, de clé ni de construction de message du protocole. | propriété |
| `CX-T08` | section 3.2 | Après une connexion réussie par formulaire, la liste des vues apparaît et la vue `position` du personnage authentifié est affichée sans second choix du joueur. | exemple |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| journal vide | la vue est affichée, phrase `view.logbook.empty` |
| serveur injoignable | ligne de refus `client.connection_failed` avec son paramètre, affichée |
| agent qui écrit plusieurs lignes | `client.feed_failed` |
| vue demandée inconnue du registre | `panel.error.unknown_view` |
| `--logbook N` absent | le serveur emploie le journal détenu par le personnage |

## 7. Choix techniques (tranchés par Claude, signalés)

- Un processus par vue, lancé à la sélection et attendu : **provisoire** (CG4). Il bloque l'interface le temps de la session ; le remplacement (agent durable, requêtes par lignes, lecture sur un fil) est le phénomène qui l'efface.
- `OS.execute(path, args, output, true)` plutôt que `OS.execute_with_pipe` : la lecture d'un tube vide bloque le fil principal (constaté en essai le 2026-11-29).
- La ligne est un message du protocole, pas un format propre à l'agent : le client Godot contrôle la vue avec les mêmes panneaux que les fichiers d'exemple, et le protocole n'a qu'un écrivain.
- L'agent emploie la forme de refus du protocole pour ses échecs locaux (`client.feed_configure` compris) : une seule forme à lire, un seul contrôle de conformité.
- Les identifiants locaux sont écrits dans la ligne avec leurs paramètres ; le client Godot les rend par `Texts.text`, jamais à la main.
- Termes à ajouter au glossaire avant le code : agent de vues (`ViewAgent`).

## 8. Questions ouvertes

- Q1 : l'affichage du paramètre `detail` de `client.connection_failed` est le texte brut de rustls, en anglais ; dette déjà consignée pour le client Rust, à régler avec les messages du vrai client.
- Q2 : l'actualisation automatique et l'agent durable n'ont pas de spécification ; ils viendront avec la première vue qui doit changer seule.
- Q3 : l'installation de l'agent auprès du client (chemin, distribution) n'est pas décrite ; les tests passent un chemin explicite.

## 9. Sources

Aucune : composant technique.
