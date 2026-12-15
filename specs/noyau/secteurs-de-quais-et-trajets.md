# Secteurs de quais et trajets du port

- Statut : validée par JF le 2026-12-14 (« OK » après la proposition de regrouper les quais par gabarit puis de mesurer les trajets)
- Date : 2026-12-14
- Suppose : `specs/noyau/plans-des-lieux.md`, `specs/noyau/attente-et-docks.md`

## Objet

Un petit vaisseau ne doit plus se retrouver entre de grands porteurs. Le regroupement concerne les postes physiques, pas une interdiction de classe : un petit vaisseau peut toujours utiliser un grand poste libre selon la règle de compatibilité existante.

## Premier incrément

1. Au monde de départ, chaque établissement conserve les mêmes vaisseaux amarrés, leurs numéros de quai et le même nombre de postes.
2. Les postes libres gardent leur tirage gaussien ; chaque poste occupé au départ prend le gabarit de la coque qu'il reçoit. Le générateur place physiquement les petits postes avant les grands dans les galeries, tout en conservant le lien entre le numéro de quai et sa capacité. La compatibilité à l'arrivée continue de choisir le plus petit poste libre qui convient.
3. Mesurer sur les plans matérialisés la longueur approximative du chemin intérieur entre le hall et chaque poste, en suivant les raccords des modules. Pour les stations, le franchissement de l'ascenseur compte comme une correspondance distincte ; aucune durée d'ascenseur n'est inventée. Rendre compte des distances pour décider ensuite où un transport intérieur serait utile.

Les plans de l'état zéro changent, bien que les numéros de postes restent identiques : ce premier incrément nécessite un nouveau monde ou un reset explicite. Les lieux déjà matérialisés dans une sauvegarde ne sont pas modifiés silencieusement.

## Garanties

| Repère | Garantie |
| --- | --- |
| SQ-T01 | À chaque établissement, les vaisseaux initialement amarrés conservent leurs numéros de quai. |
| SQ-T02 | Les petits postes précèdent physiquement les grands sur chaque galerie, et chaque numéro garde une capacité compatible avec son vaisseau initial. |
| SQ-T03 | Le relevé de distance trouve un chemin du hall à chaque quai et distingue la marche de la correspondance par ascenseur. |
