# Décision : « classe de vaisseau », et un système par fonction

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29), modifiée par `2026-11-29-module-et-systeme-embarque.md`
- **Modifie** : `2026-11-29-mfd-et-installations-de-bord.md` (section 3 : « type de vaisseau » conservé) ; `2026-11-29-fiches-de-modules.md` et `2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (nom « type de vaisseau », fait `vessel.type.defined`)
- **Concerne** : `specs/noyau/fiches-de-catalogue.md` ; `2026-11-25-standardisation-des-modules.md`
- **Origine** : réponses de JF du 2026-11-29 à des questions fermées ; rédaction de Claude

## 1. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| CV1 | « Classe de vaisseau » remplace « type de vaisseau » partout : documents, données, modèle de données, code et types de faits. |
| CV2 | Chaque classe a ses propres caractéristiques, notamment ses emplacements disponibles, selon sa taille. Exemples donnés : corvette, croiseur, cargo léger, cargo lourd, dépanneur. |
| CV3 | Une classe a au plus un système par fonction (catégorie de système). |

CV2 précise IB2 et IB6 de la décision sur les MFD. Les exemples ne créent aucune classe : seul le cargo léger existe, et les valeurs de chaque classe restent à fixer, avec leur statut.

## 2. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| noms anglais | `VesselClass`, `vessel_class`, fait `vessel.class.defined` |
| données et modèle | `classe_de_vaisseau`, `CLASSE_DE_VAISSEAU`, `etre_de_classe` |
| hors du renommage | les autres « types » (d'interface, de fait, affirmable) et la classe spectrale |
| calendrier | avec le renommage de « module » (`specs/noyau/fiches-de-catalogue.md`) |

## 3. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| décisions citées en « Modifie » | nom | statut seul |
| `specs/noyau/fiches-de-catalogue.md` | fiche et renommage | amendée avec cette décision |
| code, données, schémas, MCD et MLD, outils, traductions | nom | renommés avec la spécification |
| autres spécifications | nom | à réviser avec le code |
| fichiers `.feature` | aucun n'écrit « type de vaisseau » | aucune |
| `docs/glossaire.md` | nom | lignes remplacées ; le code dit `type` jusqu'au renommage |
