# Interception d'un vaisseau par des pirates

Statut : proposée par Claude le 2026-12-23, d'après les réponses de JF du même jour (« pillé et endommagé », le conflit avant les améliorations). Décision : `docs/decisions/2026-12-23-conflit-spatial-et-petit-vaisseau.md`.

## 1. Objet
Donner un risque au transport de marchandises. Un vaisseau chargé peut être attaqué ; l'équipage fuit, cède sa cargaison ou se bat. Le noyau décide de l'attaque et de ses conséquences ; le client joue le combat et envoie seulement son issue (`docs/decisions/2026-12-17-roles-client-et-moteur.md`).

## 2. Quand un vaisseau est attaqué
- **Moments** : après le départ, pendant l'éloignement ; après l'émergence, pendant l'approche. Le trajet du vaisseau n'est pas modifié.
- **Cible** : un vaisseau dont la soute contient de la marchandise et qui porte un personnage joué présent (session ouverte). Condition vérifiée au début de la fenêtre et de nouveau au moment de l'attaque.
- **Tirage** : hasard à compteur, une seule fois par fenêtre. L'agresseur est un vaisseau existant d'une bande pirate, d'une classe autorisée. Après une attaque, un répit protège le vaisseau.
- **Danger du lieu** : la probabilité dépend du lieu quitté ou rejoint. `dangers` est une liste ordonnée de conditions (zone, genre d'établissement, présence d'un État) ; la première qui convient donne `rencontres_pour_mille`. Un établissement qu'aucune ligne ne couvre fait échouer le chargement.
- **Bandes** : les bandes dont le siège est dans le lieu y attaquent en premier ; sans elles, toutes le peuvent. Une bande n'attaque pas ses propres vaisseaux, et un vaisseau dont le propriétaire a son siège dans le lieu n'y risque rien.
- **Proie** : `proies` ne laisse courir à certaines classes qu'une part du danger du lieu.
- `@simplification` : la position réelle de l'agresseur n'est pas prise en compte. Remplacée par les déplacements des vaisseaux pirates et le choix de leurs proies.

## 3. Issues
| Issue | Comment | Conséquence |
|---|---|---|
| repoussée | l'agresseur est touché assez de fois | cargaison gardée |
| échappée | le vaisseau tient jusqu'à la fin de l'attaque | cargaison gardée |
| cédée | l'équipage livre la cargaison, ou personne ne répond dans le délai | cargaison perdue, le vol continue |
| perdue | le vaisseau ne peut plus se défendre | cargaison perdue, propulsion endommagée |

- Toute issue peut endommager la propulsion, la tourelle ou le radar. Une défaite endommage toujours la propulsion.
- Chaque personnage à bord peut donner l'issue ; la première réponse compte. Sans attaque en cours, elle est refusée.
- Une déconnexion pendant l'attaque revient à céder la cargaison.
- `@simplification` : la cargaison volée sort du monde comme une perte. Remplacée par sa revente par les pirates.

## 4. Ce que sait l'équipage
Le message `aboard` donne la classe et l'immatriculation de l'agresseur, le début et la fin de l'attaque, puis les systèmes en panne et l'heure de leur réparation.

## 5. Systèmes endommagés
L'équipage répare seul, en un temps fixe. D'ici là : propulsion en panne, ni départ, ni dégagement, ni saut ; radar en panne, plus d'image ; tourelle en panne, plus de tir. Un vol déjà lancé va à son terme.

## 6. Poste du tireur
Côté client seulement ; le noyau ne reçoit que l'issue de l'attaque.

- La tourelle suit la souris à la vitesse de ses moteurs. L'azimut et le site sont relatifs au vaisseau : l'azimut se lit sur le pourtour du radar, le site sur l'échelle à sa droite.
- Les instruments sont dessinés sur la vue, sans panneau qui la masque.
- Le radar propose l'agresseur, puis les vaisseaux qu'il détecte. La cible choisie donne sa distance, sa vitesse d'approche et le temps de vol du projectile. Contre l'agresseur, le viseur marque le point à viser.
- Un vaisseau sans tourelle ne riposte pas : il cède ou tient jusqu'à la fin. Plus il est court, moins il est touché.
- Le tir est libre hors attaque et reste sans effet sur les autres vaisseaux. Il est verrouillé à quai et impossible quand la tourelle est en panne.
- Le tireur voit la coque de son vaisseau sous lui, et les impacts reçus sur son pont. À quai, les radiateurs sont repliés et les moteurs éteints.
- Radar en panne : aucune cible, visée à l'œil.

## 7. Valeurs
`data/monde-depart/pirates.json` et `client/data/combat.json` (DÉCISION DE CONCEPTION, provisoire). Un tick vaut 2,5 s réelles.

## 8. Garanties
Tests `crates/server/tests/interception.rs`.

- IN-T01 : un vaisseau chargé rencontre un pirate connu par sa classe et son immatriculation ; le même tirage donne le même pirate.
- IN-T02 : soute vide, probabilité nulle ou joueur absent : aucune attaque.
- IN-T03 : attaque repoussée ou échappée : cargaison gardée, une seule attaque.
- IN-T04 : cargaison cédée, ou personne ne répond : cargaison perdue, vol poursuivi.
- IN-T05 : défaite : cargaison perdue, propulsion en panne puis réparée.
- IN-T06 : aucune réponse admise sans attaque.
- IN-T07 : une attaque restaurée depuis un instantané continue à l'identique.
- IN-T08 : la bande qui a son siège dans le lieu attaque avant les autres.
- IN-T09 : une bande épargne ses propres vaisseaux.
- IN-T10 : une arrivée dépend du lieu rejoint, pas du lieu quitté.
- IN-T11 : chaque établissement a son danger ; ceinture et relais sont plus dangereux que les capitales, la ceinture sans État plus que celle d'un État.
- IN-T12 : une classe déclarée dans `proies` ne court que sa part du danger ; celle du vaisseau de départ est inférieure à 100 %.

## 9. Hors périmètre
Attaque des établissements eux-mêmes, blessés, prime, réputation, réparation par le joueur, combat entre joueurs.
