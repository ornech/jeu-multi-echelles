# Jeu de stratégie multi-échelles

## Contexte
Jeu de stratégie géopolitique et tactique dans le système solaire, plusieurs générations après les premières colonies.
Le joueur incarne un seul personnage ; il n'accède aux échelles supérieures que par la position acquise dans le monde. Liberté d'action complète : chaque choix a des conséquences calculées par le système.
Les échelles (individu, équipage, vaisseau, station, organisation, géopolitique) agissent concrètement les unes sur les autres.
Cible : multijoueur massif. Version en cours : tranche verticale à petit nombre de joueurs (Terre, Lune, Mars, ceinture d'astéroïdes). L'architecture est prête pour le massif ; ne rien construire pour lui qu'une spécification ne demande.
Le monde vit sans les joueurs : sa cohérence et sa vie autonome sont la première chose que le joueur expérimente.
Architecture : `docs/architecture.md`. Avant une proposition de conception, lire les sections concernées et les décisions acceptées qui s'y rapportent.

## Statut
Phase en cours et critères de passage : `docs/feuille-de-route.md` (seul endroit où la phase est indiquée). Les critères de porte sont un objectif, pas un interdit : les travaux hors phase sont listés dans la feuille de route (section des dérogations ouvertes), une ligne suffit à en ajouter ; JF seul déclare une porte franchie (`docs/decisions/2026-12-17-derogations-de-phase.md`).
AUCUN code sans spécification validée par JF dans `specs/`.
Méthode : spécification juste à temps, un module à la fois (`docs/decisions/2026-11-22-methode-juste-a-temps.md`).
Plafond : environ 3 000 mots par spécification de module ; au-delà, découper.
Formats : Markdown = le pourquoi, Gherkin (`.feature`) = ce qui est attendu, tests Rust = garanties techniques ; un fait à un seul endroit (`docs/decisions/2026-11-22-methode-juste-a-temps.md`, section 6).
L'outil d'état est abandonné et sa spécification supprimée (2026-11-23) : aucun travail dessus.

## Règles non négociables
- Règles de jeu : constitution et frontière `regles/` / `.feature` / décision dans `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`. Point sans source : poser la question à JF (« doit-il être sourcé ? »), sans refuser ni inventer (`docs/decisions/2026-11-25-sourcage-par-question.md`) ; cas particuliers : la fiction documentée, provisoire (voir « Portée du réalisme »), et les valeurs de catalogue, dont la source est facultative mais le statut obligatoire (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`).
- Aucune donnée du monde codée en dur : catalogues (types de vaisseaux, modèles de robots, catégories…) et état initial sont des données. Les catalogues sont transmis au noyau sous forme de faits de définition ; les objets du monde de départ sont importés dans un état zéro, sans fait de création, et tout changement ensuite passe par des faits (`docs/decisions/2026-12-03-etat-zero-du-monde.md`). Leur format et leur stockage (fichiers, base de données alimentée depuis des fichiers) ne sont pas décidés : ne pas les fixer sans décision de JF. Seule exception : le stockage des données astronomiques de référence (`docs/decisions/2026-11-26-stockage-des-donnees-astronomiques.md`).
- Chaque valeur du monde déclare son statut : RÉEL, PROJECTION, FICTION DOCUMENTÉE PROVISOIRE, SOURCE À VÉRIFIER, DÉCISION DE CONCEPTION ou CHOIX FICTIF.
- Toute simplification est marquée provisoire : champ `provisoire` et phénomène qui la remplacera dans les données, étiquette `@simplification` dans le `.feature`. La règle est écrite sous sa forme définitive ; seule son entrée vient d'une source provisoire, remplaçable sans toucher au reste.
- Le canal transporte des faits horodatés, jamais des coefficients. Seul le moteur du monde calcule les conséquences.
- Le noyau est déterministe : hasard à compteur (racine de hasard, entité, région ou bulle, tick local, type de tirage), jamais de générateur à état global.
- Ce qui se compte (monnaie, effectifs, stocks) est en entiers ou virgule fixe ; les lois de conservation sont testées.
- La logique est séparée de l'affichage ; le noyau tourne sans interface.
- Le client représente la réalité du joueur, le moteur celle du monde : le client envoie l'état résultant d'un objet, jamais les étapes qui y ont mené ; les collisions locales sont calculées par le client, la collision vaisseau-astre par le noyau (`docs/decisions/2026-12-17-roles-client-et-moteur.md`).
- Les actions sont des combinaisons de primitives (voir l'architecture), jamais des actions scriptées.
- Chaque exigence devient un test. Pour le client Godot, régime propre : `docs/decisions/2026-12-17-regime-du-client-godot.md` (jouable d'abord, test à la consolidation, tout bug corrigé reçoit un test de non-régression dans le même commit).
- N'écrire que le code exigé par un test ou un scénario existant : pas de code « pour plus tard », pas de code laissé en commentaire (hors essai sur branche `essai/<sujet>` : voir « Régime d'exploration »). Garde-fous mécaniques prévus (décision proposée, pas encore en place) : `docs/decisions/2026-11-23-garde-fous-et-tests-massif.md`.

## Façon de travailler
- Autonomie bornée : trancher seul tout ce qui ne modifie ni une règle du jeu, ni une valeur du monde, ni une décision acceptée, et le signaler dans le compte rendu. S'arrêter uniquement dans ces trois cas, y compris quand une ambiguïté de spécification les touche : poser alors la question, ne pas supposer. Pas de question sur ce qui découle de la physique ou d'une conception donnée, ni sur un cas que l'étape en cours n'exige pas (`docs/decisions/2026-12-17-autonomie-bornee-precisee.md`).
- Pour le jalon Commerce, le référentiel est `docs/decisions/2026-12-10-jalon-commerce.md` et les spécifications B1 à B8 : il prime sur l'état actuel du code, des données, des tests et des `.feature`. Quand un scénario validé contredit ce référentiel ou une décision de données plus récente, Claude le met à jour et le signale dans le compte rendu, sans accord préalable, jusqu'à ce que JF déclare le jalon fini (`docs/decisions/2026-12-17-referentiel-commerce-et-feature.md`).
- Régime d'exploration : un essai se fait sur une branche `essai/<sujet>` ou dans un arbre isolé ; pendant l'essai, ni spécification, ni décision, ni recherche de code mort ou de doublons. Piste abandonnée : branche supprimée. Piste gardée : une passe de consolidation avant la fusion dans `main` (`docs/decisions/2026-12-17-regime-d-exploration.md`).
- Plusieurs agents (Claude, Codex) travaillent en parallèle : chaque agent travaille sur sa propre branche, dans son propre worktree (`git worktree add ../<dépôt>-<agent>-<sujet> -b <agent>/<sujet>`), jamais directement dans l'arbre principal ni sur `main`. Avant de rendre la main, il fusionne `main` dans sa branche, résout les conflits et fait passer `tools/verifier.sh intermediate` sur le résultat ; la fusion dans `main` se fait ensuite en avance rapide, une branche à la fois. Ne jamais commiter ni indexer le travail d'un autre agent.
- Pour faire valider JF : une série de questions fermées, pas un document à relire.
- Commandes explicites à copier-coller, pas de scripts opaques, pas d'éditeur interactif au milieu d'un bloc.
- Réponses en français, ton sérieux.

## Organisation du dépôt
- `docs/` : architecture, glossaire, `sources.bib` ; `docs/decisions/` : une décision par fichier
- `specs/regles/` : une spécification par règle, selon `specs/_gabarit-regle.md`
- `specs/cas-usage/` : cas d'usage de référence (tests d'acceptation)
- `specs/noyau/` : une spécification par composant du noyau ; MCD dans `specs/noyau/mcd/`
- `regles/` : données des règles sourcées
- `schemas/` : schémas des tables
- `crates/` : code Rust ; structure détaillée dans `specs/noyau/structure-du-depot.md`

## Spécification exécutable
- Workflow Gherkin + cucumber-rs, règle anti-conflit, commande : `docs/decisions/2026-11-22-workflow-gherkin.md`. Un `.feature` validé par JF ne se modifie jamais sans son accord explicite, sauf pour le jalon Commerce (voir « Façon de travailler »).

## Décisions complémentaires
- Expérience du joueur : `docs/experience-joueur.md`.
- Délégation : `docs/decisions/2026-11-20-delegation-ordres.md` (exigence A11, cas C5).
- Internationalisation : `docs/decisions/2026-11-20-internationalisation.md` (exigence A12). Aucune chaîne affichable dans le noyau ni le serveur.

## Langue et conventions
- Code (identifiants, fichiers sources, commentaires, commits) : anglais.
- Documents (`docs/`, `specs/`, `regles/`) et échanges avec JF : français.
- Rust : conventions standard (rustfmt, clippy).
- Termes du domaine : toujours selon le glossaire de `docs/glossaire.md`. Ajouter un terme au glossaire avant de l'utiliser dans le code.
- Ne jamais écrire « journal » seul : FactLog pour le journal de faits du noyau (rejeu, instantanés), Logbook pour le journal de bord du monde (tenu par le personnage ou son robot).

## Code Godot
- Tout nouveau code Godot et toute modification de code Godot respectent les [bonnes pratiques de Godot 4.x](https://docs.godotengine.org/fr/4.x/tutorials/best_practices/). Vérifier que les API utilisées correspondent à la version du projet indiquée dans `client/project.godot`.
- Itérer à partir d'un besoin jouable et vérifiable. Ajouter scènes, abstractions et paramètres quand un cas concret les exige ; ne pas anticiper des fonctionnalités hypothétiques.
- Encapsuler les scènes : garder leur état et leurs nœuds internes privés, fournir les données configurables par propriétés `@export` ou injection explicite, appeler une méthode publique pour demander une action, émettre des signaux pour annoncer les événements. La scène qui compose les autres connecte les signaux et transmet les dépendances.
- Ne pas faire dépendre une scène de la structure externe de l'arbre (`get_parent()`, chemins `../`, chemins absolus ou recherche de nœuds frères). Les chemins vers des nœuds appartenant à la scène elle-même restent possibles. Pour une interaction entre scènes, passer une référence ou une donnée par leur API explicite plutôt que découvrir l'autre scène dans l'arbre.

## Sources
- Ne jamais inventer une référence.
- Bibliographie unique : `docs/sources.bib`. Ajouter une entrée avec le statut a-verifier avant toute nouvelle citation.
- Ne jamais attribuer le statut verifiee : seul JF le fait.

## Décisions
- Seules les décisions au statut acceptée font foi : voir `docs/decisions/README.md`.
- Toute décision créée ou modifiée par Claude est au statut « proposée » ; seul JF la passe à « acceptée ».
- Pour changer une décision : commande `/changer-decision <fichier>`. Ne jamais effacer ni réécrire une ancienne décision. Une décision d'essai se consigne au moment de la consolidation, pas pendant l'essai (`docs/decisions/2026-12-17-regime-d-exploration.md`, E6).

## Portée du réalisme
- Les comportements (social, économique, militaire, politique) sont fondés sur des sources.
- La physique du cadre peut comporter des exceptions fictives, uniquement celles consignées dans `docs/decisions/`. Ne jamais en introduire d'autre.
- Exception consignée : pesanteur de 1 g, sans rotation, dans les établissements en orbite (`docs/decisions/2026-12-18-exception-pesanteur-des-stations.md`).
- Les hypothèses technologiques consignées (propulsion par fusion, longévité, matériaux durables) ne sont pas des exceptions à la physique ; elles se limitent à ce que leurs décisions décrivent.
- Exception encadrée (fiction documentée, provisoire) : R5 de `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`, étendue à la technologie par `docs/decisions/2026-11-23-fiction-documentee-technologique.md`.

## Vérification
- Après toute modification de `docs/`, `specs/` ou `schemas/`, lancer `python3 tools/check_docs.py` et corriger les erreurs avant de rendre la main.
- Au commit : `tools/verifier.sh intermediate`. À la fusion dans `main` et sur demande : `tools/verifier.sh full`. Suite `@wip`, sur demande seulement : `tools/verifier.sh wip`. Niveaux et conditions : `docs/decisions/2026-12-17-verification-par-niveaux.md`.
