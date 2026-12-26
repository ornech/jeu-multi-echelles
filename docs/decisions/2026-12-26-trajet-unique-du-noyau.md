# Décision : un seul trajet, calculé par le noyau et affiché tel quel

- **Date** : 2026-12-26
- **Statut** : proposée
- **Modifie** : `2026-11-28-trajectoire-a-bascule-libre.md` (conséquence 1 : le trajet ne traverse plus un astre)
- **Concerne** : réalise le contournement choisi par JF dans `2026-12-04-navigation-vers-stations-et-astres.md` ; `specs/noyau/trajectoire-a-bascule-libre.md`, 3.6 ; `specs/noyau/mfd-nav.md`, 3.6
- **Origine** : accord de JF du 2026-12-26 (« je ne veux plus voir de succession de rustines ») ; conception de Claude

## 1. Choix de JF
- Le noyau calcule le contournement des astres ; l'écran montre ce tracé tel quel.
- Des durées et un carburant un peu plus élevés sont acceptés.

## 2. Conception proposée par Claude
- **Trajet en parties** : une liste de parties à accélération constante, la même pour le monde, le radar, les rencontres et l'écran.
- **Contournement** : des points de passage sur un cercle autour de l'astre, du côté le plus court.
- **Bouts en douceur** : le ralentissement que l'écran ajoutait à l'arrivée est désormais dans le trajet.
- **Après un saut** : l'approche est un trajet comme un autre, sans carburant brûlé (simplification existante).
- **Écran** : les corrections de trajet du client sont supprimées.

## 3. Conséquences
- Un long trajet dure environ 34 min du monde de plus (85 s réelles), un trajet d'une heure environ 17 min ; le carburant augmente de 1 à 2 %.
- Les valeurs attendues des scénarios validés qui citent une durée, un tick ou un carburant sont recalculées. Un seul change de sens, PO-S4 (`positions_orbitales.feature`) : le trajet contourne la planète placée sur sa route, au lieu de la traverser.
- Une partie enregistrée se recharge (essai du 2026-12-26 sur 39 475 faits) ; un vol en cours à ce moment prend le nouveau tracé, son heure d'arrivée change.
- Le pilotage manuel et la dérive traversent toujours un astre sans effet : la collision est une règle à décider par JF.
