# Composant : catalogue du monde (faits de définition)

- Statut : proposée, à valider par JF
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 (points 2 à 4) ; `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (proposée)

## 1. Objet

Le catalogue est l'ensemble des définitions dont les faits de création ont besoin : types de vaisseau, modèles de robot, catégories d'entrée, types affirmables, types d'interface, motifs de création. Aucune n'est codée en dur dans le Rust. Chacune entre dans le journal par un **fait de définition** ; les fichiers de `data/catalogue/` sont des descriptions pour l'humain que le chargeur traduit. Le noyau ne lit jamais de fichier.

Cette spécification ne contient aucun code et ne modifie pas le noyau. Les registres actuels (`registry.rs`, `protocol.rs`, `kernel.rs`) sont inchangés ; leur migration est une étape ultérieure.

## 2. Vue 7 proposée du MCD

Proposition, non appliquée : [specs/noyau/mcd-propositions/7-catalogue.mcd](mcd-propositions/7-catalogue.mcd) et son diagramme [7-catalogue.svg](mcd-propositions/7-catalogue.svg). Elle est hors de `specs/noyau/mcd/`, donc hors du MLD versionné, jusqu'à l'accord de JF. Fusionnée en essai avec les vues 1 à 5, elle donne un MLD sans conflit.

| Entité | Rôle | Liens |
| --- | --- | --- |
| TYPE_DE_VAISSEAU | type de vaisseau, avec `désignation` (clé de libellé, A12) | compose des gabarits de systèmes |
| GABARIT_DE_SYSTÈME | catégorie de système | compose des gabarits de composants |
| GABARIT_DE_COMPOSANT | `libellé`, `état initial` | |
| CATÉGORIE_D_ENTRÉE | catégorie du journal (navigation, avarie, cargaison, quart) | |
| TYPE_AFFIRMABLE | type de fait qu'une entrée peut affirmer | affirmable dans 0N catégories |
| PARAMÈTRE_AFFIRMABLE | `nom`, `nature` (identifiant d'entité ou texte) | décrit un type affirmable |
| TYPE_D_INTERFACE | porte, terminal, vaisseau | |
| MOTIF_DE_CRÉATION | motif porté par `reason` | |
| MODÈLE_DE_ROBOT | `nom de modèle` (inventé, voir §4) | porte des règles de consignation |
| RÈGLE_DE_CONSIGNATION | type de fait, identifiant de message | classe en une catégorie ; ses paramètres de message sont `PARAMÈTRE_DE_MESSAGE` (`nom`, `source`) |

Compléments aux vues validées (non appliqués) : PERSONNAGE.`nom` ; chaque ROBOT a exactement un modèle (lien ÊTRE_DU_MODÈLE, 11) ; INTERFACE.`type` devient un lien vers TYPE_D_INTERFACE ; VAISSEAU.`type` reste ÊTRE_DE_TYPE vers TYPE_DE_VAISSEAU. Le dernier point règle l'écart du tableau des impacts (protocole unique pour tous les robots) : le protocole est propre au modèle.

Choix de notation à signaler : un attribut `désignation` a été ajouté aux entités qui sinon se réduiraient à leur identifiant, car Mocodo n'en fait alors aucune table (pas de clé étrangère vers elles).

## 3. Faits de définition

Noms, charges utiles esquissées, cycle de vie (`defined` puis `updated`) : décision proposée citée en tête, section « Faits de définition proposés ». Genre `world`, émetteur `world-engine`, motif porté par `reason`.

| Définition | Fait | Mise à jour |
| --- | --- | --- |
| type de vaisseau | `vessel.type.defined` | `vessel.type.updated` |
| modèle de robot et protocole | `robot.model.defined` | `robot.model.updated`, `robot.model.assigned` (un robot change de modèle) |
| catégorie d'entrée et types affirmables | `logbook.entry_category.defined` | `logbook.entry_category.updated` |
| type d'interface | `interface.type.defined` | (aucune) |
| motif de création | `world.creation_reason.defined` | (aucune) |

Évolution : un nouveau modèle de robot est un fait `robot.model.defined` daté ; la mise à jour d'un robot existant est un `robot.model.assigned` daté. Le journal rejoué redonne le catalogue à chaque tick.

## 4. Valeurs de départ

Provisoires, marquées **[fiction R5]** : elles reprennent la recette actuelle de `registry.rs` (`light_freighter`, 10 systèmes, 12 composants ; catégories navigation, avarie, cargaison, quart ; protocole `vessel.departure.occurred` → navigation, message `decollage`, paramètres `base` et `tick`) et ne se lisent pas comme règle de jeu (`docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`, R5).

- **Modèle de robot** : « Valdrik M1 » **[inventé, aucun nom existant ; à remplacer par JF]**. Son protocole est celui ci-dessus.
- Le détail ligne à ligne (systèmes, composants, états initiaux) sera lu dans `data/catalogue/` ; il n'est pas recopié ici (un fait à un seul endroit).

## 5. Ordre de chargement et garde

1. Faits de définition (le motif `bootstrap` d'abord), dans l'ordre : motifs, types d'interface, catégories et types affirmables, types de vaisseau, modèles de robot.
2. Faits de création (`specs/noyau/monde-de-reference.md`).

Un fait de création qui cite une définition absente est rejeté. Le test de garde interdit les identifiants de catalogue littéraux dans `crates/kernel/src`, hors tests.

## 6. Tests prévus

| # | Test | Attendu |
| --- | --- | --- |
| C1 | Rejeu du seul journal | le catalogue reconstruit est identique, sans fichier |
| C2 | `defined` deux fois pour un même identifiant | refusé |
| C3 | `updated` sans définition préalable | refusé |
| C4 | Création citant un type de vaisseau non défini | refusée |
| C5 | Mise à jour d'un modèle | les faits antérieurs restent valides à leur tick (question D1 de la décision) |
| C6 | Garde : littéral de catalogue dans `crates/kernel/src` | le test échoue |
| C7 | Fichier de catalogue → faits | même fichier, mêmes faits (reproductibilité) |

## 7. Questions ouvertes

Les questions D1 à D3 de la décision proposée. En plus :

- **K1.** Nom du modèle de robot (voir §4).
- **K2.** Faut-il garder l'esquisse de charge utile de `robot.model.defined` (protocole imbriqué) ou un fait par règle de consignation ?
