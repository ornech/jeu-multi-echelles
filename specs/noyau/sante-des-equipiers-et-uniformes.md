# Santé des équipiers et prise d'uniforme partagées

- Statut : validé par JF le 2026-12-14 (accord pour le raccordement ; trois points de vie par équipier confirmés)
- Date : 2026-12-14
- Origine : accord de JF pour rendre les blessures, la mort et la prise d'uniforme communes aux joueurs, après la persistance du FactLog
- Suppose : `touche-de-projectile-signalee.md`, `consequences-locales-du-tir.md`, `reprise-et-reset-du-monde.md`

## Objet

Après une touche acceptée sur un équipier, le serveur conserve ses points de vie et son décès. Tous les joueurs présents à bord voient le même état, y compris après reconnexion ou redémarrage du serveur. L'uniforme d'un équipier mort ne peut être pris qu'une fois ; le changement de tenue du joueur est également conservé. Le comptoir commercial et son vendeur gardent leur fonctionnement distinct.

Les numéros d'équipage déjà utilisés par `character.projectile.hit.report` identifient les cibles dans les messages, même si deux équipiers portent le même nom. Le serveur conserve leurs identifiants réels ; le client ne les reçoit pas.

## Contrat proposé

1. Le maximum de points de vie de ce premier groupe d'équipiers vaut trois, inscrit dans les données du monde de départ plutôt que dans une constante du client ou du noyau. Chaque `character.projectile.hit` accepté retire un point de vie à sa cible. Une cible à zéro est morte ; toute touche ultérieure est refusée sans nouveau fait.
2. Le fait de touche conserve déjà tireur, cible, vaisseau, lieu et tick. L'état du décès, dont le tick, se déduit de la suite des touches conservées dans le FactLog. Un décès reste définitif pendant cette partie. Le reset explicite à T0 restaure la santé initiale.
3. La vue `aboard` transmet, pour chaque équipier visible, ses points de vie, son état de décès et la disponibilité de son uniforme. Le corps reste visible deux minutes de temps de jeu après le tick du décès, puis disparaît ; la mort reste dans l'état du monde. Un équipier mort ne marche plus, ne parle plus, ne reçoit plus d'ordre et ne gère plus aucune interaction personnelle.
4. Le joueur peut demander de prendre l'uniforme d'un équipier mort. Le serveur vérifie la session, le même vaisseau et la même pièce, la présence du corps dans sa durée de visibilité et l'absence de prise antérieure. Il inscrit un fait de prise portant le joueur, le défunt, l'uniforme et le tick. La distance précise du client au corps reste une vérification locale provisoire, comme pour le tir signalé : le serveur ne dispose pas encore des coordonnées des personnages.
5. Le joueur peut demander de passer en civil ou de porter un uniforme qu'il possède. Le serveur vérifie la possession et inscrit le changement comme fait distinct. L'affiliation réelle du joueur ne change pas. La vue du joueur donne sa tenue courante et les uniformes possédés ; le client les dessine depuis `client/data/uniforms.json`.
6. La faction affichée par l'uniforme du défunt provient de son organisation d'affiliation dans le monde, sans être déduite du nom ou de la couleur locale du personnage. Le vol et le changement de tenue ne déclenchent encore aucune réaction de faction ; l'observation de ces actes relève de l'incrément suivant.

Les demandes sont `personal_item.transfer` v1 avec le numéro d'équipier `corpse` (ou `station_corpse` pour un mort du port) et la cible `carried`, puis `personal_item.equip` v1 avec le numéro `uniform` de l'inventaire personnel dans `aboard` (zéro pour la tenue civile). Leurs faits sont respectivement `character.uniform.taken` v1 et `character.outfit.changed` v1. Le numéro d'inventaire ne transmet aucun identifiant d'organisation brut. La durée de visibilité de deux minutes se convertit en ticks du monde ; le monde de départ utilise une minute par tick.

## Garanties à tester

| Id | Scénario |
| --- | --- |
| SE-T01 | Plusieurs tirs distincts réduisent les points de vie d'un même équipier ; deux clients voient le même total, une seule transition vers la mort et aucune touche après celle-ci. |
| SE-T02 | Deux équipiers homonymes gardent des états distincts et les demandes du client utilisent leur numéro, jamais leur nom. |
| SE-T03 | Le corps apparaît jusqu'à la limite de deux minutes du monde, puis disparaît ; l'équipier ne réapparaît ni après reconnexion ni après redémarrage. |
| SE-T04 | Deux joueurs tentent de prendre le même uniforme : une seule prise est acceptée ; le propriétaire le retrouve après redémarrage et le reset restaure l'état initial. |
| SE-T05 | Un joueur passe en civil puis porte un uniforme possédé ; les autres voient sa tenue affichée, tandis que son affiliation réelle reste la même. |
| SE-T06 | Le terminal du magasin fonctionne encore après la mort du vendeur ; aucun point de vie n'est attribué au comptoir. |

## Décision de valeur

- **Q1 — maximum de points de vie.** JF a choisi trois points pour chaque équipier dans ce premier incrément. Le test Godot à quatre points reste un test de l'affichage, sans valeur de monde correspondante.
