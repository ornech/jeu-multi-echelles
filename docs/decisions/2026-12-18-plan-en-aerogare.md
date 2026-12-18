# Décision : plan des ports en aérogare

- **Date** : 2026-12-18
- **Statut** : abandonnée (JF, 2026-12-18 : pas assez crédible, lieux face aux quais, formes trop régulières), remplacée par `2026-12-18-station-par-croissance.md`
- **Concerne** : `specs/noyau/plans-des-lieux.md` (section 3.3, révision du 2026-12-18) ; `2026-11-20-generation-des-lieux.md` (acceptée, inchangée) ; `2026-12-18-exception-pesanteur-des-stations.md` (proposée)
- **Origine** : JF, 2026-12-18 : l'ancien plan est pénible, avec trop de vide et trop de marche. Il délègue le choix selon deux critères, l'expérience de jeu et une architecture crédible. Rédaction de Claude.

## 1. Constat

Mesures de l'ancien plan sur les 650 bases, racine 1, à la vitesse du joueur (2,8 m/s) :

| Genre | Sas → lieu, en moyenne | Sas → lieu, au plus | Part de circulation |
| --- | --- | --- | --- |
| capitale | 110 m (39 s) | 202 m (72 s) | 40 % |
| station | 103 m (37 s) | 208 m (75 s) | 73 % |
| habitat | 100 m | 136 m | 71 % |
| mine | 59 m | 69 m | 48 % |

Le trajet s'allonge pour cinq raisons : les galeries de 12 m, les ailes de six postes en ligne, le dégagement qui laisse un tronçon sur deux sans poste, les allées marchandes séparées des quais et, en orbite, le détour par le moyeu, l'ascenseur et l'anneau.

## 2. Décision proposée

Le port suit le modèle d'une aérogare : le hall est au centre, un îlot compact de lieux l'entoure, et une galerie étroite le longe, avec les postes à l'extérieur et les lieux à l'intérieur. La forme (façade, barre, équerre ou ceinture) est tirée parmi celles qui respectent les plafonds de distance. La spécification fixe le détail.

## 3. Justification des choix

| Choix | Justification architecturale | Effet pour le joueur |
| --- | --- | --- |
| Îlot compact autour du hall | Dans un lieu pressurisé, au sol (Lune, Mars) comme en orbite, chaque mètre cube coûte de la structure, de l'air, du chauffage et du blindage. Le concepteur crédible réduit le volume et regroupe tout. Une galerie vide de 12 m est le contraire de ce qu'il ferait. | Tout est proche, le plan se lit d'un coup d'œil. |
| Postes sur la face extérieure, lieux sur la face intérieure | Un vaisseau reste dehors : le poste ne peut être que sur le bord. À l'intérieur, la façade de la galerie ne doit pas rester vide : on y met des lieux, comme dans les aérogares, où les portes donnent sur les commerces. | En sortant du sas, on a un lieu en face. |
| Galerie étroite (couloir le plus étroit du catalogue) | Les coursives des vaisseaux, des sous-marins et des stations sont étroites, pour la même raison de volume. | Moins de vide à traverser. |
| Comptoir et atelier à 30 m de chaque aile | Ce sont les services dont un équipage a besoin au quai : vendre la cargaison, réparer. Les aérogares groupent de même les services essentiels près de chaque groupe de portes. | Les besoins courants ne demandent pas de traverser la station. |
| Passages vers le hall et ceinture fermée | Un lieu pressurisé a deux chemins vers chaque zone, pour évacuer et isoler une brèche. Une impasse est une faute de conception. | On ne revient jamais sur ses pas. |
| Squelette selon le nombre de quais | Un petit port n'a pas besoin de galerie : les postes se posent sur le hall, comme les portes d'un petit aérodrome donnent sur sa salle. | Une mine ou un relais tient en quelques pas. |
| Ni anneau, ni moyeu, ni ascenseur | Une fois la pesanteur posée comme exception (décision liée), l'anneau n'a plus de raison d'être, et l'ascenseur unique était un goulot qu'aucun architecte ne garderait. | La station orbitale cesse d'être le lieu le plus pénible. |
| Plafonds de distance par taille | Un quai occupe environ 21 m de façade : au-delà de 18 quais, aucun plan ne met tous les sas à moins de 100 m du hall. Les plafonds suivent cette géométrie au lieu de promettre l'impossible. | 40 m (15 s) au plus du sas au hall dans un port de 8 quais ou moins. |

Ces justifications relèvent du raisonnement de conception, sans source citée. DÉCISION DE CONCEPTION.

## 4. Options écartées

- **Services en double dans chaque aile, plan inchangé** : la marche vers les autres lieux reste longue, et les doublons pèseraient sur l'économie.
- **Resserrer seulement les galeries** : on gagne environ un tiers, mais la structure et les maximums restent.
- **Plusieurs ascenseurs** : sans objet une fois l'anneau supprimé.
- **Trottoir roulant, marche automatique** : refusés par JF, le plan doit suffire.

## 5. Conséquences à l'acceptation

Les plans changent, donc l'état zéro du monde aussi : il faudra un nouveau monde ou une remise à zéro explicite. Les modules moyeu, ascenseur et allée ne servent plus.
