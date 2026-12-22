# Composant : catalogue du monde (faits de définition)

- Statut : corrigée selon les décisions de JF du 2026-11-22, à valider par JF
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 (points 2 à 4, puis vue 7 et catalogue) ; `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (acceptée)

## 1. Objet

Le catalogue est l'ensemble des définitions dont les faits de création ont besoin : modules de vaisseau, classes de vaisseau et leurs systèmes prévus, modèles de robot et leurs versions, catégories d'entrée, types affirmables, types d'interface, motifs de création. Aucune n'est codée en dur dans le Rust. Chacune entre dans le journal par un **fait de définition** ; les fichiers de `data/catalogue/` sont des descriptions pour l'humain que le chargeur traduit. Le noyau ne lit jamais de fichier.

Cette spécification ne contient aucun code. Le noyau lit désormais son catalogue dans le journal (`crates/kernel/src/catalog.rs`) ; les registres de données de `registry.rs`, `protocol.rs` et `kernel.rs` n'existent plus. Le catalogue de test est `crates/kernel/tests/data/catalogue-test.json`.

## 2. Vue 7 du MCD

La vue est dans [specs/noyau/mcd/7-catalogue.mcd](mcd/7-catalogue.mcd) (source unique ; le MLD généré est dans `specs/noyau/mld/`). Rôle des entités :

| Entité | Rôle | Liens |
| --- | --- | --- |
| MODULE_DE_VAISSEAU | `désignation` (clé de libellé, A12), `catégorie de système`, `état initial` ; partagé entre classes de vaisseau | emporté par 0N systèmes prévus (avec `quantité`) ; installé comme 0N composants |
| CLASSE_DE_VAISSEAU | `désignation` | prévoit 1N systèmes prévus |
| SYSTÈME_PRÉVU | `catégorie de système` ; une ligne de la définition d'une classe | emporte 0N modules de vaisseau ; concrétisé par 0N systèmes réels |
| CATÉGORIE_D_ENTRÉE | catégorie du journal (navigation, avarie, cargaison, quart) | |
| TYPE_AFFIRMABLE | type de fait qu'une entrée peut affirmer | affirmable dans 0N catégories |
| PARAMÈTRE_AFFIRMABLE | `nom`, `nature` (identifiant d'entité ou texte) | décrit un type affirmable |
| TYPE_D_INTERFACE | porte, terminal, vaisseau | type de 0N interfaces |
| MOTIF_DE_CRÉATION | motif porté par `reason` ; `admis en genèse` (0 ou 1) : le motif peut accompagner un fait de création soumis par `from_genesis` | |
| MODÈLE_DE_ROBOT | `désignation` | a 1N versions |
| VERSION_DE_MODÈLE_DE_ROBOT | `numéro de version` | porte 0N règles de consignation ; installée sur 0N robots |
| RÈGLE_DE_CONSIGNATION | type de fait, identifiant de message | appartient à une version ; classe en une catégorie ; ses paramètres de message sont `PARAMÈTRE_DE_MESSAGE` (`nom`, `source`) |

Liens avec le monde réel, tous dans la vue 7 (la vue 2b n'est pas modifiée, Mocodo permet les compléments) : chaque COMPOSANT garde son module de vaisseau ; chaque SYSTÈME garde le système prévu qu'il concrétise ; chaque INTERFACE a un type ; chaque ROBOT a exactement une version installée, avec le tick de l'installation (INSTALLER_VERSION). PERSONNAGE reçoit `nom` (vue 1).

Contrainte non dessinée : la catégorie d'un module de vaisseau égale celle du système prévu qui l'emporte (test à écrire avec le module). La catégorie d'un système réel se lit par son système prévu (`SYSTÈME.catégorie` retiré, accord de JF).

## 3. Règle de mise à jour

Une nouvelle définition (nouvelle version de robot, classe de vaisseau ou module de vaisseau modifié) ne s'applique qu'aux créations postérieures à son tick. Les objets existants ne changent que par un fait explicite : installation d'une version sur un robot, remplacement d'un composant. Les classes de vaisseau n'ont pas de version : une mise à jour est un nouveau fait `updated`.

## 4. Faits de définition

Noms, charges utiles esquissées et cycle de vie : décision citée en tête, section « Faits de définition ». Genre `world`, émetteur `world-engine`, motif porté par `reason`. Un fait par définition complète.

| Définition | Fait | Mise à jour |
| --- | --- | --- |
| module de vaisseau | `vessel.module.defined` | `vessel.module.updated` |
| classe de vaisseau avec tous ses systèmes prévus | `vessel.class.defined` | `vessel.class.updated` |
| modèle de robot | `robot.model.defined` | (aucune) |
| version de modèle de robot avec tout son protocole | `robot.model_version.defined` | nouvelle version, jamais `updated` |
| installation d'une version sur un robot | `robot.model_version.installed` | (acte daté) |
| catégorie d'entrée et types affirmables | `logbook.entry_category.defined` | `logbook.entry_category.updated` |
| type d'interface | `interface.type.defined` | (aucune) |
| motif de création | `world.creation_reason.defined` | (aucune) |

Le journal rejoué redonne le catalogue à chaque tick.

## 5. Valeurs de départ

Provisoires, marquées **[fiction R5]** : elles reprennent la recette qu'avait `registry.rs` avant la migration (`light_freighter`, 10 systèmes, 12 composants ; catégories navigation, avarie, cargaison, quart ; protocole `vessel.departure.occurred` → navigation, message `decollage`, paramètres `base` et `tick`) et ne se lisent pas comme règle de jeu (`docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`, R5).

- **Modèle de robot** : « Valdrik M1 » **[inventé, aucun nom existant ; à remplacer par JF]**, version 1, avec le protocole ci-dessus.
- Le détail ligne à ligne (systèmes prévus, modules de vaisseau, états initiaux) sera lu dans `data/catalogue/` ; il n'est pas recopié ici (un fait à un seul endroit). Les modules et les classes de vaisseau y sont décrits chacun dans une fiche (`specs/noyau/fiches-de-catalogue.md`).

## 6. Ordre de chargement et garde

1. Faits de définition (le motif `bootstrap` d'abord), dans l'ordre : motifs, types d'interface, catégories et types affirmables, propriétés, modules, systèmes embarqués, classes de vaisseau et leurs valeurs, préréglages, modèles de robot, versions de robot.
2. Faits de création (`specs/noyau/monde-de-reference.md`).

Un fait de création qui cite une définition absente est rejeté. `from_genesis` refuse aussi un fait de création dont le motif n'est pas marqué `admis en genèse` dans son fait de définition (`GenesisError::ReasonNotAdmitted`) : `fresh_start` n'est jamais admis, `bootstrap` ne sert qu'aux définitions. La liste des motifs admis est une donnée (`data/catalogue/motif_de_creation.json`), jamais du code. Les fonctions d'écriture `record_creation` et `record_definition` ne sont pas publiques ; un test de garde (`crates/kernel/tests/write_guard.rs`) limite les écritures publiques aux entrées définies dans `marche-au-lancement.md`, section 3.5. Le test de garde interdit les identifiants de catalogue littéraux dans `crates/kernel/src`, hors tests. Les noms de champs du protocole qui coïncident avec un identifiant du catalogue sont des constantes de champ vérifiables contre les schémas de faits.

## 7. Tests prévus

| # | Test | Attendu |
| --- | --- | --- |
| C1 | Rejeu du seul journal | le catalogue reconstruit est identique, sans fichier |
| C2 | `defined` deux fois pour un même identifiant | refusé |
| C3 | `updated` sans définition préalable | refusé |
| C4 | Création citant une classe de vaisseau non définie | refusée |
| C5 | Mise à jour d'une classe ou d'un module | les objets déjà créés ne changent pas ; les créations postérieures au tick suivent la nouvelle définition |
| C6 | Garde : littéral de catalogue dans `crates/kernel/src` | le test échoue |
| C7 | Fichier de catalogue → faits | même fichier, mêmes faits (reproductibilité) |
| C8 | Nouvelle version de robot | les robots existants gardent leur version installée jusqu'à `robot.model_version.installed` |
| C9 | Robot sans version installée, ou avec deux | refusé |
| C10 | Module de vaisseau dont la catégorie diffère de celle du système prévu | refusé |

## 8. Questions

Résolues : D1 (à partir du tick), D2 (un fait par définition complète), K1 (nom du modèle de robot : reste provisoire, voir §5), K2 (un fait par version avec tout son protocole), D3 (le motif `bootstrap` est l'unique exception logique ; le test de garde l'autorise, et lui seul).
