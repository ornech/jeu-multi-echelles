# Décision : systèmes du vaisseau et dégradation

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-materiaux-et-reparations.md`, `2026-11-25-standardisation-des-modules.md`
- **Concerne** : gestion du vaisseau ; modèle de croyances (A8) ; multi-résolution (A3) ; provenance (A9) ; `2026-11-20-facteurs-humains.md`

## 1. Découpage

- Systèmes : propulsion (réacteur à fusion), énergie, évacuation de la chaleur (contrainte majeure dans le vide, gilmore2002thermal), support vie, structure et blindage, capteurs et communications, navigation, soute, médical, sécurité.
- Deux niveaux seulement : système et composants principaux. Une pièce n'existe individuellement que si elle compte.
- Multi-résolution : vaisseaux des joueurs et vaisseaux proches d'un joueur simulés composant par composant ; les autres au niveau de la flotte, de façon statistique.

## 2. Dégradation

- Taux de défaillance selon la courbe en baignoire ; modélisation par la loi de Weibull (weibull1951statistical).
- Usure en régime d'accumulation, accélérée par l'environnement (radiations, éruptions solaires, micrométéorites, cycles thermiques).
- Conditions latentes (fatigue, maintenance bâclée) : HEART et modèle de Reason.

## 3. État réel caché

- Le moteur connaît l'état réel ; l'équipage ne connaît que l'état perçu (instruments, inspections, indices).
- Un instrument peut être en panne et donner une indication fausse.
- Une inspection produit une croyance avec une confiance qui dépend de la compétence de l'inspecteur et du temps passé.

## 4. Propagation des défaillances

- AMDE (milstd1629a) : modes de défaillance et effets par composant.
- Arbres de défaillance (nureg0492) : combinaison des pannes jusqu'à l'incident.
- Dépendances entre systèmes décrites en données, par type de vaisseau.

## 5. Consommables et pièces

- Combustible, réactifs du support vie, eau, pièces détachées : achetés, volés, revendus, avec provenance (A9).
- Pièces non approuvées ou contrefaites (faa-ac21-29) : défaillance prématurée réaliste.

## Décisions intéressantes

Investissement dans l'entretien ; confiance dans les instruments ou inspection ; pièce neuve, d'occasion ou d'origine douteuse ; placement de la redondance.

## Délégué

Entretien courant par le chef mécanicien (ordre permanent) ; consignation au journal de bord par le robot.

## Frontière

Décision de partir avec une panne et maintenance différée : décision suivante (liste minimale d'équipements).
