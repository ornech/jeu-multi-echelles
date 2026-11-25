# Composant du noyau : monde jouet
<!-- PROVISIONAL(toy-world): spécification du monde jouet ; sortie : porte G1 franchie (section 8) -->

- Statut : validée par JF le 2026-11-23
- Date : 2026-11-23
- Porte visée : G1

## 1. Objet

Fournir le plus petit monde qui exerce de bout en bout le hasard à compteur, le temps logique, le journal chaîné, les instantanés, le rejeu et la conservation, afin de prouver les quatre tests reportés (HC-T09, TL-T09, JI-T04, CO-T13) et de servir de base au banc d'essai G1 (étape 15). C'est une fixture technique : elle ne contient aucune règle de jeu, aucune donnée sourcée et rien de ce qui relève de `regles/`. Ses comportements sont arbitraires et le disent.

Choix de JF du 2026-11-23 : économie minimale (détenteurs, soldes entiers, transferts, créations et destructions nommées, tirages par entité) ; taille petite et paramétrable ; état en mémoire, sérialisé en JSON canonique, sans SGBD (la persistance reste différée).

Hors périmètre, à cause du gel des décisions du 2026-11-23 : graines, statuts d'organisations, planètes, positions. Le monde jouet est seulement dimensionné pour qu'une graine puisse s'y greffer plus tard : une graine agit par faits horodatés, avec des ressources prélevées sur un détenteur ; le monde jouet offre déjà ces deux mécanismes (faits horodatés, détenteurs à solde) et n'en suppose aucun autre.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A1 hasard à compteur | architecture §12 | `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` |
| A2 conservation | architecture §8 | `specs/noyau/conservation.md` |
| A4, A6, A7 temps, rejeu, exécution sans interface | architecture §5, §12 | `docs/decisions/2026-11-20-rythme-et-temps.md` |
| Porte G1 : même racine de hasard = même journal ; rejeu depuis instantané = rejeu complet ; conservation sur 10 ans × 20 racines de hasard | `docs/feuille-de-route.md` | `docs/decisions/2026-11-22-methode-juste-a-temps.md` §2 D6 |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | paramètres | racine de hasard ; nombre de régions R ; détenteurs par région H ; solde initial par unité ; probabilités d'action en ppm ; durée du tick par région ; nombre de ticks à exécuter. Lus en données de test, jamais en dur dans le code |
| entrée | unités | deux unités de test, `toy-a` et `toy-b`, indivisibles, jamais additionnées (CO-T10) |
| entrée | motifs | deux motifs de création et de destruction de test (CO-T18) |
| sortie | journal | un journal chaîné par région (`journal-et-instantanes.md`), faits des trois types ci-dessous |
| sortie | instantané | état d'une région à un tick : soldes par détenteur et par unité, tick, bilan de conservation, canoniques ; son empreinte SHA-256 figure dans `region.checkpointed` |
| sortie | bilan | somme des soldes, création cumulée, destruction cumulée, par unité et par région |

Types de faits du monde jouet (noms provisoires, dans le style des types existants) :

- `toy.transferred` : source, destination, unité, montant entier.
- `toy.created` : détenteur, unité, montant, motif.
- `toy.destroyed` : détenteur, unité, montant, motif.

À la création, les soldes initiaux sont des faits `toy.created` de motif `genesis-test`, au tick 0 : le total n'a ainsi qu'une origine, le journal.

## 4. Comportement par tick

Pour chaque région, à chaque tick, dans cet ordre :

1. Le moteur du monde établit les détenteurs actifs du tick : ceux dont le tirage « activité » (ppm) réussit. Les détenteurs inactifs ne coûtent rien (pas de tirage d'ordre, pas de fait).
2. Les détenteurs actifs sont triés par la clé « ordre-tick » du hasard à compteur ; égalité : identifiant croissant.
3. Chaque détenteur actif, dans cet ordre, tire son action : transfert (destination et unité tirées dans la même région, montant tiré entre 1 et son solde de l'unité), création ou destruction (motif tiré). Tout tirage passe par la clé complète (racine de hasard, détenteur, région, tick local, type de tirage, indice) ; aucun générateur à état.
4. Un transfert dont le montant dépasse le solde au moment du traitement, ou dont la source est vide, est refusé et ne produit aucun fait ; la région reste identique (CO-I6). Une destruction ne dépasse jamais le solde, par le même contrôle.
5. À l'instant d'un instantané et à l'arrêt, le moteur inscrit `region.checkpointed`, dernier fait du tick (`temps-logique-et-ticks.md` TL-I7).

Les détenteurs du monde jouet n'émettent pas de faits : ce sont des entités que le moteur du monde fait agir, ce qui ne contredit pas la règle « un acteur émet une intention » (voir D2). Il n'y a aucun échange entre régions dans cette première version (voir D3).

## 5. Invariants

- **MJ-I1** Le monde jouet est une fonction pure de ses paramètres : mêmes paramètres, même suite de faits, octet par octet. Aucune horloge, aucun générateur global.
- **MJ-I2** Aucune quantité n'est un flottant ; tous les calculs intermédiaires restent entiers (CO-I1, CO-I7).
- **MJ-I3** Pour chaque unité et chaque région, somme des soldes = création cumulée − destruction cumulée, à chaque tick (CO-I2).
- **MJ-I4** Aucun solde n'est négatif, à aucun tick (CO-I6).
- **MJ-I5** L'état d'une région à un tick est la fonction pure de son journal jusqu'à ce tick (rejeu).
- **MJ-I6** L'instantané d'une région à un tick, relu puis suivi du rejeu de la suite du journal, donne le même état que le rejeu complet.
- **MJ-I7** Ajouter ou retirer un détenteur d'une région ne change aucun tirage d'un autre détenteur ; seul change ce que sa présence modifie par ses transferts (voir HC-T09).
- **MJ-I8** Les régions sont indépendantes : le journal d'une région ne dépend pas de l'avancement des autres (aucun échange, D3).

## 6. Critères d'acceptation

Les critères reportés sont repris tels qu'ils figurent dans leur spécification d'origine ; N est un paramètre de test (au moins 20 racines de hasard, D5).

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| HC-T09 | MJ-I7 | Ajouter une entité qui tire du hasard ne modifie aucun tirage des autres entités (comparaison des clés et des valeurs tirées, pas des faits dérivés des soldes). | métamorphique |
| TL-T09 | G1 | Deux exécutions de même racine de hasard, sur N racines de hasard, produisent la même suite de temps du monde et de ticks locaux pour chaque région. | porte |
| JI-T04 | G1 | Deux exécutions de même racine de hasard, sur N racines de hasard, produisent des journaux identiques octet par octet. | porte |
| CO-T13 | CO-I2 | Ajouter des transferts internes à somme nulle ne modifie aucune somme par unité. | métamorphique |
| MJ-T01 | MJ-I3, CO-T11 | Sur N racines de hasard et la durée du banc, le bilan de chaque unité est nul à chaque tick. | porte |
| MJ-T02 | MJ-I4 | Aucun solde négatif n'apparaît sur N racines de hasard ; une tentative de transfert supérieur au solde est refusée et laisse la région identique. | négatif |
| MJ-T03 | MJ-I5, CO-T12 | Le bilan reconstruit par rejeu complet est identique au bilan de génération. | porte |
| MJ-T04 | MJ-I6, CO-T12 | Pour un instantané pris à un tick tiré, le rejeu depuis l'instantané donne le même état et le même bilan que le rejeu complet, sur N racines de hasard. | porte, métamorphique |
| MJ-T05 | JI-I2 | Altérer un fait du journal d'une exécution est détecté et désigné à la vérification de la chaîne. | négatif |
| MJ-T06 | MJ-I8 | Exécuter une seule région ou toutes les régions donne le même journal pour cette région. | métamorphique |
| MJ-T07 | CO-T10, CO-T17, CO-T18 | Une unité ou un motif inconnu, une quantité hors unité et l'addition de deux unités sont refusés à l'inscription. | négatif |
| MJ-T08 | MJ-I1 | Une exécution reproduite avec l'horloge système falsifiée (avance, recul, gel) donne le même journal (reprend TL-T02 sur ce monde). | métamorphique |
| MJ-T09 | A7 | L'exécution tourne sans interface ni serveur : seul le noyau et le monde jouet sont liés. | négatif |

Un test de reproductibilité (même racine de hasard, même résultat) accompagne chaque fonction de simulation écrite pour ce monde (`.claude/rules/noyau.md`).

## 7. Cas limites

- Région à un seul détenteur : le transfert n'a pas de destination, l'action est un non-événement et ne consomme aucun solde.
- Solde nul : le détenteur actif ne peut ni transférer ni détruire ; il peut créer.
- Transfert de la totalité du solde ; transfert d'un détenteur vers lui-même (refusé).
- Tick sans détenteur actif : aucun fait, sauf éventuellement `region.checkpointed`.
- Plus de 10^8 faits dans un tick : refusé par le journal, jamais tronqué.
- Montants et cumuls à la borne de l'entier de 64 bits : refusés, jamais enveloppés.
- Instantané pris à un tick sans fait ; instantané pris au dernier tick de l'exécution.
- Dépassement du temps du monde (années × durée de tick) : refusé par le noyau.

## 8. Provisoire et durable

Le monde jouet ne doit laisser aucun héritage. Deux catégories, séparées dès la première ligne de code.

**Provisoire (à supprimer ou remplacer)** : tout ce qui est propre au monde jouet.
- Code dans un crate dédié `crates/toy-world`, jamais dans `kernel`. Le noyau ne dépend pas de lui.
- Chaque fichier du crate commence par la ligne `// PROVISIONAL(toy-world): <raison> ; sortie : <condition de suppression>`.
- Données de test sous `tests/toy-world/`, schémas `toy.*` sous `schemas/toy/`, spécification et tests nommés `MJ-*` : même marque `PROVISIONAL(toy-world)` en tête.
- `tools/verifier.sh` échoue si un fichier du monde jouet n'a pas la marque, ou si le noyau y fait référence. Un fichier `PROVISIONAL.md` à la racine du crate liste ce qui doit disparaître et à quelle étape.
- Sortie : à la porte G1 franchie, le monde jouet est remplacé par le premier monde de référence réel (étape 16 et suivantes), ou supprimé. Rien de provisoire ne passe la phase 2 sans décision de JF.

**Durable (promu dans le noyau, sans marque)** : tout ce que le monde jouet exerce et qui servira au vrai jeu. Instantané canonique et sa lecture, rejeu depuis un instantané, `region.checkpointed`, vérification du bilan de conservation, enregistrement des faits à type déclaré. Ces éléments sont écrits et testés dans `kernel` selon sa spécification propre ; le monde jouet les appelle, il ne les contient pas.

## 9. Décisions prises sur délégation de JF (2026-11-23)

JF a délégué ces choix, avec pour exigence que le résultat soit à la hauteur du projet et ne devienne pas une application héritée. Elles restent révisables par JF.

- **D1 (ex-Q1)** Les types `toy.*` ont un schéma sous `schemas/toy/` avec `x-emitters` et `x-kinds`, comme tout type de fait. Aucune exception à la règle du noyau ; le schéma est provisoire et marqué.
- **D2 (ex-D2)** Phase 1 : le moteur du monde fait agir les détenteurs, dans une seule fonction isolée et marquée provisoire. Le journal, lui, ne reçoit que des faits. Le remplacement par des intentions validées se fait sans toucher au journal ni à la conservation.
- **D3 (ex-D3)** Pas d'échange entre régions dans le monde jouet. Ce sujet relève de la spécification du temps (TL-I6, TL-T08), à traiter avant l'étape 15.
- **D4 (ex-Q4)** Provenance exclue ; spécifiée avec le module de conservation (étape 12).
- **D5 (ex-Q5)** Tests courants : 20 racines de hasard, durée courte. Le banc G1 (étape 15) fixe ses propres valeurs, à partir de la feuille de route.
- **D6 (ex-Q6)** Paramètres de test en JSON sous `tests/toy-world/`, lus par le harnais, jamais par le noyau.

## 10. Questions ouvertes

Aucune ne bloque le code. Deux points ont été confirmés par JF le 2026-11-23 : le nom du crate (`toy-world`) et le sort des faits `toy.*` à la sortie du monde jouet (suppression de leurs schémas avec le crate).

## 11. Sources

Aucune règle de jeu : composant technique. Les techniques employées (Philox, chaîne d'empreintes, JSON canonique) sont justifiées dans leurs spécifications respectives. Aucune source nouvelle.
