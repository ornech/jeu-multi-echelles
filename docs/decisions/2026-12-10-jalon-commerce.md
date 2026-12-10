# Décision acceptée : ouverture et arbitrages du jalon Commerce

- **Date** : 2026-12-10
- **Statut** : acceptée par JF le 2026-12-10 (réponses aux formulaires d'arbitrage de l'audit)
- **Origine** : référentiel « SILLAGE — Jalon Commerce » fourni par JF ; audit du dépôt du 2026-12-10.
- **Modifie** : `docs/feuille-de-route.md` (phase ajoutée) ;
  `specs/noyau/contrats-de-livraison-et-stations-provisoires.md` (remplacée, voir A3).

## Contexte

Le référentiel fixe les décisions fonctionnelles du jalon (comptoir, terminal, contrats
fractionnables, conteneurs standard, manutention, MFD cargo, réception automatique, Datapad).
L'audit a relevé des conflits avec l'existant validé et des anomalies du noyau. JF a tranché :

| Id | Question | Décision |
|---|---|---|
| A1 | Ouverture du jalon | Phase « 3 bis. Commerce » ajoutée à la feuille de route |
| A2 | Découpage des spécifications | Une spécification par bloc B1 à B8 (≈ 3 000 mots chacune au plus) |
| A3 | Spécification des contrats du 2026-12-07 | Remplacée par la spécification du bloc B3 ; l'ancienne et son `.feature` sont conservés sans modification |
| A4 | Décision CC1–CC8 | Acceptée telle quelle ; CC8 sera aligné sur la réception en zone de dépose |
| A5 | Débit du paiement | Le client donneur d'ordre est débité, le personnage crédité, dans le même système de crédits ; conservation testée |
| A6 | Base de la rémunération | Quantité × tarif de fret, valeur de catalogue provisoire |
| A7 | Contrôle de police | Conservé en amont de la réception automatique |
| A8 | Masse cargo et vol | Exception physique provisoire : `docs/decisions/2026-12-10-masse-cargo-sans-effet.md` |
| A9 | Ordre de travail | Par dépendances : socle monétaire, B3, B1 et B2, B4, B5, B7, B6 et B8 |
| A10 | Négociation | Règle simple provisoire : acceptation jusqu'à une marge maximale, refus au-delà |
| A11 | Défaut d'arrimage | Dommage tiré par hasard à compteur, probabilité et fraction en valeurs de catalogue provisoires |
| A12 | Réputation | Points entiers cachés, globaux et par client, règle simple provisoire, module distinct des relations entre organisations |

## Conséquences

- Chaque bloc suit le cycle spécification validée par JF, puis code.
- Le moment du contrôle de police (départ ou arrivée) se tranche dans la spécification de B7.
- Les valeurs de A6, A10, A11 et A12 sont des valeurs de catalogue : statut obligatoire, source facultative.
