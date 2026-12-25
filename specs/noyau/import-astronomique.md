# Composant : import des données astronomiques (fichiers locaux vers export JSON)

- Statut : validée par JF le 2026-11-26 ; compléments validés par JF le 2026-11-28 ; taille estimée (§3.7, AST-I2, AST-I3, AST-T17) : validée par JF le 2026-11-28 ; noms des petits corps du catalogue : choix de JF du 2026-12-03
- Date : 2026-11-26
- Porte visée : aucune (lot 1, travail anticipé sous dérogation)
- Complétée par : `specs/noyau/carte-textures.md` (orientation des astres, export au format 4)
- Origine : `docs/decisions/2026-11-26-donnees-astronomiques-de-reference.md`, `docs/decisions/2026-11-26-carte-fichiers-locaux-export-direct.md`, `docs/decisions/2026-11-26-carte-tous-les-satellites.md`, `docs/decisions/2026-11-28-complements-de-l-export-astronomique.md`, `docs/decisions/2026-11-28-cometes-et-pluton.md`, `docs/decisions/2026-11-28-taille-estimee-des-transneptuniens.md`, réponses de JF du 2026-11-28 (noms des lunes et leur forme, types des petits corps, type de Pluton, contrôles des nouveaux lecteurs, maintien de Daphnis)

## 1. Objet

Un outil de développement lit des fichiers astronomiques locaux et écrit un export JSON, seul contrat avec la spécification d'affichage (`specs/noyau/carte-affichage.md`).

Hors périmètre : réseau, base de données, affichage, calcul des positions à une autre date, stations et vaisseaux, transmission des corps au noyau.

## 2. Exigences couvertes

Aucune exigence A1 à A15 : l'outil ne touche ni le noyau ni le jeu. Les exigences viennent des décisions.

| Exigence | Critères |
| --- | --- |
| corps et champs retenus ; valeur absente laissée absente | AST-T03, AST-T04, AST-T12, AST-T13 |
| source et statut par valeur | AST-T05 |
| copie datée : fichiers identifiés par leur empreinte | AST-T01, AST-T06, AST-T16 |
| orbites, tailles et rotations tirées des fichiers SPICE | AST-T02, AST-T07 à T10 |
| paramètre gravitationnel publié ; masse absente négligée | AST-T11, AST-T14 |
| catégorie de composition | AST-T15 |
| taille estimée des transneptuniens | AST-T17 |

## 3. Entrées et sorties

```bash
python3 tools/astro/astro.py --files ~/astro-jpl --epoch 2026-11-26 --out data/astronomy/map_export.json
```

| Option | Contenu |
| --- | --- |
| `--files` | dossier des fichiers téléchargés |
| `--epoch` | date des éléments orbitaux des planètes, satellites et de Pluton, 00:00 TDB ; obligatoire |
| `--out` | export ; remplacé seulement après réussite de tous les contrôles |
| `--entry` | fichier d'entrée ; par défaut `entry.json`, à côté de l'outil |

La date reste celle du temps du monde 0 (`docs/decisions/2026-11-27-positions-au-temps-zero.md`).

### 3.1 Fichier d'entrée (suivi par git)

Il porte toutes les données que le programme ne doit pas contenir :

- `fichiers` : identifiant, nom, clé bibliographique, date de consultation, empreinte SHA-256, statut ;
- `constantes` : unité astronomique (`au_m`), obliquité (`obliquity_arcsec`), chacune avec son statut ; la clé est facultative pour une DÉCISION DE CONCEPTION ;
- `provisoire` : les simplifications des décisions, avec les corps concernés ou la règle qui les désigne (§3.6) ;
- `corps` : corps déclarés un à un (Soleil, planètes, Lune, Phobos, Deimos, Pluton) : identifiant, type, corps central ; code NAIF de l'orbite, code du centre, fichier d'orbite ; code NAIF des grandeurs physiques ; paramètres gravitationnels à additionner ; paramètre gravitationnel du corps (fichier et nom ou code), quand il est publié ;
- `satellites` : des groupes, un par fichier : corps central, liste explicite des codes NAIF ; noms qui complètent ou remplacent ceux des tableaux (code sans nom, coquille, nom attribué depuis) ;
- `petits_corps` : pour chaque fichier de la base, le type donné à ses corps ; les classes de la base qui désignent une comète ; les identifiants à ne pas reprendre (Pluton) ; le nom des petits corps que cite le catalogue (`ceres`, `pallas`, `vesta`, `hygiea`) ;
- `compositions` : catégorie par identifiant de corps, avec son statut ; valeurs du §4 de la décision sur les compléments.

### 3.2 Fichiers retenus

| Corps | Fichiers |
| --- | --- |
| planètes, Lune, Pluton | `de440s.bsp` |
| Phobos, Deimos | `mar099s.bsp` |
| lunes de Jupiter | `jup365`, `jup347`, `jup348`, `jup349` |
| lunes de Saturne | `sat441`, `sat415`, `sat455`, `sat456`, `sat457`, `sat459`, `sat480`, `sat393_daphnis` |
| lunes d'Uranus | `ura184_part-1`, `_part-2`, `_part-3` |
| lunes de Neptune | `nep098_part-1`, `_part-2`, `_part-3`, `nep104` |
| tailles et rotations | `pck00011.tpc` |
| petits corps | `sbdb-main-belt.json`, `sbdb-neo.json`, `sbdb-trojans.json`, `sbdb-tno.json` |

`sbdb-main-belt.json` remplace `sbdb.json` (mêmes corps et mêmes valeurs sur les colonnes communes, constaté le 2026-11-28).

| Fichier | Lecture |
| --- | --- |
| `.bsp` | segments SPK de types 2, 3 et 17, repère 1 (J2000 équatorial), en remontant la chaîne des centres ; paramètres gravitationnels et noms dans la zone de commentaires |
| `.tpc` | affectations des seuls blocs `\begindata` ; la dernière l'emporte ; `RADII` et terme linéaire de `PM` |
| `sbdb-*.json` | colonnes lues par leur nom ; version de signature 1.0 ; nombre annoncé égal au nombre de lignes ; repère J2000 |

Types 2 et 3 : polynômes de Tchebychev (le type 3 porte aussi ceux de la vitesse). Type 17 : éléments équinoxiaux précessants, rapportés au pôle que donne le segment.

Un fichier `.bsp` n'est jamais chargé en entier : son empreinte est calculée par parties et les segments sont lus à la demande.

**Tableaux des commentaires.** Pour un code NAIF, la première ligne de tableau qui le porte donne son nom (première colonne, reprise telle quelle) et son paramètre gravitationnel (troisième colonne, km³/s²). Un paramètre nul signifie « non publié ».

### 3.3 Corps et types

| Corps | Identifiant | Type | Nombre au 2026-11-28 |
| --- | --- | --- | --- |
| Soleil, planètes | `sun`, `mercury` … `neptune` | `star`, `planet` | 1 et 8 |
| Lune, Phobos, Deimos | `moon`, `phobos`, `deimos` | `satellite` | 3 |
| autres lunes | `sat-<code NAIF>` | `satellite` | 453 |
| ceinture principale | `ast-<identifiant SBDB>`, ou son nom | `asteroid` | 210 |
| géocroiseurs | `ast-<identifiant SBDB>` | `near_earth_asteroid` | 403 |
| comètes | `com-<identifiant SBDB>` | `comet` | 19 |
| troyens de Jupiter | `ast-<identifiant SBDB>` | `jupiter_trojan` | 17 |
| transneptuniens | `ast-<identifiant SBDB>` ; `pluto` | `trans_neptunian` | 487 et Pluton |

Total : 1 602 corps. Une lune présente dans deux fichiers n'est déclarée que dans un groupe (Méthone : `sat441`).

### 3.4 Champs

| Champ | Corps déclarés et lunes | Petits corps de la base |
| --- | --- | --- |
| `orbit` | calculé (le Soleil n'en a pas) | repris de la base |
| `gm.km3_s2` | paramètre du corps seul ; absent si non publié (Pluton : toujours) | colonne `GM`, quand elle existe |
| `size` | `radii_km` : les trois rayons publiés | `mean_radius_km` : moitié du diamètre |
| `rotation.period_hours` | 360 / vitesse de `PM` (degrés par jour), en heures ; négative si rétrograde | période publiée |
| `composition` | absente | albédo, `spectral_class_smass`, `spectral_class_tholen`, quand ils existent |
| `category` | catégorie de l'entrée, quand le corps en a une | idem |
| `name` | nouvelles lunes seulement : nom de l'entrée s'il existe, sinon celui du tableau (forme ci-dessous) | nom complet |

**Forme des noms.** Une désignation provisoire d'un tableau (`S`, année, lettre de la planète, numéro, séparés ou non par `_` ou `/`) est écrite sous sa forme usuelle, numéro sans zéro initial : `S2011_j4` devient `S/2011 J 4`. Tout autre nom est repris tel quel.

La masse en kilogrammes n'est pas calculée. Les noms des corps déclarés restent à la charge de l'affichage.

`category` vaut `rocky`, `metallic`, `icy`, `gas_giant` ou `ice_giant`, avec le statut DÉCISION DE CONCEPTION, sans source.

### 3.5 Orbites calculées

Position et vitesse du corps moins celles de son centre, tournées dans l'écliptique J2000, puis éléments osculateurs avec la somme des paramètres gravitationnels :

| Corps | Cible, centre | Paramètre gravitationnel |
| --- | --- | --- |
| planètes et Pluton | barycentre du système (corps lui-même pour Mercure et Vénus), Soleil | Soleil + système |
| Lune | Lune, Terre | système Terre–Lune |
| autres satellites | satellite, planète | planète seule + satellite ; planète seule si celui du satellite n'est pas publié |

Le paramètre de la planète seule vient d'un fichier désigné par l'entrée : `jup365`, `sat441`, `ura184_part-3`, `nep098_part-1`, `mar099s`.

### 3.6 Export

Un fichier JSON, corps triés par identifiant, nombres calculés ou convertis arrondis à 12 chiffres significatifs. Un champ absent est omis (jamais `null`, jamais zéro). Taille attendue : environ 1 Mo (estimation).

```json
{
  "version_format": 3,
  "sources": [ { "id": "…", "cle": "…", "fichier": "…", "sha256": "…",
                 "consultee_le": "AAAA-MM-JJ", "statut": "RÉEL" } ],
  "constantes": [ { "id": "au_m", "valeur": "…", "statut": "…", "cle": "…" } ],
  "provisoire": [ { "id": "…", "remplace_par": "…", "concerne": ["…"] } ],
  "corps": [
    { "id": "…", "type": "planet", "centre": "sun", "name": "…",
      "orbit": { "frame": "ecliptic_j2000", "epoch_jd_tdb": 0, "a_km": 0, "e": 0,
                 "i_deg": 0, "node_deg": 0, "peri_arg_deg": 0,
                 "mean_anomaly_deg": 0, "mean_motion_deg_per_day": 0, "source": "…" },
      "gm": { "km3_s2": 0, "source": "…" },
      "size": { "radii_km": [0, 0, 0], "source": "…" },
      "rotation": { "period_hours": 0, "source": "…" },
      "category": { "value": "rocky", "statut": "DÉCISION DE CONCEPTION" } }
  ]
}
```

| Simplification (`provisoire`) | Corps concernés |
| --- | --- |
| `two_body_propagation` | tous les corps avec orbite |
| `planet_at_system_barycentre` | liste de l'entrée, Pluton compris |
| `satellite_mass_neglected` | désignés par l'outil : satellites calculés sans paramètre propre |
| `simple_composition_category` | désignés par l'outil : corps avec `category` |

### 3.7 Taille estimée

Un objet transneptunien de la base sans diamètre et avec une magnitude `H` reçoit une taille estimée (`docs/decisions/2026-11-28-taille-estimee-des-transneptuniens.md`). Sans `H`, il reste sans taille ; aucune autre famille n'est estimée.

- Le fichier d'entrée porte, sous `estimation` : la constante de la relation (km), le seuil de `H`, les deux fourchettes d'albédo, la clé de tirage, le statut.
- u = les 8 premiers octets de SHA-256 du texte `<clé>:<identifiant>` (UTF-8), lus en entier gros-boutiste, divisés par 2^64.
- albédo = minimum + (maximum − minimum) × u, dans la fourchette que désigne `H` (brillante : `H` strictement inférieure au seuil).
- diamètre = constante / √albédo × 10^(−`H`/5) ; `mean_radius_km` en est la moitié.
- Dans l'export : `"size": { "mean_radius_km": …, "statut": "…", "estimated_from": { "h": …, "albedo": … } }`, sans `source` ; les corps sont listés dans la simplification `estimated_size_from_brightness`, remplacée par un diamètre mesuré. `composition.albedo` n'est pas rempli.
- `version_format` passe à 3.

## 4. Invariants

- `AST-I1` Un fichier dont l'empreinte diffère de l'entrée fait refuser l'export.
- `AST-I2` Une valeur absente reste absente ; rien n'est estimé, hormis la taille du §3.7.
- `AST-I3` Chaque valeur de corps renvoie à une source portant un statut et une clé ; toute clé citée est présente dans `docs/sources.bib`. Seules exceptions : `category` et une taille estimée, qui portent leur statut sans source.
- `AST-I4` Mêmes entrées, même export, octet pour octet (même machine).
- `AST-I5` Un échec ne crée ni ne modifie aucun export.

## 5. Critères d'acceptation

Les tests emploient des fichiers construits par eux, aux corps et valeurs manifestement fictifs.

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| AST-T01 | Un fichier modifié ou absent fait refuser l'export, et un export existant reste intact. | négatif |
| AST-T02 | La position et la vitesse lues d'un fichier SPK construit égalent les valeurs calculées à la main, chaîne de centres comprise ; autre type, autre repère ou date hors couverture sont refusés. | propriété |
| AST-T03 | Un champ facultatif vide est absent de l'export. | propriété |
| AST-T04 | Champ obligatoire manquant, signature ou nombre inattendu, repère autre que J2000, identifiant répété, corps central inconnu, paramètre ou code absent des fichiers : refus nommant le corps ou le paramètre. | négatif |
| AST-T05 | Statut hors liste, source inconnue ou clé absente de la bibliographie : refus. | négatif |
| AST-T06 | Deux exports des mêmes entrées sont identiques. | propriété |
| AST-T07 | Les éléments calculés à partir d'états construits depuis des éléments connus redonnent ces éléments, cercle et plan de référence compris ; une orbite non fermée est refusée. | propriété |
| AST-T08 | Le lecteur de noyau texte ignore les commentaires, garde la dernière affectation et lit les exposants `D` ; la rotation rétrograde reste négative. | propriété |
| AST-T09 | Un segment de type 3 construit donne la position et la vitesse calculées à la main. | propriété |
| AST-T10 | Un segment de type 17 construit donne les états calculés à la main : cercle, ellipse, précession, pôle incliné ; centre égal à la planète compris. | propriété |
| AST-T11 | Les tableaux donnent nom et paramètre, noms avec chiffres et soulignés compris ; la première ligne l'emporte ; un paramètre nul est absent, l'orbite emploie alors la planète seule et le corps est listé dans `satellite_mass_neglected`. | propriété |
| AST-T12 | Chaque code d'un groupe donne un satellite avec son identifiant et son nom, désignation provisoire sous sa forme usuelle, nom de l'entrée prioritaire ; code absent, répété ou sans nom : refus. | négatif |
| AST-T13 | Chaque fichier de la base donne son type ; une classe de comète donne le type et l'identifiant de comète ; un identifiant écarté n'est pas repris. | propriété |
| AST-T14 | Le paramètre gravitationnel exporté est celui du corps seul, jamais la somme employée pour l'orbite ; absent, le champ est omis. | propriété |
| AST-T15 | Une catégorie hors liste ou sans statut est refusée ; une catégorie d'un corps absent de l'export est ignorée ; les corps catégorisés sont listés dans la simplification. | négatif |
| AST-T16 | Aucun fichier `.bsp` n'est lu en un seul bloc, et l'empreinte calculée par parties égale celle du fichier. | garantie |
| AST-T17 | Seul un transneptunien sans diamètre et avec `H` reçoit une taille : valeur calculée à la main pour une clé connue, fourchette selon `H` seuil compris, même résultat à chaque export, diamètre publié conservé, corps listé dans la simplification ; entrée incomplète ou fourchette inversée : refus. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| `--epoch` hors de la couverture d'un fichier | refus nommant le fichier |
| nombre de corps d'un fichier de la base différent du tableau du §3.3 | accepté et affiché |
| rayons ou rotation absents du noyau texte | champ omis (constaté le 2026-11-28, sur les 453 lunes ajoutées : rayons pour 63, rotation pour 47) |
| petit corps à l'époque ancienne (comètes) | époque reprise telle quelle ; fidélité couverte par `two_body_propagation` |
| orbite non fermée | refus (aucune constatée le 2026-11-28 sur les lunes de types 2 et 3) |
| date affichée loin de l'époque | fixé par la spécification d'affichage |

**Daphnis** (`sat393_daphnis`) est gardée avec deux réserves (choix de JF du 2026-11-28), lues dans les commentaires du fichier :

- orbite ajustée sur des images de la sonde Cassini, la dernière du 16 juillet 2016 : sa position à la date de l'export est prolongée d'environ dix ans ; l'incertitude annoncée sur sa vitesse angulaire (12,5e-11 degré par seconde) représente alors de l'ordre de 100 km le long de l'orbite (calcul de Claude) ;
- usage restreint jusqu'au dépôt du fichier dans l'archive PDS de la NASA ou à une publication par l'équipe d'imagerie. La levée de la restriction n'est pas vérifiée : à vérifier avant toute diffusion de données qui en viennent.

## 7. Choix techniques (tranchés par Claude, signalés)

- Python, bibliothèque standard seule, dans `tools/astro/` ; tests dans `tests/tools/`, lancés par `tools/verifier.sh`. Aucune bibliothèque SPICE.
- Lecture des `.bsp` par projection en mémoire (`mmap`).
- Calculs flottants hors du noyau : l'exigence de déterminisme du noyau ne s'applique pas.
- Rayons exportés tels que publiés : aucun rayon moyen calculé pour les planètes et satellites.
- Saturne : cinq fichiers donnent la même valeur du paramètre de la planète, `sat415` une valeur légèrement différente ; `sat441` est désigné.
- L'export n'est régénéré dans le dépôt de travail qu'avec la carte adaptée à son `version_format`.
- Le calcul des orbites du catalogue (`tools/build_orbits.py --plane deimos --plane moon --plane sun --plane sat-503 --plane sat-606 --plane sat-801 --check`) doit rester conforme après régénération.
- Glossaire, avant le code : paramètre gravitationnel, catégorie de composition, géocroiseur, troyen de Jupiter, objet transneptunien, comète.

## 8. Contrôles à la livraison (choix de JF du 2026-11-28)

Les tests sur segments construits ne prouvent pas que le format est bien compris. Les onze lunes lues dans des segments de types 3 et 17 (Méthone est lue dans `sat441`) sont donc comparées une fois au service Horizons [@jplhorizons], à la date de l'export : positions et vitesses par rapport à Saturne. JF lance les requêtes ; Claude fournit les commandes et rapporte les écarts, que JF juge. Les réponses restent hors du dépôt.

Faits le 2026-11-28 :

- dix lunes concordent à la date de l'export (écart de position au plus 0,15 mm environ) ;
- Horizons ne donne plus Daphnis après le 2018-01-17 : comparée les 2017-01-01 et 02, à une autre solution d'orbite (`sat415_merged_DE437`), elle s'en écarte de 15 à 17 km, surtout le long de l'orbite. Ce n'est pas un contrôle exact du lecteur.

**Second contrôle**, fait une fois le même jour avec la bibliothèque SPICE du NAIF (CSPICE N0067), appelée par SpiceyPy [@spiceypy] dans un environnement temporaire hors du dépôt, sans en faire une dépendance :

| Comparaison, mêmes fichiers | Écart de position maximal |
| --- | --- |
| les 453 lunes ajoutées (types 2, 3 et 17), six dates entre 1950 et 2050 | moins de 2 mm |
| segments de type 17 construits par CSPICE (excentricité jusqu'à 0,85, inclinaison jusqu'à 140°), 2 001 dates chacun | moins de 4 mm |

## 9. Sources

[@naifgenerickernels], [@jplsbdbqueryapi], [@jplastropar], [@jplhorizons], [@spiceypy]. Toutes au statut a-verifier.
