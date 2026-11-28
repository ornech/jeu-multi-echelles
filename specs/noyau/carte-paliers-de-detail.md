# Composant : paliers de détail de la carte (outil de développement)

- Statut : validée par JF le 2026-11-28
- Date : 2026-11-28
- Porte visée : aucune (lot 1, travail anticipé sous dérogation)
- Origine : demandes de JF du 2026-11-28 (le zoom choisit les corps affichés ; le nombre de corps calculés est limité) ; `docs/decisions/2026-11-28-taille-estimee-des-transneptuniens.md`

## 1. Objet

La carte ne calcule qu'un nombre plafonné de corps à chaque image, choisis selon le zoom. Ce document complète `specs/noyau/carte-affichage.md` et l'emporte sur lui quant aux corps dessinés (§3.3 et 3.5) ; un renvoi y sera ajouté.

Hors périmètre : densifier la ceinture (nouveaux seuils d'import), liste des corps, dessin par la carte graphique.

## 2. Exigences couvertes

| Exigence | Critères |
| --- | --- |
| le zoom fixe la taille minimale | PAL-T01 |
| les corps lointains sont écartés de près | PAL-T02 |
| nombre de corps calculés plafonné | PAL-T03, PAL-T04 |
| corps toujours affichés | PAL-T05 |
| choix annoncé à l'écran | PAL-T06 |
| taille estimée présentée comme telle | PAL-T07 |

## 3. Comportement

Toutes les valeurs de ce paragraphe sont des réglages d'affichage (statut DÉCISION DE CONCEPTION, sans source), à ajuster à l'œil.

### 3.1 Corps toujours retenus

Le Soleil, les planètes, les grandes lunes (rayon moyen d'au moins 200 km), le corps sélectionné, le corps mesuré, les corps portant une station ou un vaisseau, et les corps centraux de tous ceux-là. Les filtres par type gardent leur effet actuel sur leurs marqueurs.

### 3.2 Choix des autres corps

Un corps est **candidat** s'il passe les trois conditions, vérifiées sans calculer sa position :

1. son type est affiché ;
2. sa taille atteint le **palier** en cours, d'après la distance de la caméra au corps centré, la même pour toutes les familles :

| Distance de la caméra | Diamètre minimal |
| --- | --- |
| 5 au et plus | 100 km |
| de 0,5 au à moins de 5 au | 20 km |
| moins de 0,5 au | aucun : les corps sans taille passent aussi |

3. son orbite peut l'amener à moins de 5 fois la distance de la caméra du corps centré. L'écart le plus petit possible est le plus grand de 0, r − Q et q − r, avec le périastre q = a × (1 − e), l'apoastre Q = a × (1 + e) et la distance r entre son corps central et le corps centré.

Parmi les candidats, les plus grands d'abord (à taille égale, ordre des identifiants ; les corps sans taille en dernier) sont retenus jusqu'au **plafond** : 2 000 corps retenus au total, corps du §3.1 compris. Ces derniers sont retenus même au-delà.

### 3.3 Effet

- Un corps non retenu n'a ni position calculée, ni marqueur, ni nom, ni orbite.
- Il reste dans la liste ; le sélectionner le retient.
- Le choix est refait à chaque image à partir du zoom, du corps centré, de la date et des filtres ; tourner la vue ne le change pas.
- Sous la mention permanente, l'écran indique le palier : « corps de plus de 100 km », « corps de plus de 20 km » ou « toutes tailles », suivi de « plafond atteint » quand des candidats sont écartés.

Une taille estimée compte comme une autre. La fiche la présente comme estimée, avec l'éclat et l'albédo tirés, et le statut.

## 4. Invariants

- `PAL-I1` Le nombre de corps dont la position est calculée pour une image ne dépasse pas le plus grand du plafond et du nombre des corps du §3.1.
- `PAL-I2` Mêmes zoom, corps centré, date et filtres : mêmes corps retenus.
- `PAL-I3` Le calcul du choix ne dépend d'aucun nœud d'affichage.

## 5. Critères d'acceptation

Les tests emploient des exports construits par eux, aux corps et valeurs manifestement fictifs.

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| PAL-T01 | À chaque palier, bornes comprises, sont retenus les corps qui atteignent son diamètre minimal, quelle que soit leur famille, et aucun autre hors §3.1. | propriété |
| PAL-T02 | Un corps dont l'orbite ne peut pas approcher assez le corps centré est écarté ; un corps qui le peut est retenu, satellites d'une autre planète et du corps centré compris. | propriété |
| PAL-T03 | Avec plus de candidats que le plafond, les plus grands sont retenus, l'ordre à égalité est celui des identifiants, et deux calculs donnent le même résultat. | propriété |
| PAL-T04 | Sur un export de 10 000 corps, à chaque palier, les positions calculées pour une image (marqueurs, noms et orbites) respectent `PAL-I1`. | garantie |
| PAL-T05 | Chaque corps du §3.1 est retenu quels que soient sa taille et son éloignement ; un corps choisi dans la liste le devient. | propriété |
| PAL-T06 | La mention donne le palier en cours et signale le plafond atteint. | propriété |
| PAL-T07 | La fiche présente une taille estimée avec l'éclat, l'albédo tiré et le statut, sans source ; elle compte pour les paliers ; une donnée d'estimation mal formée fait refuser l'export. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| lune sans taille | visible seulement au palier « toutes tailles » |
| corps central qui n'est ni une étoile ni une planète (aucun aujourd'hui) | le corps n'est candidat que si son corps central est retenu |
| corps mesuré ou sélectionné de type masqué | position calculée pour la distance ; marqueur masqué, comme aujourd'hui |
| un corps passe un seuil pendant la lecture | il apparaît ou disparaît, par la condition 3 seule |

## 7. Choix techniques (tranchés par Claude, signalés)

- La condition 3 écarte surtout les lunes des autres planètes et les orbites éloignées ; près de la ceinture, ses corps ont des orbites voisines et le plafond fait le tri.
- q et Q sont calculés une fois au chargement ; les candidats sont parcourus par taille décroissante et le parcours s'arrête au plafond.
- La liste, dont la reconstruction coûte environ 260 ms à 10 000 corps (mesure de Claude, 2026-11-28), sera traitée avec la densification.
- Les tests existants de la carte qui supposent tous les corps dessinés sont adaptés.
- Glossaire, avant le code : palier de détail, corps retenu, plafond de corps retenus, taille estimée.

## 8. Contrôle à l'œil par JF

La ceinture lisible à l'ouverture ; des corps qui paraissent en approchant ; lecture fluide à l'ouverture et centrée sur Saturne et Jupiter ; rien qui clignote pendant la lecture.

## 9. Sources

Aucune source nouvelle.
