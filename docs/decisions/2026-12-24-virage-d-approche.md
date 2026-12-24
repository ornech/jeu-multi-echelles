# Décision : virage d'approche quand la vitesse ne permet plus de s'arrêter

- **Date** : 2026-12-24
- **Statut** : proposée
- **Concerne** : `specs/noyau/trajectoire-a-bascule-libre.md` ; `specs/noyau/mfd-nav.md`
- **Origine** : demande de JF du 2026-12-24 (arc, spirale ou courbe fonction du manque de distance de décélération) ; choix de la courbe et valeurs par Claude

## 1. Problème
Un vaisseau dont le moteur est coupé pendant une approche dérive. Quand le trajet reprend, la solution la plus rapide est presque rectiligne : le vaisseau dépasse sa destination, s'éloigne jusqu'à une vitesse nulle, puis revient.

## 2. Choix
- Le départ depuis une dérive commence par un **virage** quand la distance d'arrêt dépasse la distance restante. Il contourne la destination, puis le calcul habituel à deux poussées prend la suite.
- La durée du virage croît avec la distance qui manque pour s'arrêter. Aucun virage quand la place suffit, ni quand la destination est déjà dépassée : il n'y a plus rien à contourner.
- La règle vaut pour toute reprise depuis une dérive, remorquage compris.
- Si le carburant ne suffit pas pour le trajet courbe, le trajet droit est retenu.

## 3. Conséquences
- Le dépassement ne disparaît pas : à accélération donnée, la distance d'arrêt est fixée par la physique. Le vaisseau contourne sa destination au lieu de s'arrêter au loin avant de revenir.
- Le trajet courbe demande plus de temps et de carburant que le trajet droit : de 28 à 54 % dans les cas simulés.

## 4. Valeurs (DÉCISION DE CONCEPTION, provisoires)
Poussée du virage : 4/5 contre la vitesse, 3/5 de côté, à l'opposé de la destination. Durée : 15/16 du temps d'arrêt, multipliés par la part de distance qui manque et par l'alignement de la vitesse sur la destination.
