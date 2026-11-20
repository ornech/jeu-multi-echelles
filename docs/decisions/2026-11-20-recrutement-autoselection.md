# Décision : recrutement par autosélection et matérialisation des PNJ

- **Date** : 2026-11-20
- **Statut** : acceptée
- **Modifie** : `2026-11-20-postes-competences-organisations.md` (section 5, recrutement)

## Principe

Les candidats qui se présentent dépendent de l'offre et de son émetteur : réputation du capitaine, état du vaisseau, faction d'affiliation, activité supposée. Autosélection (roy1951thoughts) et différences compensatrices (rosen1986theory).

## Algorithme

1. Publication de l'offre : poste, rémunération, durée, destination, risques déclarés (éventuellement mensongers).
2. Perception de l'offre par chaque cohorte de la station, à travers ses croyances : réputation du capitaine auprès de ce public, état apparent du vaisseau, faction, légalité supposée.
3. Évaluation par profil : rémunération comparée aux options locales ; risque perçu comparé à la tolérance au risque ; compatibilité des normes (A13) ; intérêt de carrière ; situation personnelle.
4. Tirage du nombre de candidats par cohorte (binomial, A5), puis de leurs caractéristiques dans la distribution des candidats, pas dans celle de la population. Tirages reproductibles (A1).
5. Matérialisation des candidats en individus, retirés de leur cohorte (conservation, A2). Le capitaine ne voit que leurs signaux ; la compétence réelle reste cachée.
6. Les candidats non recrutés retournent dans leur cohorte après le départ du joueur (A3).

C'est la voie générale de création de nouveaux PNJ : ils naissent d'un besoin du monde (offre, enquête, rencontre), avec un profil cohérent avec le lieu et la situation.

## Passé des PNJ matérialisés

La matérialisation produit un fait présent décrivant le passé de l'individu (exemple : mandat émis il y a trente jours, enregistré au moment de la matérialisation). Les enquêtes ne trouvent que ce qui a été matérialisé. À confirmer par prototype en phase 3.

## Condition

Distributions de population par station (compétences, tolérance au risque, normes, situations personnelles), plausibles et autant que possible sourcées. Travail de contenu à prévoir.
