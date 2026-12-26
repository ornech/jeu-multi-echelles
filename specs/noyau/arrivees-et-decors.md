# Composant : arrivées, bases et stations vues du pare-brise

- Statut : même statut que `specs/noyau/vue-pilote.md`, dont le texte est repris sans changement de fond le 2026-12-25 (plafond de 3 000 mots par spécification, `CLAUDE.md`)
- Date : 2026-12-25
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : `specs/noyau/vue-pilote.md`, 3.5, demandes de JF du 2026-12-25
- Suppose : `specs/noyau/vue-pilote.md`, `specs/noyau/mfd-nav.md`, `specs/noyau/carte-textures.md`
- Source des règles : aucune règle de jeu ni valeur du monde ajoutée

## 1. Objet

Ce que le pilote voit par le pare-brise en arrivant : la descente vers un lieu au sol, la base, la station en orbite. Affichage seul.

## 2. Comportement

**Arrivée au sol** (demande de JF du 2026-12-25 : « on n'a plus l'impression d'avancer ») :

- **Trajectoire.** Une longue descente en pente douce, toujours vers la base, dans le repère du sol qui tourne ; aucun glissement de côté. Le changement de latitude du globe se fait plus haut, en route. Autour d'une lune, le trajet se calcule dans le repère de cette lune, puis se reporte dans celui de sa planète : même descente, sans à-coup d'arrondi.
- **D'un astre à un autre** (demande de JF du 2026-12-25 : « que l'on voie les choses clairement, l'approche finale et l'arrivée au quai »). Le trajet quitte un lieu et rejoint l'autre comme un trajet autour d'un seul astre : chaque bout se calcule dans le repère du sien, et le vaisseau passe de l'un à l'autre au loin, sans rupture de position, de vitesse ni de cap. Le globe d'arrivée finit de s'incliner loin de lui.
- **Allure.** La distance qui reste se divise par le même nombre dans le même temps : environ une minute réelle pour les 140 derniers kilomètres, plus de 20 s pour les dix derniers, le quai rejoint presque à l'arrêt. La vitesse affichée est celle de ce trajet. Le départ suit la même loi, deux fois plus vite. L'heure d'arrivée reste celle du noyau. Réglages : `arrival_fold_s` et `arrival_near_m` de `client/data/pilote.json`.
- **Sol de près.** Sous 8 % du rayon, le sol est calculé au mètre et non plus peint sur la sphère : relief, parcelles là où la carte est verte, houle en mer, brume. Grain : `carte-textures.md`, 3.4.
- **Rien ne scintille près du sol** (demande de JF du 2026-12-26). Le grain du sol qui défile plus vite que les images est flouté, en proportion de la vitesse ; une barre plus fine qu'un pixel s'efface au lieu de clignoter, son ombre avec elle ; les bords sont lissés.
- **Au quai** (demande de JF du 2026-12-26). Le contact et la mise à quai ne changent pas l'image : le vaisseau garde à quai l'orientation avec laquelle il est arrivé, et la station ne bouge plus.
- **Base.** À moins de 60 km, la base se dessine en volume, dans le même registre que les stations : aires d'atterrissage cernées de murs pare-souffle et de portiques de service (une par quai), aérogare blindée à trois hangars éclairés, tour, antennes, centrale, grues, balisage, logements selon le nombre d'habitants (sous dômes là où l'air manque), abris et relais autour. Le couloir d'approche reste dégagé. Ses **stocks réels** se comptent : un conteneur par tranche entamée de 10 t d'une marchandise, à sa couleur, une cuve par tranche de 40 t pour ce qui coule, 600 conteneurs et 24 cuves au plus ; ce sont les stocks connus quand la base apparaît. Disposition et aspect : CHOIX FICTIF, réglages `bases` de `client/data/pilote.json`.

**Stations en orbite** (demande de JF du 2026-12-25 : des infrastructures proches de Star Wars et de The Expanse). À moins de 60 km, une station se dessine en volume dans le repère du vaisseau : un noyau d'étages empilés, blindés et éclairés, des jetées d'accostage (une pour trois quais), des tambours de logements selon le nombre d'habitants, ses conteneurs et ses cuves (150 et 14 au plus), panneaux solaires, radiateurs et mâts. Le vaisseau accoste par bâbord, passerelle posée ; la station arrive donc par l'arrière quand il finit son freinage. En attente d'un quai, elle est vue de côté, à 1,2 km environ. Disposition et aspect : CHOIX FICTIF, tirés du nom de la station ; aucun vaisseau n'y est dessiné s'il n'existe pas. Pour une destination en orbite, distance et rapprochement sont comptés par rapport à la station, qui se déplace.

## 3. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| VP-T16 | 2 | Sur plusieurs trajets vers une base au sol, sous 100 km le vaisseau avance toujours vers elle, sans dérive de côté, sur une pente de moins de 35 % ; la base apparaît avec le nombre de conteneurs et de cuves de ses stocks. | propriété |
| VP-T18 | 2 | À quai en orbite, la station est dessinée à bâbord, passerelle posée, et aucun de ses points ne passe le plan de la coque ; au départ, la passerelle se retire ; au-delà de la distance d'affichage, la station disparaît ; quais, logements, conteneurs et cuves suivent ce qui est connu d'elle. | exemple |
| VP-T19 | 2 | Entre la Terre et la Lune, dans les deux sens et à plusieurs heures, le trajet finit au quai sans rupture, jamais sous le sol ; 20 s réelles avant le quai, la base est encore à plus de 100 m et à moins de 10 km, droit devant pendant toute la descente. | propriété |
| VP-T20 | 2 | Le sol d'un astre vu de loin écrit sa profondeur comme de près : sa carte n'est pas mouchetée. | non-régression |
| VP-T21 | 2 | Du dernier instant du vol au quai, au sol comme en orbite, ni la visée ni la place de la station ne sautent. | non-régression |
| VP-T22 | 2 | Près du sol, les bords sont lissés, la vitesse au-dessus du sol est suivie, le flou couvre au moins une image, et une barre dit sa largeur. | non-régression |
