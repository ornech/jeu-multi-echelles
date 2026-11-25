# Décision : une valeur de catalogue peut être sans source

- **Date** : 2026-11-25
- **Statut** : acceptée
- **Modifie** : `2026-11-23-fiction-documentee-technologique.md` (T1, condition 3) ; `2026-11-22-constitution-et-frontiere-des-regles.md` (R1, portée) ; `CLAUDE.md` (« Règles non négociables ») à l'acceptation
- **Concerne** : `specs/noyau/catalogue-des-vaisseaux.md`
- **Origine** : réponse de JF du 2026-11-25 (« supprimer la contrainte de source », valeurs du catalogue seulement)

## 1. Problème

La condition 3 de la décision sur la fiction technologique exige un statut et une source pour chaque valeur du catalogue. Une propriété de catalogue (masse d'un module, poussée d'un réacteur) n'a souvent aucune source utile ; l'obliger à une base réelle et à un facteur explicite (T1) force à fabriquer une base.

## 2. Décision

**S1.** Une valeur de catalogue peut n'avoir **aucune source** (champ source égal à `aucune`). Son **statut reste obligatoire**.

**S2.** Une valeur sans source porte DÉCISION DE CONCEPTION ou CHOIX FICTIF. Les conditions T1 (base réelle, facteur explicite) ne s'appliquent que si la valeur se déclare FICTION DOCUMENTÉE PROVISOIRE.

**S3.** Une valeur qui cite une source garde les statuts RÉEL, PROJECTION ou SOURCE À VÉRIFIER, et R2 s'applique : aucune référence inventée.

## 3. Limites

- R1 reste entière pour les **règles de comportement** (social, économique, militaire, politique) : aucune règle sans source.
- Une valeur de catalogue ne contredit pas une loi physique (T2 inchangée).
- Une règle qui s'appuie sur une valeur de catalogue sans source hérite de son statut : sa validation (porte G2) le dit.
