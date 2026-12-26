# Composant : serveur sur le monde de départ

- Statut : validée par JF le 2026-12-03 (« je valide », avec le fichier `partie.toml` et la lecture depuis les fichiers seuls)
- Modifiée par : `specs/noyau/connexion-locale.md` (2026-12-04 : clé et certificat locaux par défaut, `server run --local`) ; réponse de JF du 2026-12-04 (« en attente près de Kourou » : situation du vaisseau choisie par compte, pour que le radar du compte de test soit allumé dès la connexion) ; réponse de JF du 2026-12-05 (« Personnage commandant » : métier facultatif par compte) ; demande de JF du 2026-12-26 (rejoindre une partie déjà commencée : section 8)
- Date : 2026-12-03
- Porte visée : G3
- Origine : `specs/noyau/genese-du-monde-de-depart.md` (validée par JF le 2026-12-03, section 6 et réponse Q4 : « le serveur démarre sur le monde de départ dès le premier palier ») ; `docs/decisions/2026-12-03-etat-zero-du-monde.md` (acceptée, point 4) ; réponses de JF du 2026-12-03 (personnage tiré à un lieu, compte de test à Kourou)
- Suppose : `specs/noyau/squelette.md`, `specs/noyau/genese-du-monde-de-depart.md`, `specs/noyau/hasard-a-compteur.md`

## 1. Objet

Faire démarrer le serveur (`server run`) sur le monde de départ au lieu du monde de référence, et donner à chaque compte inscrit un personnage de ce monde. C'est la condition d'ouverture de l'étape « le monde vivant, vu par le joueur » (`docs/feuille-de-route.md`) : un joueur à bord, dans un monde peuplé.

Hors périmètre : l'avance du monde par le serveur (brique 1 de l'étape suivante) ; la conservation du FactLog entre deux démarrages (le temps du monde s'arrête avec le serveur, `2026-12-03-perception-et-radar.md`) ; le monde de départ lu depuis la base de données ; le choix du personnage par le joueur ; la migration des tests du monde de référence.

## 2. Ce qui change au démarrage

```
data/catalogue/ + data/monde-depart/*.toml + partie.toml
        ──► starting_world : lignes des tables, dont `personnage.controler`
        ──► world::load_zero_state(région, sources) ──► noyau (définitions, point de contrôle du tick 0)
        ──► inscriptions : chaque compte doit contrôler un personnage (contrôle inchangé)
```

1. **Monde chargé.** `server run` charge le monde de départ par `world::load_zero_state`, avec la racine de hasard de `partie.toml`. Le monde de référence n'est plus chargé par le serveur ; il reste le jeu d'essai des tests (`genese-du-monde-de-depart.md`, section 6).
2. **Origine des données.** Le monde de départ est lu depuis les fichiers. L'option `--pg-config` (lecture du monde de référence en base) est refusée par `server run` avec le motif `world.database_not_supported` ; l'option `--from-files` devient sans objet et est retirée. *Provisoire* : remplacé par la lecture en base quand le monde de départ y sera stocké.
3. **Paramètres de temps.** `k` et la durée du tick de région restent lus dans `data/monde-reference/parametres/temps.json`. *Provisoire* : remplacé par un fichier de paramètres du monde de départ à la migration du monde de référence.
4. **Contrôle des inscriptions** : inchangé (un compte inscrit qui ne contrôle aucun personnage fait refuser le démarrage, `auth.unknown_account`).

## 3. Le fichier de la partie

Nouveau fichier `data/monde-depart/partie.toml`, lu par `starting_world` :

```toml
racine = 1                       # racine de hasard de la genèse

[[compte]]
compte = "compte-test"           # identifiant opaque du compte
etablissement = "Station capitale de Kourou"
situation = "en_attente"         # "a_quai" ou "en_attente"
metier = "commandant"            # facultatif
```

- `racine` : entier positif. La même racine et les mêmes fichiers redonnent le même monde et les mêmes personnages contrôlés (GE-T01).
- `compte` : identifiant de compte, non vide, unique dans le fichier. Il n'est jamais envoyé à un client, sauf celui d'un utilisateur de la page du serveur : c'est le nom que porte son personnage (section 8).
- `etablissement` : nom d'un établissement de `lieux.toml`.
- `situation` : `a_quai` (vaisseau amarré à l'établissement) ou `en_attente` (vaisseau en attente près de lui, non amarré). Le compte de test est `en_attente` : à quai, le radar est éteint (`radar-de-bord.md`, RB5) ; en attente, il fonctionne (réponse de JF du 2026-12-04).
- `metier` (facultatif) : métier du personnage contrôlé, non vide. Le compte de test a le métier qui commande (`data/catalogue/metier_qui_commande.json`), pour que ses ordres à l'équipage soient reçus (`marche-de-l-equipage.md` ; réponse de JF du 2026-12-05 : « Personnage commandant »).
- Statut des valeurs : DÉCISION DE CONCEPTION (réponses de JF du 2026-12-03) ; `compte-test` est une donnée d'essai.

## 4. Attribution d'un personnage à un compte

Pour chaque compte, dans l'ordre du fichier :

1. Les candidats sont les membres d'équipage des vaisseaux à l'établissement nommé, dans la situation du compte (**à quai** ou **en attente**), du métier du compte s'il en nomme un, sans compte déjà attribué, rangés par identifiant de personnage.
2. Un candidat est tiré par le hasard à compteur : racine de `partie.toml`, type de tirage `compte`, rang du compte dans le fichier.
3. La ligne `personnage` du candidat reçoit le compte dans sa colonne `controler`, celle que le monde de référence emploie déjà.

L'attribution ne crée ni ne retire aucun habitant : les totaux de la genèse (300 000 habitants, 25 000 personnages, effectifs d'équipage) restent inchangés.

**Dans le noyau.** L'état zéro admet l'attribution du contrôle d'un personnage (même description que le fait `character.control.assigned`), après le personnage qu'elle cite. Le noyau la contrôle comme ce fait : personnage existant, un seul compte par personnage, un seul personnage par compte. Aucun fait n'est inscrit (`2026-12-03-etat-zero-du-monde.md`, point 1).

## 5. Refus

Chaque refus arrête le chargement avant toute écoute réseau ; il porte un motif stable et nomme la donnée fautive.

| Cas | Motif |
| --- | --- |
| `partie.toml` absent, illisible, de champ inconnu ou de situation inconnue | `genesis.game_file_malformed` |
| racine absente ou non entière positive | `genesis.game_file_malformed` |
| compte vide ou présent deux fois | `genesis.duplicate_account` |
| établissement inconnu | `genesis.unknown_place` |
| aucun candidat restant à cet établissement dans cette situation | `genesis.no_character_available` |
| `--pg-config` donné à `server run` | `world.database_not_supported` |

## 6. Garanties à traduire en tests et scénarios

| Repère | Garantie |
| --- | --- |
| SM-T01 | Le serveur démarre sur le monde de départ : le FactLog contient les faits de définition puis un seul `region.checkpointed`, et le compte de test contrôle un personnage. |
| SM-T02 | Le personnage du compte de test est membre d'équipage d'un vaisseau en attente près de la Station capitale de Kourou ; un compte `a_quai` reçoit un membre d'équipage d'un vaisseau à quai. |
| SM-T03 | Même fichiers et même racine : même personnage attribué et même empreinte au tick 0 ; deux comptes au même établissement reçoivent deux personnages distincts. |
| SM-T04 | L'attribution ne change aucun total de la genèse (GE-T03 et GE-T05 restent vrais). |
| SM-T05 | Chaque cas de la section 5 refuse le chargement avec son motif ; le serveur n'écoute pas. |
| SM-T06 | Le noyau refuse dans l'état zéro une attribution à un personnage inexistant, deux comptes pour un personnage, deux personnages pour un compte. |
| SM-T07 | Un client connecté avec le compte de test obtient sa position (requête existante) : le lieu intérieur de son vaisseau. |

Les scénarios suivront la validation de la présente spécification ; SM-T05 (option du serveur) et SM-T06 sont des garanties techniques, testées en Rust.

## 7. Choix confirmés par JF le 2026-12-03

- La racine et les comptes vont dans un fichier du monde de départ plutôt qu'en option du serveur : un redémarrage ne peut pas oublier la racine.
- Seuls les vaisseaux à quai fournissent des candidats, pour que le joueur commence à quai. Modifié par JF le 2026-12-04 : la situation (`a_quai` ou `en_attente`) est donnée par compte ; le compte de test commence en attente près de Kourou.
- Le monde de départ n'est pas lu en base à ce palier.

## 8. Un joueur rejoint une partie en cours

Ajouter un utilisateur suffit : il entre dans la partie en cours, sans nouvelle partie ni redémarrage (demande de JF du 2026-12-26). Le serveur compare, à chaque tick de région, la liste des utilisateurs au monde, et fait entrer ceux qui n'y contrôlent aucun personnage. Un serveur arrêté le fait au lancement suivant.

1. **Ce qu'il reçoit** : ce que l'état zéro lui aurait donné s'il avait été là au début, c'est-à-dire le vaisseau choisi, son équipage, son personnage, son compte, son Logbook et ses objets.
2. **Personne ne perd rien** : ce sont des entités nouvelles. Le vaisseau est du même modèle, au même lieu, sous la première immatriculation libre de sa série ; les noms de l'équipage sont tirés parmi ceux de la population.
3. **Où est le vaisseau** : au premier dock libre de son port qui l'admet ; sinon en attente près de lui, comme à l'état zéro.
4. **Des faits** : l'arrivée est inscrite au FactLog au tick en cours, tout ou rien, par les mêmes faits que l'état zéro emploie comme descriptions. L'état zéro et son empreinte ne changent pas : la partie se reprend comme avant.
5. **Refus** : un compte qui contrôle déjà un personnage, ou à qui le monde décrit ne donne aucun vaisseau, n'entre pas, et rien n'est inscrit. Le serveur le signale une fois et continue.
6. **Son nom** : le personnage d'un utilisateur porte son nom de connexion partout où un nom est montré. Le serveur l'indique au noyau à chaque lancement : aucun fait n'est inscrit, une partie déjà commencée en bénéficie.

Changer le vaisseau d'un joueur déjà dans la partie demande toujours une nouvelle partie.

| Repère | Garantie |
| --- | --- |
| SM-T08 | Un joueur arrivé en cours de partie a le même équipage, le même solde, le même carburant et autant d'objets que s'il avait été là au début ; la partie reprise le contient. |
| SM-T09 | Deux arrivées donnent des entités et des immatriculations distinctes ; les mêmes arrivées redonnent le même FactLog. |
| SM-T10 | Sans dock libre, le vaisseau attend près du port. |
| SM-T11 | Un utilisateur ajouté pendant que le serveur tourne entre dans la partie et son invitation l'ouvre. |
| SM-T12 | Le personnage d'un utilisateur porte son nom de connexion, pour lui et pour les autres. |
