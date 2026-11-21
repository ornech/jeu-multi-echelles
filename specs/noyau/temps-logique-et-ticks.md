# Composant du noyau : temps logique et ticks

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation)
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
- **TL-I2** Le tick local d'une bulle commence à 0 à l'ouverture, ne dépend que du nombre de ticks exécutés par cette bulle, et n'est pas réutilisé après sa fermeture pour un même identifiant de bulle.
- **TL-I3** Le tick de région est la division entière du temps du monde par la durée du tick, sans compteur séparé. Le temps du monde et les ticks sont entiers ; aucune conversion ne passe par un flottant.
- **TL-I4** La valeur d'une dissipation à un instant ne dépend pas de la fréquence à laquelle elle a été lue (évaluation paresseuse exacte).
- **TL-I5** Une accumulation ne change que par un fait.
- **TL-I7** Chaque instantané et chaque arrêt donnent lieu à un fait `region.checkpointed` portant le temps du monde et le tick de la région, inscrit en dernier du tick (`journal-et-instantanes.md`, JI-I10) ; une région restée silencieuse retrouve, au rejeu, son instant final par son dernier point de contrôle.
- **TL-I6** Une région ne reçoit aucune information d'une autre avant le délai physique entre elles (lookahead).

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| TL-T01 | TL-I1 | Pour N graines et des séquences aléatoires d'avances, le temps du monde de chaque région est croissant au sens large après chaque avance. | propriété |
| TL-T02 | TL-I3, A7 | Le noyau, exécuté sans interface avec une horloge système falsifiée (avance, recul, gel), produit le même journal que sans falsification. | métamorphique |
| TL-T03 | TL-I2, A1 | Une bulle ouverte à deux moments différents du monde, avec le même contenu et la même graine, produit les mêmes ticks locaux et le même journal local. | métamorphique |
| TL-T04 | TL-I4, A4 | Pour N graines, lire une dissipation à chaque tick ou une seule fois à la fin donne la même valeur, au même entier ; la lecture n'écrit rien. | métamorphique |
| TL-T13 | TL-I7 | Pour N graines, une région sans autre fait depuis son dernier point de contrôle retrouve au rejeu le temps du monde et le tick de son arrêt, identiques à ceux de la génération. | propriété |
| TL-T12 | TL-I4, Q4 | Pour des valeurs initiales et des instants tirés, la demi-vie lue par la table entière diffère d'au plus une unité d'une référence en précision arbitraire. | propriété |
| TL-T05 | A4 | Une variable en dissipation non lue n'est pas recalculée : le compteur d'évaluations reste nul sur une exécution sans lecture. | propriété |
| TL-T06 | TL-I5 | Une accumulation ne change entre deux instants que s'il existe un fait qui la modifie dans l'intervalle. | propriété |
| TL-T07 | régime amplification | Une variable en amplification en dessous de son seuil n'est pas suivie activement ; elle l'est dès que le seuil est approché, sans changer son résultat par rapport à un suivi à chaque tick. | métamorphique |
| TL-T08 | TL-I6 | Un fait d'une région A n'est visible dans une région B qu'à un temps du monde au moins égal à son temps d'émission plus le délai déclaré entre A et B. | propriété |
| TL-T09 | G1 « même graine = même journal » | Deux exécutions de même graine sur N graines produisent la même suite de temps du monde et de ticks locaux pour chaque région. | porte |
| TL-T11 | TL-I3 | Pour 10 000 temps du monde tirés, le tick de région vaut la division entière par 60 000, et une durée de tick lue en données différente change le résultat en conséquence. | propriété |
| TL-T10 | valeur de k | Une conversion durée réelle vers avance du monde avec k = 24 donne exactement 24 s du monde par seconde réelle pour 1 000 durées tirées ; k est un paramètre lu en données, non une constante dans le noyau. | propriété |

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
- **Q8** Valeur de N (nombre de graines) des tests métamorphiques : fermée par décision de JF du 2026-11-21. N = 20 en intégration continue longue (G1) ; pour les tests unitaires rapides, une valeur plus petite, à fixer.

## 8. Sources

- Synchronisation conservatrice et lookahead : [@fujimoto2000parallel], [@chandy1979distributed] (statuts à consulter dans `docs/sources.bib`, pages à préciser).
- Dilatation du temps en surcharge : [@ccp2011tidi] (page à préciser).
- Régimes temporels : [@sterman2000business] (pages à préciser). Les valeurs de demi-vie et de seuil : source à trouver, propres aux règles (phase 2).
- Un composant technique ne porte aucune règle de jeu : aucune source de jeu n'est requise pour la phase 1.

## 9. Réserves à la validation

- **Contenu et pas de la table de demi-vie** : ouverts (Q4). Bloquent TL-T12.
- **Valeur de N des tests unitaires rapides** : à fixer (Q8). Ne bloque pas la CI longue (N = 20), seulement la configuration rapide des tests métamorphiques.
