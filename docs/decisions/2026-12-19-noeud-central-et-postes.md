# Décision : le nœud central, les jetées et les vaisseaux non amarrables

- **Date** : 2026-12-19
- **Statut** : proposée
- **Complète** : `2026-12-18-station-par-croissance.md` (acceptée, inchangée)
- **Concerne** : `specs/noyau/plans-des-lieux.md` (sections 3.2 et 3.3) ; données `data/lieux/port.json` et classes de vaisseaux
- **Origine** : JF, 2026-12-19, par questions fermées : « Nœud + locaux + secours », « Jetées + plusieurs faces », quais jusqu'à 60 m, gros porteurs en orbite, rues bordées des deux côtés, plafonds relevés aux valeurs mesurées avec une marge. Rédaction de Claude.

## 1. Le nœud central à la place de la salle d'accueil

Le premier jet posait une grande salle d'accueil, seule porte entre les deux quartiers. JF a demandé ce qui justifie une grande salle sur un satellite au milieu d'un milieu hostile. Rien ne la justifie :

- un volume pressurisé coûte en structure, en air et en chaleur ; une station n'en ouvre pas un grand sans fonction ;
- une seule grande salle entre les deux quartiers est un point unique de défaillance : une brèche ou un incendie y coupe la station en deux ;
- les stations réelles (ISS, Mir) se raccordent par des nœuds compacts, des modules de jonction de quelques mètres, pas par des halls.

D'où :

- **le nœud central**, jonction de 4 × 4 m, est le seul passage ordinaire entre le quartier des quais et le quartier de vie ;
- **les locaux de contrôle** (capitainerie, guichet, accueil de police) sont de petites pièces (4 m de façade) qui donnent sur le nœud ; deux de ses côtés servent aux quartiers, les deux autres reçoivent la capitainerie puis l'accueil de police ou le guichet, et le troisième local, quand il existe, s'ouvre sur le premier tronçon de la rue, contre le nœud ; on y passe forcément, comme à un poste de contrôle, sans salle d'attente vide ;
- **la liaison de secours**, couloir fermé hors du nœud, relie aussi les deux quartiers ; elle supprime le point unique de défaillance ; ses portes restent closes en temps normal, elle ne raccourcit aucun trajet.

## 2. Les postes en jetées, sur plusieurs faces

Des postes alignés sur une seule face allongent le quartier des quais. Rangés en jetées sur plusieurs faces, ils restent groupés autour du nœud, comme les jetées d'un port ou les satellites d'une aérogare. Les plus grands vaisseaux sont placés d'abord.

## 3. Les vaisseaux non amarrables

Le jeu ne fera pas piloter un gros porteur. Un poste de 100 m et plus allonge tous les trajets sans servir le récit. Chaque classe de vaisseau porte donc `amarrable` : seules les classes de 60 m au plus accostent. Les autres restent en orbite, et leur fret passe par navette, comme un cargo en rade. Valeur : DÉCISION DE CONCEPTION.

## 4. Le quartier de vie en rues

Les lieux bordent un couloir des deux côtés : chaque mètre de couloir dessert deux portes.

## 5. Plafonds de distance

Avec la règle « aucune pièce vide de plus de 25 m² », les plafonds serrés de la première rédaction ne tenaient pas (le port de Lagrange, 15 postes dont quatre de 60 m, échouait). JF a choisi de les relever aux meilleures valeurs mesurées avec une marge : 60/110/90 m jusqu'à 8 postes, 160/210/100 m de 9 à 18, 225/310/190 m au-delà (accueil, lieu, comptoir). Valeurs : DÉCISION DE CONCEPTION, dans `data/lieux/port.json`.
