# Décision : provenance, étiquetage, arrondi et usage de la vérité

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-etiquetage-sans-marque-secrete.md`
- **Modifie** : `2026-11-20-arbitrages-cas-usage.md` (section 1)
- **Concerne** : architecture §8 (A9) ; exigences A2, A8 ; cas C1 (Q7), C2 (Q2, Q3, Q7), C3 (Q2), C5, C6 (Q9), C7 (Q5)
- **Origine** : revue des cas C1 à C11 : sept cas posent des variantes des mêmes questions

## 1. Problème

L'arbitrage acté fixe la propagation au prorata de fractions étiquetées par affaire, un plafond d'étiquettes et des enquêteurs qui ne lisent jamais cette vérité. Il laisse ouverts : qui pose l'étiquette et sur quelle part ; comment arrondir sans créer ni perdre de valeur ; si les biens portent la même structure ; quelle règle lit la vérité, faute de quoi elle n'a aucun effet de jeu.

## 2. Pose de l'étiquette

- **Option A (recommandée)** : le moteur du monde appose l'étiquette de l'affaire au moment du fait de transfert, d'après une table de données qui désigne les circonstances concernées (transfert sans consentement, finalité déclarée illégale par la juridiction, opération marquée secrète par l'ordre de mission). L'étiquette porte sur la totalité de la valeur transférée dans ces circonstances. Une part n'est partielle qu'après mélange.
- **Option B (écartée)** : l'émetteur de l'intention choisit l'étiquette. La provenance deviendrait un choix du joueur, contraire à A8.
- L'origine politique d'un financement (C3, Q2) n'est pas une étiquette : elle se remonte par la chaîne des comptes.

## 3. Représentation, arrondi, biens

- **Option 1** : fractions en parties par million, somme 1 000 000. L'arrondi crée ou perd de la valeur attribuée à une affaire.
- **Option 2 (recommandée)** : pour chaque solde ou stock, des **montants entiers par affaire** dont la somme égale le solde (au plus N_max entrées, le reste regroupé dans l'affaire nulle). Un transfert de x depuis un solde b prélève, pour chaque affaire, la part x·a/b arrondie par la méthode du plus fort reste ; une égalité est départagée par l'identifiant d'affaire croissant. La somme des parts vaut x exactement. Les fractions en ppm deviennent une vue dérivée, pour l'affichage et les tests.
- Conséquences : la conservation par affaire est exacte (borne 0 pour C2-T05) ; le produit montant par montant peut dépasser 64 bits, arithmétique entière large à tester ; le schéma `value.transferred` v1 change (aucun fait enregistré, pas de migration).
- **Biens** : `goods.transferred` porte la même structure, en quantités entières par affaire.
- **Conversion à la vente** : l'étiquette reste attachée à l'objet qui la porte. Vendre un bien étiqueté ne salit pas les crédits reçus ; l'acheteur détient le bien étiqueté. Le blanchiment porte donc sur la piste observable (écritures, registres), pas sur la vérité du moteur. À confirmer lors de la validation (C2, E2).

## 4. Usage de la vérité de provenance

- La vérité est lue par : les tests (mesure d'exactitude d'un enquêteur, tests métamorphiques) ; les règles d'**instruments** (audit, analyse d'une marchandise) qui émettent des faits de perception avec une probabilité de détection tirée dans les données.
- Aucune autre règle ne la lit. Les enquêteurs, juges et autorités agissent sur leurs croyances.
- Conséquence assumée : le plafond N_max n'a d'effet que sur ces lecteurs.
- **Option réservée** : supprimer les étiquettes et recalculer la vérité à la demande depuis le journal des transferts (`causation_id`). À réévaluer après le banc d'essai.

## 5. Tests à ajouter ou modifier

C1-T04, C2-T04, C2-T05, C2-T19, C3-T21, C5-T19 : invariants sur les montants entiers par affaire (somme égale au solde, ordre de regroupement déterministe, aucune création de valeur).
