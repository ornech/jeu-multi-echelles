# Composant du noyau : entités

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : G1

Ce document est un brouillon. Aucune valeur non décidée n'y est tranchée : chaque point de conception est une question ouverte (section 7) avec une proposition « à valider par JF ». Les propositions ne font pas foi.

## 1. Objet

Définir l'entité du noyau : un identifiant stable (entier non signé de 64 bits, c'est le champ « entité » de la clé de hasard), son cycle de vie (création, disparition, jamais de réutilisation), son propriétaire (une région ou, pendant une scène, une bulle) et ce qui la rend « active » dans un tick. L'entité n'est que l'identifiant ; son état vit dans des tables typées par composant, ordonnées, sans hachage. Le composant garantit que l'identifiant est unique sur tout le monde, alloué de façon déterministe, jamais tiré au hasard, et qu'une entité a un propriétaire et un seul à chaque instant.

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
- **EN-E04** Un identifiant n'est jamais réutilisé après la disparition de l'entité (proposition Q2).
- **EN-E05** Une valeur d'identifiant hors plage, ou une allocation qui dépasserait la plage, est refusée ; jamais tronquée (D2).
- **EN-E06** L'état d'une entité est stocké dans des tables par composant, ordonnées par identifiant ; aucune table hachée.
- **EN-E07** La création, la disparition et le transfert de propriété sont des faits journalisés (noms et contenu : Q6).
- **EN-E08** À tout instant, une entité a un propriétaire et un seul (une région ou une bulle).
- **EN-E09** Une bulle ne modifie jamais une entité qu'elle ne possède pas.
- **EN-E10** L'ensemble des entités actives d'un tick est une fonction de l'état seul.
- **EN-E11** La structure d'allocation et l'index des échéances sont reconstruits à l'identique depuis un instantané.
- **EN-E12** Aucune donnée affichable dans l'état des entités.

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
| sortie | contribution à l'instantané | tables de composants, propriétaires, état d'allocation, échéances (selon Q5, Q13) |

## 4. Invariants

- **EN-I1** Un identifiant d'entité tient dans 64 bits non signés ; toute valeur hors plage est refusée, jamais tronquée.
- **EN-I2** Deux entités distinctes n'ont jamais le même identifiant, y compris après disparition de l'une d'elles (si Q2 est retenue comme proposée).
- **EN-I3** L'identifiant alloué est une fonction de l'état d'allocation seul (aucun hasard, aucune horloge, aucun ordre d'exécution parallèle).
- **EN-I4** Chaque entité vivante a exactement un propriétaire : l'ensemble des propriétaires partitionne l'ensemble des entités vivantes.
- **EN-I5** Une bulle ne produit de fait que pour les entités qu'elle possède.
- **EN-I6** L'ensemble des entités actives d'un tick ne dépend que de l'état (tables, échéances, faits reçus à ce tick selon Q5) : ni historique d'exécution, ni hasard, ni horloge.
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
| `EN-T04` | EN-I3 | Le même scénario, régions traitées dans deux ordres d'exécution différents, alloue les mêmes identifiants (selon Q1). | métamorphique |
| `EN-T05` | EN-E04, EN-I2 | Après la disparition d'une entité, mille créations suivantes n'allouent jamais son identifiant. | propriété |
| `EN-T06` | EN-E05 | L'épuisement de la plage d'allocation est refusé, état inchangé, refus au journal de sécurité, aucun fait au journal rejoué. | négatif |
| `EN-T07` | EN-E05, Q7 | La création de la (max + 1)-ième entité d'une région est refusée, état inchangé. | négatif |
| `EN-T08` | EN-E06, EN-I8 | Le parcours de chaque table de composants est en ordre d'identifiant croissant, quel que soit l'ordre d'insertion. | propriété |
| `EN-T09` | EN-E07 | Chaque création, disparition et transfert produit exactement un fait du type convenu, valide contre son schéma, avec `x-emitters` et `x-kinds` déclarés. | propriété |
| `EN-T10` | EN-E07 | Un fait de création émis par un acteur autre que l'émetteur déclaré est refusé. | négatif |
| `EN-T11` | EN-E08, EN-I4 | Après toute suite de créations, transferts et disparitions, chaque entité vivante a un propriétaire et un seul. | métamorphique |
| `EN-T12` | EN-E08 | Un transfert d'une entité vers deux propriétaires dans le même tick est refusé (le second), état du premier intact. | négatif |
| `EN-T13` | EN-E09, EN-I5 | Une bulle qui tente de modifier une entité de la région ou d'une autre bulle est refusée ; l'état est inchangé. | négatif |
| `EN-T14` | EN-E09 | Le changement de bulle dans la même région est un fait de changement de propriété (C9, E8) et non une modification directe. | propriété |
| `EN-T15` | EN-E10, EN-I6 | Deux états identiques (même empreinte) au même tick produisent le même ensemble actif, quel que soit l'historique pour y parvenir. | métamorphique |
| `EN-T16` | EN-E10 | La définition de l'entité active n'appelle ni horloge ni générateur (contrôle statique et test de reproductibilité). | propriété |
| `EN-T17` | EN-I7, HC-I6 | L'ajout d'une entité inactive à un tick ne change ni l'ensemble actif ni l'ordre relatif des autres (voir HC-T13). | métamorphique |
| `EN-T18` | HC-T16 | Deux entités actives de même clé « ordre-tick » sont départagées par identifiant croissant (voir HC-T18). | propriété |
| `EN-T19` | EN-E10 | Une entité dont l'échéance de réveil est supérieure au tick n'est pas active ; une dont l'échéance est ≤ tick l'est (si Q5 retient l'échéance). | propriété |
| `EN-T20` | EN-E11, EN-I9 | Restaurer un instantané puis rejouer donne la même empreinte d'état que le rejeu complet, allocation et échéances comprises. | porte |
| `EN-T21` | EN-E11 | L'index des échéances reconstruit depuis l'instantané est identique à l'index de l'exécution d'origine. | propriété |
| `EN-T22` | EN-I11 | Après disparition, aucun composant ni aucune échéance ne subsiste pour l'identifiant. | propriété |
| `EN-T23` | EN-E12, EN-I10 | Aucun type de composant ni de fait d'entité ne déclare de champ chaîne affichable (contrôle de schéma). | négatif |
| `EN-T24` | EN-E06 | Aucune table d'entités n'utilise de structure hachée (contrôle statique, règle D2/no_std). | négatif |
| `EN-T25` | A1, porte G1 | Même graine, même journal d'entités sur N graines. | porte |
| `EN-T26` | Q1 | Après déplacement d'une entité entre régions, son identifiant est inchangé et le propriétaire est la région d'arrivée (selon Q1). | propriété |
| `EN-T27` | Q1 | Après fusion de deux régions, aucun identifiant n'est dupliqué (selon Q1). | propriété |
| `EN-T28` | Q4 | Coût mémoire de la pierre tombale, pour 100 000 entités disparues, mesuré et comparé à la valeur retenue (seuil : Q4, Q11). | propriété |

## 6. Cas limites

- Plage d'identifiants épuisée dans une région (compteur local plein) : refus, jamais rebouclage (EN-T06).
- Création et disparition de la même entité dans le même tick : ordre d'inscription des faits = ordre « ordre-tick ». L'entité n'a pas existé avant la création ni après la disparition ; à préciser (Q5, Q6).
- Entité qui change de région pendant qu'elle appartient à une bulle : le propriétaire est la bulle ; le transfert vers une autre région est une suite de faits à ordonner (Q9).
- Fermeture d'une bulle dont des entités sont encore possédées : leur retour à la région est un fait de transfert (TL-I2 évoque la réutilisation de l'identifiant de bulle fermée : Q9).
- Entité sans aucun composant : vivante, propriétaire défini, jamais active par elle-même (Q12).
- Deux entités actives à clé « ordre-tick » égale : voir EN-T18.
- Instantané pris à un tick où une entité vient d'être créée ou supprimée : l'état d'allocation est celui d'après le tick (à vérifier avec le composant « journal et instantanés »).
- Fusion de régions : unicité des identifiants (EN-T27) ; la région fusionnée reçoit son identifiant de région selon la décision sur les régions (Q8).
- Disparition d'une entité référencée par un autre composant (identifiant dans une table d'un autre composant) : la référence devient une référence vers une entité disparue ; son traitement relève des règles ; ouvert (Q4).
- Rejeu depuis un instantané d'une région dont le compteur d'allocation a été modifié par un refus (refus hors rejeu : le compteur ne bouge pas, EN-T06).

## 7. Questions ouvertes

Pour chaque question : l'effet visible pour le joueur (oui/non et lequel), la proposition « à valider par JF », ce qui est bloqué. Toutes les propositions ci-dessous sont à valider par JF.

- **Q1** Structure de l'identifiant et allocation. Effet visible pour le joueur : non (aucun identifiant n'est affiché, A12) ; indirect pour le coût de déplacement et de fusion de régions. Bloque : EN-E01 à EN-E03, EN-T02 à EN-T04, EN-T26, EN-T27, la spécification des régions.
  - Option A : compteur par région, identifiant de région dans les bits hauts, compteur local dans les bits bas. Avantages : allocation locale à la région, sans coordination ; rejeu d'une région indépendant. Risques : la largeur des bits hauts doit contenir l'identifiant de région (Q8) ; une entité déplacée conserve les bits de sa région d'origine, donc les bits hauts n'indiquent plus le propriétaire ; à la fusion, les compteurs des régions d'origine continuent d'exister (il faut conserver tous les compteurs) ; la plage locale est finie (Q7).
  - Option B : compteur global unique. Avantages : unicité triviale, aucune largeur à répartir. Risques : l'allocation dépend de l'ordre global entre régions, ce qui couple les journaux de régions pourtant indépendants ; le rejeu d'une région seule ne suffit plus à régénérer ses identifiants ; goulot de coordination si les régions tournent en parallèle.
  - Option C : compteur par région, avec identifiant de région dans les bits hauts, plus un compteur global de repli pour les entités déplacées ou fusionnées. Risque : deux mécanismes à tester ; complexité.
  - Proposition à valider par JF : option A, sous réserve de la réponse à Q8 sur la largeur de l'identifiant de région. Ne rien figer avant.
- **Q2** Réutilisation d'un identifiant après disparition. Effet visible pour le joueur : oui, indirect : une réutilisation pourrait faire confondre deux entités dans un journal de bord, un dossier d'enquête ou un historique transmis (C11). Bloque : EN-E04, EN-I2, EN-T05. Proposition à valider par JF : jamais de réutilisation (compteur seulement croissant), ce qui évite les pierres tombales pour l'unicité.
- **Q3** Lien avec `PermanentId` et avec l'identifiant d'un personnage de joueur. Effet visible pour le joueur : oui : la continuité d'identité d'un vaisseau (identité permanente de la coque, décision d'identité du vaisseau) et la transmission du journal de bord (seul moyen de changer de personnage, C11) touchent ce que le joueur perçoit comme « le même » objet ou personnage. Bloque : toute entité représentant un vaisseau ou un personnage ; les composants correspondants.
  - `PermanentId` (glossaire, section Vaisseau, `docs/decisions/2026-11-20-identite-vaisseau.md`) désigne un numéro attaché à la coque, modelé sur le numéro OMI. C'est une donnée du jeu (falsifiable, avec traces) ; l'identifiant d'entité est un objet du noyau, jamais affiché. Les deux portées sont distinctes.
  - Proposition à valider par JF : l'identifiant d'entité est interne et sans signification de jeu ; `PermanentId` est un composant de l'entité vaisseau (pas son identifiant) ; l'identifiant du personnage d'un joueur est l'identifiant d'entité, et la transmission du journal de bord ne change pas l'identifiant d'entité du personnage prédécesseur. Collision à trancher par JF (voir ci-dessous).
- **Q4** Pierre tombale et contenu. Effet visible pour le joueur : oui, indirect : une trace d'entité disparue peut servir à une enquête ou à un fait historique ; sans trace, une référence tardive vers une entité disparue serait indécidable. Bloque : EN-E07, EN-I11, EN-T22, EN-T28.
  - Option A : aucune pierre tombale (le compteur croissant garantit l'unicité) ; la disparition vit dans le journal.
  - Option B : pierre tombale minimale : identifiant, tick de disparition, motif (entiers uniquement). Estimation de coût à vérifier par mesure, non mesurée : environ 20 à 30 octets par pierre, soit 2 à 3 Mo par 100 000 entités disparues, sans compter les arbres ordonnés.
  - Proposition à valider par JF : option B limitée à identifiant, tick et motif, avec mesure au banc d'essai G1 ; décision sur la purge après mesure.
- **Q5** Définition de l'entité active d'un tick. Effet visible pour le joueur : oui, indirect : une entité active se met à jour à ce tick ; une définition trop étroite retarde des conséquences visibles, une trop large coûte du temps de calcul. Bloque : EN-E10, EN-I6, EN-I7, EN-T15 à T19, HC-T13, HC-T16.
  - Candidate (a) : échéance de réveil planifiée ≤ tick, dans une table ordonnée (tick d'échéance, identifiant).
  - Candidate (b) : fait reçu à ce tick pour l'entité (arrivée d'un fait cible).
  - Candidate (c) : variable paresseuse à évaluer (dépassement d'un seuil, régime d'amplification, voir A4).
  - Candidate (d) : union de (a), (b) et (c).
  - Ce que la définition doit garantir au tri « ordre-tick » : dépendre de l'état seul (EN-I6) ; être calculable sans parcourir toutes les entités (coût en k actifs, O(k log k) pour le tri) ; ne pas changer l'ordre relatif des autres entités quand une entité absente du tick est ajoutée ou retirée (EN-I7, HC-T13) ; fournir un ensemble stable à égalité de clé (départage par identifiant, HC-T16, HC-T18) ; ne pas dépendre de l'ordre d'insertion.
  - Structure d'index proposée : table ordonnée (tick d'échéance, identifiant d'entité) ; reconstruite à l'identique depuis un instantané (EN-T21).
  - Piste à vérifier (non consultée) : indices à génération pour les systèmes entité-composant.
  - Proposition à valider par JF : (d), avec (a) comme seule définition obligatoire en G1.
- **Q6** Nom et contenu des faits de création, de disparition et de transfert. Effet visible pour le joueur : non directement ; oui, indirect, par le journal de bord et les croyances dérivées. Bloque : EN-E07, EN-T09, EN-T10, les schémas dans `schemas/facts/`.
  - Cohérence avec le format v1 : types existants non consultés en détail (`value.transferred`, `assertion.learned`, `region.checkpointed`, faits de bulle : ouverture, fermeture, changement de propriété). Noms proposés : `entity.created`, `entity.removed`, `entity.ownership_transferred` (version 1). Contenu : identifiant d'entité, propriétaire (région ou bulle, genre et identifiant), motif nommé issu d'un registre pour création et disparition.
  - Point à trancher : le fait de bulle « changement de propriété » du format v1 est-il le même fait que `entity.ownership_transferred`, ou deux faits ? Risque de doublon (voir les collisions).
  - Proposition à valider par JF : un seul fait de transfert, partagé avec la bulle ; un fait de création distinct d'un fait de création de quantité (CO).
- **Q7** Maximum d'entités par région et comportement au dépassement. Effet visible pour le joueur : oui : au dépassement la création est refusée (par exemple l'apparition d'une entité dans la zone), ce qui peut empêcher une action du joueur ou d'une règle. Bloque : EN-E05, EN-T06, EN-T07.
  - Proposition à valider par JF : maximum paramétrable en données ; refus à la création sans modification d'état, consigné au journal de sécurité hors rejeu (D2) ; valeur à fixer après le premier banc d'essai (cible G1 : 100 000 entités au total, répartition par région non décidée).
- **Q8** Largeur de l'identifiant de région. La clé de hasard réserve 56 bits à l'identifiant de région ou de bulle (contexte 8 + 56), l'identifiant d'entité n'a que 64 bits. Une région identifiée sur 56 bits ne peut pas tenir dans les bits hauts d'un identifiant d'entité avec un compteur utile. Effet visible pour le joueur : non. Bloque : Q1, option A. Proposition à valider par JF : fixer par décision la largeur de l'identifiant de région pour l'allocation, ou utiliser un index de région plus court distinct de l'identifiant de région dans le journal.
- **Q9** Propriété pendant une scène et identifiant de bulle. Effet visible pour le joueur : oui, indirect : une scène de combat ou d'abordage met temporairement des entités sous le contrôle d'une bulle. Le TL-I2 de `specs/noyau/temps-logique-et-ticks.md` (non consulté pour ce brouillon, à vérifier) évoque un identifiant de bulle fermée réutilisable : à vérifier la cohérence avec une entité qui garde le contexte « bulle » dans sa clé de hasard. Bloque : EN-E08, EN-E09, EN-T11 à T14. Proposition à valider par JF : à la fermeture, tout transfert de retour est un fait explicite avant la libération de l'identifiant de bulle.
- **Q10** Termes de glossaire à créer (non créés). « entité » / `Entity` ; « identifiant d'entité » / `EntityId` ; « propriétaire d'une entité » / `Owner` ; « entité active » / `ActiveEntity` ; « pierre tombale » / `Tombstone` (selon Q4). Effet visible pour le joueur : non. Bloque : tout code (le glossaire doit précéder le code). Proposition à valider par JF : ajouter ces termes au glossaire une fois la spécification validée.
- **Q11** Valeur de N (graines) et seuils des tests chiffrés (EN-T02, EN-T11, EN-T25, EN-T28). Effet visible pour le joueur : non. Bloque : le plan de code. Proposition à valider par JF : même N que les autres composants du noyau (valeur à reprendre du composant « hasard à compteur »).
- **Q12** Entité sans composant. Effet visible pour le joueur : non. Proposition à valider par JF : autorisée, jamais active d'elle-même ; sa disparition est un fait comme les autres.
- **Q13** Index des échéances : dans l'instantané ou reconstruit. Effet visible pour le joueur : non. Bloque : EN-T20, EN-T21 et la taille de l'instantané. Proposition à valider par JF : l'instantané contient les tables de composants et les échéances ; l'index est reconstruit à partir d'elles.

### Collisions de vocabulaire et de portée relevées

- **`PermanentId` contre identifiant d'entité** : le premier est une donnée de jeu falsifiable de la coque (numéro OMI), le second un identifiant du noyau ; risque de confusion dans le registre des vaisseaux et le transpondeur (Q3).
- **Identifiant de personnage et transmission du journal de bord (C11)** : le joueur change de personnage seulement par transmission ; il faut dire si l'identifiant d'entité du personnage change (Q3).
- **« Région » dans la clé de hasard contre « région » dans l'identifiant de fait** : deux usages du même mot avec des largeurs différentes (56 bits de contexte, `<région>` dans l'identifiant de fait) (Q8).
- **« Entité » dans `conservation.md`** : un fait de création ou de destruction y porte un champ « entité » ; ce sens (qui crée ou détruit une quantité) n'est pas la création d'entité ici (Q6).
- **« Création »** : création d'entité contre création de quantité (CO).
- **« Propriété »** : propriété d'une entité par une bulle ou une région contre propriété d'un bien (propriétaire d'un vaisseau, identité modifiable) (Q3, Q6).
- **« Actif »** : entité active d'un tick contre « suivi actif » du régime d'amplification (A4) (Q5).
- **Identifiant de bulle fermée réutilisable (TL-I2)** contre identifiant d'entité jamais réutilisé (Q9).

## 8. Sources

Aucune source de jeu : ce composant ne porte aucune règle de jeu. Aucune entrée de `docs/sources.bib` n'est citée.

Pistes à vérifier (non consultées, aucune entrée créée dans la bibliographie, statut a-verifier à créer avant toute citation) :

- Indices à génération (generational indices) des systèmes entité-composant, pour l'allocation sans réutilisation et la détection de références périmées : source à trouver.
- Files de priorité ordonnées par échéance pour planifier des réveils : source à trouver.
