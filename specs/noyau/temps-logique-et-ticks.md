# Composant du noyau : temps logique et ticks

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation) ; modifications du 2026-11-21 (TL-I2, TL-T03a, TL-T03b, questions Q9 et Q10) : à valider par JF, désormais dans `specs/noyau/identifiant-de-bulle.md` ; mis en conformité avec le code construit et découpé le 2026-11-24 (colonne « État » du §5, rapports ouverts du §9) : aucune exigence ni aucune valeur du monde modifiée
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Fournir un temps du monde logique, entier et jamais lu sur l'horloge système ; un compteur de ticks local par région et par bulle ; le rapport k entre temps du monde et temps réel ; et l'évaluation des trois régimes temporels des variables (dissipation, accumulation, amplification). Le composant ne contient aucune durée de jeu : les demi-vies et seuils sont des données sourcées des règles.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A4 évaluation paresseuse des régimes | architecture §6, §12 | `docs/decisions/2026-11-20-rythme-et-temps.md` |
| A1 (fournit le « tick local » de la clé de tirage) | architecture §12 | `docs/decisions/2026-11-20-regions-et-bulles.md`, `docs/decisions/2026-11-20-arbitrages-cas-usage.md` §3 |
| A6 (le temps entre dans chaque fait) | architecture §5, §7 | `docs/decisions/2026-11-20-format-des-faits.md` §2 |
| A7 (exécution accélérée sans interface) | architecture §12 | `docs/decisions/2026-11-20-valeur-de-k.md` |

k = 24 : une heure réelle vaut un jour du monde (`docs/decisions/2026-11-20-valeur-de-k.md`). Le noyau ne lit pas l'horloge réelle ; k n'intervient que là où un composant extérieur convertit une durée réelle en avance du temps (serveur, lot accéléré).

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | avance | pour une région ou une bulle : nombre entier de ticks à exécuter |
| entrée | déclaration de variable | régime, paramètres (demi-vie, seuil) et clé de source, lus en données |
| entrée | faits | seuls moyens de modifier une accumulation |
| sortie | temps du monde | entier signé 64 bits, millisecondes du monde ; 0 = création du monde ; une année vaut 365 jours par convention, le calendrier est en données et le cadre ne fixe aucune année |
| entrée | durée du tick | donnée du contexte, en millisecondes du monde : 60 000 pour une région, 1 000 par défaut pour une bulle (fixée à l'ouverture) |
| sortie | fait `system` « point de contrôle » | type unique `region.checkpointed` (nom provisoire, dans le style de `bubble.opened`), émis par le moteur du monde à chaque instantané et à l'arrêt ; inscrit en dernier du tick ; porte le temps du monde, le tick de la région et, pour un instantané, l'empreinte d'état ; voir `docs/decisions/2026-11-20-format-des-faits.md` §3 (« horloges, instantanés ») et `docs/decisions/2026-11-21-journal-en-tete-et-numero-d-ordre.md` |
| sortie | tick local | entier non signé : pour une région, temps du monde ÷ durée du tick (division entière) ; pour une bulle, nombre de ticks exécutés depuis 0 |
| sortie | valeur d'une variable à un instant | calculée à la lecture (dissipation) ou entretenue (amplification) |

## 4. Invariants

- **TL-I1** Le temps du monde d'une région ne décroît jamais.
- **TL-I2** Identifiant de bulle jamais réutilisé, tick local d'une bulle compté depuis 0 : voir `specs/noyau/identifiant-de-bulle.md` (§2). Le tick local d'une bulle compte les ticks exécutés par cette bulle depuis 0 (TL-I3 ci-dessous fixe la durée du tick).
- **TL-I3** Le tick de région est la division entière du temps du monde par la durée du tick, sans compteur séparé. Le temps du monde et les ticks sont entiers ; aucune conversion ne passe par un flottant.
- **TL-I4** La valeur d'une dissipation à un instant ne dépend pas de la fréquence à laquelle elle a été lue (évaluation paresseuse exacte).
- **TL-I5** Une accumulation ne change que par un fait.
- **TL-I7** Chaque instantané et chaque arrêt donnent lieu à un fait `region.checkpointed` portant le temps du monde et le tick de la région, inscrit en dernier du tick (`journal-et-instantanes.md`, JI-I10) ; une région restée silencieuse retrouve, au rejeu, son instant final par son dernier point de contrôle.
- **TL-I6** Une région ne reçoit aucune information d'une autre avant le délai physique entre elles (lookahead).

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature | État (code tel que construit) |
| --- | --- | --- | --- | --- |
| TL-T01 | TL-I1 | Pour N racines de hasard et des séquences aléatoires d'avances, le temps du monde de chaque région est croissant au sens large après chaque avance. | propriété | réalisé (`crates/kernel/src/time.rs`) |
| TL-T02 | TL-I3, A7 | Le noyau, exécuté sans interface avec une horloge système falsifiée (avance, recul, gel), produit le même journal que sans falsification. | métamorphique | partiel (`crates/kernel/tests/no_clock.rs`) : le noyau n'a aucune horloge à falsifier ; le test vérifie l'absence de dépendance à une horloge et le garde la détecte |
| TL-T04 | TL-I4, A4 | Pour N racines de hasard, lire une dissipation à chaque tick ou une seule fois à la fin donne la même valeur, au même entier ; la lecture n'écrit rien. | métamorphique | réalisé (`crates/kernel/tests/temporal_regimes.rs`) |
| TL-T13 | TL-I7 | Pour N racines de hasard, une région sans autre fait depuis son dernier point de contrôle retrouve au rejeu le temps du monde et le tick de son arrêt, identiques à ceux de la génération. | propriété | partiel (`crates/kernel/tests/temporal_regimes.rs`, `crates/toy-world/tests/toy_world.rs`) : seul le point de contrôle du dernier tick est exercé |
| TL-T12 | TL-I4, Q4 | Pour des valeurs initiales et des instants tirés, la demi-vie lue par la table entière diffère d'au plus une unité d'une référence en précision arbitraire. | propriété | réalisé (`crates/kernel/tests/temporal_regimes.rs`) ; contenu et pas de la table : voir §9 |
| TL-T05 | A4 | Une variable en dissipation non lue n'est pas recalculée : le compteur d'évaluations reste nul sur une exécution sans lecture. | propriété | partiel (`crates/kernel/tests/temporal_regimes.rs`) : compteur d'évaluations de la dissipation seulement |
| TL-T06 | TL-I5 | Une accumulation ne change entre deux instants que s'il existe un fait qui la modifie dans l'intervalle. | propriété | partiel (`crates/kernel/tests/temporal_regimes.rs`) : accumulation seule |
| TL-T07 | régime amplification | Une variable en amplification en dessous de son seuil n'est pas suivie activement ; elle l'est dès que le seuil est approché, sans changer son résultat par rapport à un suivi à chaque tick. | métamorphique | **non réalisé** : l'amplification est un module futur (`regimes-temporels.md` §8) ; voir §9 |
| TL-T08 | TL-I6 | Un fait d'une région A n'est visible dans une région B qu'à un temps du monde au moins égal à son temps d'émission plus le délai déclaré entre A et B. | propriété | **non réalisé** : le lookahead est à traiter avant l'étape 15 (`monde-jouet.md`, D3) ; voir §9 |
| TL-T09 | G1 « même racine de hasard = même journal » | Deux exécutions de même racine de hasard sur N racines de hasard produisent la même suite de temps du monde et de ticks locaux pour chaque région. | porte | réalisé (`crates/toy-world/tests/toy_world.rs`) |
| TL-T11 | TL-I3 | Pour 10 000 temps du monde tirés, le tick de région vaut la division entière par 60 000, et une durée de tick lue en données différente change le résultat en conséquence. | propriété | réalisé (`crates/kernel/src/time.rs`) |
| TL-T10 | valeur de k | Une conversion durée réelle vers avance du monde avec k = 24 donne exactement 24 s du monde par seconde réelle pour 1 000 durées tirées ; k est un paramètre lu en données, non une constante dans le noyau. | propriété | réalisé (`crates/kernel/src/time.rs`) |

TL-T03a et TL-T03b (identifiant de bulle, « journal local », à valider par JF) : voir `specs/noyau/identifiant-de-bulle.md` (§3).

## 6. Cas limites

- Avance de 0 tick ; avance très grande en une fois (accumulation sur 10 ans du monde, porte G1).
- Variable dont le seuil d'amplification est franchi pendant une avance longue : le franchissement doit être daté au tick exact et non à la fin de l'avance.
- Bulle ouverte et fermée dans le même tick de sa région.
- Dépassement de capacité du temps sur 64 bits (très éloigné en millisecondes, mais à borner explicitement).
- Entité qui change de bulle dans la même région : elle prend le tick local de la nouvelle bulle (`docs/decisions/2026-11-20-regions-et-bulles.md`).

## 7. Questions ouvertes

- **Q1** Durée d'un tick : fermée par décision de JF du 2026-11-21. Tick de région = 60 000 ms du monde ; tick de bulle = 1 000 ms par défaut, fixé à l'ouverture ; la durée du tick est une donnée du contexte.
- **Q2** Tick commun ou propre à chaque région : fermée par décision de JF du 2026-11-21 (durées de tick distinctes pour région et bulle, lues en données ; le tick de bulle est compté depuis 0).
- **Q3** Tick de région dérivé ou compté : fermée par décision de JF du 2026-11-21. Tick de région = temps du monde ÷ durée du tick (division entière), sans compteur séparé ; tick de bulle compté depuis 0.
- **Q4** Arithmétique de demi-vie : fermée par décision de JF du 2026-11-21. La demi-vie est une fonction pure de (valeur initiale, instant initial, instant de lecture) par table entière ; la lecture n'écrit rien ; test TL-T12 : erreur d'au plus une unité face à une référence en précision arbitraire. Reste ouvert : contenu et pas de la table. Voir `docs/precedents-noyau.md` (c).
- **Q5** Origine du temps du monde : fermée par décision de JF du 2026-11-21. 0 = création du monde ; année = 365 jours par convention ; calendrier en données (le cadre ne fixe pas d'année).
- **Q6** Dilatation locale du temps en surcharge : fermée par décision de JF du 2026-11-21 : en surcharge, hors phase 1 (citée en architecture §7 [@ccp2011tidi]).
- **Q7** Délai entre deux régions du banc d'essai (lookahead) : fermée par décision de JF du 2026-11-21. Valeur de fixture = 60 ticks de région (1 h du monde) ; valeur de test, non une règle de jeu ; utilisée par TL-T08.
- **Q8** Valeur de N (nombre de racines de hasard) des tests métamorphiques : fermée par décision de JF du 2026-11-21. N = 20 en intégration continue longue (G1) ; pour les tests unitaires rapides, une valeur plus petite, à fixer.
- **Q9** (fermée) et **Q10** (ouverte) : portée de TL-T03 et attribution de l'identifiant d'une bulle ; déplacées sans changement dans `specs/noyau/identifiant-de-bulle.md` (§4) lors du découpage du 2026-11-24. Les renvois « Q10 de `temps-logique-et-ticks.md` » (par exemple `docs/decisions/2026-11-22-methode-juste-a-temps.md`) se lisent désormais à cet endroit.

## 8. Sources

- Synchronisation conservatrice et lookahead : [@fujimoto2000parallel], [@chandy1979distributed] (statuts à consulter dans `docs/sources.bib`, pages à préciser).
- Dilatation du temps en surcharge : [@ccp2011tidi] (page à préciser).
- Régimes temporels : [@sterman2000business] (pages à préciser). Les valeurs de demi-vie et de seuil : source à trouver, propres aux règles (phase 2).
- Un composant technique ne porte aucune règle de jeu : aucune source de jeu n'est requise pour la phase 1.

## 9. Réserves à la validation

- **Attribution de l'identifiant de bulle** : ouverte (Q10) ; voir `specs/noyau/identifiant-de-bulle.md` (§5). Bloque EN-E19 en code, EN-T33 et le contenu de `bubble.opened`.
- **Contenu et pas de la table de demi-vie** : ouverts (Q4). Bloquent TL-T12.
- **Valeur de N des tests unitaires rapides** : à fixer (Q8). Ne bloque pas la CI longue (N = 20), seulement la configuration rapide des tests métamorphiques.

### Rapports ouverts (code construit au 2026-11-24)

- **TL-T07, non réalisé.** L'amplification (franchissement de seuil daté au tick exact) est un module futur (`specs/noyau/regimes-temporels.md` §8) ; aucune règle de jeu ne fournit encore de seuil.
- **TL-T08, non réalisé.** Le lookahead entre régions n'est pas construit ; il attend la synchronisation (`specs/noyau/monde-jouet.md`, D3).
- **TL-T02, TL-T05, TL-T06, TL-T13, partiels.** TL-T02 : garanti par construction du noyau (`no_std`, pas d'horloge), sans test de recherche exhaustive ; TL-T05 et TL-T06 : régimes testés sur la table de demi-vies de test, pas sur la table du monde ; TL-T13 : seul le dernier point de contrôle est vérifié.
- **TL-T03a et TL-T03b, non réalisés.** Voir `specs/noyau/identifiant-de-bulle.md` : attendent la validation de JF et Q10.
- **Q4 (table de demi-vie) et Q8 (valeur de N)** : ouvertes, voir §9.

