# Composant du noyau : temps logique et ticks

- Statut : brouillon, à valider par JF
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
| sortie | temps du monde | entier signé 64 bits, millisecondes du monde depuis une origine fixée (format v1) |
| sortie | tick local | entier non signé, propre à une région ou à une bulle |
| sortie | valeur d'une variable à un instant | calculée à la lecture (dissipation) ou entretenue (amplification) |
| sortie | faits `system` d'horloge | émis par le système, conformément à `docs/decisions/2026-11-20-format-des-faits.md` §3 |

## 4. Invariants

- **TL-I1** Le temps du monde d'une région ne décroît jamais.
- **TL-I2** Le tick local d'une bulle commence à 0 à l'ouverture, ne dépend que du nombre de ticks exécutés par cette bulle, et n'est pas réutilisé après sa fermeture pour un même identifiant de bulle.
- **TL-I3** Le temps du monde et les ticks sont entiers ; aucune conversion ne passe par un flottant.
- **TL-I4** La valeur d'une dissipation à un instant ne dépend pas de la fréquence à laquelle elle a été lue (évaluation paresseuse exacte).
- **TL-I5** Une accumulation ne change que par un fait.
- **TL-I6** Une région ne reçoit aucune information d'une autre avant le délai physique entre elles (lookahead).

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| TL-T01 | TL-I1 | Pour N graines et des séquences aléatoires d'avances, le temps du monde de chaque région est croissant au sens large après chaque avance. | propriété |
| TL-T02 | TL-I3, A7 | Le noyau, exécuté sans interface avec une horloge système falsifiée (avance, recul, gel), produit le même journal que sans falsification. | métamorphique |
| TL-T03 | TL-I2, A1 | Une bulle ouverte à deux moments différents du monde, avec le même contenu et la même graine, produit les mêmes ticks locaux et le même journal local. | métamorphique |
| TL-T04 | TL-I4, A4 | Pour N graines, lire une dissipation à chaque tick ou une seule fois à la fin donne la même valeur, au même entier. | métamorphique |
| TL-T05 | A4 | Une variable en dissipation non lue n'est pas recalculée : le compteur d'évaluations reste nul sur une exécution sans lecture. | propriété |
| TL-T06 | TL-I5 | Une accumulation ne change entre deux instants que s'il existe un fait qui la modifie dans l'intervalle. | propriété |
| TL-T07 | régime amplification | Une variable en amplification en dessous de son seuil n'est pas suivie activement ; elle l'est dès que le seuil est approché, sans changer son résultat par rapport à un suivi à chaque tick. | métamorphique |
| TL-T08 | TL-I6 | Un fait d'une région A n'est visible dans une région B qu'à un temps du monde au moins égal à son temps d'émission plus le délai déclaré entre A et B. | propriété |
| TL-T09 | G1 « même graine = même journal » | Deux exécutions de même graine sur N graines produisent la même suite de temps du monde et de ticks locaux pour chaque région. | porte |
| TL-T10 | valeur de k | Une conversion durée réelle vers avance du monde avec k = 24 donne exactement 24 s du monde par seconde réelle pour 1 000 durées tirées ; k est un paramètre lu en données, non une constante dans le noyau. | propriété |

## 6. Cas limites

- Avance de 0 tick ; avance très grande en une fois (accumulation sur 10 ans du monde, porte G1).
- Variable dont le seuil d'amplification est franchi pendant une avance longue : le franchissement doit être daté au tick exact et non à la fin de l'avance.
- Bulle ouverte et fermée dans le même tick de sa région.
- Dépassement de capacité du temps sur 64 bits (très éloigné en millisecondes, mais à borner explicitement).
- Entité qui change de bulle dans la même région : elle prend le tick local de la nouvelle bulle (`docs/decisions/2026-11-20-regions-et-bulles.md`).

## 7. Questions ouvertes

- **Q1** Durée d'un tick du monde (en millisecondes du monde) : non fixée par une décision. Elle conditionne le coût de 10 ans du monde (G1) et la granularité des délais. Bloque TL-T09 et le banc d'essai.
- **Q2** Un tick est-il commun à toutes les régions (même durée) ou propre à chaque région ? Les bulles ont « leur propre compteur de ticks » (`2026-11-20-arbitrages-cas-usage.md` §3) ; la relation entre le tick d'une bulle et le temps du monde pendant la bulle (ralentissement, durée du tick de bulle) n'est pas définie. Bloque TL-T03.
- **Q3** Le tick local d'une région est-il dérivé de son temps du monde (division entière) ou compté séparément ? Bloque TL-I2 pour les régions.
- **Q4** Calcul d'une demi-vie : quelle arithmétique déterministe (entiers, virgule fixe, table) ? Une décroissance exponentielle exacte n'est pas entière ; le choix touche la reproductibilité entre plateformes. Bloque TL-T04.
- **Q5** Quelle est l'origine du temps du monde ? Non fixée dans le format v1 (« origine fixée »). Bloque la date de départ du monde.
- **Q6** Comment une région en dilatation locale du temps en surcharge est-elle traitée ? Citée en architecture §7 [@ccp2011tidi], sans décision ; hors phase 1 sauf avis contraire de JF.
- **Q7** Quel est le délai entre deux régions du banc d'essai (lookahead) en l'absence de règles de transport ? Une valeur de fixture est nécessaire pour TL-T08.
- **Q8** Valeur de N (nombre de graines) des tests métamorphiques : G1 cite 20 graines pour la longue exécution ; qu'en est-il des tests rapides ? Proposition à valider : N = 20 en intégration continue longue, valeur plus petite pour les tests unitaires.

## 8. Sources

- Synchronisation conservatrice et lookahead : [@fujimoto2000parallel], [@chandy1979distributed] (statuts à consulter dans `docs/sources.bib`, pages à préciser).
- Dilatation du temps en surcharge : [@ccp2011tidi] (page à préciser).
- Régimes temporels : [@sterman2000business] (pages à préciser). Les valeurs de demi-vie et de seuil : source à trouver, propres aux règles (phase 2).
- Un composant technique ne porte aucune règle de jeu : aucune source de jeu n'est requise pour la phase 1.
