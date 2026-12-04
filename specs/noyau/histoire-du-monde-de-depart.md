# Composant : histoire du monde de départ (outil de développement)

- Statut : validée par JF le 2026-12-04 (« je valide », durée par défaut d'une semaine)
- Date : 2026-12-04
- Porte visée : aucune (outil de développement)
- Origine : demande de JF du 2026-12-04 (voir le monde de départ tourner sur la carte, sans connecter la carte au serveur : « voie 3 »)
- Complète `specs/noyau/carte-monde-de-depart.md`, dont elle lève la limite « le monde de départ qui tourne » (§1, hors périmètre) ; reprend le fichier d'histoire de `specs/noyau/prehistoire-histoire-et-carte.md` (§3.2), dans la version de `specs/noyau/carte-vaisseaux-en-mouvement.md`
- Suppose : `specs/noyau/serveur-sur-le-monde-de-depart.md` (chargement du monde de départ), `specs/noyau/ravitaillement-du-monde-de-depart.md` (le cargo Kourou ↔ Tycho)

## 1. Objet

La carte montre le monde de départ dans son état zéro : le cargo de Kourou y est à quai et n'en part jamais. La préhistoire, elle, ne sait avancer que le monde de référence.

Une commande charge le monde de départ comme le serveur, l'avance sans joueur et écrit son histoire dans le même format que la préhistoire. La carte la rejoue avec `--history`. Exemple : à 1 h 00 du monde, le fil montre l'échéance des marchés de Kourou et de Tycho ; vers 2 h 00, le cargo quitte Kourou chargé de métal et se dessine sur sa trajectoire vers la Lune ; la fiche de Tycho montre la caisse qui baisse à chaque caisson acheté.

La carte reste hors ligne : elle lit des fichiers et rien d'autre (`CAR-I1`). L'histoire montre la vérité du monde. C'est un outil de développement, jamais une surface de jeu, comme la préhistoire.

Hors périmètre :

- la connexion de la carte au serveur, le monde calculé pendant qu'on le regarde (voies 1 et 2) ;
- tout changement de règle, de valeur du monde ou du format du fichier d'histoire ;
- les personnages, les organisations et les cargaisons sur la carte, au-delà de ce que la préhistoire en montre déjà.

## 2. Comportement

### 2.1 Commande

```bash
cargo run --release -p observer --bin starting_history -- --data .
```

| Option | Effet |
| --- | --- |
| `--data <dossier>` | racine du dépôt : schémas, catalogue et `data/monde-depart/` |
| `--weeks <n>` | durée du monde à calculer, en semaines ; 1 par défaut (réglage de l'outil) |
| `--out <fichier>` | fichier écrit ; par défaut `data/astronomy/map_history_depart.json`, non suivi par git |

Le monde est chargé exactement comme le lance le serveur (`serveur-sur-le-monde-de-depart.md`) : fichiers de `data/monde-depart/`, racine de hasard lue dans `partie.toml`, comptes attribués, état zéro importé. L'histoire est donc celle du monde que le serveur fait tourner.

Une semaine suffit pour voir plusieurs allers-retours du cargo : un trajet Terre-Lune dure environ 3 h 30 à 1 g et un chargement de 4 caissons une heure.

Refus, sans écrire de fichier, avec un message du catalogue de l'outil : monde de départ refusé (le motif de la genèse est donné) ; durée trop grande pour un entier ; échec d'une règle ou refus d'un composant pendant l'avance ; fichier impossible à écrire.

### 2.2 Fichier d'histoire

Format inchangé : celui de la préhistoire, à la version en vigueur. Deux différences tiennent à l'état zéro (`docs/decisions/2026-12-03-etat-zero-du-monde.md`) :

1. **Les objets de l'état zéro.** Le monde de départ ne naît pas par des faits : ses établissements, ses vaisseaux, ses lignes de marché, ses caisses et ses cohortes entrent dans le noyau sans fait. L'histoire les lit dans la description de l'état zéro, comme s'ils étaient des faits du tick 0 : noms des stations, valeurs au départ des marchés, des populations et des caisses, état de départ des vaisseaux.
2. **Le fil des faits.** Il ne contient que les faits du FactLog : ces objets n'y figurent pas, puisqu'aucun fait ne les a créés. Chaque fait du FactLog y figure une fois (`PH-I3`).

### 2.3 Carte

Aucun changement de la carte n'est attendu : elle lit déjà une histoire à côté d'un export du monde, compte les vaisseaux à la date affichée et dessine les vaisseaux en vol (`carte-monde-de-depart.md`, §2.3). La commande d'affichage du monde de départ devient :

```bash
cargo run --release -p starting_world --bin rows -- data/monde-depart data/catalogue 42 data/astronomy/monde-depart
python3 tools/build_map_world.py --data data/astronomy/monde-depart --out data/astronomy/map_world_depart.json
cargo run --release -p observer --bin starting_history -- --data .
godot --path tools/system_map -- --export "$PWD/data/astronomy/map_export.json" --world "$PWD/data/astronomy/map_world_depart.json" --history "$PWD/data/astronomy/map_history_depart.json"
```

La racine 42 donnée à `rows` doit être celle de `partie.toml` : sinon l'export et l'histoire décrivent deux mondes différents. Le test `HDD-T05` le vérifie pour les fichiers du dépôt.

Si la carte refuse l'histoire, elle le dit et garde le reste, comme aujourd'hui : un tel refus est un défaut de la commande, à corriger.

## 3. Invariants

- **HDD-I1** Mêmes fichiers et même durée donnent le même fichier d'histoire, octet pour octet.
- **HDD-I2** La commande n'écrit que le fichier d'histoire ; elle ne modifie aucun fichier de `data/monde-depart/` ni du catalogue.
- **HDD-I3** Chaque valeur d'un point est celle que donne le rejeu de l'état zéro puis du FactLog à cet instant.
- **HDD-I4** Aucun nom ni identifiant du monde n'est écrit dans le code de la commande, hors les types de faits que le constructeur d'histoire lit déjà.
- **HDD-I5** La préhistoire du monde de référence est inchangée, octet pour octet.

## 4. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| HDD-T01 | 2.1 | Sur les fichiers du dépôt et une semaine, la commande écrit une histoire dont `fin_ms` est une semaine et dont les stations sont les établissements du monde de départ. | acceptation |
| HDD-T02 | 2.2, HDD-I3 | Les premiers points des marchés, des populations et des caisses égalent les valeurs de l'état zéro ; aucun fait du fil n'est au tick 0 hors les définitions et le point de contrôle. | propriété |
| HDD-T03 | 1, 2.2 | L'histoire contient le vol du cargo du service de ravitaillement de Kourou vers Tycho, parti après la première échéance des marchés. | exemple |
| HDD-T04 | HDD-I1 | Deux lancements écrivent des fichiers identiques. | métamorphique |
| HDD-T05 | 2.3 | La racine de `partie.toml` est celle des commandes documentées pour `rows`. | exemple |
| HDD-T06 | 2.1 | Un monde de départ refusé, une durée trop grande et un fichier impossible à écrire laissent le fichier de sortie absent ou inchangé, avec leur message. | négatif |
| HDD-T07 | HDD-I5 | Les tests de la préhistoire (`PH-T01` à `PH-T14`) passent sans changement. | porte |
| HDD-T08 | HDD-I4 | La garde des identifiants et des textes ne trouve rien dans la commande. | négatif |

## 5. Contrôle à l'œil par JF

Carte ouverte avec l'histoire, Terre sélectionnée, lecture lancée depuis 0 h. Vers 2 h, un vaisseau quitte la Station capitale de Kourou et se dessine sur sa trajectoire vers la Lune ; le compteur « à quai » de Kourou baisse d'un. Le fil des faits, filtré sur `cargo` et `credit`, montre les achats de métal. Vers 5 h 30, le vaisseau arrive à la Colonie de Tycho.

## 6. Choix techniques (tranchés par Claude, signalés)

- Second exécutable de l'outil d'observation, à côté de `prehistory`, dont il reprend l'avance du temps, l'écriture et les messages.
- Le chargement du monde de départ, aujourd'hui dans le serveur (`server::starting::load`), passe dans le paquet `world`, qui dépend alors de `starting_world` : le serveur et la commande appellent la même fonction. Le serveur ne change pas de comportement.
- Le constructeur d'histoire reçoit, en plus des faits, la description de l'état zéro ; pour la préhistoire, elle est vide. Le rejeu part de l'état zéro : le noyau donne à chaque objet la forme du fait qui l'aurait créé (`Fact::of_zero_state`), suivie avant le FactLog comme à l'import. Les objets ne sont pas contrôlés une seconde fois : ce sont ceux que `import_zero_state` vient d'accepter pour le même monde (précisé au codage, le 2026-12-04).
- Durée par défaut d'une semaine, nom du fichier par défaut : réglages de l'outil, modifiables par les options.
- Préfixe des repères : `HDD` (histoire du monde de départ).

## 7. Sources

Aucune : l'outil ne porte ni règle de jeu ni valeur du monde.
