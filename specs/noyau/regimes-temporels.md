# Composant du noyau : régimes temporels (dissipation et accumulation)

- Statut : validée par JF le 2026-11-23 (réponses aux questions Q1 à Q5, §7)
- Date : 2026-11-23
- Porte visée : G1
- Réalise, pour la dissipation et l'accumulation, les exigences A4, TL-I4, TL-I5 et Q4 de `specs/noyau/temps-logique-et-ticks.md` (validée) ; aucune décision acceptée n'est modifiée. L'amplification (TL-T07) est **hors de cette spécification** (§8).
- Aucun `.feature` : le composant est un mécanisme technique sans comportement propre pour le joueur ; les garanties sont des tests Rust (`docs/decisions/2026-11-22-methode-juste-a-temps.md`, section 6). Les scénarios « la peur diminue de moitié après une demi-vie » appartiendront aux règles qui déclarent une demi-vie (phase 2).

## 1. Objet

Une variable du monde déclare en données son régime (architecture §6). Ce composant donne au noyau :

- **la dissipation** : une valeur qui décroît avec une demi-vie, **calculée à la lecture** par une fonction pure de (valeur d'ancrage, instant d'ancrage, instant de lecture) ; la lecture n'écrit rien ;
- **l'accumulation** : une valeur qui ne change que par un fait.

Le composant ne contient ni demi-vie, ni seuil, ni nom de variable : ce sont des données sourcées des règles (CLAUDE.md, « aucune donnée du monde codée en dur »).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| A4 évaluation paresseuse des régimes | `docs/architecture.md` §6, §12 ; `docs/decisions/2026-11-20-rythme-et-temps.md` |
| TL-I4, TL-I5, Q4 | `specs/noyau/temps-logique-et-ticks.md` §4, §7 |
| TL-T04, TL-T05, TL-T06, TL-T12 | ibid. §5 : ces quatre tests sont réalisés ici sous leurs identifiants d'origine |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | déclaration de variable | clé de variable (au catalogue), régime, **demi-vie en ms du monde** (dissipation seulement), échelle de l'entier, statut de chaque valeur, clé de source. Transmise au noyau par un fait de définition, comme le reste du catalogue (`specs/noyau/catalogue-du-monde.md`) ; format de stockage non fixé ici |
| entrée | ancrage d'une dissipation | (valeur entière signée, instant d'ancrage en temps du monde), fixé par un fait |
| entrée | fait de modification | variation entière signée d'une variable, à un instant |
| entrée | instant de lecture | temps du monde de la région qui lit |
| sortie | valeur | entier signé, à l'échelle déclarée |
| sortie | compteur d'évaluations | nombre d'évaluations de dissipation faites ; observable par les tests, **hors état et hors empreinte** |

Les variables se lisent au temps du monde de la région, jamais au tick local d'une bulle (une bulle a sa propre durée de tick ; une variable d'entité garde la même valeur à l'instant du monde quelle que soit la bulle).

## 4. Invariants

- **RT-I1** (TL-I4) La valeur d'une dissipation à l'instant `t` ne dépend que de l'ancrage et de `t`, jamais du nombre ni de la date des lectures antérieures. La lecture n'écrit rien : elle ne réancre pas.
- **RT-I2** Seul un fait réancre une dissipation : nouvelle valeur d'ancrage = valeur lue à l'instant du fait + variation, nouvel instant = instant du fait. L'arrondi n'intervient donc qu'à la lecture et à l'ancrage, jamais en cascade de lectures.
- **RT-I3** (TL-I5) Une accumulation ne change que par un fait. Aucune lecture, aucun avancement d'horloge ne la modifie.
- **RT-I4** (Q4) Erreur de la dissipation : `|valeur lue − valeur exacte| ≤ 1` unité, face à une référence en précision arbitraire, pour toute valeur d'ancrage de module au plus `V_max` (§5) et tout intervalle admis.
- **RT-I5** La valeur lue a le signe de la valeur d'ancrage (ou vaut 0) et un module au plus égal au sien. Le signe est traité par symétrie : `lue(−v) = −lue(v)`.
- **RT-I6** Aucun flottant, aucune horloge, aucun hasard ; `no_std` + `alloc`, aucune dépendance nouvelle ; tout dépassement est refusé (erreur typée), jamais tronqué ni bouclé (D2).
- **RT-I7** Une demi-vie de 0 ms, un instant de lecture antérieur à l'ancrage, une valeur d'ancrage de module supérieur à `V_max` sont refusés, jamais corrigés.
- **RT-I8** Les ancrages et les valeurs d'accumulation sont reconstruits du FactLog et de l'instantané ; l'état d'un régime entre dans l'empreinte d'état sous la forme (valeur, instant d'ancrage), jamais sous celle d'un résultat de lecture.

## 5. Arithmétique de la dissipation (proposition, Q4 : contenu et pas de la table)

Statut des paramètres : **DÉCISION DE CONCEPTION** (le choix de la méthode et de ses largeurs est technique ; il ne fixe aucune valeur du monde). Les constantes de la table sont des **constantes mathématiques**, pas des données du monde.

**Méthode (proposée).** Soit `Δ = t − t₀` (ms du monde, ≥ 0) et `H` la demi-vie (ms, ≥ 1).

1. `n = Δ ÷ H` (demi-vies entières) et `r = Δ mod H`.
2. Si `n ≥ 64`, la valeur lue est 0 (garde de décalage ; pour `|v₀| ≤ V_max < 2^41`, le résultat serait déjà arrondi à 0).
3. Partie fractionnaire `f = ⌊r · 2^48 ÷ H⌋` (entier de 48 bits, calcul sur 128 bits ; `r < H`, donc `f < 2^48`).
4. Facteur `a = ∏ c_j` sur les bits `j` de `f` à 1, où `c_j = 2^(−2^(−j))` pour `j = 1..48`, en virgule fixe `Q0.64` (u64) ; produit sur 128 bits, chaque multiplication suivie d'un décalage de 64 bits (troncature).
5. Valeur lue = `|v₀| · a · 2^(−n)`, arrondie **au plus proche, égalité s'éloignant de zéro**, puis signe de `v₀`.

La « table » est donc de **48 constantes** (`c_1 … c_48`), sans interpolation. Autotest de la table (sans référence externe) : `c_j² = c_{j−1}` à une unité de la dernière décimale près (`|c_j² − c_{j−1}·2^64| ≤ 1,5·2^64` en `Q0.128` : si chaque `c_j` est arrondie au plus proche, l'erreur de `c_j²` est au plus `2^64` et celle de `c_{j−1}·2^64` au plus `0,5·2^64`), avec `c_0 = 1/2`.

**Budget d'erreur** (avant arrondi final) : quantification de `f` : relative `ln 2 · 2^−48 ≈ 2,5·10⁻¹⁵` ; 48 troncatures de produit et constantes à `Q0.64` : relative au plus `≈ 10⁻¹⁷`. Avec `V_max = 2^40` (≈ 1,1·10¹²), l'erreur avant arrondi est inférieure à 0,003 unité ; l'arrondi au plus proche ajoute au plus 0,5 : total < 1, **RT-I4 tient avec une marge**. Le choix « arrondi au plus proche » (et non troncature) est ce qui permet de tenir « au plus une unité » : une troncature seule peut dépasser une unité de l'écart d'approximation.

**Ce que la méthode ne garantit pas** : la monotonie stricte dans le temps (deux instants voisins peuvent, par erreur d'approximation de l'ordre de 10⁻³ unité, s'arrondir dans l'ordre inverse). Elle n'est donc pas un invariant ; si un besoin de monotonie apparaît dans une règle, il fera l'objet d'une décision.

**Méthode alternative, écartée pour l'instant** : table de `2^k` valeurs de `2^(−i/2^k)` avec interpolation linéaire. Erreur relative `≈ 0,06 ÷ 2^(2k)` : pour `V_max = 2^40` il faudrait `k ≥ 21`, soit 2 M d'entrées (≈ 16 Mo) contre 48 constantes. Écartée sur la taille ; reconsidérée seulement si la méthode proposée coûte trop cher au banc.

**Coût** : au plus 48 multiplications 64×64 → 128 bits par lecture, indépendantes du nombre de ticks écoulés ; à mesurer au banc seulement si une lecture apparaît dans un profil (aucune mesure n'est demandée ici).

## 6. Tests prévus

Les quatre premiers portent les identifiants de `temps-logique-et-ticks.md` (§5). Valeurs de demi-vie et de variation des tests : **CHOIX FICTIF** de test, non des règles de jeu.

| Id | Invariant | Énoncé | Type |
| --- | --- | --- | --- |
| TL-T04 | RT-I1 | Pour N racines de hasard, lire une dissipation à chaque tick ou une seule fois à la fin donne la même valeur, au même entier ; la lecture n'écrit rien (l'empreinte d'état est inchangée par les lectures). | métamorphique |
| TL-T05 | A4, RT-I1 | Avancer l'horloge d'une région de 10 ans du monde, avec 10 000 variables en dissipation et aucune lecture, laisse le compteur d'évaluations à 0 ; lire une variable le porte à 1. | propriété |
| TL-T06 | RT-I3 | Pour N racines de hasard, une accumulation ne change entre deux instants que s'il existe un fait qui la modifie dans l'intervalle ; la valeur finale est la somme des variations des faits. | propriété |
| TL-T12 | RT-I4 | Pour des valeurs d'ancrage, des demi-vies et des instants tirés (N racines de hasard), la valeur lue diffère d'au plus une unité d'une référence en précision arbitraire ; cas d'angle : `V_max`, `Δ = 0`, `Δ = H`, `Δ = n·H` pour plusieurs `n`, `Δ = H − 1`, `H = 1`, `H` de 10 ans. | propriété |
| RT-T01 | RT-I4 | Table : `c_j² = c_{j−1}` à la précision de `Q0.64` pour `j = 1..48`, avec `c_0 = 1/2`. | exemple |
| RT-T02 | RT-I5 | Signe et module : `lue(−v) = −lue(v)` ; module lu ≤ module d'ancrage ; 0 reste 0. | propriété |
| RT-T03 | RT-I2 | Réancrage : après un fait de variation, la valeur d'ancrage est la valeur lue à l'instant du fait plus la variation, et une lecture suivante équivaut à une lecture directe depuis ce nouvel ancrage. | propriété |
| RT-T04 | RT-I6, RT-I7 | Refus typés : demi-vie 0, lecture antérieure à l'ancrage, ancrage au-delà de `V_max`, dépassement d'une accumulation en `i64`, intervalle dont le calcul déborderait (`Δ` maximal de 63 bits). | négatif |
| RT-T05 | RT-I8 | Rejeu : le rejeu complet et le rejeu depuis un instantané redonnent les mêmes ancrages et valeurs d'accumulation, donc les mêmes lectures à un instant donné. | propriété |
| RT-T06 | RT-I6 | Reproductibilité : mêmes faits, mêmes lectures, sur N racines de hasard, deux exécutions. | propriété |

**Référence en précision arbitraire de TL-T12.** Elle est écrite **dans le test**, indépendante de la méthode (par exemple développement en série de `2^(−x)` sur des entiers à plusieurs centaines de bits, avec une borne d'erreur propre). Aucune bibliothèque de grands nombres n'est ajoutée au noyau ; l'ajout d'une dépendance de développement est une question pour JF (Q3).

## 7. Décisions de JF du 2026-11-23 (réponses aux questions fermées)

- **Q1** Méthode du §5 acceptée (48 constantes, `f` sur 48 bits, `Q0.64`, arrondi au plus proche).
- **Q2** `V_max = 2^40` accepté ; refus typé au-delà. Stocks et monnaie restent en `i64` plein, hors dissipation.
- **Q3** La référence de TL-T12 est écrite dans le test, sans dépendance nouvelle.
- **Q4** Le composant fournit le calcul et des fixtures de test ; faits de modification réels (types, `x-emitters`, `x-kinds`) et demi-vies viennent avec la première règle qui déclare une variable (phase 2). Amplification et TL-T08 hors périmètre.
- **Q5** Aucune valeur du monde introduite ; toute demi-vie reste « SOURCE À VÉRIFIER » jusqu'à la première règle ([@sterman2000business] ne donne que le cadre).

## 8. Non-objectifs et hors périmètre

- **Amplification** (TL-T07) : suivi actif près du seuil, datation du franchissement au tick exact. Autre module, après celui-ci ; il réutilisera la dissipation et l'accumulation.
- Délais entre régions (TL-T08), dilatation du temps en surcharge (Q6) : inchangés.
- Format de stockage des déclarations et des états : non décidé, non fixé.
- Aucun nom, aucune valeur, aucune durée de jeu dans le noyau : les demi-vies sont des données.

## 9. Sources

- Régimes temporels : [@sterman2000business] (statut `a-verifier`, pages à préciser) ; cadre uniquement.
- Méthode du §5 : aucune source n'est invoquée. `docs/precedents-noyau.md` (c) consigne qu'aucune méthode publiée de demi-vie entière à erreur bornée n'a été trouvée ; la méthode proposée est une construction de conception dont l'exactitude est **démontrée par le test TL-T12**, non par autorité.
- Aucune règle de jeu n'est portée par ce composant : aucune source de jeu n'est requise.
