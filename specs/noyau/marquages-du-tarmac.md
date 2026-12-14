# Composant : marquages du tarmac au dock (client)

- Statut : validée par JF le 2026-12-12
- Date : 2026-12-12
- Porte visée : jalon Commerce (phase 3 bis), vue du bord
- Origine : demande de JF du 2026-12-12 (marquages plus sérieux, inspirés des tarmacs d'aviation version spatiale ; position d'amarrage constante) ; réponses de JF du même jour : ancrage sur la coque, quatre familles de marquages
- Suppose : `specs/noyau/attente-et-docks.md` (validée, numéro de dock) ; `specs/noyau/manutention-et-chargement.md` (zone de dépôt)

## 1. Objet

Aujourd'hui le tarmac du dock n'affiche qu'un numéro (« D1 ») et des repères posés à des coordonnées fixes du monde, alors que la forme de la coque change d'un vaisseau à l'autre : le vaisseau n'a pas toujours la même place par rapport aux repères. Cette spécification fixe des marquages au sol lisibles, inspirés des aires de stationnement d'aéronefs, **ancrés sur la coque** du vaisseau à quai.

Le marquage du vaisseau présent reste calculé depuis sa coque. Le port peint aussi l'emprise de chacun de ses quais, occupé ou non, depuis la capacité inscrite dans son plan. Le noyau utilise cette même capacité pour décider si un vaisseau peut y entrer.

## 2. Règles

1. **Ancrage.** Les marquages sont calculés depuis l'emprise de la coque (rectangle englobant des pièces du vaisseau) : pour un même vaisseau, ils occupent toujours la même place par rapport à lui, à chaque amarrage et à chaque dock.
2. **Cadre de stationnement.** Un cadre entoure l'emprise de la coque avec une marge fixe ; ses quatre coins portent des repères de calage ; une ligne axiale part du nez, le long de l'axe de la coque, avec une flèche vers l'avant.
3. **Barre d'arrêt.** Une ligne d'arrêt en T marque la position du nez et un repère « arrêt » la double ; la coque ne la dépasse pas.
4. **Zones de service.** Trois zones sont balisées : zone de manutention (hachures jaunes, devant la porte de soute, confondue avec la zone de dépôt), zone de passerelle (devant la porte d'accès) et bande interdite aux piétons derrière les tuyères (hachures rouges et blanches).
5. **Identification.** Le numéro de dock s'affiche en grand sur le sol, devant le cadre ; la ligne de désignation donne le nom de l'établissement en petit. Un dock sans numéro connu n'affiche pas de numéro (jamais inventé).
6. **Données.** La marge, l'épaisseur des lignes, les couleurs et les dimensions des zones sont des valeurs de présentation (DÉCISION DE CONCEPTION) lues d'un fichier de données du client ; aucune valeur n'est codée dans le code. Les libellés sont des textes de `client/locale/fr.po`.
7. **Silence.** Aucun marquage n'est dessiné hors dock (vol, attente).
8. **Tous les quais.** Chaque quai du plan a un cadre, une ligne axiale, une barre d'arrêt et son numéro. Le cadre représente la capacité maximale du poste et demeure visible lorsqu'il est vide. Sa géométrie se règle pour toutes les stations par `client/data/tarmac.json` ; les dimensions du poste viennent du plan du port.

## 3. Tests

| Id | Garantie |
|---|---|
| TM-T01 | Pour deux vaisseaux de formes différentes, le cadre de chacun entoure sa coque avec la même marge. |
| TM-T02 | Le même vaisseau amarré à deux docks a le même cadre relatif à sa coque. |
| TM-T03 | La barre d'arrêt est au nez, sur l'axe, et la coque ne la dépasse pas. |
| TM-T04 | Les trois zones de service existent, sans chevauchement avec la coque. |
| TM-T05 | Sans numéro de dock, aucun numéro n'est dessiné. |
| TM-T06 | Hors dock, aucun marquage. |
| TM-T07 | Aucun texte affiché n'est codé en dur : tous passent par `fr.po`. |
