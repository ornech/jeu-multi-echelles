# Composant : connexion locale sans réglage

- Statut : validée sur ordre de JF du 2026-12-04 (« Je clique sur connecter et c'est déjà configuré » ; moyens laissés à Claude)
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Décisions servies : `docs/decisions/2026-11-20-authentification.md` (acceptée : la clé de la machine locale est créée par le client) ; `docs/decisions/2026-12-24-cle-tiree-de-l-invitation.md` (acceptée : la clé d'un joueur invité vient de son invitation) ; `docs/decisions/2026-11-29-connexion-du-client-godot.md`
- Modifie : `specs/noyau/client-connexion.md` (3.1, 3.2) ; `specs/noyau/serveur-sur-le-monde-de-depart.md` (commande `server run`)
- Source des règles : aucune ; outillage de connexion, aucune règle ni valeur du monde

## 1. Objet

Jouer sur sa propre machine sans manipuler de fichier. Exemple : JF lance le serveur dans un terminal (`server run --local`), puis le client Godot ; la fenêtre ne montre qu'un bouton « Se connecter » ; il clique et voit sa position. Aucune clé à générer, enrôler ni chercher sur le disque.

Hors périmètre : la connexion à un serveur distant (elle garde les options explicites de `client-connexion.md`) ; WebAuthn et le coffre matériel (décision d'authentification, points 1 et 3, phase ultérieure).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| un clic suffit, rien à configurer | ordre de JF du 2026-12-04 |
| la clé de la machine locale est créée par le client et ne le quitte pas | `2026-11-20-authentification.md`, point 1 |
| aucune donnée du monde dans le code : le compte vient de `partie.toml` | `CLAUDE.md` |

## 3. Comportement

### 3.1 Dossier local

Un dossier fixe, `~/.sillage/`, réunit trois fichiers :

| Fichier | Écrit par | Contenu |
| --- | --- | --- |
| `device.key` | le client, une fois | clé privée de l'appareil (droits 600) |
| `device.pub` | le client, avec la clé | clé publique (base64url), donnée publique |
| `cert.der` | le serveur local, à chaque démarrage | certificat à épingler |

### 3.2 Client (agent Rust)

`--key` et `--trust` deviennent facultatifs ; absents, ils valent `~/.sillage/device.key` et `~/.sillage/cert.der`. Quand la clé par défaut n'existe pas, l'agent la crée avec `device.pub`, puis se connecte. Une clé donnée explicitement et absente reste un refus local (`client.key.io`), comme avant.

`--invitation <code>` remplace `--key` pour jouer chez un autre joueur : l'agent calcule la clé à partir du code, sans rien écrire. Le serveur calcule la même et inscrit sa partie publique dès que la liste des utilisateurs change, sans redémarrer ; une nouvelle invitation ferme aussitôt l'ancienne. Deux fenêtres d'une même machine peuvent donc jouer deux joueurs.

### 3.3 Serveur local

`server run --local` :

- `--data` vaut `.` par défaut ; `--enrolments` devient facultatif ;
- écrit le certificat dans `~/.sillage/cert.der` (sauf `--cert-out` donné) ;
- reconnaît l'appareil local : à chaque authentification d'une clé inconnue du fichier d'enrôlement, il lit `~/.sillage/device.pub` ; si c'est la clé présentée, la session prend le **premier compte** de `partie.toml` ;
- refuse de démarrer si `--listen` n'est pas une adresse de bouclage (`server.local_not_loopback`) : le mode local n'est jamais exposé au réseau.

Sans `--local`, `server run` garde son comportement (fichier d'enrôlement obligatoire, certificat à l'emplacement donné).

### 3.4 Fenêtre de connexion Godot

La fenêtre montre le titre et le bouton « Se connecter ». Les champs clé et certificat disparaissent. Les réglages avancés gardent l'adresse du serveur (127.0.0.1:8443 par défaut) et le chemin de l'agent. Le client Godot ne passe `--key` et `--trust` à l'agent que s'ils ont été donnés en arguments de lancement (`-- --key …`). Pour le serveur d'un autre joueur, un seul champ : l'invitation (`docs/decisions/2026-12-24-equipage-de-joueurs.md`). Aucune clé n'est jamais montrée. Le fichier de configuration garde l'adresse, l'agent et l'invitation.

## 4. Invariants

- **CL-I1.** Aucune clé privée ni aucun code d'invitation n'est envoyé par la connexion au jeu. Le serveur n'écrit aucune clé privée ; il garde le code des invitations, dont la clé se calcule.
- **CL-I2.** Le mode local n'écoute que sur une adresse de bouclage.
- **CL-I3.** Une clé donnée explicitement n'est jamais créée à la place de l'utilisateur.
- **CL-I4.** Le serveur n'écrit le certificat qu'une fois son adresse d'écoute obtenue : un second serveur qui ne peut pas écouter laisse en place celui du serveur déjà lancé (défaut constaté le 2026-12-04, corrigé le même jour).

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CL-T01 | 3.2 | Sans `--key` ni clé existante, l'agent crée `device.key` (600) et `device.pub` dans le dossier local, et ne les recrée pas au lancement suivant. | exemple |
| CL-T02 | 3.3 | Un serveur local reconnaît la clé de `device.pub` pour le premier compte de la partie et la session voit sa position ; une autre clé est refusée (`auth.unknown_device`). | exemple |
| CL-T03 | CL-I2 | `server run --local --listen 0.0.0.0:8443` refuse de démarrer avec `server.local_not_loopback`. | négatif |
| CL-T04 | 3.4 | La fenêtre de connexion n'a ni champ clé ni champ certificat ; un clic sur « Se connecter » lance l'agent sans `--key` ni `--trust` et affiche la vue reçue. | exemple |
| CL-T05 | CL-I3 | Avec `--key` explicite absent, l'agent refuse (`client.key.io`) sans rien créer. | négatif |
| CL-T06 | CL-I4 | Un serveur local lancé sur une adresse déjà prise sort en erreur et laisse `cert.der` inchangé. | négatif |

## 6. Cas limites

- `device.pub` absent ou illisible : la clé est inconnue, refus `auth.unknown_device` ; le prochain lancement du client la crée.
- Le dossier local n'existe pas : le client le crée (droits 700).
- La variable `HOME` manque : refus local `client.home_missing` côté client, `server.home_missing` côté serveur.

## 7. Choix techniques (tranchés par Claude, signalés)

- Dossier `~/.sillage/` plutôt qu'un dossier du dépôt : une clé privée n'a rien à faire près de fichiers suivis par git.
- Lecture de `device.pub` à chaque authentification inconnue plutôt qu'au démarrage : l'ordre de lancement du serveur et du client devient indifférent.
- Premier compte de `partie.toml` : la partie de départ n'en a qu'un.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant d'outillage sans source de règle.
