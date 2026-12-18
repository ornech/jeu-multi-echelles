# Décision : la station par croissance, en deux quartiers

- **Date** : 2026-12-18
- **Statut** : acceptée (JF, 2026-12-18)
- **Remplace** : `2026-12-18-plan-en-aerogare.md` (proposée, abandonnée le même jour)
- **Concerne** : `specs/noyau/plans-des-lieux.md` (section 3.3) ; `2026-11-20-generation-des-lieux.md` (acceptée, inchangée) ; `2026-12-18-exception-pesanteur-des-stations.md` (acceptée)
- **Origine** : JF, 2026-12-18. L'ancien plan est pénible : trop de vide, trop de marche. JF a écarté le plan en aérogare : pas assez crédible, lieux face aux quais, formes trop régulières. Il a retenu une station par croissance, en deux quartiers, et posé une règle : aucune pièce vide de plus de 25 m². Il serre les plafonds des petits ports seulement. Rédaction de Claude.

## 1. Constat

Mesures de l'ancien plan sur les 650 bases, racine 1, à la vitesse du joueur (2,8 m/s) :

| Genre | Sas → lieu, en moyenne | Sas → lieu, au plus | Part de circulation |
| --- | --- | --- | --- |
| capitale | 110 m (39 s) | 202 m (72 s) | 40 % |
| station | 103 m (37 s) | 208 m (75 s) | 73 % |
| habitat | 100 m | 136 m | 71 % |
| mine | 59 m | 69 m | 48 % |

Les causes : galeries de 12 m de large, ailes de six postes en ligne, halls et places vides de 150 à 250 m², allées marchandes loin des quais et, en orbite, le détour par le moyeu, l'ascenseur et l'anneau.

## 2. Décision proposée

- **Croissance.** Le port naît d'un noyau : la salle d'accueil et les services du socle. Il grandit ensuite par ajouts successifs. Chaque ajout est un nœud (une jonction de 25 m² au plus) ou un lieu, posé sur une ouverture libre d'un nœud existant. Le générateur rejoue cette croissance dans l'ordre des besoins d'une colonie : le socle d'abord, puis la police, les bars, et enfin les boutiques tirées. Chaque ajout prend l'emplacement libre le plus proche de l'accueil. Le hasard ne départage que les emplacements à égalité et le choix des modules.
- **Deux quartiers.** Le quartier des quais ne contient que les postes, le comptoir et l'atelier. Le quartier de vie contient tout le reste. L'accueil est la seule porte entre les deux : capitainerie, guichet, accueil de police.
- **Aucune pièce vide de plus de 25 m².** Un nœud et un tronçon de couloir ont 25 m² au plus, soit au plus 12 m de long pour un couloir de 2 m. Le hall, les places marchandes et les galeries disparaissent. Un lieu peut être plus grand, puisqu'il a une fonction et un mobilier.
- **Plafonds de distance** : ceux des petits ports sont serrés, ceux des grands restent ceux de la proposition précédente (voir la spécification).

## 3. Justification des choix

| Choix | Justification architecturale | Effet pour le joueur |
| --- | --- | --- |
| Croissance à partir d'un noyau | Aucune station habitée n'est construite d'un bloc : l'ISS, Mir ou un port de commerce s'étendent par modules, ajoutés au fil des besoins et des moyens. Le plan raconte cette histoire : les plus vieux services sont au centre, les derniers venus en bordure. | Chaque station a sa forme propre, et le plan se comprend : l'essentiel est au cœur. |
| Ajout au plus près de l'accueil | Un bâtisseur relie le nouveau module par le plus court raccord possible : moins de structure, de câbles et de conduites. Personne ne pousse un bras de 100 m pour un barbier. | Pas de long bras à parcourir : la croissance reste compacte d'elle-même. |
| Nœuds de jonction | C'est l'architecture modulaire des stations réelles : des nœuds à plusieurs écoutilles (Unity, Harmony sur l'ISS), où se raccordent les modules. | Les carrefours se repèrent : un nœud, quelques portes. |
| Quartier des quais séparé | Le quai est la zone la plus exposée : chocs d'accostage, fuites, incendie de cargaison, intrus. On l'isole de la population derrière une cloison, comme un port maritime sépare ses quais de la ville et un aéroport sa zone de piste de son hall. | En sortant du sas, on est dans un lieu de travail, pas dans une galerie marchande. |
| Comptoir et atelier côté quais | La cargaison et les réparations concernent le vaisseau. Dans un port, l'avitailleur, le négociant et le chantier sont sur le quai, pas en ville. | Vendre ou réparer se fait à 30 m du sas, sans traverser la station. |
| L'accueil comme seule porte | Un point de contrôle unique entre la zone exposée et la zone de vie, comme une douane ou une capitainerie à l'entrée du port. C'est aussi une frontière étanche qu'on ferme en cas de brèche. | On passe toujours par l'accueil : on sait où l'on est, et l'autorité du lieu est visible. |
| Aucune pièce vide de plus de 25 m² | Dans un volume pressurisé, chaque mètre cube coûte de la structure, de l'air, du chauffage et du blindage : une surface sans usage est un gaspillage qu'aucun concepteur ne laisse. Les couloirs courts, coupés par des écoutilles, reprennent le compartimentage des navires : une brèche ne vide qu'un tronçon. | Plus de traversée de halls déserts : chaque pas mène à quelque chose. |
| Ni anneau, ni moyeu, ni ascenseur | L'exception de pesanteur (acceptée) rend l'anneau inutile, et l'ascenseur unique était un goulot qu'aucun architecte ne garderait. | La station orbitale cesse d'être le lieu le plus pénible. |
| Plafonds par taille | Un poste occupe environ 21 m de bord, à cause de la bande de dégagement : au-delà de 18 quais, aucun plan ne met tous les sas près de l'accueil. Les plafonds suivent la géométrie. | 30 m au plus du sas à l'accueil dans un port de 8 quais ou moins, soit 11 s de marche. |

Ces justifications relèvent du raisonnement de conception, sans source citée. DÉCISION DE CONCEPTION.

## 4. Options écartées

- **Plan en aérogare** (îlot, galerie des quais bordée de lieux) : jugé peu crédible par JF, trop régulier, avec des lieux face aux quais.
- **Quartiers dessinés d'un bloc, sans croissance** : plus lisible, mais les stations se ressemblent.
- **Croissance sans quartiers** : plus compacte, mais des lieux publics se retrouvent au bord des quais.
- **Trottoir roulant, marche automatique** : refusés par JF, le plan doit suffire.

## 5. Conséquences à l'acceptation

- Les plans font partie de l'état zéro : JF a retenu un nouveau monde, à générer une fois le code écrit.
- Deux nouveaux modules sont à créer : le nœud et le tronçon. Les modules hall, place marchande, galerie, moyeu, ascenseur et allée ne servent plus.
- Le hall cède la place à une salle d'accueil dimensionnée pour ses comptoirs.
