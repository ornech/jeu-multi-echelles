# Décision : aucune donnée du monde dans le Rust ; le catalogue entre par des faits de définition

- **Date** : 2026-11-22
- **Statut** : proposée
- **Concerne** : `crates/kernel/src/registry.rs` (catégories d'entrée, paramètres affirmables, motifs, types d'interface, recette de vaisseau) ; `crates/kernel/src/protocol.rs` (protocole de consignation) ; `2026-11-22-consignation-reactive-du-robot.md` ; `2026-11-22-entrees-structurees-du-journal.md` ; `2026-11-22-faits-de-creation-complets.md` ; `specs/noyau/monde-de-reference.md`
- **Origine** : décisions de JF du 2026-11-22 (spécification du monde de référence, points 2 et 3)
- **Portée** : aucune décision acceptée n'est modifiée. La présente décision précise où vivent les registres que ces décisions disent « en données » : elles n'en fixaient pas le lieu. Aucun code n'est écrit ici.

## Décision

1. **Principe.** Aucune donnée du monde n'est codée en dur dans le Rust. Sont des données du monde : les types de vaisseau et leurs gabarits de systèmes et de composants ; les modèles de robot et leur protocole de consignation ; les catégories d'entrée du journal et les types affirmables avec leurs paramètres ; les types d'interface ; les motifs de création. Le Rust ne contient que de la logique. Un test le garde (voir « Garde »).
2. **Transmission : le journal se suffit à lui-même (option B).** Chaque définition du catalogue est un **fait de définition** inscrit dans le journal de faits. Le validateur lit le catalogue dans l'état reconstruit depuis le journal, jamais dans un fichier ni dans une constante. Le rejeu du journal seul redonne donc le catalogue et le monde.
3. **Évolution du catalogue.** Un nouveau modèle de robot, la mise à jour d'un modèle, un nouveau type de vaisseau sont des faits datés. Un fait de définition n'est jamais modifié (règle du noyau) ; une mise à jour est un nouveau fait, qui remplace la définition à partir de son tick. Les faits déjà inscrits restent valides au regard de la définition en vigueur à leur tick.
4. **Fichiers de catalogue.** Ils sont des descriptions pour l'humain (`data/catalogue/`, un fichier par table de la vue 7). Le chargeur (`crates/world`) les traduit en faits de définition, puis les données du monde de référence en faits de création. Le noyau ne lit jamais de fichier.
5. **Ordre de chargement.** Faits de définition (catalogue), puis faits de création. Un fait de création qui cite une définition absente est rejeté.
6. **Genre et émetteur.** Comme les faits de création : genre `world`, émis par le moteur du monde, champ `reason` (motif du registre). Le motif `reference_world` est lui-même défini par un fait de définition ; l'amorçage est la seule exception : les faits `world.creation_reason.defined` se valident sans motif préalable, et portent le motif `bootstrap`.
7. **Ce qui reste hors du catalogue.** Les schémas de faits (`schemas/facts/`) sont le contrat du format des faits, pas une donnée du monde : ils restent des fichiers versionnés. Un type affirmable ou consigné désigne un schéma existant ; le validateur le vérifie à la définition.

## Faits de définition proposés

Noms provisoires, figés au codage. Convention `domaine.objet.verbe_au_passé`. Les charges utiles ci-dessous sont des esquisses ; le détail vient avec le module concerné, juste à temps.

| Fait | Définit | Charge utile (esquisse) |
| --- | --- | --- |
| `vessel.type.defined` | un type de vaisseau | `vessel_type`, `designation` (clé de libellé), `systems` : liste de `{category, components : liste de {label, initial_state}}` |
| `robot.model.defined` | un modèle de robot et son protocole de consignation | `robot_model`, `model_name` (clé de libellé), `protocol` : liste de `{fact_type, category, message_id, params : liste de {name, source}}` |
| `logbook.entry_category.defined` | une catégorie d'entrée et ses types affirmables | `category`, `designation`, `claimable` : liste de `{fact_type, params : liste de {name, kind}}` |
| `interface.type.defined` | un type d'interface | `interface_type`, `designation` |
| `world.creation_reason.defined` | un motif de création | `reason`, `designation` |
| `vessel.type.updated` | nouvelle définition d'un type de vaisseau (même charge que `vessel.type.defined`) | |
| `robot.model.updated` | nouvelle définition d'un modèle de robot (même charge) | |
| `logbook.entry_category.updated` | nouvelle définition d'une catégorie d'entrée | |

Une mise à jour d'un robot précis (changer son modèle) est un fait distinct, `robot.model.assigned` (`robot`, `robot_model`) ; la création d'un robot porte son modèle (`robot_model` dans `robot.creation.completed`, à ajouter à cette décision-là lorsque la vue 7 sera validée). Les types d'interface et les motifs, simples identifiants, n'ont pas de fait `updated` tant qu'un besoin ne l'exige pas.

**Cycle de vie.** Un fait `…defined` pour un identifiant déjà défini est rejeté (utiliser `…updated`) ; un fait `…updated` pour un identifiant jamais défini est rejeté.

## Garde

- Un test du dépôt échoue si `crates/kernel/src` contient un identifiant de catalogue du monde de référence en littéral (`light_freighter`, `navigation`, `decollage`…), hors des tests. Les tests du noyau construisent leur catalogue par des faits de définition.
- Les registres actuels (`ENTRY_CATEGORIES`, `CLAIM_PARAMS`, `VESSEL_RECIPES`, `INTERFACE_TYPES`, `CREATION_REASONS`, `DEFAULT_PROTOCOL`) disparaissent du Rust à l'implémentation ; cette décision ne les touche pas. Les scénarios Gherkin validés qui s'en servent partiront d'un catalogue défini par faits ; leur texte ne change pas (un `.feature` validé ne se modifie pas sans l'accord de JF).

## Conséquences

- L'écart du tableau des impacts de `specs/noyau/mcd-tranche-verticale.md` (protocole unique pour tous les robots) se règle : le protocole est propre au modèle, et chaque robot a exactement un modèle (vue 7 proposée).
- Le monde de référence compte deux familles de fichiers : le catalogue, puis les données de création (`specs/noyau/monde-de-reference.md`, `specs/noyau/catalogue-du-monde.md`).
- Coût : le journal grossit de quelques faits au départ ; en contrepartie, le rejeu est autonome.

## Questions ouvertes pour JF

- **D1.** Une mise à jour de définition s'applique-t-elle à partir de son tick seulement (proposé), ou rétroactivement aux entités déjà créées sur l'ancienne définition (un vaisseau existant garde-t-il ses systèmes) ? Proposé : à partir de son tick, les entités existantes ne changent que par un fait de changement.
- **D2.** Faut-il un fait par ligne de table (granularité fine : un fait par gabarit de système) ou un fait par définition complète (proposé : un fait par type, modèle ou catégorie, qui porte ses sous-lignes) ?
- **D3.** Le motif `bootstrap` (point 6) convient-il, ou le premier fait du journal doit-il être d'une autre nature ?
