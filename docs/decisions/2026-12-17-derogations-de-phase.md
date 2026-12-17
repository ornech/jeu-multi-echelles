# Décision : les portes de phase se pilotent par une liste de dérogations

- **Date** : 2026-12-17
- **Statut** : acceptée par JF le 2026-12-17
- **Modifie** : à l'acceptation : `CLAUDE.md` (section « Statut »), `docs/feuille-de-route.md`
- **Concerne** : `2026-11-26-carte-3d-et-priorites.md`, `2026-12-14-derogation-outil-plans-des-lieux.md`, `2026-12-14-derogation-visite-d-un-port.md`, `2026-12-16-exception-cabine-privee.md`
- **Origine** : demande de JF du 2026-12-17 : les règles de blocage par phase le gênent dans la conduite du projet

## 1. Problème

« Ne jamais commencer une phase avant que la porte précédente soit franchie » est écrit comme un interdit. En pratique il est levé à chaque jalon : audit du travail hors ordre (2026-11-23), client Godot, carte du système, outil des plans des lieux, visite d'un port, cabine privée, phase 3 suspendue pour le jalon Commerce. Chaque dérogation coûte une décision et un audit, et l'interdit laisse croire que le périmètre est tenu alors qu'il ne l'est plus que par ces décisions.

## 2. Décision

**P1.** Les critères de chaque porte restent l'objectif de la phase. Ils ne sont plus un interdit de commencer la suivante.

**P2.** `docs/feuille-de-route.md` tient une liste unique des dérogations ouvertes : travail anticipé, phase de rattachement, ce qui lui manque faute de la porte, date, décision de JF qui l'autorise. La liste remplace les lignes « Travaux anticipés sous dérogation » dispersées.

**P3.** Un travail anticipé s'ajoute à la liste par une ligne, sans décision séparée, quand JF le demande ou le valide dans la conversation. Une décision n'est requise que si le travail change une règle, une valeur du monde ou une décision acceptée.

**P4.** Les critères d'une porte ne sont jamais réduits (principe de la feuille de route : « on réduit le périmètre, jamais les critères »). C'est JF qui déclare une porte franchie.

**P5.** L'en-tête de la feuille de route ne porte qu'une ligne « Mise à jour » et une ligne « Phase en cours ».

## 3. Ce qui ne change pas

- Le gel du travail dont dépend une porte non franchie reste signalé dans la liste.
- Les décisions de dérogation déjà acceptées gardent leur force.

## 4. Piège

Sans gel, le périmètre peut dériver. La liste P2 est le seul signal : elle doit être relue à chaque fin de module.
