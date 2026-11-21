# Décision : langage du noyau

- **Date** : 2026-11-21
- **Statut** : proposée
- **Concerne** : `docs/architecture.md` §4 (noyau décrit comme C#/.NET) ; `docs/feuille-de-route.md` (première décision de la phase 1) ; `CLAUDE.md` (conventions C#) ; `docs/decisions/2026-11-20-langue-et-conventions.md`
- **Origine** : décision de JF du 2026-11-21

## Contexte

Le choix de C#/.NET pour le noyau, inscrit dans l'architecture, n'a jamais été validé par JF. Une comparaison a été faite entre C#, Rust et Go. JF retient Rust.

## Critère de choix (de JF, tel quel)

« Un langage se choisit pour les gains réels sur la fluidité et le réalisme du rendu final, non pour la forme ; un gain marginal ne compte pas. »

## Décision proposée

Le noyau est écrit en **Rust**.

- **Portée** : le noyau (moteur du monde). Pour le reste du serveur (canal de faits, bulles, validateur, passerelle de sessions), proposition : « Rust, par simplicité d'hébergement du noyau » ; à valider par JF.
- **Le client n'est PAS décidé** : le choix du moteur reste en phase 5 (`2026-11-20-frontiere-client.md`). Le protocole et les schémas JSON isolent le client du langage du noyau. Le rendu graphique est sans lien avec le langage du noyau (logique séparée de l'affichage).

## Gains attendus (HYPOTHÈSES NON MESURÉES)

À vérifier au premier banc de performance G1 :
- régularité des temps de calcul (pas de ramasse-miettes) : hypothèse non mesurée ;
- plafond d'entités simulées par seconde : hypothèse non mesurée.

## Condition de réexamen

Si le banc G1 montre un écart négligeable, le langage reste inchangé, sauf avis de JF.

## Garde-fous proposés (à valider par JF)

Chacun est une proposition, marquée « à vérifier » :
1. Entiers seulement dans le noyau ; `u128`/`i128` natifs pour le produit exact de CO-I7 : à vérifier.
2. Vérification des dépassements activée dans tous les profils de compilation, y compris en version optimisée : à vérifier.
3. Lint `clippy` interdisant l'arithmétique flottante dans le crate du noyau : à vérifier.
4. Aucun `HashMap` / `HashSet` dans le noyau (ordre d'itération non déterministe) ; structures ordonnées : à vérifier.
5. `unsafe` interdit dans le noyau : à vérifier.
6. Chaîne d'outils fixée par fichier (`rust-toolchain.toml`) et `Cargo.lock` versionné : à vérifier.
7. Test d'exécution sur au moins deux systèmes d'exploitation : à vérifier.
8. Premier banc de performance G1 tôt en phase 1.

## À reporter après acceptation

Aucune de ces lignes n'est modifiée avant acceptation.

- `CLAUDE.md:48` : « C# : conventions de nommage .NET standard. »
- `docs/decisions/2026-11-20-langue-et-conventions.md:21` : convention C#, `.editorconfig` et `dotnet format` (décision acceptée : à traiter par `/changer-decision`, sans réécriture).
- `docs/architecture.md:72` (schéma : « noyau C# »), `:88` (« bibliothèque C#/.NET »), `:315` (« chaînes C# pour gettext »).
- `docs/feuille-de-route.md:114` : ligne de la décision de langage, à cocher à l'acceptation.
- `specs/` : aucune mention de .NET ou C#.
- Passages supposant un client Godot 4 (.NET) / C# ou un noyau C#, **à réexaminer en phase 5** (sans trancher sur le client ; aucune décision existante n'est modifiée) :
  - `docs/decisions/2026-11-20-frontiere-client.md:24` (candidat Godot 4 .NET), `:26` (Unreal écarté, « pas de C# »), `:30` (export navigateur d'un projet C#), `:31` (prototypes Godot), `:35` (dossier `locale/` du client retenu).
  - `docs/decisions/2026-11-20-internationalisation.md:5` (« client Godot »), `:16` (dossier `locale/` du projet Godot), `:27` (extraction des chaînes C#), `:37` (référence Godot).
  - `docs/architecture.md` §4 : `:90` (client : Godot 4 .NET ou client web) ; §15 : `:315` (extraction des chaînes C#), `:316` (moteur du client Godot 4 .NET) ; §11 : `:202` (gettext, `locale/` du client retenu, sans conflit).
  - `docs/sources.bib:1238-1243` (entrée `godot2025webdotnet`, « à revoir avant la phase 5 »).
- Glossaire : ajouter les termes nécessaires avant usage dans le code.
