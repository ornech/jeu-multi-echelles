# Décision : aucune donnée du monde dans le Rust ; le catalogue entre par des faits de définition

- **Date** : 2026-11-22
- **Statut** : acceptée (JF, 2026-11-22), modifiée par `2026-11-29-fiches-de-modules.md`, `2026-11-29-classe-de-vaisseau.md`, `2026-12-03-etat-zero-du-monde.md`
- **Concerne** : `crates/kernel/src/registry.rs` (catégories d'entrée, paramètres affirmables, motifs, types d'interface, recette de vaisseau) ; `crates/kernel/src/protocol.rs` (protocole de consignation) ; `2026-11-22-consignation-reactive-du-robot.md` ; `2026-11-22-entrees-structurees-du-journal.md` ; `2026-11-22-faits-de-creation-complets.md` ; `specs/noyau/monde-de-reference.md`
- **Origine** : décisions de JF du 2026-11-22 (spécification du monde de référence, points 2 et 3 ; vue 7 et catalogue, points 1 à 6)
- **Portée** : aucune décision acceptée n'est modifiée. La présente décision précise où vivent les registres que ces décisions disent « en données » : elles n'en fixaient pas le lieu. Aucun code n'est écrit ici.

## Décision

1. **Principe.** Aucune donnée du monde n'est codée en dur dans le Rust. Sont des données du monde : les modèles d'équipement (partagés entre types de vaisseau) ; les types de vaisseau et leurs systèmes prévus ; les modèles de robot, leurs versions et le protocole de consignation de chaque version ; les catégories d'entrée du journal et les types affirmables avec leurs paramètres ; les types d'interface ; les motifs de création. Le Rust ne contient que de la logique. Un test le garde (voir « Garde »).
2. **Transmission : le journal se suffit à lui-même (option B).** Chaque définition du catalogue est un **fait de définition** inscrit dans le journal de faits. Le validateur lit le catalogue dans l'état reconstruit depuis le journal, jamais dans un fichier ni dans une constante. Le rejeu du journal seul redonne donc le catalogue et le monde.
3. **Évolution du catalogue : à partir du tick, jamais rétroactive.** Une nouvelle définition (nouvelle version de modèle de robot, type de vaisseau modifié, modèle d'équipement modifié) est un fait daté ; un fait de définition n'est jamais modifié (règle du noyau). Elle ne s'applique qu'aux créations postérieures à son tick. Les objets existants ne changent que par un fait explicite : installation d'une version sur un robot, remplacement d'un composant. Les faits déjà inscrits restent valides au regard de la définition en vigueur à leur tick. (Question D1 tranchée.)
4. **Fichiers de catalogue.** Ils sont des descriptions pour l'humain (`data/catalogue/`, un fichier par table de la vue 7). Le chargeur (`crates/world`) les traduit en faits de définition, puis les données du monde de référence en faits de création. Le noyau ne lit jamais de fichier.
5. **Ordre de chargement.** Faits de définition (catalogue), puis faits de création. Un fait de création qui cite une définition absente est rejeté.
6. **Genre et émetteur.** Comme les faits de création : genre `world`, émis par le moteur du monde, champ `reason` (motif du registre). Le motif `reference_world` est lui-même défini par un fait de définition ; l'amorçage est la seule exception : les faits `world.creation_reason.defined` se valident sans motif préalable, et portent le motif `bootstrap`.
7. **Équipements.** Un catalogue de **modèles d'équipement** (désignation = clé de libellé, catégorie de système, état initial) est partagé entre les types de vaisseau. Un type de vaisseau liste ses **systèmes prévus** (catégorie de système) et, pour chacun, les modèles d'équipement emportés avec leur quantité. Chaque système et chaque composant réels gardent le lien vers leur modèle du catalogue (un composant démonté ou récupéré garde son modèle : compatibilité, commerce de pièces, MEL plus tard).
8. **Robots.** Un modèle de robot a des **versions** ; le protocole de consignation appartient à une version ; chaque robot porte exactement une version installée. Installer une mise à jour est un acte daté (fait d'installation), jamais un effet automatique d'une nouvelle version.
9. **Granularité : un fait par définition complète.** Un type de vaisseau avec tous ses systèmes prévus, une version de modèle de robot avec tout son protocole, une catégorie d'entrée avec ses types affirmables : un seul fait chacun, sur le principe des faits de création. (Question D2 tranchée.)
10. **Ce qui reste hors du catalogue.** Les schémas de faits (`schemas/facts/`) sont le contrat du format des faits, pas une donnée du monde : ils restent des fichiers versionnés. Un type affirmable ou consigné désigne un schéma existant ; le validateur le vérifie à la définition.

## Faits de définition

Noms provisoires, figés au codage. Convention `domaine.objet.verbe_au_passé`. Les charges utiles ci-dessous sont des esquisses ; le détail vient avec le module concerné, juste à temps. Un fait par définition complète (point 9).

| Fait | Définit | Charge utile (esquisse) |
| --- | --- | --- |
| `equipment.model.defined` | un modèle d'équipement | `equipment_model`, `designation` (clé de libellé), `system_category`, `initial_state` |
| `vessel.type.defined` | un type de vaisseau complet | `vessel_type`, `designation`, `planned_systems` : liste de `{category, equipment : liste de {equipment_model, quantity}}` |
| `robot.model.defined` | un modèle de robot | `robot_model`, `designation` |
| `robot.model_version.defined` | une version de modèle de robot et tout son protocole | `robot_model`, `model_version`, `version_number`, `protocol` : liste de `{fact_type, category, message_id, params : liste de {name, source}}` |
| `logbook.entry_category.defined` | une catégorie d'entrée et ses types affirmables | `category`, `designation`, `claimable` : liste de `{fact_type, params : liste de {name, kind}}` |
| `interface.type.defined` | un type d'interface | `interface_type`, `designation` |
| `world.creation_reason.defined` | un motif de création | `reason`, `designation` |
| `equipment.model.updated`, `vessel.type.updated`, `logbook.entry_category.updated` | nouvelle définition complète (même charge que `…defined`) ; vaut pour les créations postérieures à son tick | |

Une nouvelle version d'un modèle de robot est un nouveau fait `robot.model_version.defined` (jamais `updated` : une version est immuable). L'installation d'une version sur un robot existant est le fait **`robot.model_version.installed`** (`robot`, `model_version`), daté ; la création d'un robot porte sa version installée (`model_version` dans `robot.creation.completed`, à ajouter à cette décision-là). Les types d'interface et les motifs, simples identifiants, n'ont pas de fait `updated` tant qu'un besoin ne l'exige pas. Le composant remplacé sur un vaisseau existant relève du module des équipements (juste à temps).

**Cycle de vie.** Un fait `…defined` pour un identifiant déjà défini est rejeté (utiliser `…updated`, sauf versions) ; un fait `…updated` pour un identifiant jamais défini est rejeté ; une définition qui cite une définition absente (modèle d'équipement d'un type, modèle de robot d'une version) est rejetée.

## Garde

- Un test du dépôt échoue si `crates/kernel/src` contient un identifiant de catalogue du monde de référence en littéral (`light_freighter`, `navigation`, `decollage`…), hors des tests. Les tests du noyau construisent leur catalogue par des faits de définition.
- Les registres actuels (`ENTRY_CATEGORIES`, `CLAIM_PARAMS`, `VESSEL_RECIPES`, `INTERFACE_TYPES`, `CREATION_REASONS`, `DEFAULT_PROTOCOL`) disparaissent du Rust à l'implémentation ; cette décision ne les touche pas. Les scénarios Gherkin validés qui s'en servent partiront d'un catalogue défini par faits ; leur texte ne change pas (un `.feature` validé ne se modifie pas sans l'accord de JF).

## Conséquences

- L'écart du tableau des impacts de `specs/noyau/mcd-tranche-verticale.md` (protocole unique pour tous les robots) se règle : le protocole est propre à une version de modèle, et chaque robot a exactement une version installée (vue 7).
- Le monde de référence compte deux familles de fichiers : le catalogue, puis les données de création (`specs/noyau/monde-de-reference.md`, `specs/noyau/catalogue-du-monde.md`).
- Coût : le journal grossit de quelques faits au départ ; en contrepartie, le rejeu est autonome.

## Questions

- **D1.** Tranchée (point 3) : à partir du tick, jamais rétroactive.
- **D2.** Tranchée (point 9) : un fait par définition complète.
- **D3.** Tranchée (JF, 2026-11-22) : le motif `bootstrap` est l'unique exception logique au principe (il faut un motif avant qu'aucun motif n'existe). Le test de garde l'autorise explicitement, et lui seul.

## Mises à jour du 2026-11-22 (JF)

- Les faits `equipment.model.defined` et `robot.model_version.defined`, ajoutés à l'implémentation de l'étape A, sont acceptés ; `robot.model_version.installed` aussi.
- `model_version` dans `robot.creation.completed` : voir `2026-11-22-version-installee-a-la-creation-du-robot.md`.
- Chemin de production du chargeur : le noyau n'accepte les faits de définition et de création que par un point d'entrée étroit d'amorçage (journal vide, motifs d'amorçage prévus) ; `record_world_fact` reste réservé aux tests.
