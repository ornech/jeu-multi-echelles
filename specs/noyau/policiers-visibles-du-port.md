# Policiers visibles du port — premier lot

- Statut : validée par JF le 2026-12-14 (deux policiers, 3 PV chacun), complétée par JF le 2026-12-16 : les agents restent visibles au poste lorsqu'ils ne sont pas en intervention.
- Date : 2026-12-14
- Suppose : `specs/noyau/plans-des-lieux.md`, `specs/noyau/controle-des-lieux-du-depart.md`, `specs/noyau/consequences-locales-du-tir.md`

## Objet

Faire apparaître les premiers PNJ du port dans la scène unifiée, à partir de la présence effective d'un service de police dans le plan et de l'autorité du lieu. Un policier est un individu du monde, visible de tous les joueurs du port ; ce n'est pas une silhouette créée librement par chaque client.

## Premier incrément proposé

1. Seul un port qui possède un `poste de police` ou un `commissariat` matérialise des policiers. Un port sans tel service reste sans policier. L'affiliation est celle de l'organisation qui contrôle le lieu, jamais une faction choisie par le client.
2. Deux agents par port : chacun a 3 points de vie. Les effectifs individualisés sont retirés de la cohorte de l'établissement pour conserver la population. Au repos, les deux agents sont visibles dans le poste ou le commissariat, à des points de service praticables. Lors d'une intervention, ils peuvent quitter ce poste ; ils y reviennent ensuite et restent visibles.
3. Le serveur conserve l'identité, le lieu, les points de vie et le décès des agents. Il transmet une vue locale actualisée aux joueurs présents ; une reconnexion ne recrée pas un agent mort. Le client réutilise la représentation vectorielle et la tenue de l'organisation, et place l'agent dans la pièce annoncée sans s'appuyer sur un chemin externe de l'arbre Godot. Le corps reste visible deux minutes de temps de jeu ; pendant ce délai, l'uniforme peut être pris une fois et le cercle bleu de butin disparaît après la prise.
4. Le joueur peut voir l'agent et son rôle. Une touche de projectile déclarée depuis un vaisseau amarré à ce port réduit ses points de vie ; après trois touches, son décès persiste. Le serveur vérifie la station et l'identité de la cible. La vérification géométrique de la trajectoire reste provisoirement annoncée par le client, comme pour le vendeur. Son premier dialogue et sa réaction à une blessure demanderont une règle locale distincte ; une attaque ne doit jamais provoquer automatiquement une police dans un lieu sans police.

## Garanties à vérifier

| Repère | Garantie |
| --- | --- |
| PV-T01 | Les ports avec police matérialisent l'effectif validé au poste lorsqu'il est au repos ; les autres n'en matérialisent aucun. |
| PV-T02 | Les mêmes agents sont vus par deux joueurs du port et après reconnexion, avec leur état courant. |
| PV-T03 | Le client les dessine dans la pièce annoncée et les retire si le serveur ne les y voit plus. |
| PV-T04 | Matérialiser un agent réduit l'effectif de la cohorte source d'une unité ; il n'est pas créé deux fois. |
| PV-T05 | Trois tirs sur un agent du port l'abattent ; son corps et son uniforme sont partagés entre les connexions, puis le corps disparaît après deux minutes. |
