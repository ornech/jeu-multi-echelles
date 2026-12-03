# Règle : fatigue d'un personnage non joueur

- Statut : validée par JF le 2026-12-02, dans sa version réduite à l'éveil continu (la dette de sommeil est retirée, le sommeil remet l'éveil à zéro) ; seuil d'éveil et repère de performance repris de sources au statut a-verifier ; les valeurs de conception sont marquées provisoires
- Date : 2026-12-02
- Porte visée : G3 ; ne compte pour aucune porte tant qu'aucun cas historique n'y est rattaché
- Suppose : `docs/decisions/2026-11-20-facteurs-humains.md` (acceptée, section 1) ; modèle de jauges décrit en section « Cadre des jauges »
- Règle : `regles/fatigue.toml` (créée après validation)
- Scénarios : `crates/kernel/tests/features/fatigue.feature` (créé après validation)

## Vue d'ensemble

- Objet : la fatigue d'un personnage non joueur monte avec l'éveil continu ; le sommeil remet l'éveil à zéro.
- Entités et variables d'état : durée d'éveil continu (minutes), niveau de fatigue (entier de 0 à 1 000), dérivé de l'éveil.
- Échelles touchées : individu ; l'équipage par agrégation (quarts, relèves).
- Régime temporel : accumulation avec seuil (éveil) ; remise à zéro par le sommeil.
- Déclenchement : à chaque changement d'état de veille ou de sommeil du personnage, et à la demande quand un fait ou une règle consomme son niveau de fatigue.

## Cadre des jauges

Chose décidée avec JF le 2026-12-02 (questions fermées), sans décision de remplacement :

- Une jauge est un entier à virgule fixe stocké sous forme de faits datés, modifié seulement par des règles de jeu, jamais par un statut ni par le client.
- La fatigue est calculée à la demande à partir des heures d'éveil et de repos, sans simuler chaque minute de sommeil (A5).
- Le joueur ne voit aucune jauge : la vue ne porte que des signes de comportement (A15). Un test garantit que la vue ne contient aucune valeur de jauge.
- Le moral et la loyauté restent tels que décrits par `docs/decisions/2026-11-20-moral-loyaute-remuneration.md`. Cette règle ne les modifie pas.

## Concepts

- Ce qui émerge : une relève de quart mal organisée ou une mission sans repos produit des équipiers moins efficaces, puis plus enclins à l'erreur (conditions latentes, `reason1990human`).
- Ce que les acteurs perçoivent : des signes de fatigue (bâillements, lenteur), jamais la valeur de la jauge. Le robot personnel les interprète pour le joueur et peut se tromper.
- Part d'aléa : aucune dans cette règle.

## Détails

Tous les niveaux sont des entiers. Les durées sont en minutes du monde. Chaque quotient est arrondi vers le bas.

| Symbole | Sens | Valeur | Statut |
| --- | --- | --- | --- |
| E0 | seuil d'éveil sans effet | 950 min (15,84 h arrondies à la minute) | RÉEL, source `vandongen2003cumulative` |
| E1 | éveil auquel la fatigue vaut F1 | 1 080 min (18 h) | RÉEL (repère de 17 à 19 h), source `williamson2000moderate` |
| F1 | fatigue au repère E1 | 500 | DÉCISION DE CONCEPTION (échelle de 0 à 1 000), provisoire |

### Formule

1. Éveil continu `e` : minutes écoulées depuis la dernière fin de sommeil.
2. Fatigue : `F = 0` si `e ≤ E0`, sinon `min(1 000, F1 × (e − E0) / (E1 − E0))`.
3. Un sommeil remet `e` à zéro (JF, 2026-12-02).

### Simplifications provisoires (`@simplification`)

- **Sommeil = remise à zéro de l'éveil** (JF, 2026-12-02). Tout sommeil remet l'éveil à zéro, quelle que soit sa durée. Phénomène remplaçant : une récupération proportionnelle à la durée du sommeil.
- **Dette de sommeil absente.** Une restriction chronique sous 6 h par nuit produit un déficit comparable à 2 nuits blanches (`vandongen2003cumulative`), mais un cas d'usage court (C5, C6) n'en a pas besoin. Phénomène remplaçant : une dette cumulée, ajoutée quand un scénario l'exige.
- **Rythme circadien absent.** Le modèle à trois processus (`akerstedt1997three`, `akerstedt1995validation`) ajoute une composante circadienne dont l'amplitude n'est pas sourcée ici. Phénomène remplaçant : un terme additif de période 24 h, sans toucher aux autres termes. L'heure de bord et son respect sont déjà décidés (`docs/decisions/2026-11-20-facteurs-humains.md`, section 1).
- **Charge de travail absente** (JF, 2026-12-02). Un quart d'abordage et une veille calme fatiguent pareil. Phénomène remplaçant : un multiplicateur d'éveil selon l'activité, quand une source sera lue.

### Faits produits sur le canal

- `fatigue.level_changed` : personnage, niveau, tick. Consommé par les règles de décision et de comportement, jamais transmis au client.

## Sources

- Source principale : `vandongen2003cumulative` (résumé lu, texte intégral non ouvert).
- Repère de performance : `williamson2000moderate` (résumé et page PMC lus).
- Cadre : `borbely1982two`, `akerstedt1997three`, `icao9966` (déjà cités dans la décision acceptée).
- Fiction documentée, provisoire : non. Les simplifications ci-dessus sont marquées provisoires.
- Passage du texte au modèle : seuil et repère de performance repris tels quels ; la mise à l'échelle 0-1 000 est un choix de conception.

## Validation

- Cas historique rattaché : aucun (la règle ne compte pour aucune porte).
- Garanties attendues (tests) : fatigue nulle sous E0 ; égale à F1 à E1 ; monotone en éveil ; remise à zéro par un sommeil ; F plafonnée à 1 000 ; aucune valeur de jauge dans la vue du client.

## Décisions du joueur

- Aucune par cette règle : la fatigue de son propre personnage suit les mêmes formules, mais le repos est un ordre permanent appliqué automatiquement (`docs/decisions/2026-11-20-facteurs-humains.md`, section 2).
