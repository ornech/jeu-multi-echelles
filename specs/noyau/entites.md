# Composant du noyau : entités

- Statut : brouillon, à valider par JF
- Date : 2026-11-23 (découpage du brouillon du 2026-11-21)
- Porte visée : G1

Ce document est la partie de la spécification des entités nécessaire à la porte G1 : identifiants, blocs, cycle de vie, pierre tombale, entités actives par échéance, instantanés. Le découpage a été décidé par JF le 2026-11-23 (plafond de 3 000 mots). La propriété région/bulle, les transferts et la transmission du journal de bord sont dans `specs/noyau/entites-propriete.md` (brouillon gelé jusqu'à G1). Les questions « fermée par décision de JF » (section 7) sont tranchées ; les autres sont des propositions « à valider par JF » qui ne font pas foi.

## 1. Objet

Définir l'entité du noyau : un identifiant stable (entier non signé de 64 bits, c'est le champ « entité » de la clé de hasard), son cycle de vie (création, disparition, jamais de réutilisation, allocation par blocs attribués aux régions) et ce qui la rend « active » dans un tick. L'entité n'est que l'identifiant ; son état vit dans des tables typées par composant, ordonnées, sans hachage. Le composant garantit que l'identifiant est unique sur tout le monde, alloué de façon déterministe, jamais tiré au hasard. À G1, toute entité appartient à une région ; la propriété par une bulle relève de `entites-propriete.md`.

Le composant ne définit aucun composant de jeu (corps, équipage, station) : ceux-là relèvent des règles sourcées. Il ne définit aucune chaîne affichable (A12).

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A1 déterminisme (identifiants alloués sans hasard ni horloge) | `docs/architecture.md` | `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` |
| A4 évaluation paresseuse (une variable paresseuse peut rendre une entité active) | `docs/architecture.md` | `docs/decisions/2026-11-20-format-des-faits.md` |
| A6 / A7 journal, instantanés, rejeu (la structure d'allocation et l'index des échéances se reconstruisent à l'identique) | `docs/architecture.md` | `docs/decisions/2026-11-20-format-des-faits.md` |
| A12 aucune chaîne affichable dans le noyau | `docs/architecture.md` | voir `CLAUDE.md` (décision d'internationalisation) |
| B4 ECS : interface réservée (entité = identifiant, composants en tables) | `docs/architecture.md` | — |
| Règle noyau : les entités sont des identifiants, pas des objets qui se référencent | `.claude/rules/noyau.md` | — |
| Refus (jamais troncature) d'une valeur hors plage ; BTreeMap, jamais de hachage | `docs/decisions/2026-11-21-noyau-no-std.md` (règle D2) | `docs/decisions/2026-11-21-noyau-no-std.md` |
| Ordre de traitement : seules les entités actives sont triées | `specs/noyau/hasard-a-compteur.md` (HC-I6, HC-T13, HC-T16) | `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` |

Exigences propres au composant (numérotées EN-E, à valider) :

- **EN-E01** Un identifiant d'entité est un entier non signé de 64 bits.
- **EN-E02** Un identifiant est unique sur tout le monde, à tout instant et sur toute l'histoire du monde.
- **EN-E03** Un identifiant est alloué de façon déterministe, jamais tiré au hasard, sans horloge.
- **EN-E04** Un identifiant n'est jamais réutilisé après la disparition de l'entité (Q2, fermée).
- **EN-E05** Une valeur d'identifiant hors plage, ou une allocation qui dépasserait la plage, est refusée ; jamais tronquée (D2).
- **EN-E06** L'état d'une entité est stocké dans des tables par composant, ordonnées par identifiant ; aucune table hachée.
- **EN-E07** La création et la disparition d'une entité sont des faits journalisés (genre, émetteur et contenu : Q6). Le transfert de propriété relève de `entites-propriete.md`.
- **EN-E10** L'ensemble des entités actives d'un tick est une fonction de l'état seul : tables de composants, index des échéances, faits reçus à ce tick (Q5). En G1, l'échéance de réveil est la seule définition obligatoire.
- **EN-E11** La structure d'allocation et l'index des échéances sont reconstruits à l'identique depuis un instantané.
- **EN-E12** Aucune donnée affichable dans l'état des entités.
- **EN-E13** Un bloc d'identifiants est attribué à une région par un fait journalisé, inscrit à sa création, après l'en-tête de son journal ; une région n'alloue que dans ses blocs ; une entité déplacée garde son identifiant (Q1, Q8).
- **EN-E14** Si plusieurs régions sont créées dans le même tick, les blocs sont attribués par identifiant de région croissant (proposition, Q8).
- **EN-E15** Le compteur global de blocs fait partie de l'état et de l'instantané (Q8).
- **EN-E16** L'épuisement d'un bloc, ou du compteur global de blocs, est refusé (D2) : état inchangé, refus au journal de sécurité, jamais rebouclage.

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | demande de création | région propriétaire, composants initiaux (entiers), motif nommé issu d'un registre (Q6) |
| entrée | demande de disparition | identifiant d'entité, motif nommé |
| entrée | demande de transfert de propriété | identifiant d'entité, propriétaire actuel, nouveau propriétaire |
| entrée | état d'allocation | compteur(s) d'allocation (forme : Q1) |
| sortie | fait de création | identifiant d'entité, propriétaire, motif (nom : Q6) |
| sortie | fait de disparition | identifiant d'entité, motif ; pierre tombale éventuelle (Q4) |
| sortie | refus | cause (plage, dépassement de maximum, propriétaire incorrect) ; état inchangé ; consigné au journal de sécurité hors rejeu (D2) |
| sortie | ensemble actif d'un tick | liste d'identifiants, triée par clé « ordre-tick » (HC-I6) |
| sortie | contribution à l'instantané | tables de composants, propriétaires, état d'allocation (blocs, compteurs, compteur global de blocs), échéances (Q5, Q13) |

## 4. Invariants

- **EN-I1** Un identifiant d'entité tient dans 64 bits non signés ; toute valeur hors plage est refusée, jamais tronquée.
- **EN-I2** Deux entités distinctes n'ont jamais le même identifiant, y compris après disparition de l'une d'elles (Q2).
- **EN-I3** L'identifiant alloué est une fonction de l'état d'allocation seul (blocs de la région, compteur dans le bloc) : aucun hasard, aucune horloge, aucun ordre d'exécution parallèle.
- **EN-I12** Deux blocs attribués ne se recouvrent jamais ; un identifiant appartient à un seul bloc, donc à une seule région d'origine, même si l'entité a été déplacée.
- **EN-I6** L'ensemble défini par EN-E10 ne dépend de rien d'autre que ce qu'EN-E10 énumère : ni historique d'exécution, ni hasard, ni horloge. EN-E10 est l'unique définition.
- **EN-I7** L'ajout ou le retrait d'une entité absente du tick ne change pas l'ordre relatif des entités actives (cohérent avec HC-I6).
- **EN-I8** Toute table de composants est ordonnée par identifiant ; son parcours est déterministe.
- **EN-I9** L'état restauré depuis un instantané a la même empreinte d'état que l'état d'origine, allocation et échéances comprises.
- **EN-I10** Aucune chaîne affichable n'est stockée dans l'état d'une entité ni dans ses faits.
- **EN-I11** Une entité disparue n'a plus de composant ni d'échéance ; son identifiant n'est plus alloué (Q2).

## 5. Critères d'acceptation

N (nombre de graines pour les tests métamorphiques) : Q11. Les seuils numériques sont ouverts (Q7, Q11) ; les tests ci-dessous les prennent en paramètre.

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `EN-T01` | EN-E01, EN-I1 | L'identifiant 2^64 − 1 est accepté ; une valeur qui exigerait 65 bits est refusée, sans troncature. | négatif |
| `EN-T02` | EN-E02, EN-I2 | Sur N graines, après M créations et disparitions, aucun identifiant n'apparaît deux fois dans l'histoire du journal. | métamorphique |
| `EN-T03` | EN-E03, EN-I3 | Deux exécutions de même graine et mêmes intentions allouent les mêmes identifiants dans le même ordre. | propriété |
| `EN-T04` | EN-I3, EN-E13 | Le même scénario, régions traitées dans deux ordres d'exécution différents, alloue les mêmes blocs et les mêmes identifiants. | métamorphique |
| `EN-T05` | EN-E04, EN-I2 | Après la disparition d'une entité, mille créations suivantes n'allouent jamais son identifiant. | propriété |
| `EN-T06` | EN-E05 | L'épuisement de la plage d'allocation est refusé, état inchangé, refus au journal de sécurité, aucun fait au journal rejoué. | négatif |
| `EN-T07` | EN-E05, Q7 | La création de la (max + 1)-ième entité d'une région est refusée, état inchangé. | négatif |
| `EN-T08` | EN-E06, EN-I8 | Le parcours de chaque table de composants est en ordre d'identifiant croissant, quel que soit l'ordre d'insertion. | propriété |
| `EN-T09` | EN-E07 | Chaque création, disparition et transfert produit exactement un fait du type convenu, valide contre son schéma, avec `x-emitters` et `x-kinds` déclarés. | propriété |
| `EN-T10` | EN-E07 | Un fait de création émis par un acteur autre que l'émetteur déclaré est refusé. | négatif |
| `EN-T15` | EN-E10, EN-I6 | Deux états de même empreinte (tables et échéances) au même tick, avec les mêmes faits reçus à ce tick, produisent le même ensemble actif, quel que soit l'historique. | métamorphique |
| `EN-T16` | EN-E10 | La définition de l'entité active n'appelle ni horloge ni générateur (contrôle statique et test de reproductibilité). | propriété |
| `EN-T17` | EN-I7, HC-I6 | L'ajout d'une entité inactive à un tick ne change ni l'ensemble actif ni l'ordre relatif des autres (voir HC-T13). | métamorphique |
| `EN-T18` | HC-T16 | Deux entités actives de même clé « ordre-tick » sont départagées par identifiant croissant (voir HC-T18). | propriété |
| `EN-T19` | EN-E10 | Une entité dont l'échéance de réveil est supérieure au tick n'est pas active ; une dont l'échéance est ≤ tick l'est. | propriété |
| `EN-T20` | EN-E11, EN-I9 | Restaurer un instantané puis rejouer donne la même empreinte d'état que le rejeu complet, allocation et échéances comprises. | porte |
| `EN-T21` | EN-E11 | L'index des échéances reconstruit depuis l'instantané est identique à l'index de l'exécution d'origine. | propriété |
| `EN-T22` | EN-I11 | Après disparition, aucun composant ni aucune échéance ne subsiste pour l'identifiant. | propriété |
| `EN-T23` | EN-E12, EN-I10 | Aucun type de composant ni de fait d'entité ne déclare de champ chaîne affichable (contrôle de schéma). | négatif |
| `EN-T24` | EN-E06 | Aucune table d'entités n'utilise de structure hachée (contrôle statique, règle D2/no_std). | négatif |
| `EN-T25` | A1, porte G1 | Même graine, même journal d'entités sur N graines. | porte |
| `EN-T27` | EN-I12 | Après création de nombreuses régions, aucun identifiant n'est dupliqué et aucun bloc n'en recouvre un autre ; si une fusion de régions existe un jour (la décision sur les régions n'en parle pas), les blocs des deux régions sont conservés. | propriété |
| `EN-T28` | Q4 | Coût mémoire de la pierre tombale (identifiant, tick, motif), pour 100 000 entités disparues, mesuré au banc d'essai G1 (estimation de 20 à 30 octets non mesurée). | propriété |
| `EN-T29` | EN-E14 | Plusieurs régions créées dans le même tick reçoivent leurs blocs par identifiant de région croissant, quel que soit l'ordre d'exécution. | métamorphique |
| `EN-T30` | EN-E15, EN-I9 | Le compteur global de blocs est dans l'instantané ; restaurer puis rejouer attribue les mêmes blocs que le rejeu complet. | porte |
| `EN-T31` | EN-E16 | L'épuisement d'un bloc, puis celui du compteur global, est refusé : état inchangé, refus au journal de sécurité, aucun fait au journal rejoué. | négatif |

## 6. Cas limites

- Bloc d'identifiants épuisé dans une région, ou compteur global de blocs épuisé : refus, jamais rebouclage (EN-T06, EN-T31).
- Création et disparition de la même entité dans le même tick : ordre d'inscription des faits = ordre « ordre-tick ». L'entité n'a pas existé avant la création ni après la disparition ; à préciser (Q5, Q6).
- Entité sans aucun composant : vivante, propriétaire défini, jamais active par elle-même (Q12).
- Deux entités actives à clé « ordre-tick » égale : voir EN-T18.
- Rejeu depuis un instantané d'une région dont le compteur d'allocation a été modifié par un refus (refus hors rejeu : le compteur ne bouge pas, EN-T06, EN-T31).

## 7. Questions

Questions fermées par décision de JF du 2026-11-21 (réponses résumées) :

- **Q1, Q8** L'identifiant reste un entier de 64 bits ; l'allocation se fait par blocs attribués aux régions par un fait journalisé à leur création, premier fait après l'en-tête du journal ; une entité déplacée garde son identifiant. Attribution simultanée par identifiant de région croissant (EN-E14, à valider) ; compteur global de blocs dans l'instantané (EN-E15) ; épuisement refusé (EN-E16). Taille du bloc : donnée, à fixer après le premier banc d'essai.
- **Q2** Jamais de réutilisation d'un identifiant.
- **Q4** Pierre tombale : identifiant, tick de disparition, motif (entiers). Coût à mesurer au banc G1 (EN-T28), purge décidée après mesure.
- **Q5** Entité active d'un tick : union de l'échéance, du fait reçu et de la variable paresseuse ; seule l'échéance est obligatoire en G1 (EN-E10). Index : table ordonnée (tick d'échéance, identifiant), reconstruite depuis l'instantané (EN-T21). Constat à valider, sans trancher : aucun texte lu n'établit que l'instant de franchissement d'une variable paresseuse est calculable directement (`temps-logique-et-ticks.md`, TL-T07, Q4).
- **Q7** Maximum d'entités par région : paramétrable en données ; refus sans modification d'état, au journal de sécurité hors rejeu ; valeur fixée après le premier banc d'essai.
- **Q11** Même N de graines que les autres composants du noyau (`hasard-a-compteur.md`).
- **Q12** Entité sans composant : autorisée, jamais active d'elle-même ; sa disparition est un fait comme les autres.
- **Q13** L'instantané contient les tables de composants et les échéances ; l'index est reconstruit.

Questions ouvertes (propositions à valider par JF) :

- **Q6** Faits de création et de disparition. Lu : `docs/decisions/2026-11-20-faits-systeme-et-securite.md` ; décision proposée `docs/decisions/2026-11-22-faits-de-creation-complets.md`. Aucun acteur n'émet de fait et le système n'émet pas de fait `world`.
  - (2) Genre. G-a `system` : cohérent avec les faits de bulle, mais la construction ou la destruction d'un vaisseau est un résultat du monde. G-b `world` : aligné sur C9 E9 (`entity.destroyed`), le fait garde sa règle d'origine. G-c selon la cause : deux schémas, test d'émission plus complexe. Proposition : G-b, G-c seulement si un cas d'usage montre une création purement mécanique.
  - (3) Émetteur. M-a le moteur du monde, `causation_id` renvoyant à l'intention éventuelle ; M-b le validateur d'intentions (inadapté à une disparition sans intention) ; M-c un émetteur dédié (surcoût pour peu de gain). Proposition : M-a ; EN-T10 teste le refus de tout autre émetteur.
  - (4) Contenu. Création : identifiant, région, motif nommé du registre, composants initiaux entiers. C-a composants dans le fait (autoportant, rejeu de région seule, fait plus gros) ; C-b composants par faits ultérieurs (fait petit). Disparition : identifiant, motif ; quantités détenues soldées avant, par faits de conservation nommés (CO-I2). Proposition : C-a, motif obligatoire. Les types de faits d'entité sont distincts de ceux de création et destruction d'une quantité (conservation).
  - Le transfert région → région (questions de jeu J1 à J5) est dans `entites-propriete.md`.
- **Q10** Termes de glossaire à créer (non créés) : « entité » / `Entity`, « identifiant d'entité » / `EntityId`, « entité active » / `ActiveEntity`, « pierre tombale » / `Tombstone`, « bloc d'identifiants » / `IdBlock`. Bloque tout code. Proposition : les ajouter au glossaire après validation.

Collisions de vocabulaire : « entité » dans `conservation.md` (champ de qui crée ou détruit une quantité) et « création » (entité contre quantité) ; « région » dans la clé de hasard (56 bits) contre l'identifiant de fait ; « actif » (entité active d'un tick) contre « suivi actif » du régime d'amplification (A4).

## 8. Sources

Aucune source de jeu : ce composant ne porte aucune règle de jeu. Aucune entrée de `docs/sources.bib` n'est citée. Pistes à vérifier (non consultées, entrée a-verifier à créer avant toute citation) : indices à génération des systèmes entité-composant ; files de priorité ordonnées par échéance.
