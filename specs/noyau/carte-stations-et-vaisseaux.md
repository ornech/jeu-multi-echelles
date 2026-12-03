# Composant : stations et vaisseaux sur la carte (outil de développement)

- Statut : validée par JF le 2026-11-28
- Date : 2026-11-28
- Porte visée : aucune (lot 2, `docs/decisions/2026-11-26-carte-3d-et-priorites.md`)
- Complète `specs/noyau/carte-affichage.md`
- Complétée par : `specs/noyau/carte-tailles-reelles.md` (export du monde version 2, tailles réelles des stations et des vaisseaux)
- Origine : demande de JF du 2026-11-28 (voir les stations et les vaisseaux)
- Remplacé en partie par : `specs/noyau/carte-monde-de-depart.md` (§2.3 : vaisseaux à quai comptés et non dessinés, sauf le vaisseau sélectionné ; liste repliée par station)

## 1. Objet

Montrer sur la carte les stations rattachées à un corps et les vaisseaux à quai, dans l'état initial du monde de référence.

Hors périmètre : vaisseaux en vol (après le code de `specs/noyau/vol-et-carburant.md`), carburant, cargaison, stocks, état courant d'un monde qui tourne.

## 2. Comportement

### 2.1 Export du monde

L'outil `tools/build_map_world.py` lit `data/monde-reference/lieu.json` et `vaisseau.json` et écrit `data/astronomy/map_world.json`, non suivi par git :

- `version_format` : 1 ;
- `stations` : identifiant, nom et corps de chaque lieu rattaché à un corps ;
- `vaisseaux` : identifiant, nom, immatriculation et station de chaque vaisseau à quai à une de ces stations.

Il refuse, sans écrire, une station sans nom ou un vaisseau sans nom.

### 2.2 Affichage

```bash
python3 tools/build_map_world.py
godot --path tools/system_map -- --export "$PWD/data/astronomy/map_export.json" --world "$PWD/data/astronomy/map_world.json"
```

Sans `--world`, la carte lit ce fichier du dépôt ; s'il est absent, elle montre les astres seuls.

| Élément | Affichage |
| --- | --- |
| station | marqueur carré et nom, décalés à côté du marqueur de son corps |
| vaisseau à quai | marqueur triangulaire et nom, sous sa station |
| liste | une ligne par station, ses vaisseaux en dessous, avant les astres ; la recherche les couvre |
| sélection | centre le corps de la station ; la fiche donne nom, corps ou station, immatriculation |
| filtre | « stations et vaisseaux », affiché à l'ouverture |

Le décalage est un réglage d'affichage, pas une position : une station est au centre de son corps (simplification `place_at_body_centre`), et la fiche le dit. Plusieurs stations d'un même corps sont empilées par identifiant.

La carte refuse le fichier du monde, avec un message nommant la cause, et garde les astres, si : il est illisible ; sa version n'est pas 1 ; une station cite un corps absent de la carte ; un vaisseau cite une station absente.

Tailles, couleurs et décalage sont dans `display_settings.json`, DÉCISION DE CONCEPTION. Les libellés sont dans le fichier `.po` de la carte.

## 3. Invariants

- `CSV-I1` La carte ne lit que les deux exports ; aucun nom ni identifiant du monde dans son code.
- `CSV-I2` Aucun fichier du monde n'est modifié.

## 4. Critères d'acceptation

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| CSV-T01 | L'export d'un monde fictif contient ses stations rattachées et leurs vaisseaux à quai, et aucun autre lieu. | exemple |
| CSV-T02 | L'outil refuse une station ou un vaisseau sans nom sans écrire de fichier. | négatif |
| CSV-T03 | Chaque cas de refus de la section 2.2 donne son message et laisse les astres. | négatif |
| CSV-T04 | La liste, la recherche, le filtre, la sélection et la fiche suivent la section 2.2. | propriété |
| CSV-T05 | Les marqueurs suivent leur corps à toute date et distance, décalés du réglage, sans se recouvrir. | propriété |

## 5. Contrôle à l'œil par JF

Sur Deimos : le Relais des Quais et l'Aube à quai.
