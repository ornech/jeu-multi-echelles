# Revue de littérature : mondes en ligne massifs, du problème au test

- **Date de la recherche** : 2026-11-23
- **Statut** : brouillon ; formulations dérivées des exigences MM-7 à MM-13 et contrôles de la section 5 validés par JF le 2026-11-23 ; MM-14 et MM-15 (section 6, 2026-12-03) proposées, à valider par JF ; les sources restent `a-verifier`
- **Décision liée** : `docs/decisions/2026-11-23-garde-fous-et-tests-massif.md` (table des exigences `MM-n`, statut « proposée »)

## 1. Ce que ce document garantit, et ce qu'il ne garantit pas

Il garantit une **traçabilité** : chaque problème et chaque recommandation relevés dans les sources ci-dessous est soit retenu (il devient une exigence `MM-n` avec un test ou une mesure et une échéance), soit écarté ou reporté avec sa raison écrite. Un contrôle mécanique (section 5) vérifie que cette chaîne ne se rompt pas.

Il ne garantit pas :

- la **fidélité à l'article** : un test prouve la conformité à *notre traduction* de la recommandation. Chaque traduction dérivée est à valider par JF ;
- l'**exhaustivité** ni la **nouveauté** : « les dernières avancées » ne se garantissent que par un protocole daté et répétable (section 2), pas par une affirmation.

## 2. Protocole de recherche

- **Date** : 2026-11-23.
- **Outil** : recherche web, mode standard, 10 requêtes.
- **Thèmes** : gestion de la zone d'intérêt ; architectures serveur des mondes massifs ; déterminisme des flottants entre plateformes ; classification des triches ; dilatation du temps d'EVE ; travaux récents (2022-2024) sur le partitionnement dynamique ; économies virtuelles ; niveau de détail de simulation pour personnages persistants ; journaux inviolables ; simulation parallèle à événements discrets (PDES).
- **Critères d'inclusion** : source revue par les pairs, rapport technique d'une institution, ou retour d'expérience publié par un exploitant ou un développeur de moteur ; recommandation transposable à un noyau déterministe de faits horodatés.
- **Critères d'exclusion** : recommandation portant sur un client temps réel (précision de visée, détection de logiciel côté client) ; source sans auteur identifiable.
- **Limites, à ne pas masquer** :
  1. seuls des **résumés et des extraits** ont été lus ; aucun texte intégral. Les colonnes « problème » et « recommandation » reflètent ces extraits ;
  2. plusieurs entrées de `docs/sources.bib` portent « à compléter » (auteurs, titre exact, année) : la référence est incertaine, d'où le statut `a-verifier` ;
  3. **aucun travail récent (2022-2024) n'a été trouvé** sur le partitionnement dynamique ou les architectures sans serveur fixe ; cela ne prouve pas qu'il n'en existe pas ;
  4. aucune source n'a été identifiée avec certitude sur les économies virtuelles (duplication, robinets et puits) : ce thème n'a donc pas de ligne citable.
- **Répétition** : relire et relancer ce protocole avant chaque porte de la feuille de route, et avant la création des bulles.

## 3. Sources, recommandations et décision

La colonne « Décision » prend l'une des formes : « retenue → MM-n », « reportée → MM-n (raison) », « écartée : raison ».

| Source | Problème relevé | Recommandation (d'après l'extrait lu) | Décision |
| --- | --- | --- | --- |
| [@boulanger2006comparing] | La diffusion à tous est intenable | Gestion de la zone d'intérêt ; joueurs simulés pour mesurer | retenue → MM-1, MM-2 |
| [@interestmanagement2014survey] | Choix du modèle de zone d'intérêt (par espace ou par classe d'objets) | Comparer les approches sur le coût de calcul et le trafic | retenue → MM-1 (la mesure de coût par client) |
| [@mapping2019mmog] | Cartographie des travaux sur les jeux massifs (contenu détaillé non lu) | Sert de carte des axes : partitionnement, triche | retenue → MM-9, MM-10 comme pistes ; à confirmer par lecture |
| [@waldo2008scaling] | Le débit total masque la latence ressentie | Mesurer la latence ; arbitrer côté serveur | retenue → MM-3, MM-4 |
| [@ccp2011tidi], [@ccp2010infinitespace] | Une région surchargée ne peut pas s'arrêter ni perdre des faits | Ralentir l'horloge de la région plutôt que dégrader les faits (TiDi) | retenue → MM-7 |
| [@fiedler2010floatingpoint], [@pollard2024determinism], [@box3d2024determinism], [@boxerman2017osmos], [@breitner2017lockstep] | Les flottants divergent selon la plateforme, le compilateur et les instructions fusionnées | Empreintes d'état aux points de contrôle ; éviter les fonctions transcendantes ; ou arithmétique entière | retenue → MM-8 |
| [@yan2009cheating], [@pritchard2000cheating], [@arxiv2512anticheat] | Taxonomie des triches : le client ne doit pas être cru | Autorité du serveur ; valider chaque action | retenue → MM-4, MM-10. Les triches propres au client temps réel sont écartées : le client ne détient pas la vérité (A15) |
| [@chandy1979distributed], [@fujimoto2000parallel], [@fujimoto1990cacm] | Causalité entre processus parallèles | Synchronisation conservatrice : jamais d'événement antérieur à un événement déjà traité | retenue → MM-5 |
| [@fujimoto1996hlatm], [@fujimoto2015wsc], [@fujimoto2017wsc] | Un processus conservateur bloque sans garantie d'avenir | Déclarer un lookahead | retenue → MM-6. Synchronisation optimiste (retour arrière) : écartée pour l'instant, le noyau ne sait pas défaire un fait (un fait enregistré n'est jamais modifié) |
| [@chenney2001simulationlod], [@brom2007lodai], [@kistler2012lodnpc], [@osborne2005lodcrowd], [@ohalloran2016lod] | Simuler chaque personnage persistant au même niveau de détail est impossible | Niveau de détail de simulation : simplifier hors de vue, retrouver la cohérence au retour | retenue → MM-12 |
| [@arxiv2210tamperlog], [@arxiv1808pdfs] | Une chaîne de hachages ne prouve rien sans ancre externe | Ancrer la tête de chaîne ; preuves de cohérence de type Merkle | reportée → MM-13 (le chargement ancré exige déjà la tête attendue ; les preuves de Merkle sont reportées par décision de JF) |
| Partitionnement dynamique et sans serveur fixe | Coût du transfert entre régions | Aucune source récente trouvée | reportée → MM-9 (partition statique d'abord, coût du transfert documenté) |
| Économies virtuelles (robinets, puits, duplication) | Inflation, duplication d'objets | Aucune source citable identifiée | écartée : sans source, aucune règle (CLAUDE.md). La conservation de la monnaie, des effectifs et des stocks est déjà testée |

## 4. Exigences retenues

Les exigences MM-1 à MM-6 sont dans la décision liée. Les exigences ci-dessous sont **dérivées** : traduction proposée, à valider par JF.

| # | Exigence | Test ou mesure | Échéance |
| --- | --- | --- | --- |
| MM-7 | Sous surcharge, une région ralentit son horloge logique par rapport au temps réel au lieu de perdre ou d'omettre des faits. Le ralentissement est un mode de dégradation explicite, mesuré et signalé | Propriété : la suite de faits d'une région surchargée est identique à celle d'une région non surchargée ; le facteur de ralentissement est rapporté | création du serveur de régions |
| MM-8 | La simulation donne la même empreinte d'état sur toutes les plateformes cibles | Empreintes d'état de référence communes à deux cibles ; interdiction des fonctions transcendantes et des flottants dans la simulation | squelette (empreintes) ; cibles multiples avant G2 |
| MM-9 | Le partitionnement des régions est statique ; le coût de transfert d'une entité entre régions est documenté et mesuré | Mesure : coût d'un transfert, rapporté par le banc | G1 (mesure) |
| MM-10 | Chaque classe de triche de la taxonomie retenue est soit refusée par le validateur d'intentions, soit déclarée hors périmètre avec sa raison | Un test par classe retenue | création du serveur de régions (reportée par JF le 2026-11-23) |
| MM-12 | Une entité simulée à faible niveau de détail garde les mêmes invariants de conservation qu'à haut niveau de détail lorsqu'elle est promue dans une bulle | Propriété : bilan nul avant et après promotion | à la création des bulles |
| MM-13 | La tête de chaîne chargée est confrontée à une valeur attendue ; les preuves de cohérence de Merkle sont reportées | Test existant du chargement ancré (refus si la tête diffère) | existant ; Merkle reporté |
| MM-14 | Le coût de la détection des conflits d'un départ (trajectoire contre astres, orbites d'attente et couloirs d'approche) ne dépend pas du nombre de vaisseaux du monde ; il ne dépend que des zones des astres de départ et d'arrivée | Mesure : coût d'un départ avec N puis 10 N vaisseaux en vol, rapporté par le banc | spécification de l'évitement des astres |
| MM-15 | Le coût de l'avance du monde est proportionnel au nombre d'événements échus, ni au nombre de ticks écoulés ni au nombre de vaisseaux en vol | Mesure : avance sur une même durée avec N puis 10 N vaisseaux en vol sans événement échu | spécification de l'avance du monde par le serveur |

MM-11 n'est pas attribué : le thème des économies virtuelles est écarté faute de source (section 3).

## 5. Contrôle mécanique (à spécifier, puis à coder dans `tools/check_docs.py`)

1. Chaque clé bibliographique citée dans ce document existe dans `docs/sources.bib` (contrôle déjà en place).
2. Chaque `MM-n` cité dans la colonne « Décision » existe dans la table de la décision liée ou dans la section 4.
3. Chaque exigence `MM-n` dont l'échéance est « maintenant », « squelette » ou « existant » apparaît dans au moins un test, un scénario ou une spécification.
4. Aucune entrée de la bibliographie ne passe à `verifiee` sans JF (déjà garanti par la règle des sources).

Les contrôles ont été validés par JF le 2026-11-23.

## 6. Complément du 2026-12-03 : coût du calcul des trajectoires

Question de JF : avec des bases en latitude et longitude, l'évitement des astres et des orbites d'attente, le calcul des trajectoires risque-t-il de surcharger le serveur ?

**Limite, à ne pas masquer** : ce complément ne suit pas le protocole de la section 2. Aucune recherche n'a été faite ; les sources nouvelles sont citées de mémoire par Claude, sans lecture du texte. Le protocole est à relancer sur ce thème avant la spécification de l'évitement des astres.

Constat de départ : un vol tient en un fait de départ ; sa trajectoire se déduit de la programmation et sa position est calculée à la lecture (`specs/noyau/trajectoire-a-bascule-libre.md`, section 3). Un vaisseau en vol sans témoin ne coûte rien entre deux événements. Les points de coût sont le calcul d'un départ (une fois par vol), la détection des conflits entre trajectoires et la perception.

| Source | Problème relevé | Recommandation (de mémoire, texte non lu) | Décision |
| --- | --- | --- | --- |
| [@boulanger2006comparing], [@interestmanagement2014survey] | La perception de chaque joueur parcourt tous les vaisseaux | Zone d'intérêt ; pour ce noyau, découpage par lieu ou zone orbitale, déjà connus de l'état | retenue → MM-1 (inchangée) |
| [@hoots1984closeapproaches] | Comparer chaque trajectoire à toutes les autres croît comme le carré du nombre d'objets | Filtres successifs (altitude, plans, fenêtres de temps) avant le calcul exact des rares paires restantes | retenue → MM-14 |
| [@basch1999mobiledata] | Recalculer les voisinages d'objets mobiles à chaque pas | Structures cinétiques : recalcul aux seuls instants où l'ordre change | reportée → MM-14 (les orbites d'attente et couloirs sont des volumes fixes et peu nombreux : les filtres suffisent tant que la mesure ne dit pas le contraire) |
| [@brown1988calendarqueues], [@varghese1987timingwheels] | Avancer le monde tick par tick coûte même sans événement | File des prochains événements ; file calendrier ou roue de minuteries quand les événements sont très nombreux | retenue → MM-15 (tas binaire d'abord ; structure plus fine seulement si la mesure l'exige) |
| [@ccp2011tidi] | Surcharge locale d'une région | Ralentir l'horloge de la région plutôt que perdre des calculs | retenue → MM-7 (inchangée) |
