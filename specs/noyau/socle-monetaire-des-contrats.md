# Composant du noyau : socle monétaire des contrats de livraison

- Statut : validée par JF le 2026-12-10
- Date : 2026-12-10
- Code : non commencé
- Porte visée : phase 3 bis (Commerce), étape 1 de l'ordre A9 de `docs/decisions/2026-12-10-jalon-commerce.md`
- Met en œuvre les arbitrages A5 (débit du payeur et crédit du transporteur dans un même système de crédits) et A6 (paiement = quantité × tarif de fret) de `docs/decisions/2026-12-10-jalon-commerce.md`
- Suppose : `specs/noyau/comptes-des-proprietaires.md` (comptes des propriétaires, factures, dettes) et `specs/noyau/conservation.md` (grand livre)
- Remplace la section 6 « Compte personnel » de `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`, qui n'est pas modifiée (A3)
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Aujourd'hui, une livraison réussie crédite un solde personnel tenu à part, sans débiter personne : des crédits naissent à chaque livraison. Ce module fait du paiement d'un contrat un transfert entre deux comptes du système de crédits existant, sans création ni perte de crédits.

## 2. Périmètre

Dans le périmètre :

- le payeur, le bénéficiaire et le montant du paiement d'un contrat livré ;
- le cas où le payeur ne peut pas tout payer ;
- la suppression du solde personnel séparé ;
- le tarif de fret par marchandise dans le catalogue.

Hors périmètre, renvoyé à la spécification B3 (contrats) :

- les contrôles d'acceptation (délai, capacité), déjà décrits au §4.2 de l'ancienne spécification ;
- l'exécution des scénarios de l'ancienne spécification.

Ce découpage garde l'étape 1 limitée à l'argent ; B3 reprend tout le cycle du contrat.

## 3. Règles

### 3.1 Payeur

Le payeur est la station de destination : c'est elle qui exprime le besoin satisfait par la livraison. Elle paie depuis son compte de station (`ACCOUNT_OPENED`).

### 3.2 Bénéficiaire

Le bénéficiaire est le compte de propriétaire (`OWNER_ACCOUNT_OPENED`) du transporteur :

- le personnage, quand il livre lui-même ;
- l'organisation propriétaire du vaisseau, pour un transporteur autonome.

Il n'existe plus de solde personnel hors du système de crédits : un seul compte par propriétaire.

### 3.3 Montant

Montant = quantité livrée (kg) × tarif de fret de la marchandise (crédits par kg).

Le tarif appliqué est d'abord celui de la paire de zones de fret (`specs/noyau/contractualisation.md`, section 3.1) ; le tarif du catalogue sert à défaut.

Le tarif de fret du catalogue est un champ du catalogue des biens (`data/catalogue/bien.json`), un par marchandise, avec son statut. C'est une valeur de catalogue : la source est facultative, le statut obligatoire (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`). Le montant est en millièmes de crédit, entier.

Le montant est fixé à l'acceptation et inscrit dans le contrat ; une variation ultérieure du tarif ne le change pas.

Valeur initiale : 1 crédit par kg pour toutes les marchandises, statut CHOIX FICTIF, provisoire (JF, 2026-12-10).

### 3.4 Payeur insuffisamment pourvu

Le paiement passe par le mécanisme de facture existant (`BILL_ISSUED`) : le payeur paie ce que sa caisse permet ; le reste devient une dette du payeur envers le bénéficiaire. Aucun crédit ne se crée ni ne se perd.

### 3.5 Absence de paiement

Aucun paiement pour un contrat échoué, expiré ou une livraison refusée.

## 4. Faits

Aucun nouveau type de fait. Le paiement est un fait `BILL_ISSUED` existant, avec pour motif comptable un nouveau motif de catalogue `contract.payment` (sens : transfert). Le fait de livraison réussie ne porte plus de montant crédité à part.

Le type de fait qui portait le solde personnel, s'il existe, n'est plus émis ; les faits déjà enregistrés ne sont pas modifiés (rejeu : ils restent lisibles, sans effet sur les comptes).

## 5. Invariants

- SM-I1 : le total des crédits est le même avant et après un paiement de contrat.
- SM-I2 : le débit du payeur plus la dette inscrite égale le montant du contrat.
- SM-I3 : un contrat livré produit exactement un paiement ; un contrat non livré n'en produit aucun.
- SM-I4 : même racine de hasard, mêmes faits, mêmes soldes (reproductibilité).

## 6. Critères d'acceptation

Scénarios proposés dans `specs/noyau/socle-monetaire-des-contrats.feature`, à déplacer dans `crates/kernel/tests/features/` après validation.

## 7. Simplifications provisoires

- Tarif de fret fixe par marchandise, sans dépendance à la distance, au délai ou au risque. Phénomène qui le remplacera : prix du fret formé par l'offre et la demande de transport (bloc B5, négociation, et suivants). Champ `provisoire` dans le catalogue ; étiquette `@simplification` dans le `.feature`.

## 8. Choix techniques signalés

- Transporteur autonome payé sur le compte de son organisation propriétaire (confirmé par JF le 2026-12-10).
- Contrôles d'acceptation déplacés vers B3 (découpage).
