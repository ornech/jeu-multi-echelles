# Décision : économie décentralisée portée par les organisations existantes

- **Date** : 2026-12-08
- **Statut** : acceptée par délégation explicite de JF du 2026-12-08
- **Concerne** : `docs/architecture.md`, `docs/decisions/2026-11-25-decisions-pnj-par-regle.md`, les composants du marché, des crédits, des contrats et de la production
- **Origine** : validation de la synthèse consolidée de l'expérimentation économique par JF le 2026-12-08

## 1. Objet

Cette décision ferme la conception économique expérimentale et fixe le cadre du
premier incrément : une boucle économique complète, décentralisée et
reproductible, sans recherche d'optimalité.

## 2. Décision

### D1. Porteur des responsabilités

Il n'existe pas d'entité `EconomicAgent`. Les responsabilités économiques sont
portées par les entités déjà définies :

- l'organisation possède ou contrôle les ressources selon ses statuts ;
- l'acteur, son poste et sa fonction portent la décision ;
- la règle de décision d'acteur applique la politique de l'organisation ;
- le moteur vérifie la faisabilité et produit les conséquences.

Une organisation n'est pas confondue avec son établissement, son lieu d'opération
ou sa population.

### D2. Décision des PNJ

L'architecture actuelle des décisions des PNJ est conservée. Les règles de
décision d'acteur du moteur produisent les décisions des PNJ selon le mécanisme
déjà accepté ; aucun pipeline concurrent ni validateur spécial n'est introduit.

La règle ne peut lire que les connaissances accessibles à l'acteur décideur :
faits de perception, provenance, date d'acquisition et statut de validité.
L'exécution dans le moteur ne donne pas à l'acteur l'accès à la vérité du monde.
Une simplification qui fournit directement une information distante doit être
marquée provisoire et remplacée par la projection de connaissances prévue.

### D3. Frontière moteur / politique

Le moteur garantit seulement les invariants techniques : conservation,
entiers ou virgule fixe, limites de capacité, disponibilité, atomicité,
délais, propriété, permissions, déterminisme et rejeu.

Les politiques économiques sont des données de l'organisation ou du poste :
priorités, seuils de réserve, choix de production, vente, approvisionnement,
transport et prise de risque. Le moteur ne les optimise pas, ne les corrige pas
et ne les remplace pas lorsqu'elles créent une pénurie ou une perte.

### D4. Première boucle commerciale

Le premier incrément couvre, avec les mécanismes existants :

```text
besoin → décision → approvisionnement → production → vente → conséquences économiques
```

Le contrat de transport reçoit dès cette boucle une rémunération fixe déclarée
dans le contrat. Elle est versée à la livraison conforme, sans tarification
dynamique, courtage ni négociation.

### D5. Périmètre différé

Restent hors de cette décision : concurrence entre transporteurs, prix
dynamiques négociés, faillite, investissement complet, démographie réactive,
flotte globale, comportements complexes, catalogue exhaustif et simulation
individuelle de la population.

## 3. Conséquences

- Une décision économiquement mauvaise mais techniquement faisable est
  acceptée et ses conséquences sont enregistrées.
- Une décision techniquement impossible est refusée sans modification d'état.
- Une opportunité publiée ne déclenche jamais automatiquement un transport.
- Une rémunération fixe n'est pas un prix du marché : elle appartient au contrat.
- Les paramètres expérimentaux restent des données provisoires tant qu'une
  spécification ne leur attribue pas un autre statut.

## 4. Validation et traçabilité

Cette décision est validée dans le cadre de la délégation explicite de JF.
Elle ne modifie aucune décision architecturale acceptée ; elle précise leur
application à l'économie.
