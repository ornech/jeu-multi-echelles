# Composant : préhistoire, première brique (histoire du monde et carte)

- Statut : validée par JF le 2026-11-28 (question fermée) ; code fait le 2026-11-28 (PH-T01 à T14)
- Date : 2026-11-28
- Porte visée : aucune (travail anticipé, comme la carte)
- Décision servie : `docs/decisions/2026-11-28-prehistoire-sans-graines.md` (acceptée)
- Suppose : `specs/noyau/outil-observation-courbes.md`, `specs/noyau/marche-au-lancement.md`, `specs/regles/demographie.md`, `specs/noyau/carte-affichage.md`, `specs/noyau/carte-stations-et-vaisseaux.md`

## 1. Objet

Une commande charge le monde de référence, avance le temps sans joueur et écrit l'**histoire** du monde dans un fichier. La carte la rejoue : elle liste tous les faits, les filtre par catégorie et par date, et se place à l'instant du fait choisi pour montrer l'état du monde ; la fiche d'une station donne ses valeurs et leurs courbes. Outil de développement qui montre la vérité du monde, jamais une surface de jeu.

Hors périmètre : vaisseaux en mouvement (deuxième brique), carburant et cargaison, monde calculé pendant qu'on le regarde, conservation d'une histoire, joueurs, intentions, graines, filtre par station ou recherche dans les faits, phrases rédigées pour les faits.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| A7 (en partie : simulation sans interface) | `docs/architecture.md` §12 |
| A12 | `docs/decisions/2026-11-20-internationalisation.md` |
| la carte lit des fichiers, sans connexion | `docs/decisions/2026-11-26-carte-3d-et-priorites.md`, D1 |
| temps du monde 0 | `docs/decisions/2026-11-27-positions-au-temps-zero.md` |
| préhistoire sans graine | décision servie |
| calcul puis rejeu ; tous les faits, filtrables ; carte à l'instant du fait ; valeurs et courbes | réponses de JF du 2026-11-28 à des questions fermées |

## 3. Comportement

### 3.1 Commande

```bash
cargo run --release -p observer --bin prehistory -- --data . --from-files
```

| Option | Effet |
| --- | --- |
| `--data`, `--from-files` | origine des données, comme l'outil d'observation |
| `--weeks <n>` | durée en semaines du monde ; 520 par défaut (réglage de l'outil) |
| `--out <fichier>` | fichier écrit ; par défaut `data/astronomy/map_history.json`, non suivi par git |

Refus, sans écrire de fichier : monde que le chargeur refuse ; durée trop grande pour un entier ; échec de règle ou refus du marché pendant l'avance. Les messages sont ceux de l'outil d'observation.

### 3.2 Fichier d'histoire

JSON, version donnée par `specs/noyau/carte-tableau-de-bord.md`, §3.5. Les temps sont en millisecondes depuis le temps du monde 0 ; les quantités et les montants sont entiers.

| Partie | Contenu |
| --- | --- |
| `fin_ms` | temps atteint |
| `stations` | identifiant et nom de chaque station qui a un marché, une population ou une caisse |
| `biens`, `categories` | identifiant, désignation et unité d'un bien ; identifiant et désignation d'une catégorie de population |
| `marches` | par station et bien : un point au départ, puis à chaque échéance : stock, prix, demande non servie |
| `populations` | par station et catégorie : un point au départ, puis à chaque changement : adultes, enfants |
| `caisses` | par station : un point au départ, puis à chaque changement : solde |
| `faits` | tous les faits du FactLog, faits du lancement compris, dans son ordre : temps, type, station concernée s'il y en a une, champs tels qu'enregistrés |

Un point donne l'état après tous les faits de son instant. Tout se déduit du FactLog. La station concernée par un fait est celle qu'il nomme, à défaut celle de la cohorte qu'il nomme, à défaut celle du fait qui l'a causé.

La **catégorie** d'un fait est le premier mot de son type : `market` pour `market.price.assessed`.

### 3.3 Carte : fil des faits

La carte lit le fichier désigné par `--history`, ou celui du dépôt ; sans fichier, elle est inchangée.

| Élément | Comportement |
| --- | --- |
| fil | les faits retenus par les filtres, dans l'ordre du temps ; chaque ligne donne date, heure, catégorie, type et station ; le dernier fait à la date affichée ou avant est repéré |
| filtre par catégorie | une case par catégorie présente dans le fichier, toutes cochées à l'ouverture ; deux boutons : tout cocher, tout décocher |
| filtre par date | « du » et « au », au format AAAA-MM-JJ, jours compris ; vide, sans borne ; une saisie invalide est signalée et le filtre ne change pas |
| clic sur un fait | met la lecture en pause, place la carte à la date et l'heure du fait, sélectionne et centre sa station s'il en a une, et montre ses champs |

L'**état du monde à l'instant du fait** est ce que montre alors la carte : les astres à cette date, les stations et leurs vaisseaux à quai, et les valeurs des stations (§3.4), après tous les faits de cet instant.

Les libellés des catégories et des types viennent du fichier `.po` de la carte ; sans libellé, l'identifiant est affiché. Les noms de champs et leurs valeurs sont affichés tels quels, comme les données de l'export astronomique.

### 3.4 Carte : fiche de station

L'affichage décrit ici (valeurs, courbes) et la version du fichier sont remplacés par `specs/noyau/carte-tableau-de-bord.md` ; PH-T09 à T11 y sont adaptés. La lecture et les causes de refus restent en vigueur.

| Élément | Affichage |
| --- | --- |
| valeurs | à la date affichée : stock et prix de chaque bien, demande non servie si elle n'est pas nulle, adultes et enfants par catégorie, solde de la caisse ; le dernier point à cette date ou avant |
| courbes | pour chaque bien, le stock et le prix sur toute l'histoire, à partir de zéro, avec un repère à la date affichée, la plus grande valeur écrite |
| hors de l'histoire | avant le temps 0 ou après `fin_ms` : la fiche le dit, sans valeur ni repère |
| lecture | elle s'arrête à `fin_ms` ; la date reste saisissable au-delà |

Unités affichées : tonnes à trois décimales pour les quantités, crédits à trois décimales pour les montants et les prix au kilogramme. Les désignations des biens et des catégories de population sont des clés du fichier `.po` ; les noms de stations viennent du fichier.

La carte refuse le fichier d'histoire, avec un message nommant la cause, et garde le reste, si : il est illisible ; sa version n'est pas 1 ; un point ou un fait cite une station, un bien ou une catégorie absents du fichier ; un temps est négatif, au-delà de `fin_ms` ou hors d'ordre.

## 4. Simplifications

Aucune simplification de règle n'est ajoutée. Limite de l'outil : l'histoire est calculée d'avance sur une durée fixée au lancement.

## 5. Invariants

- **PH-I1** Mêmes données et même durée donnent le même fichier, octet pour octet.
- **PH-I2** La commande n'écrit que le fichier d'histoire.
- **PH-I3** Chaque valeur d'un point est celle que donne le rejeu du FactLog à cet instant ; chaque fait du FactLog figure une fois.
- **PH-I4** Aucun nom ni identifiant du monde n'est écrit dans le code du lanceur ni de la carte, hors les types de faits que le lanceur lit.
- **PH-I5** La commande n'écrit aucune phrase affichable hors du catalogue de l'outil.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PH-T01 | 3.1 | Sur le monde de référence, la commande écrit une histoire de la durée demandée. | acceptation |
| PH-T02 | PH-I1 | Deux lancements écrivent des fichiers identiques. | métamorphique |
| PH-T03 | PH-I3 | Sur un monde fictif où les stocks, les effectifs et la caisse changent, chaque point égale la valeur recalculée à partir du FactLog, et les effectifs se conservent. | propriété |
| PH-T04 | 3.2, PH-I3 | Chaque fait figure une fois, dans l'ordre, avec sa station quand il en concerne une. | propriété |
| PH-T05 | 3.1 | Chaque refus laisse le fichier de sortie absent ou inchangé. | négatif |
| PH-T06 | PH-I4, I5 | La garde des identifiants et des textes ne trouve rien dans le lanceur. | négatif |
| PH-T07 | 3.3 | Sur des filtres tirés au hasard, le fil contient exactement les faits des catégories cochées et de la période. | propriété |
| PH-T08 | 3.3 | Un clic sur un fait met en pause, place la carte à son instant, sélectionne sa station et montre ses champs. | exemple |
| PH-T09 | 3.4 | À des dates tirées au hasard, la fiche montre le dernier point à cette date ou avant. | propriété |
| PH-T10 | 3.4 | Les courbes passent par les points, partent de zéro et portent le repère à la date affichée. | propriété |
| PH-T11 | 3.4 | Hors de l'histoire, aucune valeur n'est montrée ; la lecture s'arrête à la fin. | exemple |
| PH-T12 | 3.4 | Chaque cause de refus du fichier donne son message et garde les astres, les stations et les vaisseaux. | négatif |
| PH-T13 | A12 | Chaque catégorie et chaque type de fait du monde de référence a son libellé. | propriété |
| PH-T14 | 3.3 | Sans fichier d'histoire, les tests existants de la carte passent. | porte |

## 7. Choix techniques (tranchés par Claude, signalés)

- Second exécutable du paquet `observer`, dont il reprend le chargement et l'avance du temps.
- Un point est écrit à chaque échéance, et aussi à tout autre instant où une valeur change (chargement, achat).
- Pour un achat, la station concernée est celle du vendeur, où les marchandises quittent le marché.
- Un fichier qui ne peut pas être écrit donne son propre message ; les dossiers manquants du chemin sont créés.
- Termes ajoutés au glossaire : préhistoire (`prehistory`), histoire (`history`), fil des faits (`fact feed`).
- Le fil est un second onglet à gauche, à côté des astres. Les champs du fait choisi s'affichent au-dessus des valeurs de la station, jusqu'au choix d'un autre objet. Un clic sur un fait sans station garde la sélection en cours.
- Une lecture lancée après la fin de l'histoire n'avance pas.
- Libellés du fichier `.po` de la carte : `fact_category.<catégorie>` et `fact.<type>`. Les dimensions et les couleurs du fil et des courbes sont des réglages (`tools/system_map/display_settings.json`).
- PH-T13 est un test de l'outil d'observation : il compare le monde de référence au fichier `.po` de la carte.

## 8. Sources

Aucune : l'outil ne porte ni règle de jeu ni technique à justifier.
