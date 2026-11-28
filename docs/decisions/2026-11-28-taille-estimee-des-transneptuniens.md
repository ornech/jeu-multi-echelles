# Décision : taille estimée des objets transneptuniens

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Origine** : choix de JF du 2026-11-28 (questions fermées et réponse libre) ; rédaction de Claude
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md` (§2 : « une valeur absente reste absente : elle n'est ni estimée ni inventée »), pour la seule taille des objets transneptuniens, à l'acceptation
- **Concerne** : `specs/noyau/import-astronomique.md`, `specs/noyau/carte-paliers-de-detail.md`
- **Raison du changement** : les paliers de détail de la carte choisissent les corps selon leur taille, et presque aucun transneptunien retenu n'en a une.

## Constats

Copie datée du 2026-11-28 [@jplsbdbqueryapi] : parmi les 487 transneptuniens importés de la base des petits corps, un seul a un diamètre ; tous ont une magnitude absolue H (leur éclat : plus petite, plus brillant).

## Décision

1. **Tirage** (choix de JF) : à un transneptunien sans diamètre, l'outil d'import tire un albédo (part de la lumière renvoyée) ; le diamètre s'en déduit avec H. Un diamètre publié n'est jamais remplacé.
2. **Fourchettes** (choix de JF), tirage à chances égales, statut DÉCISION DE CONCEPTION, sans source :

| Éclat | Albédo | Corps concernés au 2026-11-28 |
| --- | --- | --- |
| H inférieure à 2 | de 0,4 à 1,0 | 5, dont Éris et Sedna |
| autres | de 0,04 à 0,20 | 481 |

3. **Relation** (proposition de Claude) : diamètre en km = 1329 / √albédo × 10^(−H/5). C'est la relation d'usage en astronomie, citée ici de mémoire : elle porte le statut DÉCISION DE CONCEPTION, sa source reste facultative.
4. **Reproductible** (choix de JF) : le même corps reçoit toujours le même albédo ; il ne dépend que d'une clé de tirage, donnée de l'entrée, et de l'identifiant du corps.
5. **Marquage** (proposition de Claude) : la taille est écrite dans l'export comme estimée et provisoire ; elle sera remplacée par un diamètre mesuré. L'albédo tiré n'est pas écrit dans la composition, réservée aux valeurs publiées.

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| tous les transneptuniens se classent par taille | diamètres incertains : du simple au double environ dans une même fourchette |
| tailles variées, cohérentes avec l'éclat | saut au seuil H = 2 : un corps juste en dessous de cet éclat peut dépasser un corps un peu plus brillant |
| rien à télécharger | à la vue d'ensemble, environ 490 transneptuniens contre 210 astéroïdes de la ceinture : effet de critères de sélection différents |

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- Les 390 lunes sans taille ne sont pas concernées : aucune taille ne leur est estimée.
- Le terme « taille estimée » est ajouté au glossaire avant le code.
- À l'acceptation, la ligne Statut de la décision modifiée renvoie à ce fichier.
