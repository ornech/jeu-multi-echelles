# Composant du noyau : conservation

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Représenter tout ce qui se compte (monnaie, effectifs, stocks) en entiers ou en virgule fixe, et garantir les lois de conservation : un transfert ne crée ni ne détruit ; une création ou une destruction est un fait nommé. Porter la provenance : chaque solde monétaire est ventilé en montants entiers par affaire, dont la somme est le solde.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A2 entiers ou virgule fixe, conservation testée | architecture §12 | `docs/decisions/2026-11-20-provenance-etiquetage.md` |
| Étiquetage restreint (transfert sans consentement ; finalité déclarée illégale par la juridiction) | architecture §12 | `docs/decisions/2026-11-20-etiquetage-sans-marque-secrete.md` |
| Règle noyau : pas de flottant pour monnaie, effectifs, stocks | `.claude/rules/noyau.md` | — |

Crédits et biens ne sont jamais additionnés. Les ppm ne sont qu'une vue dérivée, jamais stockée.

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fait de transfert | source, destination, montant entier, affaire d'origine, unité |
| entrée | fait de création ou de destruction | entité, quantité entière, motif nommé |
| entrée | prélèvement | montant x, fraction a/b, détenteur ventilé par affaire |
| sortie | solde | entier par détenteur et par unité |
| sortie | ventilation | montants entiers par affaire, somme égale au solde |
| sortie | bilan de conservation | somme par unité avant et après, écart nul exigé |

## 4. Invariants

- **CO-I1** Aucune quantité comptée n'est un flottant.
- **CO-I2** Pour une unité donnée, somme des soldes = création cumulée − destruction cumulée.
- **CO-I3** Pour tout détenteur, la somme des montants par affaire égale le solde.
- **CO-I4** Un prélèvement x·a/b est exact en entier : somme des parts = prélèvement ; l'arrondi suit la règle du plus fort reste ; en cas d'égalité, identifiant d'affaire croissant.
- **CO-I5** Le regroupement au-delà de N_max affaires est déterministe et conserve la somme (affaire nulle).
- **CO-I6** Aucun solde ne passe sous zéro sauf règle de dette explicite.
- **CO-I7** Le calcul intermédiaire ne déborde pas : arithmétique large (plus de 64 bits) pour x·a.
- **CO-I8** Seuls les deux étiquettes décidées existent ; toute autre est refusée.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature |
| --- | --- | --- | --- |
| CO-T01 | CO-I2 | Pour N graines et 100 000 transferts aléatoires, la somme des soldes par unité est inchangée à l'entier près. | propriété |
| CO-T02 | CO-I3 | Après chaque opération d'une suite aléatoire, la somme des montants par affaire de chaque détenteur égale son solde. | propriété |
| CO-T03 | CO-I4 | Pour x, a, b tirés au hasard, la somme des parts prélevées égale exactement l'arrondi entier prescrit de x·a/b. | propriété |
| CO-T04 | CO-I4 | Une égalité de restes entre deux affaires est résolue en faveur de l'identifiant d'affaire croissant, sur N permutations de l'ordre d'entrée. | métamorphique |
| CO-T05 | CO-I5 | Un détenteur reçu avec N_max + 1 affaires est regroupé en N_max entrées ; la somme est conservée et le résultat ne dépend pas de l'ordre d'arrivée. | métamorphique |
| CO-T06 | CO-I7 | Le prélèvement de la valeur maximale d'un entier de 64 bits fois une fraction quelconque ne déborde pas et donne le résultat exact d'une référence en précision arbitraire. | propriété |
| CO-T07 | CO-I6 | Un transfert supérieur au solde est refusé, et l'état est inchangé. | négatif |
| CO-T08 | CO-I1 | Le noyau ne contient aucun type flottant dans le chemin des quantités comptées (vérification statique ou balayage des schémas). | négatif |
| CO-T09 | CO-I8 | Une étiquette hors des deux décidées est refusée à l'inscription du fait. | négatif |
| CO-T10 | A2 | Crédits et biens : tenter d'additionner deux unités différentes est refusé. | négatif |
| CO-T11 | G1 « conservation sur la longue exécution » | Sur 10 ans du monde × 20 graines (version d'un an en intégration continue), le bilan de conservation de chaque unité est nul à chaque tick. | porte |
| CO-T12 | G1 + rejeu | Le bilan reconstruit par rejeu complet et par rejeu depuis un instantané est identique au bilan de génération. | porte, métamorphique |
| CO-T13 | CO-I2 | Ajouter dans un monde jouet des transferts internes à somme nulle ne modifie aucune somme par unité. | métamorphique |

## 6. Cas limites

- Montant 0 ; fraction a/b = 0 ou 1 ; b = 0 (refusé).
- Détenteur à solde nul avec affaires résiduelles : elles doivent disparaître.
- Solde réparti sur un grand nombre d'affaires juste au seuil N_max.
- Transfert d'un détenteur vers lui-même.
- Montants maximaux (débordement à l'addition, pas seulement à la multiplication).
- Virgule fixe : arrondi de conversions entre échelles.

## 7. Questions ouvertes

- **Q1** Valeur de N_max : 8 est proposé par la décision ; à confirmer par JF. Bloque CO-T05.
- **Q2** Représentation de la virgule fixe (échelle décimale ou binaire, nombre de décimales par type de quantité) : non décidée. Bloque CO-T03, CO-T12.
- **Q3** Règle exacte d'arrondi du prélèvement (plus fort reste est décidé) : le reliquat va-t-il à la source ou à la destination quand l'arrondi n'est pas nul ? Bloque CO-T03.
- **Q4** Quand une quantité est consommée par une règle (effectifs qui meurent, stocks consommés), quel motif nommé ? Le registre des motifs de création et de destruction n'existe pas. Bloque CO-I2.
- **Q5** Ordre de regroupement des affaires dans l'affaire nulle : quelle clé de tri ? Bloque CO-T05.
- **Q6** Dette explicite : permise en phase 1 ? Sinon, CO-I6 est absolue. Bloque CO-T07.
- **Q7** Détenteurs concernés par la ventilation (comptes de personnages seuls, ou aussi factions et stations) ? Bloque l'étendue de CO-T02.
- **Q8** Compensation de sommation (erreur cumulée) : sans objet si tout est entier ; à confirmer pour la virgule fixe. [@kahan1965further] n'est utile que pour un cas flottant, exclu ici.
- **Q9** Le terme « affaire » et le type de montant sont au glossaire (`docs/glossaire.md`) ; « graine », « tirage » et « empreinte » n'y figurent pas. À ajouter avant tout usage dans le code.

## 8. Sources

- Arithmétique exacte et erreurs d'arrondi : [@kahan1965further] (statut `a-verifier` ; usage limité à la justification du rejet du flottant).
- Provenance et étiquetage : décisions du dépôt, pas de source externe ; sources juridiques réelles : source à trouver (phase 2, avec les règles).
