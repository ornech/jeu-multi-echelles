# Décision : freinage de secours devant un astre

- **Date** : 2026-12-26
- **Statut** : proposée
- **Complète** : `2026-12-17-roles-client-et-moteur.md` (la collision vaisseau-astre est calculée par le noyau)
- **Concerne** : `specs/noyau/pilotage-auto-manuel.md`, 4.5 ; `specs/noyau/service-de-depannage.md`, 3.12
- **Origine** : réponses de JF du 2026-12-26

## 1. Choix de JF
- **Route qui touche un astre en MANUEL ou à la dérive** : une alarme, puis le vaisseau freine et s'écarte seul au dernier moment utile ; sa propulsion est endommagée. On ne peut pas s'écraser.
- **Vaisseau qui ne peut plus freiner** : un remorqueur l'intercepte avant le choc et le ramène, facturé comme un dépannage, en dette si besoin.

## 2. Conception proposée par Claude
- L'alarme suit le préavis du top de freinage (30 s réelles).
- Le vaisseau s'arrête à 1 km du sol au moins, puis rejoint sa destination si elle est proche et à portée de carburant, sinon le lieu le plus proche.
- Le remorqueur coûte le carburant que le vaisseau aurait brûlé, au prix du dépanneur basé au lieu d'arrivée, sinon du premier dépanneur du monde. Il n'endommage rien.
- Un appel de détresse en cours est levé ; le dépanneur en route rentre à sa base.
- **Simplification provisoire** : le remorqueur arrive toujours à temps.

## 3. Conséquences
- Nouveau fait `vessel.ground.avoided` : la règle ne vaut que pour les parties créées après elle.
- Une dette peut s'accumuler à force de secours.
