<!-- PROVISIONAL(toy-world): liste de ce qui doit disparaître ; sortie : porte G1 franchie (spécification : specs/noyau/monde-jouet.md, section 8) -->
# Monde jouet : ce qui est provisoire

Tout ce crate est provisoire. Il n'a aucune règle de jeu et aucune donnée sourcée.

## À supprimer à la sortie

| Élément | Où | Sortie |
| --- | --- | --- |
| Ce crate | `crates/toy-world/` | porte G1 franchie, puis remplacement par le premier monde réel (étape 16) ou suppression |
| Schémas des faits `toy.*` | `schemas/toy/` | avec le crate (sort à confirmer par JF, spécification section 10) |
| Paramètres de test | `tests/toy-world/` | avec le crate |
| Spécification | `specs/noyau/monde-jouet.md` | avec le crate |

## Limites connues (à ne pas laisser passer en phase 2)

- Journal séparé : le monde jouet a son propre `FactLog<ToyPayload>`. Il ne passe ni par `Kernel`, ni par le validateur d'intentions. Le contrôle `x-emitters` / `x-kinds` est refait dans `src/authorization.rs` à partir des schémas `schemas/toy/`. Au remplacement, ce contrôle revient au noyau.
- Le moteur fait agir les détenteurs directement (fonction `Region::act`), sans intention (décision D2 de la spécification). Au remplacement, des intentions validées.
- Tirages : le registre `DrawType` du noyau ne contient que `OrderTick` et `Breakdown`. Le monde jouet utilise `Breakdown` pour tous ses tirages d'action, distingués par l'indice (constantes `DRAW_*` de `src/engine.rs`). Au remplacement, des types de tirage déclarés dans le noyau.
- Pas d'échange entre régions (décision D3).
- Conservation : bilan par unité seulement ; provenance et obligations exclues (décision D4, étape 12).

## Ce qui est durable et vit dans `kernel`

`FactLog` générique, instantanés, rejeu, `region.checkpointed`, `Ledger`. Le monde jouet les appelle sans les contenir.
