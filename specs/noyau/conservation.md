# Composant du noyau : conservation

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation)
- Date : 2026-11-21
- Porte visée : G1 pour CO-I1, I2, I6, I7 ; phase 3 (G3) pour le reste (voir section 10)

## 1. Objet

Représenter tout ce qui se compte (monnaie, effectifs, stocks) en entiers ou en virgule fixe, et garantir les lois de conservation : un transfert ne crée ni ne détruit ; une création ou une destruction est un fait nommé. Porter la provenance : chaque solde monétaire est ventilé en montants entiers par affaire, dont la somme est le solde.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A2 entiers ou virgule fixe, conservation testée | architecture §8 | `docs/decisions/2026-11-20-provenance-etiquetage.md` |
| Étiquetage restreint (transfert sans consentement ; finalité déclarée illégale par la juridiction) | architecture §8 | `docs/decisions/2026-11-20-etiquetage-sans-marque-secrete.md` |
| Règle noyau : pas de flottant pour monnaie, effectifs, stocks | `.claude/rules/noyau.md` | — |

Crédits et biens ne sont jamais additionnés. Les quantités sont des entiers dans l'unité indivisible de chaque type, déclarée en données ; aucune décimale dans le noyau. Pour le crédit, l'unité indivisible est 1/1000 de crédit : 1,587 crédit s'écrit 1587 en interne. Le nombre de décimales de chaque type est une donnée (échelle d'affichage) : 3 pour le crédit ; les autres types sont déclarés dans les données de règles, avec leur source ; la conversion n'a lieu qu'à l'affichage. Les ppm ne servent que pour les taux et les vues dérivées, jamais pour un stock.

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fait de transfert | source, destination, montant entier, affaire d'origine, unité |
| entrée | fait de création ou de destruction | entité, quantité entière, motif nommé |
| entrée | prélèvement | montant x, fraction a/b, détenteur ventilé par affaire |
| entrée | obligation | débiteur, créancier, montant entier, unité, échéance, statut, bénéficiaire du paiement |
| sortie | solde | entier par détenteur et par unité |
| sortie | ventilation | montants entiers par affaire, somme égale au solde |
| sortie | bilan de conservation | somme par unité avant et après, écart nul exigé |

## 4. Invariants

- **CO-I1** Aucune quantité comptée n'est un flottant.
- **CO-I2** Pour une unité donnée, somme des soldes = création cumulée − destruction cumulée.
- **CO-I3** Pour tout détenteur, la somme des montants par affaire égale le solde.
- **CO-I4** Un prélèvement x·a/b est exact en entier : somme des parts = prélèvement ; l'arrondi suit la règle du plus fort reste ; en cas d'égalité, identifiant d'affaire croissant. Voir `docs/precedents-noyau.md` (d).
- **CO-I5** Le regroupement au-delà de N_max affaires est déterministe et conserve la somme (affaire nulle) : les N_max − 1 origines les plus récentes sont gardées, les plus anciennes vont à l'affaire nulle. Ancienneté d'une origine = temps du monde de son dernier crédit reçu par ce détenteur ; égalité : identifiant d'affaire croissant gardé en premier. Cet instant est conservé dans l'instantané.
- **CO-I6** Aucun solde ne passe sous zéro (invariant absolu) ; une dette est une obligation, jamais un solde négatif.
- **CO-I7** Le calcul intermédiaire ne déborde pas : arithmétique large (plus de 64 bits) pour x·a.
- **CO-I9** Une obligation ne modifie aucun solde ; son paiement est un transfert conservé ; pour chaque unité, somme des créances = somme des dettes.
- **CO-I10** L'accord de paiement différé est un fait du monde ; la reconnaissance juridique est décidée par une juridiction ; le bénéficiaire du paiement et le reversement au créancier après une plainte reconnue dépendent de la juridiction, en données. En phase 1, une fixture de juridiction est nécessaire pour les tests ; la règle de bénéficiaire reste « phase 2, source à trouver ».
- **CO-I8** Seuls les deux étiquettes décidées existent ; toute autre est refusée.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| CO-T01 | CO-I2 | Pour N racines de hasard et 100 000 transferts aléatoires, la somme des soldes par unité est inchangée à l'entier près. | propriété |
| CO-T02 | CO-I3 | Après chaque opération d'une suite aléatoire, la somme des montants par affaire de chaque détenteur égale son solde. | propriété |
| CO-T03 | CO-I4 | Pour x, a, b tirés au hasard, la somme des parts prélevées égale exactement l'arrondi entier prescrit de x·a/b. | propriété |
| CO-T04 | CO-I4 | Une égalité de restes entre deux affaires est résolue en faveur de l'identifiant d'affaire croissant, sur N permutations de l'ordre d'entrée. | métamorphique |
| CO-T05 | CO-I5 | Un détenteur reçu avec N_max + 1 affaires est regroupé en N_max entrées ; la somme est conservée et le résultat ne dépend pas de l'ordre d'arrivée, y compris pour des origines dont le dernier crédit date du même instant (égalité : identifiant d'affaire croissant). | métamorphique |
| CO-T19 | CO-I5 | L'origine dont le dernier crédit est le plus récent est conservée au regroupement, les plus anciennes vont à l'affaire nulle ; recevoir un nouveau crédit d'une origine ancienne la rend la plus récente ; l'instant de dernier crédit de chaque origine figure dans l'instantané et le rejeu depuis instantané donne le même regroupement. | propriété |
| CO-T06 | CO-I7 | Le prélèvement de la valeur maximale d'un entier de 64 bits fois une fraction quelconque ne déborde pas et donne le résultat exact d'une référence en précision arbitraire. | propriété |
| CO-T07 | CO-I6 | Un transfert supérieur au solde est refusé, et l'état est inchangé ; aucun solde négatif n'apparaît sur une suite aléatoire. | négatif |
| CO-T08 | CO-I1 | Le noyau ne contient aucun type flottant dans le chemin des quantités comptées (vérification statique ou balayage des schémas). | négatif |
| CO-T09 | CO-I8 | Une étiquette hors des deux décidées est refusée à l'inscription du fait. | négatif |
| CO-T10 | A2 | Crédits et biens : tenter d'additionner deux unités différentes est refusé. | négatif |
| CO-T11 | G1 « conservation sur la longue exécution » | Sur 10 ans du monde × 20 racines de hasard (version d'un an en intégration continue), le bilan de conservation de chaque unité est nul à chaque tick. | porte |
| CO-T12 | G1 + rejeu | Le bilan reconstruit par rejeu complet et par rejeu depuis un instantané est identique au bilan de génération. | porte, métamorphique |
| CO-T14 | CO-I9 | Créer, échoir et solder des obligations aléatoires ne modifie aucun solde ; seul le paiement, un transfert, en modifie. | propriété |
| CO-T15 | CO-I9 | Les créances et les dettes étant stockées séparément (sinon le test est tautologique), pour chaque unité, après toute suite aléatoire d'opérations, somme des créances = somme des dettes. | propriété |
| CO-T16 | CO-I10 | Une obligation dont l'accord n'est pas un fait inscrit est refusée ; le bénéficiaire du paiement est lu dans une fixture de juridiction (phase 1) ; la règle réelle de bénéficiaire est « phase 2, source à trouver ». | négatif |
| CO-T17 | CO-I1, unité | Une quantité hors de l'unité indivisible déclarée est refusée. | négatif |
| CO-T20 | Q2 | La conversion entre l'unité indivisible et l'affichage (échelle d'affichage lue en données) est exacte dans les deux sens : 1587 ↔ « 1,587 » pour le crédit, sur des quantités tirées au hasard, sans flottant. | propriété |
| CO-T18 | Q4 | Un motif de création ou de destruction absent du registre est refusé ; deux motifs de test existent pour G1. | négatif |
| CO-T13 | CO-I2 | Ajouter dans un monde jouet des transferts internes à somme nulle ne modifie aucune somme par unité. | métamorphique |

## 6. Cas limites

- Montant 0 ; fraction a/b = 0 ou 1 ; b = 0 (refusé).
- Détenteur à solde nul avec affaires résiduelles : elles doivent disparaître.
- Solde réparti sur un grand nombre d'affaires juste au seuil N_max ; plusieurs origines dont le dernier crédit date du même instant.
- Fraction de prélèvement inférieure à l'unité indivisible (Q3).
- Transfert d'un détenteur vers lui-même.
- Montants maximaux (débordement à l'addition, pas seulement à la multiplication).
- Obligation échue non payée ; obligation dont créancier et débiteur sont le même détenteur ; plainte reconnue (phase 2).

## 7. Questions ouvertes

- **Q1** Valeur de N_max : fermée par décision de JF du 2026-11-21 : 8, provisoire jusqu'au premier banc d'essai.
- **Q2** Représentation de la virgule fixe : fermée par décision de JF du 2026-11-21. Entiers dans l'unité indivisible de chaque type, déclarée en données ; aucune décimale dans le noyau ; ppm seulement pour taux et vues dérivées. Précision : l'unité indivisible du crédit est 1/1000 de crédit (1,587 crédit = 1587 en interne). Décimales fermées : 3 pour le crédit ; les autres types sont déclarés dans les données de règles, avec leur source (échelle d'affichage).
- **Q3** Arrondi du prélèvement : fermée par décision de JF du 2026-11-21. Une fraction sous l'unité indivisible est arrondie vers le bas, le reliquat reste à la source (prélèvement total = partie entière de x·a/b). Une juridiction pourra définir sa propre règle d'arrondi en phase 2, avec source.
- **Q4** Motifs de création et de destruction : fermée par décision de JF du 2026-11-21. Registre de motifs en données ; motif inconnu refusé ; deux motifs de test pour G1.
- **Q5** Regroupement au-delà de N_max : fermée par décision de JF du 2026-11-21. Garder les N_max − 1 origines les plus récentes ; les plus anciennes vont à l'affaire nulle. Ancienneté = temps du monde du dernier crédit reçu par ce détenteur au titre de cette origine ; égalité : identifiant d'affaire croissant gardé en premier. Cet instant est conservé dans l'instantané. Remplace « garder les N_max − 1 plus gros montants ». Aucun conflit avec `2026-11-20-provenance-etiquetage.md`, qui ne fixe pas la règle de conservation. La durée de conservation de la traçabilité est une règle de jeu : à sourcer en phase 2. Voir `docs/precedents-noyau.md` (d bis).
- **Q6** Dette : fermée par décision de JF du 2026-11-21. Aucun solde négatif (CO-I6 absolue) ; nouvel objet « obligation » (débiteur, créancier, montant, unité, échéance, statut, bénéficiaire du paiement). Plainte, opposabilité, réputation du débiteur et enquête sur le créancier : phase 2, source à trouver ; aucune règle de jeu dans cette spécification.
- **Q7** Détenteurs ventilés : fermée par décision de JF du 2026-11-21. Suivi d'origine pour tous les comptes de crédits (personnages, factions, stations).
- **Q8** Compensation de sommation : sans objet, tout est entier ; [@kahan1965further] n'est utile que pour un cas flottant, exclu ici. À confirmer par la validation de la spécification.
- **Q9** Glossaire : « racine de hasard », « tirage », « empreinte », « obligation » et « en-tête de journal » sont ajoutés au glossaire (`docs/glossaire.md`).

## 8. Sources

- Arithmétique exacte et erreurs d'arrondi : [@kahan1965further] (statut `a-verifier` ; usage limité à la justification du rejet du flottant).
- Provenance et étiquetage : décisions du dépôt, pas de source externe ; sources juridiques réelles : source à trouver (phase 2, avec les règles).

## 9. Réserves à la validation

- **Q8 « compensation de sommation »** : déclarée sans objet (tout est entier) ; à confirmer par la validation. Ne bloque aucun test.
- **N_max = 8** : valeur provisoire jusqu'au premier banc d'essai (Q1). Ne bloque aucun test : la valeur est à revoir au banc.
- **Décimales des types autres que le crédit** : à déclarer dans les données de règles, avec leur source (phase 2). Ne bloque aucun test de la phase 1.
- **Durée de conservation de la traçabilité** : règle de jeu, à sourcer en phase 2. Ne bloque aucun test de la phase 1.

## 10. Report à la phase 3 (confirmé par JF le 2026-11-23)

Aucune exigence n'est modifiée. Faute de règle économique définie (ce que sont les crédits, leur création, leurs prix), les mécanismes suivants sont reportés à la phase 3, porte G3, et ne conditionnent pas G1 :

- CO-I3 à I5 (affaires, arrondi du prélèvement au prorata, regroupement au-delà de N_max) ; tests CO-T02 à T06, CO-T19 ;
- CO-I8 (étiquettes de provenance) ; test CO-T09 ;
- CO-I9, CO-I10 (obligations, dettes) ; tests CO-T14 à T16 ;
- affichage décimal de l'unité indivisible (Q2) ; test CO-T20.

Note de lecture à ne trancher qu'en phase 3 : le traitement d'une affaire nulle occupant l'une des N_max places. Seule la conservation CO-I2 est exigée pour G1.
