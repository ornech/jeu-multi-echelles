# Composant du noyau : entreprise agricole minimale

- **Statut** : validée par délégation explicite de JF le 2026-12-08
- **Date** : 2026-12-08
- **Porte visée** : premier incrément économique
- **Décision servie** : `docs/decisions/2026-12-08-economie-decentralisee.md`
- **Suppose** : `specs/noyau/marche-de-station.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/service-de-ravitaillement.md`, `specs/noyau/application-des-regles.md`

## 1. Objet

Faire fonctionner une entreprise agricole existante comme organisation autonome :
elle observe un besoin accessible, décide selon sa politique, s'approvisionne,
produit, publie une offre et vend ; le marché, la logistique et les comptes
enregistrent les conséquences.

Le composant réutilise l'organisation, l'acteur, le poste, la fonction et la
règle de décision d'acteur existants. Il ne crée pas d'entité d'agent
économique.

Hors périmètre : faillite, investissement, salaires, démographie, concurrence,
négociation, tarification dynamique, spéculation, flotte globale et capacité
agricole calculée à partir d'une population.

## 2. Entités et responsabilités

| Entité existante | Responsabilité dans ce composant |
|---|---|
| Organisation | propriétaire des intrants, de l'installation, du stock et du compte selon ses statuts |
| Acteur et fonction | décideur autorisé par les statuts |
| Règle de décision d'acteur | lit les connaissances accessibles et produit la décision du PNJ |
| Marché de station | stock local, prix affiché, demande et échéance |
| Crédit | paiement de l'approvisionnement et de la vente |
| Contrat de livraison | destination, quantité et rémunération fixe du transport |
| Service de ravitaillement | exécution du transport déjà accepté |
| Moteur | conservation, capacité, propriété, atomicité, délais et refus |

Une station ou une population peut avoir un besoin ; elle n'est pas pour autant
propriétaire de l'entreprise agricole.

## 3. Données minimales

Chaque valeur est une **DÉCISION DE CONCEPTION** ou un **CHOIX FICTIF**
provisoire jusqu'à remplacement par des données sourcées ou calibrées.

Une fiche d'entreprise agricole déclare :

- l'organisation propriétaire ;
- l'établissement et l'installation agricole ;
- le poste et la fonction du décideur ;
- le bien produit ;
- les intrants et leurs quantités par cycle ;
- la quantité produite par cycle ;
- la durée du cycle ;
- la capacité maximale de cycles par période ;
- le stock minimal de réserve ;
- la politique d'approvisionnement, de réserve et de vente ;
- la caisse utilisable selon les statuts.

Le contrat de transport déclare en plus `payment`, montant fixe entier en
crédits, payé à la livraison conforme. Ce montant n'est ni calculé par le
moteur ni modifié par le prix affiché.

## 4. Cycle de décision

À chaque échéance déclarée :

1. la règle d'information rend accessibles au décideur les besoins et les
   publications autorisés ;
2. la règle de décision lit uniquement ces connaissances et la politique de
   l'organisation ;
3. elle produit une décision d'acteur pour acheter les intrants, attendre,
   produire, publier ou vendre ;
4. le moteur vérifie permissions, caisse, stocks, capacité, propriété,
   réservation et compatibilité temporelle ;
5. en cas d'acceptation, les faits de réservation ou d'exécution sont produits
   atomiquement ;
6. le marché et la comptabilité appliquent les conséquences ;
7. une livraison conforme produit le paiement fixe du contrat et le stock de
   destination.

Une opportunité connue mais non choisie ne crée aucun contrat. Une publication
non connue ne peut pas être choisie par cet acteur. Une décision refusée ne
change ni stock, ni caisse, ni réservation, ni `FactLog` de la région.

## 5. Politiques initiales

Ces politiques sont des données de référence pour le premier scénario, pas des
règles universelles :

1. acheter les intrants manquants si la caisse le permet ;
2. ne lancer qu'un cycle dont tous les intrants sont disponibles ;
3. préserver le stock minimal avant de vendre ;
4. publier le surplus après constitution de la réserve ;
5. accepter un contrat de transport seulement si le vaisseau, le caisson et
   la rémunération fixe sont accessibles à l'acteur ;
6. ne pas remplacer une décision impossible par une décision optimale.

Une variante de politique peut donc produire un arrêt, une pénurie ou une vente
refusée sans constituer une erreur du moteur.

## 6. Invariants

- aucune quantité négative ;
- aucun intrant consommé deux fois ;
- aucune production sans intrants réservés et cycle accepté ;
- aucune production au-delà de la capacité déclarée ;
- aucun stock vendu depuis une réserve protégée ;
- aucun paiement sans transfert correspondant ;
- aucune rémunération de transport avant livraison conforme ;
- paiement et livraison sont atomiques ;
- un contrat, un caisson et une capacité de vaisseau ne sont engagés qu'une fois ;
- un refus laisse l'état inchangé ;
- le rejeu des faits reproduit le même état ;
- une règle de décision ne lit aucune vérité inaccessible à l'acteur.

Ces invariants sont techniques. Les seuils de réserve, priorités et choix de
vente sont des politiques configurables et ne sont pas vérifiés comme
optimaux.

## 7. Critères d'acceptation

- `EA-T01` Une entreprise dont les intrants accessibles sont suffisants accepte
  un approvisionnement et un cycle.
- `EA-T02` Un intrant absent ou une caisse insuffisante refuse l'opération sans
  stock négatif ni réservation résiduelle.
- `EA-T03` Un cycle accepté consomme exactement les intrants déclarés et ajoute
  exactement la production déclarée.
- `EA-T04` Une entreprise protège sa réserve selon sa politique et refuse une
  vente qui la franchirait.
- `EA-T05` Une publication n'engendre aucun transport sans connaissance,
  acceptation et réservation distinctes.
- `EA-T06` Un contrat accepté transporte la quantité déclarée et verse le
  paiement fixe au transporteur à la livraison conforme.
- `EA-T07` Une règle de décision exécutée par le moteur ne peut utiliser qu'une
  connaissance accessible à l'acteur.
- `EA-T08` Une décision sous-optimale mais faisable est exécutée et ses
  conséquences sont observables.
- `EA-T09` L'exécution et le rejeu produisent les mêmes faits et le même état.

## 8. Choix différés

Les recettes, unités particulières, valeurs initiales, délais, capacités,
catalogue agricole complet et mécanismes de rémunération des équipages restent
à définir dans les données des prochains incréments. Aucun de ces choix
différés ne doit être codé en dur.
