# Composant du noyau : modèle conceptuel de données (MCD) de la tranche verticale

- Statut : proposé (rédigé par Claude ; le MCD lui-même est validé par JF le 2026-11-22, série 20 du relevé)
- Date : 2026-11-22
- Origine : validation du MCD par JF le 2026-11-22 ; remplace la version du même jour fondée sur un `.mcd` unique

## 1. Objet et méthode

Ce document garde ce que les vues ne disent pas : pour chaque association, le fait créateur, le fait terminateur et la source ; les contraintes non dessinables, sous forme d'exigences numérotées, chacune avec un test candidat (sans code). Il ne tranche rien.

**La structure (entités, attributs, associations, cardinalités) vit uniquement dans `specs/noyau/mcd/*.mcd`** (6 vues, Mocodo 4.3.3 ; chaque association figure dans une seule vue). Le relevé des réponses de JF est le fichier « reponses » du dossier `specs/noyau/mcd/` ; en cas d'écart, les vues font foi. Les questions tranchées par JF ne figurent plus ici.

Vérification des vues (aussi faite par `tools/verifier.sh`) :

```bash
mocodo --input specs/noyau/mcd/1-personnes-organisations.mcd --output_dir /chemin/de/sortie
```

Conventions :
- Faits : seuls les noms déjà au glossaire ou dans `2026-11-22-rattachements-tranche-verticale.md` (RV, « proposé ») sont cités. « non nommé » : l'événement existe, aucun nom de fait. Les noms sont figés au codage de la règle qui les porte (`2026-11-22-workflow-gherkin.md`, section 9). Un acteur n'émet jamais de fait ; les faits sont émis par le moteur du monde ou le système.
- Fait « aucun » : la source n'en prévoit pas.
- DJF sN = décision de JF du 2026-11-22, série N du relevé.
- Sigles des décisions acceptées (préfixe `docs/decisions/`) : GS = `2026-11-20-gouvernance-statuts.md` ; IV = `2026-11-20-identite-vaisseau.md` ; SV = `2026-11-20-systemes-vaisseau.md` ; MD = `2026-11-20-mel-et-depart.md` ; GL = `2026-11-20-generation-des-lieux.md` ; AU = `2026-11-20-authentification.md` ; JB = `2026-11-20-journal-de-bord.md` ; OC = `2026-11-21-journal-original-copie-acces.md` ; SC = `2026-11-21-succession-et-captivite.md` ; AI = `2026-11-21-acces-interfaces-topologie.md` ; PU = `2026-11-22-personnage-unique-et-journal-transmis.md` ; RB = `2026-11-21-complement-robot-assistant.md`. RV = `2026-11-22-rattachements-tranche-verticale.md` (acceptée).

## 2. Associations

### Vue 1 : personnes, équipages, organisations (`1-personnes-organisations.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| RÉGIR_ÉQUIPAGE | fondation : non nommé | révision des statuts : non nommé | GS ; DJF s3 |
| RÉGIR_ORGANISATION | fondation : non nommé | révision des statuts : non nommé | GS ; DJF s3 |
| CAPTURER_PAR_ÉQUIPAGE | non nommé | non nommé | SC 7 à 12 ; DJF s5 |
| CAPTURER_PAR_ORGANISATION | non nommé | non nommé | SC 7 à 12 ; DJF s5 |
| DÉTENIR_AUTORITÉ_ÉQUIPAGE | nomination, élection, héritage : non nommé | destitution, fin de mandat : non nommé ; `character.death.occurred` | GS ; PU 4 ; DJF s6 ; rejet `organization.authority_not_conferred` |
| DÉTENIR_AUTORITÉ_ORGANISATION | non nommé | non nommé ; `character.death.occurred` | GS ; DJF s6 |
| PRÊTER_ALLÉGEANCE_ÉQUIPAGE | non nommé | non nommé | DJF s2, s3 |
| PRÊTER_ALLÉGEANCE_PERSONNAGE | non nommé | non nommé | DJF s19 |
| APPARTENIR_ÉQUIPAGE | admission selon les statuts : non nommé | exclusion : non nommé ; `character.death.occurred` ; dissolution du dernier membre : non nommé | GS ; SC 1 ; DJF s2, s11 |
| CONTRÔLER | création du personnage : non nommé | `player.control.reassigned` ; `player.lineage.ended` | AU 7 ; PU 1, 2, 6 ; DJF s1 |

### Vue 2a : rattachements du vaisseau (`2a-vaisseau-rattachements.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| POSSÉDER_PAR_ORGANISATION | non nommé | changement de propriétaire : non nommé | IV 1 ; PU 5 ; DJF s2 |
| POSSÉDER_PAR_PERSONNAGE | non nommé | changement de propriétaire : non nommé | IV 1 ; PU 5 ; DJF s2 |
| EXPLOITER | non nommé | non nommé | DJF s2, s10 |
| AMARRER | non nommé | `vessel.departure.occurred` | MD 3 ; DJF s7 |
| EN_VOL | non nommé (segment créé par le départ) | non nommé (arrivée) | DJF s13, s19 |
| CONSTITUER_LIEU | `vessel.registration.completed` (proposé) | aucun | RV 5 ; DJF s7 |
| COMMANDER | non nommé (conféré par le propriétaire) | non nommé ; `character.death.occurred` | OC 3 ; SC 1 ; DJF s4, s5, s8 |

### Vue 2b : type, systèmes, composants, alarmes, trajectoire (`2b-vaisseau-equipements-trajectoire.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| SUIVRE | non nommé (départ, poussée, arrivée créent les segments) | aucun (segments immuables, historique conservé) | DJF s13, s16 |
| COMPRENDRE_SYSTÈME | non nommé | non nommé | SV 1 ; DJF s13 |
| ÊTRE_DE_TYPE | non nommé | aucun | DJF s13 |
| INTÉGRER_COMPOSANT | non nommé | non nommé (démontage) | SV 1 ; DJF s15 |
| DÉPOSER_COMPOSANT | non nommé | non nommé (réinstallation) | DJF s15 |
| CONCERNER | non nommé (alarme émise) | aucun | SV 3 ; DJF s14 |

### Vue 3 : lieux, positions, interfaces (`3-lieux-interfaces.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| SE_TROUVER_PERSONNAGE | `character.place.entered` (proposé) | `character.place.left` (proposé) | RV 5 ; DJF s7 |
| SE_TROUVER_ROBOT | non nommé | non nommé | DJF s10, s11 |
| SE_TROUVER_MÉMOIRE | non nommé | non nommé | DJF s11 |
| ÉQUIPER_ROBOT | non nommé | non nommé | DJF s8 |
| ÉQUIPER_LIEU | non nommé | non nommé | AI 1 ; DJF s7 |
| RELIER | non nommé | non nommé | AI 1 à 5 ; DJF s8 |

### Vue 4 : journal, robot, mémoire (`4-journal-robot.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| DÉTENIR_DROITS | `logbook.rights.granted` (proposé) | `logbook.rights.transferred` | SC 1 ; PU 2, 5, 7 ; DJF s1 |
| PLACER_ORIGINAL | `logbook.original.placed` (proposé) | aucun (l'original reste dans le vaisseau) | OC 1, 3 ; PU 5 ; DJF s9 |
| CONTENIR_ENTRÉE | `logbook.entry.recorded` | aucun (entrée immuable) | OC 8 ; JB |
| ÉCRIRE_PERSONNAGE | `logbook.entry.recorded` | aucun | JB ; DJF s15 |
| ÉCRIRE_ROBOT | `logbook.entry.recorded` | aucun | JB ; DJF s15 |
| ANNOTER | `logbook.entry.annotated` | aucun | OC 8 ; DJF s9 |
| RÉDIGER_ANNOTATION | `logbook.entry.annotated` | aucun | OC 8 ; DJF s9 |
| JOINDRE_PIÈCE | non nommé (pièce remplacée par une nouvelle) | aucun (pièce immuable) | OC 4 ; DJF s10, s11, s16 |
| SERVIR_JOURNAL (attribut : date de synchronisation) | `robot.logbook.linked` (proposé) | `robot.body.destroyed` | RB ; RV 4 ; DJF s9 |
| PORTER_MÉMOIRE | `robot.memory_module.installed` | `robot.memory.transferred` | PU 7 ; SC 12 ; DJF s10 |

La fidélité du robot n'a ni association ni fait : elle se déduit (robot, journal servi, détenteur des droits ; RV 4). La copie du robot est une notion dérivée : les entrées du journal servi jusqu'à la date de synchronisation portée par SERVIR_JOURNAL ; elle n'est pas une entité (DJF s9, RV 4).

### Vue 5 : juridiction (`5-juridiction.mcd`)

| Association | Fait créateur | Fait terminateur | Source |
|---|---|---|---|
| CONTENIR_LIEU | non nommé (génération du lieu) | aucun | GL ; DJF s18 |
| CONTRÔLER_LIEU | non nommé | non nommé | DJF s18 |
| ÉDICTER | non nommé (le règlement naît édicté) | aucun | DJF s18 |
| S_APPLIQUER | non nommé | non nommé | DJF s18 |

## 3. Exigences et tests candidats

Chaque exigence reprend une contrainte des en-têtes des vues. Elle devient un test du noyau (« chaque exigence devient un test »). Les tests candidats décrivent un scénario, sans code.

**Vue 1**

- **MCD-1.** Des statuts régissent un équipage ou une organisation, exactement l'un des deux. *Test : enregistrer des statuts liés aux deux, puis à aucun : les deux cas sont refusés ; un lien à un seul est accepté.*
- **MCD-2.** Un captif l'est d'un équipage ou d'une organisation, au plus l'un des deux. *Test : capturer un personnage par un équipage, puis tenter de le capturer aussi par une organisation : refus.*
- **MCD-3.** Un personnage exerce au plus une fonction : autorité dans un équipage, autorité dans une organisation, ou commandement (un ou plusieurs vaisseaux comptent pour une fonction). *Test : nommer chef d'une organisation un commandant : refus ; lui faire commander deux vaisseaux : accepté ; ajouter une autorité d'équipage : refus.*
- **MCD-4.** Un seul chef par équipage ou organisation ; plusieurs intérimaires possibles. *Test : nommer un second chef : refus ; nommer deux intérimaires : accepté.*
- **MCD-5.** L'allégeance personnelle concorde avec celle de l'équipage du personnage, si celui-ci en a une. *Test : un membre d'un équipage allié à A prête allégeance à B : refus ; sans allégeance d'équipage : accepté.*
- **MCD-6.** Un équipage qui perd son dernier membre est dissous. *Test : retirer le dernier membre (mort ou exclusion) : l'équipage n'existe plus, un fait de dissolution est émis (nom à fixer au codage).*

**Vue 2a**

- **MCD-7.** Le propriétaire d'un vaisseau est un personnage ou une organisation, exactement l'un des deux. *Test : lier un vaisseau aux deux, puis à aucun : refus ; un seul : accepté.*
- **MCD-8.** Un vaisseau est amarré (AMARRER) ou en vol (EN_VOL), exactement l'un des deux ; EN_VOL est maintenu par le moteur à partir des faits de mouvement. *Test : après `vessel.departure.occurred`, le vaisseau n'est plus amarré et a un segment en cours ; après l'arrivée, l'inverse ; aucun état intermédiaire observable.*
- **MCD-9.** Le commandement est conféré par le propriétaire (ses statuts si c'est une organisation) et compte comme une fonction. *Test : un tiers sans autorité tente de nommer un commandant : rejet `organization.authority_not_conferred` ; le propriétaire se nomme lui-même : accepté.*

**Vue 2b**

- **MCD-10.** Un composant est dans un système ou déposé dans un lieu, exactement l'un des deux. *Test : démonter un composant : il est dans un lieu et dans aucun système ; le déclarer dans les deux : refus.*
- **MCD-11.** Un seul état par composant : l'état réel ; ce qu'un personnage en sait est une croyance (modèle des connaissances). *Test : un composant en panne ; la requête du client ne renvoie que la croyance du personnage du joueur, jamais l'état réel.*
- **MCD-12.** Un segment de trajectoire ne porte que ses paramètres ; les lieux de départ et d'arrivée sont dans les faits de mouvement ; la destination annoncée est une pièce « plan de vol ». *Test : un plan de vol annonce B, le vaisseau arrive en C : le segment ne contient aucune destination, la pièce reste inchangée, l'arrivée est dans le fait de mouvement.*
- **MCD-13.** La position d'un vaisseau en vol se calcule à un instant donné ; elle n'est jamais stockée par tick. *Test : deux calculs de la position au même tick, sur le même journal de faits, donnent le même résultat ; aucun fait de position n'est émis à chaque tick.*

**Vue 3**

- **MCD-14.** Une interface est fixée à un lieu ou à un robot (sa prise), exactement l'un des deux. *Test : fixer une interface aux deux, puis à aucun : refus.*
- **MCD-15.** Un module de mémoire est dans un robot ou dans un lieu, exactement l'un des deux. *Test : installer un module dans un robot : il quitte son lieu ; le retirer : il est dans un lieu.*
- **MCD-16.** Les interfaces d'un vaisseau sont celles du lieu qu'il constitue. *Test : l'ensemble des interfaces d'un vaisseau égale celui de son lieu ; un déplacement du vaisseau ne les change pas.*
- **MCD-17.** Lire le journal : se trouver dans le lieu d'une interface reliée au journal suffit ; aucune association personnage–interface. *Test : un personnage dans un lieu relié par un chemin d'interfaces lit l'original ; dans un lieu non relié : refus ; le commandant hors du lieu n'a pas de droit propre de lecture.*
- **MCD-18.** Un personnage et un robot se trouvent chacun dans exactement un lieu à tout instant. *Test : après toute séquence de `character.place.entered` / `left`, chaque personnage a un lieu et un seul.*

**Vue 4**

- **MCD-19.** L'auteur d'une entrée est un personnage ou un robot, exactement l'un des deux ; personne d'autre n'écrit dans le journal. *Test : une entrée avec un auteur autre est refusée ; sans auteur, refusée ; avec les deux, refusée.*
- **MCD-20.** Entrées, annotations et pièces sont immuables ; une nouvelle pièce remplace l'ancienne, l'historique reste. *Test : toute tentative de modifier ou supprimer une entrée est rejetée ; ajouter une pièce de même type garde l'ancienne lisible.*
- **MCD-21.** La fidélité du robot se déduit : robot, journal servi, détenteur des droits. *Test : après `logbook.rights.transferred`, le robot est fidèle au nouveau détenteur sans autre fait émis.*
- **MCD-22.** Un journal a un détenteur de droits (un seul) ; un personnage détient les droits sur un journal au plus. *Test : accorder à un personnage un second journal : refus.*
- **MCD-23.** Un vaisseau abrite au plus un original de journal. *Test : placer un second original dans un vaisseau : refus.*

**Vue 5**

- **MCD-24.** Les règlements des lieux englobants s'appliquent aux lieux contenus (cumul). *Test : un règlement sur la station s'applique à un quai qu'elle contient ; un règlement du quai ne s'applique pas à la station.*
- **MCD-25.** Chaque règlement est édicté par exactement une organisation et s'applique à au moins un lieu. *Test : créer un règlement sans organisation ou sans lieu : refus.*

## 4. Impacts sur l'existant (liste, aucun changement)

Le code, les schémas et les `.feature` ne sont pas modifiés ici ; un `.feature` validé par JF ne se modifie qu'avec son accord.

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| `crates/kernel/src/kernel.rs` (l. 44, 144, 218), `crates/kernel/tests/acceptance.rs` (l. 80-90) | `assign_robot(vessel, robot)` lie le robot au vaisseau ; le robot sert un journal | Remplacer par le lien robot → journal (`robot.logbook.linked`) |
| Étape `le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"` : 21 occurrences dans les quatre `.feature` (`journal_de_bord` 12, `succession` 6, `memoire_robot` 2, `personnage` 1) et sa définition dans `acceptance.rs` | Formulation fondée sur le lien robot–vaisseau | Voir la proposition ci-dessous |
| `journal_de_bord.feature` (règles sur la copie du robot), `memoire_robot.feature` (synchronisation, `robot.memory.transferred`) | « Copie datée de sa dernière synchronisation » : la copie est une notion dérivée du journal servi | Reformuler (accord de JF) ; vérifier la cohérence avec la date de SERVIR_JOURNAL |
| `succession.feature` | La fidélité passe par `logbook.rights.transferred` | Compatible avec la fidélité déduite ; aucun fait de fidélité à ajouter |
| `schemas/facts/logbook.entry.recorded.v1.schema.json` | `logbook` désigne aujourd'hui le vaisseau : il doit devenir l'identifiant du journal. `category` manque. L'entrée d'un personnage porte une affirmation structurée (`2026-11-22-entrees-structurees-du-journal.md`). `author` reste un identifiant d'entité ; le validateur vérifie qu'il désigne un personnage ou un robot, exactement l'un des deux (MCD-19) | Faire évoluer le schéma (nouvelle version) après validation de JF |
| Code et schémas | Aucune occurrence de « fidèle » ou « fidélité » dans `crates` | Rien |
| `specs/cas-usage/` C1 (Q11), C3 (Q12), C4 (Q10) | Les notes libres sont supprimées (décision acceptée sur les entrées structurées) | Questions renvoyées à la décision (fait) |
| `specs/cas-usage/` C1, C3, C4 | Falsification par second journal, face à PLACER_ORIGINAL (0,1 par vaisseau) | Voir la question ouverte « nature du journal secret (C5) » |
| `docs/experience-joueur.md` (l. 130) | Renvoie au journal sans mentionner l'auteur | Aucune action |

**Proposition d'un jeu d'étapes (non appliquée).** La reformulation « dont "R1" est le robot » est refusée : ambiguë, et elle impose tout le décor à chaque règle. Convention retenue : `docs/decisions/2026-11-22-workflow-gherkin.md`, section 9. Chaque étape est un `Étant donné` qui ne pose que des faits du monde ; une règle ne combine que celles dont elle a besoin.

| Étape | Faits qui la réalisent |
| --- | --- |
| A. `le vaisseau "Aube"` | `vessel.registration.completed` (le lieu du vaisseau est créé) |
| B. `le journal de "Alma", dont l'original est à bord de "Aube"` | `logbook.rights.granted` (droits à Alma), `logbook.original.placed` (original dans Aube) |
| C. `le robot "R1", qui sert le journal de "Alma"` | `robot.logbook.linked` (fidélité déduite, aucun fait de fidélité) |
| D. commandement : `"Alma" est capitaine de "Aube"`, `"Boris" est membre de l'équipage`, `"Boris" est désigné successeur par les statuts` | faits de commandement, d'équipage et de statuts : non nommés à ce jour, à proposer au codage |
| E. propriété : `"Alma" possède 500 crédits` | fait de crédit existant |
| F. présence à bord : `"Alma" est à bord de "Aube"` | `character.place.entered` (`character.place.left` pour quitter) |

Dépendances : B suppose A (l'original est placé dans un vaisseau immatriculé) ; C suppose B (le robot sert un journal existant).

Étapes utilisées, règle par règle :

| Fichier, règle | Étapes |
| --- | --- |
| `journal_de_bord`, entrées du robot (JB, OC 5) | A, B, C |
| `journal_de_bord`, entrée fausse du joueur (JB, point 2) | A, B |
| `journal_de_bord`, entrée non modifiable, seulement annotable (OC 8) | A, B ; le scénario « le robot ne peut pas modifier » ajoute C |
| `journal_de_bord`, original lisible à bord (OC 3) | A, B, F ; le captif hors du vaisseau : B et la présence ailleurs (F, `character.place.left`) |
| `journal_de_bord`, copie datée du robot (OC 2, SC 9) | A, B, C ; le captif sans son robot : présence ailleurs (F) |
| `journal_de_bord`, ravisseurs et copie (SC 7, 8, 9) | A, B, C et la captivité (fait à nommer) |
| `succession`, mort et désignation par les statuts (SC 1) | A, B, C, D |
| `succession`, abandon sans acceptation (SC 2, 6) | A, B, C, D |
| `succession`, seul le journal est transmis (PU 4, 5) | A, B, C, D, E ; le dernier exemple (détenir le journal sans autorité) : B et les statuts (D) seulement |
| `personnage`, un seul personnage (PU 1, 2) | premier exemple : A, B, C, D ; second exemple : le contrôle du joueur seulement |
| `memoire_robot`, mémoire d'un robot détruit (PU 7, SC 11) | A, B, C, E ; entrées et nouveau robot : étapes propres à la règle |

Les étapes de commandement (D) et de captivité n'ont pas de fait ni de nom arrêté : elles se proposent règle par règle, au codage.

## 5. Questions ouvertes

- **Arbitrage entre niveaux de juridiction** (guilde, État) : règle de jeu à sourcer, hors de ce document. Déclencheur : première règle qui fait appliquer deux règlements en conflit.
- **Nature du journal secret (C5).** Le journal secret du cas C5 et la falsification par second journal s'opposent à PLACER_ORIGINAL (0,1 par vaisseau) : où se trouve ce journal, est-ce un second original, un autre type de document, un objet du monde ? Déclencheur : la règle de falsification.
