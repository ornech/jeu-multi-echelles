# Plan de code proposé : contrats de livraison et stations provisoires

- **Statut** : validé par JF le 2026-12-07
- **Spécification** : `specs/noyau/contrats-de-livraison-et-stations-provisoires.md`
- **Aucun code ne doit être écrit avant validation de la spécification et de ce plan.**

## 1. Ordre d'implémentation

1. Ajouter le modèle de compte personnel, sans modifier la caisse d'une station.
2. Ajouter la déclaration et l'état des contrats de livraison.
3. Ajouter l'affectation immuable d'un contrat à un personnage, un vaisseau et un caisson.
4. Ajouter le manifeste et le contrôle documentaire.
5. Ajouter l'intention de police demandant une inspection physique.
6. Ajouter la comparaison du bien et de la quantité avec la tolérance déclarée.
7. Ajouter l'échec, la saisie et le transfert de propriété après inspection.
8. Ajouter la livraison conforme et le transfert de crédits.
9. Ajouter les données de tolérance des biens et les contrats de la fixture.
10. Ajouter la projection du plan provisoire côté chargeur de lieux et côté client.

## 2. Modules Rust pressentis

Les noms sont des propositions, conformes à la structure du dépôt :

```text
crates/kernel/src/delivery_contracts/
crates/kernel/src/personal_accounts/
crates/kernel/tests/delivery_contracts.rs
crates/kernel/tests/personal_accounts.rs
```

Le noyau ne lira aucun fichier directement. Les contrats, tolérances, comptes et plans entreront par les ports de données existants.

## 3. Faits à schématiser

Les schémas seront ajoutés avant les tests d'intégration :

- `delivery.contract.declared`
- `delivery.contract.accepted`
- `delivery.documents.presented`
- `delivery.inspection.requested`
- `delivery.inspection.completed`
- `delivery.cargo.seized`
- `delivery.contract.completed`
- `delivery.contract.failed`
- faits d'ouverture, de débit et de crédit du compte personnel

Les faits existants `cargo.container.loaded`, `cargo.container.unloaded` et `value.transferred` seront réutilisés ; aucun doublon de transport de valeur ne sera créé.

## 4. Données à ajouter

Les identifiants resteront dans les données :

- tolérance de chaque bien ;
- contrats disponibles par station ;
- montant et échéance de chaque contrat ;
- plan provisoire et ses sections ;
- convention et motifs du compte personnel ;
- juridiction et capacité de décision de la police, lorsque cette règle sera séparée.

Les montants, biens, stations, personnages et plans concrets ne seront jamais nommés dans le noyau.

## 5. Tests par incrément

Chaque incrément doit commencer par un test rouge correspondant à un critère `DL-T`. Les tests obligatoires couvriront :

- absence de plan et plan déclaré ;
- visibilité locale ;
- double affectation ;
- manifeste immuable ;
- contrôle documentaire ;
- inspection conditionnelle ;
- tolérance à zéro, sous tolérance et au-delà ;
- bien différent ;
- saisie après inspection ;
- livraison et paiement atomiques ;
- refus sans modification du FactLog ;
- conservation des biens et des crédits ;
- rejeu depuis instantané.

## 6. Garde-fous avant code

Avant le premier incrément :

- valider la spécification principale ;
- valider ce plan ;
- écrire les scénarios Gherkin dans `crates/kernel/tests/features/` ;
- déclarer les types de faits dans `schemas/facts/` ;
- ajouter les données de fixture ;
- vérifier qu'aucun identifiant concret n'est codé dans `crates/kernel/`.

Le plan provisoire de station ne sera pas implémenté dans Godot avant que le contrat de vue des plans de station soit raccordé au serveur.
