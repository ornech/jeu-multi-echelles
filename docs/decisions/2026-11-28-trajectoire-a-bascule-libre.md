# Décision : trajectoire à bascule libre

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Modifie** : `2026-11-28-cadrage-du-transport.md` (trajet en ligne droite : §1, ligne « Mars entre les deux lunes », et §2, points 7 et 8) ; `2026-11-25-acceleration-des-vaisseaux.md` (§ « Durées de trajet » : la formule t = 2 √(d / a) ne vaut qu'entre deux lieux à l'arrêt), 
- **Origine** : réponses de JF du 2026-11-28 à des questions fermées ; rédaction de Claude ; acceptée par JF le 2026-11-28
- **Raison du changement** : le vol ignore la vitesse des lieux, ce qui interdit de rejoindre un objet mobile (secours d'un vaisseau à la dérive)

## 1. Choix de JF

| Point | Choix |
| --- | --- |
| calcul de vol | sans gravité ; le vaisseau arrive à la position **et à la vitesse** du lieu visé |
| poussée | à fond tout le trajet, dans deux directions ; l'instant du changement (la bascule) est calculé |
| portée | trajets et secours ; le secours lui-même est spécifié avec la navigation |
| attente d'un créneau de départ | non retenue |
| paramètres de vaisseau | aucun ajouté |
| ordre | vol et carte des vaisseaux en mouvement menés ensemble |

## 2. Constats qui ont servi au choix

Étude de l'extraction du simulateur Orbiter et de trois fichiers du même dépôt : il ne contient pas de calcul automatique de rendez-vous, mais des instruments (alignement des plans, synchronisation des orbites, plus proche passage) pour des poussées brèves sous gravité. Aucun code n'en est repris.

Essais hors dépôt, en flottants, entre les lunes de Mars :

| Comparaison | Résultat |
| --- | --- |
| bascule libre contre deux moitiés égales | 1,6 % plus court entre lunes ; 15 minutes de moins pour un secours immédiat |
| bascule libre contre le minimum physique sans gravité | 2,5 s d'écart en moyenne, 5,5 s au plus (30 départs par trajet) |
| attendre un créneau | aucune arrivée plus tôt |

## 3. Conséquences

1. Le trajet est une courbe ; il peut encore traverser un astre (simplification provisoire).
2. La formule de consommation est inchangée.
3. Des valeurs des scénarios validés des positions, du vol et du ravitaillement changent (`specs/noyau/trajectoire-a-bascule-libre.md`, section 7).
4. La règle reste une DÉCISION DE CONCEPTION, sans source.

Aucun code n'est écrit par cette décision.
