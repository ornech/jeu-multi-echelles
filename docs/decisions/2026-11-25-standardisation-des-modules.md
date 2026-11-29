# Décision : les modules de vaisseau sont standardisés

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par `2026-11-29-mfd-et-installations-de-bord.md`, `2026-11-29-prereglages-et-emplacements.md`
- **Modifie** : `2026-11-20-systemes-vaisseau.md` (section 1, composants principaux) à l'acceptation
- **Concerne** : `specs/noyau/catalogue-des-vaisseaux.md` ; `2026-11-20-cadre-etendue-epoque.md`
- **Origine** : réponse de JF du 2026-11-25

## 1. Problème

Le catalogue doit dire si un module (équipement interchangeable monté sur un vaisseau) peut équiper n'importe quel vaisseau, ou si chaque type de vaisseau impose ses emplacements et ses interfaces.

## 2. Décision

**M1.** La standardisation a réussi : un module d'un modèle donné est compatible avec tout vaisseau dont un système prévoit sa catégorie. Le catalogue ne contient ni emplacement typé, ni table de compatibilité.

**M2.** Statut : CHOIX FICTIF, hypothèse sur l'organisation industrielle du monde, non sourcée. Elle ne contredit aucune loi physique.

**M3.** Conséquence : un vaisseau est décrit par ses systèmes prévus ; un système prévoit une catégorie et une quantité de modules (vue 7 du MCD, inchangée).

## 3. Ce que cette décision ne dit pas

Les limites physiques (masse, puissance, chaleur évacuée) restent des propriétés calculées ; une règle peut refuser une combinaison qu'un vaisseau ne supporte pas. La standardisation ne rend pas toute combinaison viable.
