# Composant du noyau : entités

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

Ce document est un brouillon. Les questions « fermée par décision de JF du 2026-11-21 » (section 7) sont tranchées ; les autres restent ouvertes, avec une proposition « à valider par JF » qui ne fait pas foi. Le statut du document reste « brouillon, à valider par JF ».

## 1. Objet

Définir l'entité du noyau : un identifiant stable (entier non signé de 64 bits, c'est le champ « entité » de la clé de hasard), son cycle de vie (création, disparition, jamais de réutilisation, allocation par blocs attribués aux régions), son propriétaire (une région ou, pendant une scène, une bulle) et ce qui la rend « active » dans un tick. L'entité n'est que l'identifiant ; son état vit dans des tables typées par composant, ordonnées, sans hachage. Le composant garantit que l'identifiant est unique sur tout le monde, alloué de façon déterministe, jamais tiré au hasard, et qu'une entité a un propriétaire et un seul à chaque instant.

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
| Propriété région/bulle ; une bulle ne modifie jamais une entité qu'elle ne possède pas (G4) | `docs/feuille-de-route.md` | `docs/decisions/2026-11-20-regions-et-bulles.md` |
| Refus (jamais troncature) d'une valeur hors plage ; BTreeMap, jamais de hachage | `docs/decisions/2026-11-21-noyau-no-std.md` (règle D2) | `docs/decisions/2026-11-21-noyau-no-std.md` |
| Ordre de traitement : seules les entités actives sont triées | `specs/noyau/hasard-a-compteur.md` (HC-I6, HC-T13, HC-T16) | `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` |

Exigences propres au composant (numérotées EN-E, à valider) :

- **EN-E01** Un identifiant d'entité est un entier non signé de 64 bits.
- **EN-E02** Un identifiant est unique sur tout le monde, à tout instant et sur toute l'histoire du monde.
- **EN-E03** Un identifiant est alloué de façon déterministe, jamais tiré au hasard, sans horloge.
- **EN-E04** Un identifiant n'est jamais réutilisé après la disparition de l'entité (Q2, fermée).
- **EN-E05** Une valeur d'identifiant hors plage, ou une allocation qui dépasserait la plage, est refusée ; jamais tronquée (D2).
- **EN-E06** L'état d'une entité est stocké dans des tables par composant, ordonnées par identifiant ; aucune table hachée.
- **EN-E07** La création, la disparition et le transfert de propriété sont des faits journalisés (noms et contenu : Q6).
- **EN-E08** À tout instant, une entité a un propriétaire et un seul (une région ou une bulle).
- **EN-E09** Une bulle ne modifie jamais une entité qu'elle ne possède pas.
- **EN-E19** (Q9, fermée) Chaque ouverture de bulle reçoit un identifiant de bulle nouveau, jamais réutilisé, même après la fermeture de la bulle : une scène qui se termine puis une scène rouverte au même endroit avec les mêmes participants sont deux scènes distinctes. Le tick local repart de 0 à chaque ouverture (`temps-logique-et-ticks.md`, TL-I2). Comment l'identifiant est attribué : question ouverte, `temps-logique-et-ticks.md`, Q10.
- **EN-E20** (Q9, fermée) À la fermeture d'une bulle, chaque entité qu'elle possède revient à sa région par un fait explicite `bubble.ownership_changed`, inscrit avant le fait `bubble.closed` ; à la clôture, la bulle ne possède plus aucune entité. Aucun identifiant de bulle n'est « libéré » : il n'est jamais réutilisé (EN-E19).
- **EN-E10** L'ensemble des entités actives d'un tick est une fonction de l'état seul : tables de composants, index des échéances, faits reçus à ce tick (Q5). En G1, l'échéance de réveil est la seule définition obligatoire.
- **EN-E11** La structure d'allocation et l'index des échéances sont reconstruits à l'identique depuis un instantané.
- **EN-E12** Aucune donnée affichable dans l'état des entités.
- **EN-E13** Un bloc d'identifiants est attribué à une région par un fait journalisé, inscrit à sa création, après l'en-tête de son journal ; une région n'alloue que dans ses blocs ; une entité déplacée garde son identifiant (Q1, Q8).
- **EN-E14** Si plusieurs régions sont créées dans le même tick, les blocs sont attribués par identifiant de région croissant (proposition, Q8).
- **EN-E15** Le compteur global de blocs fait partie de l'état et de l'instantané (Q8).
- **EN-E17** Le personnage d'un joueur est une entité du monde (décision de JF du 2026-11-21, Q3) : son identifiant d'entité ne change jamais, y compris lors de la transmission du journal de bord (C11).
- **EN-E18** La transmission du journal de bord ne change que le lien compte–personnage : le fait `player.control.reassigned` ne porte que des identifiants de personnages. L'ancien personnage reste la même entité, devenue PNJ avec sa mémoire et ses intérêts (C11, E6, E9).
- **EN-E16** L'épuisement d'un bloc, ou du compteur global de blocs, est refusé (D2) : état inchangé, refus au journal de sécurité, jamais rebouclage.

## 3. Entrées et sorties

| Sens | Nom | Contenu (types abstraits : entier, identifiant, fait) |
| --- | --- | --- |
| entrée | demande de création | région ou bulle propriétaire, composants initiaux (entiers), motif nommé issu d'un registre (voir Q6) |
| entrée | demande de disparition | identifiant d'entité, motif nommé |
| entrée | demande de transfert de propriété | identifiant d'entité, propriétaire actuel, nouveau propriétaire |
| entrée | état d'allocation | compteur(s) d'allocation (forme : Q1) |
| sortie | fait de création | identifiant d'entité, propriétaire, motif (nom : Q6) |
| sortie | fait de disparition | identifiant d'entité, motif ; pierre tombale éventuelle (Q4) |
| sortie | fait de transfert de propriété | identifiant d'entité, ancien et nouveau propriétaire (Q6) |
| sortie | refus | cause (plage, dépassement de maximum, propriétaire incorrect) ; état inchangé ; consigné au journal de sécurité hors rejeu (D2) |
| sortie | ensemble actif d'un tick | liste d'identifiants, triée par clé « ordre-tick » (HC-I6) |
| sortie | contribution à l'instantané | tables de composants, propriétaires, état d'allocation (blocs, compteurs, compteur global de blocs), échéances (Q5, Q13) |

## 4. Invariants

- **EN-I1** Un identifiant d'entité tient dans 64 bits non signés ; toute valeur hors plage est refusée, jamais tronquée.
- **EN-I2** Deux entités distinctes n'ont jamais le même identifiant, y compris après disparition de l'une d'elles (Q2).
- **EN-I3** L'identifiant alloué est une fonction de l'état d'allocation seul (blocs de la région, compteur dans le bloc) : aucun hasard, aucune horloge, aucun ordre d'exécution parallèle.
- **EN-I13** L'identifiant d'entité d'un personnage est constant sur toute sa vie ; seul le lien compte–personnage change à la transmission (EN-E17, EN-E18).
- **EN-I12** Deux blocs attribués ne se recouvrent jamais ; un identifiant appartient à un seul bloc, donc à une seule région d'origine, même si l'entité a été déplacée.
- **EN-I4** Chaque entité vivante a exactement un propriétaire : l'ensemble des propriétaires partitionne l'ensemble des entités vivantes.
- **EN-I5** Une bulle ne produit de fait que pour les entités qu'elle possède.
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
| `EN-T11` | EN-E08, EN-I4, EN-E20 | Après toute suite de créations, transferts, ouvertures et fermetures de bulles et disparitions, chaque entité vivante a un propriétaire et un seul ; après la fermeture d'une bulle, aucune entité n'a cette bulle pour propriétaire. | métamorphique |
| `EN-T12` | EN-E08 | Un transfert d'une entité vers deux propriétaires dans le même tick est refusé (le second), état du premier intact ; y compris deux bulles réclamant la même entité, ou une bulle et sa région au moment de la fermeture. | négatif |
| `EN-T13` | EN-E09, EN-I5 | Une bulle qui tente de modifier une entité de la région ou d'une autre bulle est refusée ; l'état est inchangé ; une bulle fermée n'a plus aucun pouvoir de modification sur les entités qu'elle a possédées. | négatif |
| `EN-T14` | EN-E09, EN-E20 | Le changement de bulle dans la même région est un fait de changement de propriété (C9, E8) et non une modification directe ; à la fermeture d'une bulle, le retour de chaque entité possédée à sa région est un fait `bubble.ownership_changed` inscrit avant `bubble.closed`, jamais une modification directe. | propriété |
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
| `EN-T26` | EN-E13 | Après déplacement d'une entité entre régions, son identifiant est inchangé et le propriétaire est la région d'arrivée. | propriété |
| `EN-T27` | EN-I12 | Après création de nombreuses régions, aucun identifiant n'est dupliqué et aucun bloc n'en recouvre un autre ; si une fusion de régions existe un jour (la décision sur les régions n'en parle pas), les blocs des deux régions sont conservés. | propriété |
| `EN-T28` | Q4 | Coût mémoire de la pierre tombale (identifiant, tick, motif), pour 100 000 entités disparues, mesuré au banc d'essai G1 (estimation de 20 à 30 octets non mesurée). | propriété |
| `EN-T29` | EN-E14 | Plusieurs régions créées dans le même tick reçoivent leurs blocs par identifiant de région croissant, quel que soit l'ordre d'exécution. | métamorphique |
| `EN-T30` | EN-E15, EN-I9 | Le compteur global de blocs est dans l'instantané ; restaurer puis rejouer attribue les mêmes blocs que le rejeu complet. | porte |
| `EN-T31` | EN-E16 | L'épuisement d'un bloc, puis celui du compteur global, est refusé : état inchangé, refus au journal de sécurité, aucun fait au journal rejoué. | négatif |
| `EN-T32` | EN-E17, EN-E18, EN-I13 | Après une transmission du journal de bord (fait `player.control.reassigned`, identifiants de personnages seulement), l'identifiant d'entité de l'ancien personnage est inchangé et il reste une entité vivante (PNJ) ; seul le lien compte–personnage diffère ; ses composants (mémoire, intérêts) sont inchangés. | propriété |
| `EN-T33` | EN-E19, EN-E20 | Deux ouvertures successives de bulle dans une même région, au même lieu et avec les mêmes participants, donnent deux identifiants de bulle différents ; après la fermeture de la première, son identifiant n'est attribué à aucune bulle ouverte ensuite, quel que soit le nombre d'ouvertures et de fermetures ; le tick local de la seconde repart de 0 ; les entités de la première ont toutes rejoint leur région avant sa fermeture. | propriété |

## 6. Cas limites

- Bloc d'identifiants épuisé dans une région, ou compteur global de blocs épuisé : refus, jamais rebouclage (EN-T06, EN-T31).
- Création et disparition de la même entité dans le même tick : ordre d'inscription des faits = ordre « ordre-tick ». L'entité n'a pas existé avant la création ni après la disparition ; à préciser (Q5, Q6).
- Entité qui change de région pendant qu'elle appartient à une bulle : une bulle appartient à une seule région (`docs/decisions/2026-11-20-regions-et-bulles.md`) ; l'entité revient d'abord à sa région par `bubble.ownership_changed` (EN-E20), puis se déplace comme toute entité de région ; il n'y a pas de transfert direct d'une bulle vers une autre région (Q9).
- Fermeture d'une bulle dont des entités sont encore possédées : leur retour à la région est un fait `bubble.ownership_changed` par entité, inscrit avant `bubble.closed` (EN-E20, EN-T14) ; l'identifiant de la bulle n'est pas libéré (EN-E19, EN-T33) (Q9).
- Bulle ouverte puis fermée, puis nouvelle bulle au même lieu avec les mêmes participants : deux scènes distinctes, deux identifiants, tick local à 0 à chaque ouverture (EN-E19, EN-T33) ; l'attribution de l'identifiant est la question ouverte Q10 de `temps-logique-et-ticks.md`.
- Entité sans aucun composant : vivante, propriétaire défini, jamais active par elle-même (Q12).
- Deux entités actives à clé « ordre-tick » égale : voir EN-T18.
- Instantané pris à un tick où une entité vient d'être créée ou supprimée : l'état d'allocation (blocs et compteurs) est celui d'après le tick (à vérifier avec le composant « journal et instantanés »).
- Fusion de régions : la décision sur les régions n'en prévoit pas ; si elle est ajoutée, les blocs des deux régions sont conservés et l'unicité tient (EN-T27).
- Disparition d'une entité référencée par un autre composant (identifiant dans une table d'un autre composant) : la référence devient une référence vers une entité disparue ; son traitement relève des règles ; ouvert (Q4).
- Rejeu depuis un instantané d'une région dont le compteur d'allocation a été modifié par un refus (refus hors rejeu : le compteur ne bouge pas, EN-T06, EN-T31).

## 7. Questions ouvertes

Pour chaque question : l'effet visible pour le joueur (oui/non et lequel), la proposition « à valider par JF », ce qui est bloqué. Toutes les propositions ci-dessous sont à valider par JF.

- **Q1** (fermée par décision de JF du 2026-11-21, par la voie des blocs d'identifiants) Structure de l'identifiant et allocation. Effet visible pour le joueur : non (aucun identifiant n'est affiché, A12). Réponse : l'identifiant d'entité reste un entier de 64 bits ; une entité déplacée garde son identifiant ; l'allocation se fait par blocs attribués aux régions (voir Q8). Options A, B et C du brouillon : écartées au profit de cette voie.
- **Q2** (fermée par décision de JF du 2026-11-21) Réutilisation d'un identifiant après disparition. Réponse : jamais de réutilisation (compteur seulement croissant dans chaque bloc).
- **Q3** (fermée par décision de JF du 2026-11-21) Lien avec `PermanentId` et avec l'identifiant d'un personnage de joueur. Effet visible pour le joueur : oui : continuité d'identité d'un vaisseau et transmission du journal de bord (C11). Réponse : le personnage est une entité du monde ; la transmission du journal de bord change seulement le lien compte–personnage (fait `player.control.reassigned`, identifiants de personnages seulement) ; l'ancien personnage reste la même entité, devenue PNJ avec sa mémoire et ses intérêts (C11, E6, E9). Exigences EN-E17, EN-E18, invariant EN-I13, test EN-T32.
  - Vérifié dans `specs/cas-usage/C11-capitaine-en-prison.md` : l'ancien personnage devient un PNJ, avec sa mémoire et ses intérêts, et `player.control.reassigned` ne porte que des identifiants de personnages ; la décision de JF précise que l'entité est la même.
  - `PermanentId` (glossaire, `docs/decisions/2026-11-20-identite-vaisseau.md`) est un numéro de coque modelé sur le numéro OMI : donnée de jeu falsifiable, distincte de l'identifiant d'entité ; proposition restante, à valider par JF : c'est un composant de l'entité vaisseau.
- **Q4** (fermée par décision de JF du 2026-11-21, option B) Pierre tombale : identifiant, tick de disparition, motif (entiers uniquement). Coût à mesurer au banc d'essai G1 (estimation de 20 à 30 octets par pierre, non mesurée) ; décision sur la purge après mesure (EN-T28).
- **Q5** (fermée par décision de JF du 2026-11-21, proposition (d)) Entité active d'un tick : union de l'échéance (a), du fait reçu (b) et de la variable paresseuse (c) ; l'échéance seule est obligatoire en G1 (EN-E10). Index : table ordonnée (tick d'échéance, identifiant d'entité), reconstruite à l'identique depuis un instantané (EN-T21).
  - Constat à valider par JF sur (c), sans trancher : dans `specs/noyau/temps-logique-et-ticks.md` (TL-T07, Q4) et `docs/precedents-noyau.md` (c), la demi-vie est une fonction pure par table entière dont le contenu et le pas sont ouverts ; la monotonie n'est pas énoncée ; la loi d'amplification n'est pas spécifiée au-delà de TL-T07 ; le cas limite exige un franchissement de seuil daté au tick exact. Aucun texte lu n'établit donc que l'instant de franchissement est calculable directement. Une recherche de l'instant par une fonction pure monotone serait envisageable, à valider.
  - Piste à vérifier (non consultée) : indices à génération pour les systèmes entité-composant.
- **Q6** (ouverte, partiellement) Faits de création, de disparition et de transfert. Effet visible pour le joueur : non directement ; oui, indirect, par le journal de bord et les croyances dérivées. Bloque : EN-E07, EN-T09, EN-T10, les schémas dans `schemas/facts/`.
  - Lu : `docs/decisions/2026-11-20-faits-systeme-et-securite.md` et `docs/decisions/2026-11-21-journal-en-tete-et-numero-d-ordre.md`. Les faits `system` existants sont `bubble.opened`, `bubble.closed`, `bubble.ownership_changed` (moteur du monde, `executor` et `orderer` nuls), `character.connection_changed` et `player.control.reassigned`. Le système n'émet pas de fait de genre `world`.
  - Décidé par réutilisation : tout transfert de propriété lié aux bulles (entrée dans une bulle, retour à la région, changement de bulle) est le fait `bubble.ownership_changed`. La proposition `entity.ownership_transferred` est supprimée pour ce cas.
  - Reste ouvert : (1) le transfert région → région (aucun fait existant ne le couvre) ; (2) le genre des faits de création et de disparition, `system` ou `world` ; (3) leur émetteur (aucun acteur n'émet de fait, et le système n'émet pas de fait `world`) ; (4) leur contenu (identifiant d'entité, propriétaire, motif nommé issu d'un registre). Rien n'est tranché ; tout ce qui suit est une proposition à valider par JF.
  - Points (2) et (3) : voir la décision proposée `docs/decisions/2026-11-22-faits-de-creation-complets.md` (genre `world`, émis par le moteur du monde, motif en registre de données ; un fait de création porte ses liens obligatoires). Le point (4) reste ouvert pour les composants initiaux.
  - **(1) Transfert région → région.**
    - Ce que les textes disent déjà. Architecture (§ temps et synchronisation) : synchronisation conservatrice, jamais optimiste ; le lookahead entre régions est fourni par les délais physiques de communication (lumière) et de transport. `temps-logique-et-ticks.md` : TL-I6 (une région ne reçoit rien d'une autre avant le délai physique), TL-T08 (un fait de A n'est visible dans B qu'à un temps du monde au moins égal à son émission plus le délai déclaré), Q7 (60 ticks de région en fixture, valeur de test). `regions-et-bulles.md` : les régions isolées ne rejoignent les autres que par des canaux physiques (liaison rétablie, messager), avec le délai correspondant ; les règles de resynchronisation restent à spécifier (C1, Q4). C1, V1 : le messager physique est un canal, de durée t = 2√(d/a). C9, E8 : un vaisseau qui se replie est rendu au monde par la bulle B1, se déplace pendant le temps de transport, puis est pris par la bulle B2 à son arrivée dans la région de destination ; un événement de B1 n'a d'effet ailleurs qu'après le lookahead. Q8 et EN-E13 : l'entité garde son identifiant. EN-T26 : après déplacement, l'identifiant est inchangé et le propriétaire est la région d'arrivée. Aucun texte ne dit quel fait est inscrit, dans quel journal, ni ce qu'est l'entité pendant le trajet.
    - Faits possibles (proposition, sans trancher). Option F1 : deux faits, un fait de départ dans le journal de A (au tick de A où l'entité quitte la région) et un fait d'arrivée dans le journal de B (au tick de B où l'entité arrive, au plus tôt départ + délai, TL-T08). Aucune écriture d'un journal par l'autre région. Option F2 : un seul fait, inscrit dans B à l'arrivée, A n'ayant qu'un fait de sortie sans propriétaire d'arrivée. Option F3 : un fait unique inscrit dans les deux journaux (écriture croisée, contraire à l'autonomie de chaque journal, donc écartée par construction). Proposition : F1. Le fait d'arrivée porte l'état complet de l'entité (composants, échéances) ou une référence à un message de transfert reçu portant cet état, de sorte que le rejeu de B seule n'ait pas besoin du journal de A (A6).
    - État pendant le trajet, côté technique (proposition, sans trancher). Option E1 : l'entité reste possédée par A jusqu'à l'arrivée (EN-E08 respecté sans état nouveau) ; sa position est simplement « en route » dans ses composants ; A continue de la calculer. Conséquence : A doit connaître la loi du trajet et le rejeu de A est complet, mais A calcule des événements situés hors de sa zone, et B ne sait rien de l'entité avant l'arrivée, ce qui est conforme à TL-I6. Option E2 : état de transit, c'est-à-dire un propriétaire de type « transit » (ni A ni B), avec un seul fait de départ et un seul fait d'arrivée. Conséquence : un troisième type de propriétaire dans EN-E08 (aujourd'hui région ou bulle) et une table des entités en transit à inscrire dans l'instantané. Option E3 : propriétaire = B dès le départ. Écartée : B posséderait une entité avant que l'information ne puisse lui parvenir (TL-I6, TL-T08), ce qui viole la synchronisation conservatrice. Proposition : E1 ou E2 ; la différence est surtout dans ce que la région de départ a le droit de calculer, voir les questions de jeu ci-dessous.
    - Conservation et rejeu (proposition). Le transfert ne crée ni ne détruit : il ne produit aucun fait de création ni de disparition, ce qui évite la collision de vocabulaire avec les faits de création et de destruction du composant `conservation` (CO-I2). Un bilan par région devient incomplet pendant le trajet : somme(A) + somme(B) + somme(en transit) = constante ; avec E1 le transit est dans A, avec E2 il faut un total « en transit » explicite pour que le test de conservation du monde reste exact à chaque tick. Rejeu d'une région seule : le journal de A rejoué seul reproduit le départ ; celui de B rejoué seul reproduit l'arrivée si le fait d'arrivée est autoporteur (état complet). Si l'entité n'arrive jamais (région B jamais ouverte, canal rompu), seul le journal de A en rend compte. Identifiant : inchangé dans tous les cas (Q8, EN-E13). Test candidat, non ajouté au tableau : somme conservée à chaque tick et identifiant unique dans exactement un journal comme propriétaire à chaque instant.
    - Questions de jeu, formulées en termes de jeu (à poser à JF, rien n'est supposé). (J1) Pendant que le vaisseau est en route entre deux zones, où est-il pour le monde : encore dans la zone de départ (visible et attaquable là-bas), nulle part (introuvable, hors de toute portée), ou dans l'espace entre les deux, où un autre vaisseau pourrait l'intercepter ? (J2) Qui peut agir sur lui pendant le trajet : son capitaine peut-il encore donner des ordres, et ces ordres l'atteignent-ils avec le délai de la liaison ? Un joueur à bord peut-il y jouer une scène en personne ? (J3) Les capteurs des deux zones peuvent-ils le voir en route, et avec quel délai, sachant que l'information n'arrive qu'après le délai physique ? (J4) Que se passe-t-il si la zone d'arrivée est isolée, sans liaison, ou si l'arrivée est retardée : le vaisseau reste-t-il en route indéfiniment, et quelqu'un en est-il informé ? (J5) Le vaisseau peut-il être arrêté, dérouté ou détruit en route, et par qui ? Ces cinq questions décident de E1, E2 ou d'une troisième option ; les points techniques ci-dessus n'ont de sens qu'une fois J1 à J3 tranchées.
  - **(2) Genre des faits de création et de disparition.** Option G-a : genre `system` (mécanique de simulation, comme `bubble.opened`, décision faits système et sécurité). Conséquences : cohérent avec la décision acceptée ; mais un fait `system` n'est pas une action du jeu, or la création d'un vaisseau (construction) ou la disparition d'un vaisseau (destruction, C9 E9 : `entity.destroyed`, genre `world`, émis par la bulle) est un résultat du monde. Option G-b : genre `world` (conséquence d'une règle sourcée, `produced_by` = la règle). Conséquences : alignée sur C9 E9 qui a déjà classé `entity.destroyed` en `world` ; le fait garde sa règle d'origine ; la propriété de bulle reste `system`. Option G-c : genre selon la cause : `world` quand une règle du jeu crée ou détruit (construction, destruction), `system` quand c'est de la mécanique (création de l'entité d'un personnage à la connexion, échec de matérialisation). Conséquences : deux schémas par fait ou un schéma à genre variable, test d'émission plus complexe. Proposition : G-b pour le cas général, avec G-c seulement si un cas d'usage montre une création purement mécanique ; à valider par JF.
  - **(3) Émetteur.** Aucun acteur n'émet de fait (règle du noyau) et le système n'émet pas de fait `world` (format des faits ; décision faits système et sécurité § conséquences). Option M-a : le moteur du monde émet le fait, comme pour `entity.destroyed` dans C9 (E9 : « bulle (entités possédées) », qui désigne la bulle comme source, à préciser). Conséquences : le fait `world` a un émetteur dont le genre est `world` ; il faut déclarer `x-emitters` en conséquence ; la bulle n'est pas un émetteur déclaré aujourd'hui (les faits de bulle sont émis par le moteur du monde). Option M-b : le validateur d'intentions émet à l'issue d'une intention validée (comme `player.control.reassigned`). Conséquences : adapté à une création demandée par un acteur ; inadapté à une disparition due à une règle sans intention. Option M-c : une nouvelle entité émettrice dédiée (comme la passerelle de sessions), limitée à ces types. Conséquences : surcroît de composants et de tests négatifs pour peu de gain. Proposition : M-a pour la disparition et la création produites par une règle, `causation_id` renvoyant à l'intention éventuelle ; la bulle ne devient pas émetteur, EN-T10 testant le refus de tout autre émetteur ; à valider par JF.
  - **(4) Contenu.** Création : identifiant d'entité, propriétaire (région ou bulle), motif nommé issu d'un registre en données, composants initiaux entiers (ou leur référence). Option C-a : composants initiaux dans le fait (le rejeu reconstruit l'entité sans autre source ; fait plus gros). Option C-b : seulement l'identifiant, le propriétaire et le motif, les composants étant posés par des faits ultérieurs (fait petit, mais une entité existe un instant sans composant, déjà autorisé par Q12). Disparition : identifiant, motif nommé ; aucune donnée de l'entité si la pierre tombale (Q4) la porte ; question de savoir si le fait emporte la dernière valeur des composants (utile à la conservation : les quantités détenues doivent être transférées ou détruites par des faits de conservation nommés avant ou avec la disparition, CO-I2). Pas de chaîne affichable (EN-E12, A12). Création et disparition dans le même tick : l'ordre d'inscription fait foi (cas limite). Le motif est un identifiant du registre, jamais un texte. Proposition : C-a pour la création (autoportant, rejeu de région seule), motif obligatoire, quantités détenues soldées avant la disparition ; à valider par JF. Collision de vocabulaire : ces faits d'entité sont distincts des faits de création et de destruction d'une quantité (conservation) ; deux noms de types distincts sont à prévoir.
- **Q7** (fermée par décision de JF du 2026-11-21) Maximum d'entités par région : paramétrable en données ; refus à la création sans modification d'état, consigné au journal de sécurité hors rejeu (D2) ; valeur à fixer après le premier banc d'essai.
- **Q8** (fermée par décision de JF du 2026-11-21, par la voie des blocs d'identifiants attribués à la création de la région) Un bloc d'identifiants est attribué à une région par un fait journalisé à sa création, inscrit après l'en-tête de son journal. L'identifiant de région (56 bits dans la clé de hasard) n'a plus à tenir dans l'identifiant d'entité. Cohérent avec `docs/decisions/2026-11-20-regions-et-bulles.md` : les régions sont créées à la demande, avec un identifiant déterministe dérivé du lieu ; le fait d'attribution est le premier fait du journal après l'en-tête, donc le rejeu d'une région reste autonome. Cette décision ne parle ni de fusion ni de déplacement d'identifiant ; une entité déplacée garde le sien. Points à spécifier, sans valeur chiffrée :
  - (a) Ordre d'attribution quand plusieurs régions sont créées dans le même tick : proposition, par identifiant de région croissant (EN-E14, EN-T29), à valider par JF.
  - (b) Compteur global de blocs : état du monde, entré dans l'instantané (EN-E15, EN-T30).
  - (c) Épuisement d'un bloc ou du compteur global : refus D2 (EN-E16, EN-T31).
  - (d) Taille du bloc : donnée, valeur ouverte (question à JF ; à fixer après le premier banc d'essai, avec Q7).
- **Q9** (fermée par décision de JF du 2026-11-21) Propriété pendant une scène et tick local d'une bulle. Une scène qui se termine puis une nouvelle scène ouverte plus tard au même endroit, avec les mêmes participants, sont deux scènes distinctes : chaque ouverture reçoit un nouvel identifiant de bulle, jamais réutilisé ; le tick local repart de 0 à chaque ouverture. À la fermeture d'une bulle, chaque entité qu'elle possède revient à sa région par un fait explicite (`bubble.ownership_changed`) avant la clôture ; la notion de « libération de l'identifiant de bulle » disparaît puisqu'un identifiant n'est jamais réutilisé. Effet visible pour le joueur : oui, indirect : une scène met temporairement des entités sous le contrôle d'une bulle. Débloque : EN-E08, EN-E09, EN-E19, EN-E20, EN-T11 à T14, EN-T33. Reste ouvert, dans `temps-logique-et-ticks.md` : l'attribution de l'identifiant (Q10) ; la portée de TL-T03 est tranchée (Q9 fermée, TL-T03a et TL-T03b, à valider par JF).
- **Q10** (ouverte) Termes de glossaire à créer (non créés) : « entité » / `Entity` ; « identifiant d'entité » / `EntityId` ; « propriétaire d'une entité » / `Owner` ; « entité active » / `ActiveEntity` ; « pierre tombale » / `Tombstone` ; « bloc d'identifiants » / `IdBlock`. Effet visible pour le joueur : non. Bloque : tout code. Proposition à valider par JF : ajouter ces termes au glossaire après validation de la spécification.
- **Q11** (fermée par décision de JF du 2026-11-21) Valeur de N et seuils des tests chiffrés : même N que les autres composants du noyau (à reprendre de `specs/noyau/hasard-a-compteur.md`).
- **Q12** (fermée par décision de JF du 2026-11-21) Entité sans composant : autorisée, jamais active d'elle-même ; sa disparition est un fait comme les autres.
- **Q13** (fermée par décision de JF du 2026-11-21) Index des échéances : l'instantané contient les tables de composants et les échéances ; l'index est reconstruit à partir d'elles.

### Collisions de vocabulaire et de portée relevées

- **`PermanentId` contre identifiant d'entité** : le premier est une donnée de jeu falsifiable de la coque (numéro OMI), le second un identifiant du noyau ; risque de confusion dans le registre des vaisseaux et le transpondeur (Q3, fermée pour le personnage ; `PermanentId` comme composant reste à valider).
- **Identifiant de personnage et transmission du journal de bord (C11)** : le joueur change de personnage seulement par transmission ; l'identifiant d'entité du personnage ne change pas ; seul le lien compte–personnage change (Q3, EN-E17, EN-E18).
- **« Région » dans la clé de hasard contre « région » dans l'identifiant de fait** : deux usages du même mot avec des largeurs différentes (56 bits de contexte, `<région>` dans l'identifiant de fait) ; l'identifiant d'entité n'en dépend plus (Q8).
- **« Entité » dans `conservation.md`** : un fait de création ou de destruction y porte un champ « entité » ; ce sens (qui crée ou détruit une quantité) n'est pas la création d'entité ici (Q6).
- **« Création »** : création d'entité contre création de quantité (CO).
- **« Propriété »** : propriété d'une entité par une bulle ou une région contre propriété d'un bien (propriétaire d'un vaisseau, identité modifiable) (Q3, Q6).
- **« Actif »** : entité active d'un tick contre « suivi actif » du régime d'amplification (A4) (Q5).
- **Identifiant de bulle jamais réutilisé (TL-I2, EN-E19)** contre TL-T03 (« même contenu, même graine, même journal local ») : l'identifiant de bulle entre dans le contexte de hasard (`hasard-a-compteur.md`) ; deux ouvertures ne tirent pas les mêmes nombres (`temps-logique-et-ticks.md`, Q9, fermée : TL-T03 remplacé par TL-T03a et TL-T03b, à valider par JF).

## 8. Sources

Aucune source de jeu : ce composant ne porte aucune règle de jeu. Aucune entrée de `docs/sources.bib` n'est citée.

Pistes à vérifier (non consultées, aucune entrée créée dans la bibliographie, statut a-verifier à créer avant toute citation) :

- Indices à génération (generational indices) des systèmes entité-composant, pour l'allocation sans réutilisation et la détection de références périmées : source à trouver.
- Files de priorité ordonnées par échéance pour planifier des réveils : source à trouver.
