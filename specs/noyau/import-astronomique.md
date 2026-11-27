# Composant : import des données astronomiques (fichiers locaux vers export JSON)

- Statut : validée par JF le 2026-11-26
- Date : 2026-11-26
- Porte visée : aucune (lot 1, travail anticipé sous dérogation)
- Origine : `docs/decisions/2026-11-26-donnees-astronomiques-de-reference.md`, `docs/decisions/2026-11-26-carte-fichiers-locaux-export-direct.md`

## 1. Objet

Un outil de développement lit quatre fichiers astronomiques locaux et écrit un export JSON, seul contrat avec la spécification d'affichage (à venir).

Hors périmètre : réseau, base de données, affichage, calcul des positions à une autre date, stations et vaisseaux, transmission des corps au noyau.

## 2. Exigences couvertes

Aucune exigence A1 à A15 : l'outil ne touche ni le noyau ni le jeu. Les exigences viennent des décisions.

| Exigence | Critères |
| --- | --- |
| corps et champs retenus ; valeur absente laissée absente | AST-T03, AST-T04 |
| source et statut par valeur | AST-T05 |
| copie datée : fichiers identifiés par leur empreinte | AST-T01, AST-T06 |
| orbites, tailles et rotations tirées des fichiers SPICE | AST-T02, AST-T07, AST-T08 |

## 3. Entrées et sorties

```bash
python3 tools/astro/astro.py --files ~/astro-jpl --epoch 2026-11-26 --out data/astronomy/map_export.json
```

| Option | Contenu |
| --- | --- |
| `--files` | dossier des fichiers téléchargés |
| `--epoch` | date des éléments orbitaux des planètes et satellites, 00:00 TDB ; obligatoire |
| `--out` | export ; remplacé seulement après réussite de tous les contrôles |
| `--entry` | fichier d'entrée ; par défaut `entry.json`, à côté de l'outil |

### 3.1 Fichier d'entrée (suivi par git)

Il porte toutes les données que le programme ne doit pas contenir :

- `fichiers` : identifiant, nom, clé bibliographique, date de consultation, empreinte SHA-256, statut ;
- `constantes` : unité astronomique (`au_m`), obliquité (`obliquity_arcsec`), chacune avec son statut ; la clé est facultative pour une DÉCISION DE CONCEPTION ;
- `provisoire` : les simplifications de la décision, avec les corps concernés ;
- `corps` : identifiant, type, corps central ; code NAIF de l'orbite, code du centre, fichier d'orbite ; code NAIF des grandeurs physiques ; paramètres gravitationnels à additionner.

### 3.2 Fichiers lus

| Fichier | Lecture |
| --- | --- |
| `.bsp` | segments SPK de type 2, repère 1 (J2000 équatorial) ; position et vitesse par les polynômes de Tchebychev, en remontant la chaîne des centres ; paramètres gravitationnels dans la zone de commentaires |
| `.tpc` | affectations des seuls blocs `\begindata` ; la dernière l'emporte ; `RADII` et terme linéaire de `PM` |
| `sbdb.json` | colonnes lues par leur nom ; version de signature 1.0 ; nombre annoncé égal au nombre de lignes ; repère J2000 |

### 3.3 Corps et champs

`sun` ; `mercury`, `venus`, `earth`, `mars`, `jupiter`, `saturn`, `uranus`, `neptune` ; `moon`, `phobos`, `deimos` ; `ast-<identifiant SBDB>`. Types : `star`, `planet`, `satellite`, `asteroid`.

| Champ | Corps de l'entrée | Astéroïdes |
| --- | --- | --- |
| `orbit` | calculé (le Soleil n'en a pas) | repris de la base |
| `size` | `radii_km` : les trois rayons publiés | `mean_radius_km` : moitié du diamètre |
| `rotation.period_hours` | 360 / vitesse de `PM` (degrés par jour), en heures ; négative si rétrograde | période publiée |
| `composition` | absente | albédo, `spectral_class_smass`, `spectral_class_tholen`, quand ils existent |
| `name` | absent (nom affiché : à la charge de l'affichage) | nom complet |

La masse des corps n'est pas exportée.

### 3.4 Orbites calculées

Position et vitesse du corps moins celles de son centre, tournées dans l'écliptique J2000, puis éléments osculateurs avec la somme des paramètres gravitationnels de l'entrée :

| Corps | Cible, centre | Paramètre gravitationnel |
| --- | --- | --- |
| planètes | barycentre du système (corps lui-même pour Mercure et Vénus), Soleil | Soleil + système |
| Lune | Lune, Terre | système Terre–Lune |
| Phobos, Deimos | satellite, Mars | Mars + satellite |

### 3.5 Export

Un fichier JSON, corps triés par identifiant, nombres calculés ou convertis arrondis à 12 chiffres significatifs. Un champ absent est omis (jamais `null`, jamais zéro).

```json
{
  "version_format": 1,
  "sources": [ { "id": "…", "cle": "…", "fichier": "…", "sha256": "…",
                 "consultee_le": "AAAA-MM-JJ", "statut": "RÉEL" } ],
  "constantes": [ { "id": "au_m", "valeur": "…", "statut": "…", "cle": "…" } ],
  "provisoire": [ { "id": "…", "remplace_par": "…", "concerne": ["…"] } ],
  "corps": [
    { "id": "…", "type": "planet", "centre": "sun",
      "orbit": { "frame": "ecliptic_j2000", "epoch_jd_tdb": 0, "a_km": 0, "e": 0,
                 "i_deg": 0, "node_deg": 0, "peri_arg_deg": 0,
                 "mean_anomaly_deg": 0, "mean_motion_deg_per_day": 0, "source": "…" },
      "size": { "radii_km": [0, 0, 0], "source": "…" },
      "rotation": { "period_hours": 0, "source": "…" } }
  ]
}
```

## 4. Invariants

- `AST-I1` Un fichier dont l'empreinte diffère de l'entrée fait refuser l'export.
- `AST-I2` Une valeur absente reste absente ; rien n'est estimé.
- `AST-I3` Chaque valeur de corps renvoie à une source portant un statut et une clé ; toute clé citée est présente dans `docs/sources.bib`.
- `AST-I4` Mêmes entrées, même export, octet pour octet (même machine).
- `AST-I5` Un échec ne crée ni ne modifie aucun export.

## 5. Critères d'acceptation

Les tests emploient des fichiers construits par eux, aux corps et valeurs manifestement fictifs.

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| AST-T01 | Un fichier modifié ou absent fait refuser l'export, et un export existant reste intact. | négatif |
| AST-T02 | La position et la vitesse lues d'un fichier SPK construit égalent les valeurs calculées à la main, chaîne de centres comprise ; type, repère ou date hors couverture sont refusés. | propriété |
| AST-T03 | Un champ facultatif vide est absent de l'export. | propriété |
| AST-T04 | Champ obligatoire manquant, signature ou nombre inattendu, repère autre que J2000, identifiant répété, corps central inconnu, paramètre ou code absent des fichiers : refus nommant le corps ou le paramètre. | négatif |
| AST-T05 | Statut hors liste, source inconnue ou clé absente de la bibliographie : refus. | négatif |
| AST-T06 | Deux exports des mêmes entrées sont identiques. | propriété |
| AST-T07 | Les éléments calculés à partir d'états construits depuis des éléments connus redonnent ces éléments, cercle et plan de référence compris ; une orbite non fermée est refusée. | propriété |
| AST-T08 | Le lecteur de noyau texte ignore les commentaires, garde la dernière affectation et lit les exposants `D` ; la rotation rétrograde reste négative. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| `--epoch` hors de la couverture d'un fichier | refus nommant le fichier |
| nombre d'astéroïdes différent de 210 | accepté et affiché |
| rayons ou rotation absents du noyau texte | champ omis |
| date affichée loin de l'époque | fixé par la spécification d'affichage |

## 7. Choix techniques (tranchés par Claude, signalés)

- Python, bibliothèque standard seule, dans `tools/astro/` ; tests dans `tests/tools/`, lancés par `tools/verifier.sh`. Aucune bibliothèque SPICE : un lecteur du seul type de segment présent.
- Calculs flottants hors du noyau : l'exigence de déterminisme du noyau ne s'applique pas.
- Rayons exportés tels que publiés : aucun rayon moyen calculé pour les planètes et satellites.
- `data/astronomy/` ajouté à `.gitignore`.
- Glossaire, avant le code : corps céleste, éléments orbitaux, époque, export de la carte.

## 8. Sources

[@naifgenerickernels], [@jplsbdbqueryapi], [@jplastropar]. Toutes au statut a-verifier.
