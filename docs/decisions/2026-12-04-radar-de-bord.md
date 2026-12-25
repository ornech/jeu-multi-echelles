# Décision : radar de bord, vu depuis la passerelle

- **Date** : 2026-12-04
- **Statut** : proposée
- **Modifie** : `2026-12-04-perception-par-la-capitainerie.md` (proposée ; PC4 : le module du transpondeur passe après le radar de bord, non avant la perception)
- **Origine** : demande de JF du 2026-12-03 (radar MFD 2D du cockpit, `/goal`) ; consigne de JF du 2026-12-04 (« ne règle que les problèmes qui permettent de reprendre le /goal ») ; réponses de JF aux questions fermées du 2026-12-04
- **Concerne** : `2026-12-03-perception-et-radar.md` (PR3 : plot identifié ou plot seul ; PR4 : observations non conservées ; PR5 : modèles 3D) ; `2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ3 : le monde ignore aujourd'hui la pièce où se tient un personnage)

## 1. Raison

Le radar du cockpit demandé par JF est un radar **de bord** : il montre les vaisseaux voisins d'un vaisseau, et non le trafic d'un établissement (écran de la capitainerie, `2026-12-04-perception-par-la-capitainerie.md`). Quatre points manquaient pour le spécifier ; quatre autres (RB5 à RB8) ont été tranchés par JF le même jour, avant la spécification.

## 2. Décision

| N° | Choix | Statut |
|---|---|---|
| RB1 | Le radar de bord n'est vu que par les personnages qui se trouvent **sur la passerelle** de leur vaisseau. | DÉCISION DE CONCEPTION |
| RB2 | Sa portée est de **30 000 km** autour du vaisseau (100 000 km avant la réponse de JF du 2026-12-25). | CHOIX FICTIF, provisoire |
| RB3 | Le radar de bord passe **avant** le module du transpondeur : en attendant ce module, tous les transpondeurs émettent, et chaque voisin apparaît avec sa classe et son immatriculation (PR3) ; le format prévoit déjà le plot seul. | DÉCISION DE CONCEPTION |
| RB4 | **Tout vaisseau** a un radar de bord. | DÉCISION DE CONCEPTION, simplification provisoire |
| RB5 | Un vaisseau **amarré** a son radar éteint : rien n'apparaît tant qu'il est à quai. | DÉCISION DE CONCEPTION |
| RB6 | Un plot donne la **position relative** du vaisseau perçu dans le plan commun des orbites, avec sa classe et son immatriculation quand son transpondeur émet ; pas de vitesse. | DÉCISION DE CONCEPTION |
| RB7 | Le serveur envoie l'image du radar **à chaque tick** de région, sans demande du client. | DÉCISION DE CONCEPTION |
| RB8 | Un vaisseau **amarré** n'apparaît sur aucun radar : seuls les vaisseaux en vol sont perçus. | DÉCISION DE CONCEPTION |

## 3. Conséquences

- RB1 exige que le monde sache dans quelle pièce se tient un personnage, ce qu'IJ3 exclut aujourd'hui : un module « présence et déplacement d'un personnage dans les pièces de son vaisseau » passe avant le radar de bord. Il remplace, pour les vaisseaux, l'affichage local de la marche (IJ3, provisoire).
- RB2 est une donnée du catalogue, avec son statut, son champ `provisoire` et le phénomène qui la remplacera (portée selon l'équipement radar et la taille de la cible).
- RB4 est marquée provisoire dans les données ; elle sera remplacée par un équipement radar au catalogue, monté par les préréglages, qui pourra tomber en panne.
- Ordre pour reprendre le `/goal` : présence et déplacement dans les pièces du vaisseau ; radar de bord (perception, voisinage borné par la portée, MM-1) ; envoi au client ; radar MFD et modèles 3D dans le client (PR5). L'écran de trafic de la capitainerie et le transpondeur viennent ensuite.
