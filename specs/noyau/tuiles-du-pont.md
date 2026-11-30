# Composant : tuiles du pont (assemblage hors noyau)

- Statut : validée par Claude sur délégation de JF le 2026-11-30 ; trois propositions soumises à JF le même jour, choix « Salles » retenu ; tailles de tuiles validées par JF le 2026-11-30
- Date : 2026-11-30
- Porte visée : hors porte G2, outillage des données du plan (aucune vue, aucun fait)
- Décisions servies : `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` (IJ4 : le plan est une donnée de la fiche de classe ; IJ5 : le remplissage est calculé hors du client)
- Suppose : `specs/noyau/classes-et-prereglages.md` (section 3.4, plan du pont), `specs/noyau/interieur-du-vaisseau.md` (le plan reçu, le client ne compose rien)

## 1. Objet

Un outil hors du noyau, `tools/build_deck_plan.py`, compose le **plan du pont** d'une classe de vaisseau en assemblant des **tuiles de pont**, puis l'écrit dans la fiche de classe ou le montre sur la sortie standard. Le noyau, la vue du vaisseau et le panneau ne changent pas : IJ4 reste vraie, le plan reste une donnée de la fiche, identique pour tous les vaisseaux d'une classe.

Les tuiles ne sont pas des données du monde : le noyau ne les lit jamais. Le plan produit, lui, est une valeur de catalogue de la classe, au statut de la fiche.

Inspiration : *Starship Geomorphs 2.0* (Robert Pearce, CC BY-NC 4.0) et `geomorph-shipyard` (Ivan Sanchez, GPLv3). Aucun fichier, aucune image et aucun code de ces sources n'est repris ; seule la grammaire d'assemblage sert de référence. Les valeurs de cet outil sont des DÉCISIONS DE CONCEPTION non sourcées.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| le plan est une donnée de la fiche de classe, identique pour une classe (IJ4) | `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` |
| le plan respecte la forme du §3.4 (cadre, une passerelle, couloirs, une salle par catégorie vraie, autant de places que `places_de_module`, portes sur cloisons communes, chaque pièce desservie) | `specs/noyau/classes-et-prereglages.md`, section 3.4 |
| aucune donnée du monde codée en dur | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| le noyau reste déterministe ; l'outil n'a aucun hasard | `CLAUDE.md` |

## 3. Données et outil

### 3.1 Catalogue des tuiles

`tools/deck_tiles.json`, hors du noyau :

```json
{
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "provisoire": "fixed_tile_sizes",
  "remplace_par": "des empreintes dérivées des modules et systèmes de la classe",
  "tuiles": {
    "bridge":      { "largeur": 6, "hauteur": 6, "porte": { "decalage": 2, "largeur": 2 } },
    "quarters":    { "largeur": 8, "hauteur": 4, "porte": { "decalage": 2, "largeur": 2 } },
    "mess":        { "largeur": 8, "hauteur": 4, "porte": { "decalage": 2, "largeur": 2 } },
    "system_room": { "largeur": 6, "hauteur": 4, "porte": { "decalage": 2, "largeur": 2 } },
    "module_bay":  { "largeur": 7, "hauteur": 8 }
  }
}
```

- `statut` est obligatoire et non vide ; `source` est facultative.
- `largeur`, `hauteur`, `decalage`, `largeur` d'une porte sont des entiers strictement positifs ; la porte tient dans le bord qu'elle perce.
- `porte` est facultative : une tuile sans porte (la place de module) reçoit ses portes de l'agencement (section 3.3).
- Une tuile manquante pour un genre employé est un refus.
- Tailles figées par JF le 2026-11-30 : elles sont la référence des prochaines classes ; seul leur remplacement (empreintes dérivées des modules et systèmes) les changera.

### 3.2 Entrées, sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | `--sheet` | chemin d'une fiche de classe (JSON : `dimensions_m`, `categories`, `places_de_module`) |
| entrée | `--tiles` | catalogue des tuiles (défaut : `tools/deck_tiles.json`) |
| entrée | `--write` | remplace le champ `plan` de la fiche ; sans cette option, le plan va sur la sortie standard et rien n'est écrit |
| sortie | plan | `{"pieces": [...], "portes": [...]}` conforme au §3.4 |
| sortie | refus | un message nommant la cause, rien d'écrit, code de retour 1 |

### 3.3 Règles d'assemblage

Coordonnées en mètres entiers, origine au coin avant-bâbord, `x` vers l'arrière, `y` vers tribord, comme le §3.4. Aucun hasard : mêmes entrées, même plan.

1. **Cadre** : `longueur × largeur` de la classe. Le couloir occupe `y` de 6 à 12 sur 6 m de haut ; les salles 4 m de part et d'autre ; il faut donc `largeur ≥ 18`. Le bord tribord au-delà de 18 m reste vide de pièces.
2. **Passerelle** : tuile `bridge` à `x = 2`, à l'avant, alignée sur le couloir (`y = 6`), porte à l'arrière.
3. **Couloir** : une seule pièce, de `x = 8` à `x_b` = `longueur − 7 × colonnes_de_places`, hauteur 6.
4. **Quartiers et carré** : à `x = 8`, quartiers sur le rang tribord (`y = 12`), carré sur le rang bâbord (`y = 2`).
5. **Salles de système** : les catégories vraies, dans l'ordre où la fiche les écrit ; les `⌈C/2⌉` premières sur le rang tribord, les suivantes sur le rang bâbord, une colonne de 6 m par paire à partir de `x = 16` ; l'identifiant de la pièce est celui de la catégorie.
6. **Places de module** : `⌈N/2⌉` colonnes de 7 m après le couloir, deux rangs (`y = 1` et `y = 10`), identifiants `bay_1` à `bay_N` par colonne puis par rang.
7. **Longueur minimale** : `16 + 6 × ⌈C/2⌉ + 7 × ⌈N/2⌉`. Un cadre plus court est un refus ; un cadre plus long allonge le couloir.
8. **Portes** : chaque salle de la tuile porte sa porte déclarée sur le bord qui regarde le couloir (`decalage` depuis l'extrémité avant du bord) ; une salle du rang bâbord est le miroir de la tuile, le décalage restant mesuré vers l'arrière. La passerelle perce l'arrière. Une place de module reçoit sa porte vers le couloir (première colonne) ou vers la colonne précédente, au milieu du recouvrement des deux pièces ; le rang tribord se relie de même à la colonne suivante. Une porte qui ne rencontre aucune pièce n'est pas créée.
9. **Ordre** : pièces puis portes, dans l'ordre des règles ci-dessus ; les identifiants sont uniques.

### 3.4 Refus

| Motif | Cas |
| --- | --- |
| fiche inutilisable | dimensions absentes ou non entières positives, `categories` qui n'est pas un objet de booléens, `places_de_module` négatif ou non entier |
| cadre trop étroit | `largeur < 18` |
| cadre trop court | `longueur < 16 + 6 × ⌈C/2⌉ + 7 × ⌈N/2⌉` |
| catalogue inutilisable | statut absent, tuile employée absente, dimension ou porte qui n'est pas un entier strictement positif, porte hors de son bord |
| plan invalide | le plan composé ne passe pas les contrôles du §3.4 (l'outil refuse alors son propre résultat) |

## 4. Invariants

- `TD-I1` L'outil n'écrit que le champ `plan` de la fiche, et seulement avec `--write`.
- `TD-I2` Aucun hasard, aucune horloge : mêmes entrées, mêmes sorties, octet pour octet.
- `TD-I3` Le plan produit passe les contrôles du §3.4 : cadre, une seule passerelle, au moins un couloir, une salle par catégorie vraie, autant de places que `places_de_module`, pas de chevauchement, chaque pièce desservie, chaque porte sur une cloison commune.
- `TD-I4` Aucune valeur du monde n'est écrite dans le code : tailles et portes viennent du catalogue des tuiles, le cadre et les catégories de la fiche.
- `TD-I5` Le noyau ne lit ni le catalogue des tuiles ni l'outil.

## 5. Critères d'acceptation

Tests Python dans `tests/tools/test_build_deck_plan.py`, lancés par `tools/verifier.sh`.

| Id | Test (une phrase) | Nature |
| --- | --- | --- |
| TD-T01 | Pour les contraintes du cargo léger (60 × 18 m, dix catégories dans l'ordre de la fiche, quatre places), l'outil produit les dix-huit pièces et les dix-sept portes du plan de référence. | exemple |
| TD-T02 | Le plan produit passe les contrôles du §3.4 : cadre, genres, catégories, places, chevauchements, portes sur cloison commune, chaque pièce desservie. | propriété |
| TD-T03 | Deux exécutions sur la même fiche donnent deux plans identiques. | propriété |
| TD-T04 | Une fiche dont le cadre est trop étroit ou trop court, ou dont les champs sont inutilisables, est refusée avec la cause, sans rien écrire. | négatif |
| TD-T05 | Un catalogue sans statut, une tuile employée absente ou une porte hors de son bord sont refusés avec la cause. | négatif |
| TD-T06 | `--write` remplace le plan et laisse tous les autres champs de la fiche intacts. | propriété |
| TD-T07 | Une petite classe (une catégorie, une place, 30 × 18 m) donne un plan valide de six pièces et cinq portes. | exemple |
| TD-T08 | Le couloir est une seule pièce, même quand il s'allonge. | propriété |

## 6. Contrôle à l'œil par JF

Lancer l'outil sur la fiche du cargo léger sans `--write` :

```bash
python3 tools/build_deck_plan.py --sheet data/catalogue/vaisseaux/light_freighter.json
```

Le plan affiché doit avoir les mêmes pièces, les mêmes rectangles et les mêmes paires de portes que le plan actuel de la fiche. Aucune écriture n'a lieu sans `--write`.

## 7. Hors périmètre

Les ponts multiples (le cadre est un seul pont, comme le §3.4) ; les autres classes et leur fiche ; la forme de coque non rectangulaire ; l'assemblage aléatoire ou par décor de cinéma ; le dessin du plan et la marche du personnage (`specs/noyau/interieur-du-vaisseau.md`) ; toute action de jeu.
