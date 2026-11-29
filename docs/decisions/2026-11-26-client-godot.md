# Décision : le client est écrit avec Godot, et ses premières vues sont construites avant la phase 5

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par `2026-11-29-connexion-du-client-godot.md` (C3, C4)
- **Modifie** : `2026-11-20-frontiere-client.md`, §3 seulement (§1, §2 et §4 inchangées) ; `2026-11-20-internationalisation.md`, point « Extraction des chaînes C# », devenu sans objet
- **Raison du changement** : choix de JF du 2026-11-26 : maîtrise de Godot ; résultat visible tôt ; prototype déjà fait (`prototypes/godot_ship/`)
- **Concerne** : exigences A12, A15 ; `docs/feuille-de-route.md` (phase 5, dégel)

## Décision

**C1. Moteur.** Le client est écrit avec Godot 4, en GDScript, sans attendre la phase 5. La comparaison avec un client web (TypeScript) est abandonnée. La version .NET n'est plus requise.

**C2. Frontière inchangée.** Le client ne reçoit que des projections et des fiches, n'envoie que des intentions et des requêtes, n'exécute aucune règle (A15) et ne porte aucune chaîne affichable hors des fichiers `.po` (A12). Le prototype actuel ne respecte pas ces deux exigences (propulsion simulée dans le client, chaînes en dur) : il reste un prototype, gelé.

**C3. Dérogation de phase.** Par dérogation à l'ordre des phases, les travaux suivants du client sont autorisés avant les portes G2 à G4 :

- l'affichage des vues que le serveur fournit déjà (lieu du personnage, journal de bord), d'abord à partir de fichiers d'exemple conformes à `schemas/views/`, puis par une connexion au serveur ;
- rien d'autre : ni nouvelle vue, ni envoi d'intention, ni changement du protocole, ni génération de décor, ni règle de jeu.

La dérogation vaut déclencheur de l'étape de dégel « extension du client », dans ces limites. Un besoin hors de ces limites exige une nouvelle décision de JF. La porte G5 et ses critères sont inchangés.

**C4. Ordre.** (1) Outil d'observation, version 1 : c'est un livrable de la phase 2, hors dérogation, et le prototype reste gelé pendant ce temps. (2) Correction des vues Godot. (3) Connexion au serveur, dès que (2) donne un résultat. Chaque incrément a sa spécification courte, validée par JF avant tout code.

**C5. Inchangé.** Le choix entre 2D en couches et 3D orthographique reste ouvert, à comparer par prototypes en phase 5 sous Godot (`2026-11-20-interface-visualisation.md`).

## Constats et pièges (essais du 2026-11-26, Godot 4.7.2)

| Constat | Conséquence | À traiter dans |
| --- | --- | --- |
| Une connexion WebSocket sur TLS 1.3 au serveur actuel reçoit `hello.accepted` | le transport convient | — |
| La classe `Crypto` de Godot n'offre pas de signature Ed25519 (aucune méthode trouvée), exigée par `2026-11-22-transport-et-format-du-protocole.md` | il faut un module natif (par exemple en Rust, avec la bibliothèque déjà retenue), ou Ed25519 écrit en GDScript (risque de sécurité), ou changer la décision de transport | spécification de la connexion |
| Après un refus suivi de la fermeture de la connexion, Godot signale une erreur TLS et ne reçoit aucun message ; cause non établie (déduction : le message de refus est perdu à la fermeture) | le client ne pourrait pas afficher le motif d'un refus | spécification de la connexion |
| Export navigateur d'un projet GDScript | non vérifié ; l'accès par navigateur reste souhaitable, non obligatoire | phase 5 |
| Les tests Godot ne sont pas dans `tools/verifier.sh` ; la version de Godot n'est pas fixée dans le dépôt | à outiller avant le premier code du client | spécification des vues |
| Emplacement du client et de ses fichiers `.po` (un `locale/` existe à la racine, utilisé par le client Rust du squelette) | à fixer | spécification des vues |

## Modification de la feuille de route (à appliquer après acceptation)

1. **En-tête** : ajouter « Mise à jour : date de l'acceptation, client Godot (`docs/decisions/2026-11-26-client-godot.md`). »
2. **Gel** : après « nouvelles règles de jeu. », remplacer la suite du paragraphe par « L'étape « extension du client » est dégelée par `2026-11-26-client-godot.md`, dans les limites de sa dérogation (C3). Ordre et déclencheur des autres étapes : à fixer par JF. »
3. **Phase 2** : après les livrables, ajouter « **Travaux anticipés sous dérogation** (hors porte G2) : vues du client Godot, puis connexion au serveur (`2026-11-26-client-godot.md`). »
4. **Phase 5, livrables** : remplacer « client minimal, moteur choisi par prototypes (Godot 4 ou client web) » par « client minimal sous Godot 4 (GDScript), rendu 2D ou 3D orthographique choisi par prototypes ».
5. **Sujets planifiés, ligne « Technologie du client »** : « Phase 5 (2D ou 3D, place éventuelle du noyau embarqué) ; moteur décidé : Godot, GDScript », renvoi à `2026-11-26-client-godot.md`.
6. **Risques, « Démotivation faute de visuel »** : ajouter à la parade « vues Godot anticipées sous dérogation ».

## Conséquences

Aucun de ces fichiers n'est modifié avant l'acceptation, hors l'index.

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/README.md` | index | ligne ajoutée ; à l'acceptation, statuts des deux décisions modifiées |
| `docs/decisions/2026-11-20-frontiere-client.md` | §3 : choix reporté, deux candidats | statut seul : « acceptée, modifiée par » cette décision |
| `docs/decisions/2026-11-20-internationalisation.md` | extraction des chaînes C# | statut seul : ajouter cette décision |
| `docs/decisions/2026-11-20-interface-visualisation.md` | prototypes 2D et 3D en phase 5 | aucune |
| `docs/decisions/2026-11-21-langage-du-noyau.md` | « le client n'est pas décidé » | aucune (texte daté) |
| `docs/architecture.md` (schéma du §4, ligne « Client », §11, section 15) | « moteur choisi en phase 5 », « Godot 4 (.NET) ou client web » | écrire « Godot 4, GDScript » ; retirer le choix du moteur des points ouverts |
| `docs/feuille-de-route.md` | voir ci-dessus | appliquer les six points |
| `docs/sources.bib`, entrée `godot2025webdotnet` | export navigateur d'un projet C# | aucune ; sans effet sur ce choix |
| `specs/noyau/client-commandes.md` | client Rust du squelette | aucune ; il reste en service |
| `tools/verifier.sh` | aucun test Godot | à compléter avec la spécification des vues |
