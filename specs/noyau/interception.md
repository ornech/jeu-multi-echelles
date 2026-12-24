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
- **Équipements** : `detection` retire une part du danger du lieu, `evasion` une part de la durée de l'attaque, `armor` une part des dégâts reçus et du risque de blessure ; `cannon_power` ajoute une part aux dégâts infligés (`docs/decisions/2026-12-24-ameliorations-de-vaisseau.md`).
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

### Prime
- Un agresseur repoussé ou détruit rapporte une prime d'un montant unique à celui qui donne l'issue.
- L'État qui contrôle le lieu quitté ou rejoint la paie sur son compte. Sans État, pas de prime.
- Un trésor insuffisant verse ce qu'il contient ; le joueur voit la somme due et la somme versée.

### Blessés
Chaque système endommagé peut blesser chaque personne à bord, par tirage. La blessure retire des points de vie comme un coup reçu, jamais le dernier.

### Réputation
- Des points cachés, partout et par client, suivent les livraisons, les défauts, les agresseurs repoussés et les cargaisons cédées. Une cargaison prise après une défaite n'en coûte pas.
- Au-dessus d'un certain paiement, un client réserve son contrat aux transporteurs qui ont assez de points : l'offre reste visible, marquée comme réservée, et le noyau refuse son acceptation (`delivery_reputation_insufficient`).
- Sous le premier palier, tout contrat reste ouvert.
- `@simplification` : tous les clients connaissent aussitôt les faits. Remplacée par le jugement des organisations d'après les faits qu'elles connaissent.

## 3 bis. Marine et transpondeur
Choix de JF du 2026-12-24.

- **Qui poursuit** : la marine d'un État qui recherche un personnage joué à bord, autour des lieux de cet État. Un État sans marine ne poursuit pas dans l'espace. La soute ne compte pas ; la marine passe avant les pirates.
- **Transpondeur allumé** : nom et position connus, contrôle presque certain. **Coupé** : simple écho radar sans nom, contrôle plus rare. Seul celui qui commande le vaisseau, à la passerelle, le règle (`vessel.transponder.set`).
- **Docks** : une base d'un État ne donne pas de dock à un vaisseau muet, ni à un vaisseau que sa marine cherche ou contrôle. Il attend près de la base ; l'amarrage est redemandé dès que la cause disparaît.
- **Sommation** : la marine laisse un délai avant d'ouvrir le feu, sauf si le vaisseau la touche le premier. L'équipage ne tire pas de lui-même sur elle.
- **Reddition, défaite ou absence de réponse** : la caution est prélevée, le reste devient une dette envers l'État et l'avis est levé. La cargaison n'est pas touchée.
- **Marine repoussée ou distancée** : l'avis reste, sans prime ni majoration.
- La page COMM dit l'état du transpondeur, son effet, la cause d'un dock refusé et la façon de mettre fin à un avis.
- `@simplification` : la position des vaisseaux de la marine n'est pas prise en compte. Remplacée par leurs patrouilles réelles.

## 4. Ce que sait l'équipage
Le message `aboard` donne la classe et l'immatriculation de l'agresseur, le début et la fin de l'attaque, puis les systèmes en panne et l'heure de leur réparation. Après l'attaque, il donne aussi la prime, les blessés et la cargaison perdue, le temps d'une réparation. Le client les annonce une fois, avec un son discret pour chacun.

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
`data/monde-depart/pirates.json`, `data/monde-depart/marine.json`, `data/monde-depart/reputation.json`, le trésor des États dans `data/monde-depart/etats.toml` et `client/data/combat.json` (DÉCISION DE CONCEPTION, provisoire). Un tick vaut 2,5 s réelles.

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
- IN-T13 : la prime passe du compte de l'État à celui du joueur ; une fuite ne rapporte rien.
- IN-T14 : un trésor ne verse pas plus qu'il ne contient ; sans État, pas de prime.
- IN-T15 : un système endommagé blesse sans tuer, toujours les mêmes personnes pour le même tirage.
- IN-T16 : les suites de l'attaque restent connues le temps d'une réparation, même après un redémarrage.
- IN-T17 : un agresseur repoussé ouvre des contrats réservés.
- IN-T18 : les équipements changent la rencontre : détection totale, aucune attaque ; esquive, attaque plus courte ; blindage total, aucun blessé.
- IN-T19 : la marine contrôle une personne recherchée même à soute vide ; la reddition prélève la caution, le reste devient une dette, la cargaison reste.
- IN-T20 : elle ignore les autres ; la repousser ne rapporte rien et l'avis reste.
- IN-T21 : un vaisseau muet n'est qu'un écho ; rallumer près du lieu le nomme à la marine.
- IN-T22 : un lieu sous un État laisse attendre un vaisseau muet, puis la personne recherchée jusqu'à la fin du contrôle.
- IN-T23 : un lieu sans État accueille un vaisseau muet.
- IN-T24 : chaque État a une marine et sa flotte ; un vaisseau muet est trouvé moins souvent.

## 9. Hors périmètre
Attaque des établissements eux-mêmes, réparation par le joueur, combat entre joueurs.
