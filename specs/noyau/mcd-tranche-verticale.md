# Composant du noyau : modèle conceptuel de données (MCD) de la tranche verticale

- Statut : proposé (rédigé par Claude le 2026-11-22 ; non validé par JF)
- Date : 2026-11-22
- Origine : demande de JF du 2026-11-22 (changement de priorité) ; mise à jour du 2026-11-22 d'après le retour de JF sur le MCD, consignée dans `2026-11-22-rattachements-tranche-verticale.md` (RV, proposée)

## 1. Objet et méthode

Décrire, en Merise, les entités et associations de la tranche verticale (journal de bord, robot, succession, personnage) à partir de `specs/noyau/entites.md` et des décisions acceptées. Ce document **ne tranche rien lui-même** : là où les sources se contredisent ou se taisent, il le dit et pose la question à JF (section 5). Les points tranchés par JF le 2026-11-22 sont repris d'après RV (proposée, non acceptée : elle ne fait pas foi tant que JF ne l'a pas acceptée).

**La structure (entités, attributs, associations, cardinalités) vit uniquement dans `specs/noyau/mcd-tranche-verticale.mcd`** (Mocodo 4.3.3). Le présent document garde ce que le `.mcd` ne dit pas : le pourquoi, les faits, les sources, les questions. Une association y est désignée par son nom dans le `.mcd`.

Commande qui génère le SVG (répertoire de sortie au choix) :

```bash
mocodo --input specs/noyau/mcd-tranche-verticale.mcd --output_dir /chemin/de/sortie
```

Elle écrit `mcd-tranche-verticale.svg` et `mcd-tranche-verticale_geo.json`. Pour un PNG ou un PDF, ajouter `--svg_to png` ou `--svg_to pdf`.

Conventions :
- « Fait créateur » et « fait terminateur » : seuls les faits déjà nommés au glossaire sont cités, ou proposés dans RV (« proposé »). « non nommé » : la décision exige l'événement, aucun nom de fait n'existe. « aucun » : la source n'en prévoit pas.
- Les cardinalités marquées « sans source » dans les questions (section 5) sont des lectures provisoires du `.mcd`.
- Les entités sont des identifiants (`.claude/rules/noyau.md`, EN-E17, EN-T32). Un acteur n'émet jamais de fait : les faits ci-dessous sont émis par le moteur du monde ou le système.
- Sigles de sources : JB = `2026-11-20-journal-de-bord.md` ; OC = `2026-11-21-journal-original-copie-acces.md` ; SC = `2026-11-21-succession-et-captivite.md` ; PU = `2026-11-22-personnage-unique-et-journal-transmis.md` ; RB = `2026-11-21-complement-robot-assistant.md` ; GS = `2026-11-20-gouvernance-statuts.md` ; IV = `2026-11-20-identite-vaisseau.md` ; AU = `2026-11-20-authentification.md` ; AI = `2026-11-21-acces-interfaces-topologie.md` ; MD = `2026-11-20-mel-et-depart.md` ; GL = `2026-11-20-generation-des-lieux.md` ; CR = `2026-11-22-consignation-reactive-du-robot.md` (proposée, ne fait pas foi) ; RV = `2026-11-22-rattachements-tranche-verticale.md` (proposée, ne fait pas foi).

## 2. Entités : sources et remarques

Les attributs sont dans le `.mcd`.

| Entité | Source | Remarque |
|---|---|---|
| JOUEUR | AU 7 ; PU 1 ; RV 1 | compte, hors du monde ; appareils et sessions hors tranche |
| PERSONNAGE | EN-E17, EN-T32 ; PU 6 ; SC 7 | statut : joué / PNJ ; état : vivant, mort, captif |
| VAISSEAU | IV 1 ; entites.md | identité permanente distincte de l'identifiant |
| PANNEAU | OC 1 (« tableau de bord ») ; MD 2 (« panneau d'alarmes ») | un ou deux objets : C8, Q8 |
| ROBOT | RB ; AI 1 | |
| JOURNAL | JB ; OC 1 | original ; entrées ordonnées |
| COPIE | OC 2 | |
| ENTRÉE | OC 5, 8 ; JB | contenu : identifiant de message et paramètres, ou texte libre |
| ANNOTATION | OC 8 | |
| PIÈCE | OC 4 (manifeste) ; RV 6 | types « manifeste » et « données de vol » : déclaration de JF du 2026-11-22 ; liste non fermée ; « données de vol » sans autre source (à vérifier) ; rattachement : Q7 |
| ÉQUIPAGE | GS ; entites.md | organisation à statuts |
| STATUTS | GS | |
| MÉMOIRE | PU 7 ; SC 12 | module de mémoire du robot |
| ORGANISATION | SC 7 à 12 | ravisseurs |
| LIEU | GL | |

L'« Autorité » n'est pas une entité dans les sources : c'est le fait qu'un personnage détient un pouvoir de décision selon des statuts (GS : « recevoir un journal ne donne aucune autorité »). Elle est modélisée par l'association porteuse DÉTENIR_AUTORITÉ ; la désignation par les statuts passe par RÉGIR (pas d'association propre).

## 3. Associations : faits, sources, questions

| Association (nom du `.mcd`) | Fait créateur | Fait terminateur | Source | Questions |
|---|---|---|---|---|
| CONTRÔLER (un PNJ n'a pas de joueur) | création du personnage : non nommé | `player.control.reassigned` (transmission) ; `player.lineage.ended` (fin de lignée) | PU 1, 2, 6 ; AU 7 ; EN-E18 | C6 |
| APPARTENIR_ÉQUIPAGE | admission selon les statuts : non nommé | exclusion : non nommé ; `character.death.occurred` | GS ; SC 1 | Q5 |
| RÉGIR | fondation : non nommé | révision : non nommé (statuts remplacés) | GS (« toute organisation a des statuts ») | |
| DÉTENIR_AUTORITÉ (porteuse) | nomination, élection, héritage…, selon les statuts : non nommé | destitution, fin de mandat : non nommé ; `character.death.occurred` | GS ; PU 4 ; `organization.authority_not_conferred` (rejet) | Q6 |
| EXPLOITER | non nommé | non nommé | aucune source explicite ; IV ; MD 1 | Q5 |
| COMMANDER | non nommé | non nommé ; `character.death.occurred` ; `player.control.reassigned` ? | OC 3 ; SC 1 | C7, Q3 |
| POSSÉDER_VAISSEAU | non nommé (identité modifiable) | changement de propriétaire : non nommé | IV 1 ; PU 5 | Q10 |
| COMPORTER_PANNEAU | non nommé | non nommé | OC 1 ; MD 2 | C8, Q8 |
| PLACER_ORIGINAL (emplacement physique, distinct des droits) | `logbook.original.placed` (proposé) | aucun : après un abandon l'original reste dans le vaisseau | OC 1, 3 ; PU 5 ; RV 2, 3 | Q4 |
| DÉTENIR_DROITS (distinct de l'emplacement) | `logbook.rights.granted` (proposé) | `logbook.rights.transferred` | SC 1 ; PU 2, 5, 7 ; RV 2 | C6 |
| CONTENIR_ENTRÉE (composition) | `logbook.entry.recorded` | aucun : une entrée n'est ni modifiable ni supprimable | OC 8 ; JB | |
| ANNOTER | `logbook.entry.annotated` | aucun | OC 8 | |
| ÉCRIRE_PERSONNAGE, ÉCRIRE_ROBOT (exactement un des deux par entrée) | `logbook.entry.recorded` | aucun | JB (auteur par entrée) ; glossaire (`author`) | |
| REPRODUIRE | non nommé | non nommé | OC 2 (synchronisation : point ouvert de OC) | Q4 |
| DÉTENIR_COPIE | non nommé | `robot.body.destroyed` ? | OC 2 ; SC 7 ; RB | C4 |
| SERVIR_JOURNAL | `robot.logbook.linked` (proposé), à la mise en service | `robot.body.destroyed` | RV 4 ; RB | Q2 |
| PORTER_MÉMOIRE | `robot.memory_module.installed` | `robot.memory.transferred` | PU 7 ; SC 12 ; RB | |
| SE_TROUVER (« à bord » = se trouver dans le lieu du vaisseau) | `character.place.entered` (proposé) | `character.place.left` (proposé) | glossaire (`robot.not_with_captain`) ; GL ; `.feature` ; RV 5 | |
| CONSTITUER_LIEU (un vaisseau est un lieu mobile) | `vessel.registration.completed` (proposé) : l'immatriculation crée le lieu | aucun | RV 5 | |
| AMARRER (vaisseau amarré en lieu, quai) | non nommé | `vessel.departure.occurred` | glossaire (quai d'amarrage) ; MD 3 ; RV 5 | |
| CAPTURER | non nommé | non nommé | SC 7 à 12 | |
| AUPRÈS_DE (robot auprès d'un personnage : lieu) | non nommé | non nommé | SC 7 ; `robot.not_with_captain` | C4 |

**Fidélité du robot : aucune association, aucun fait.** Le robot est fidèle au personnage qui détient les droits sur le journal qu'il sert : fidélité déduite en suivant SERVIR_JOURNAL puis DÉTENIR_DROITS (RV 4). Quand les droits changent (`logbook.rights.transferred`), la fidélité suit sans autre fait.

**PIÈCE : aucune association** (rattachement non tranché, RV 6, Q7).

Aucune association Robot–Vaisseau n'est modélisée : aucune source ne la fonde. L'idée d'un fait « affectation du robot au vaisseau » est **annulée** (décision de JF du 2026-11-22). Le code existant (`assign_robot` dans `crates/kernel/src/kernel.rs`) reste en place pour l'instant, mais il repose sur ce lien non sourcé et devra être revu après acceptation de RV (le robot est lié au personnage, RV 4) ; voir C9.

## 4. Vérifications demandées (sans trancher)

### 4.1 Rattachement du robot, du journal et du vaisseau

État après RV (proposée) : droits sur le journal = personnage (DÉTENIR_DROITS) ; emplacement de l'original = vaisseau (PLACER_ORIGINAL) ; robot fidèle au personnage détenteur des droits (déduite via SERVIR_JOURNAL) ; joueur = compte hors du monde (CONTRÔLER). Le tableau ci-dessous garde les lectures d'origine, pour trace.

| Objet | Rattaché au joueur | Rattaché au personnage | Sources |
|---|---|---|---|
| Robot | oui : fidélité au joueur, seul un acte formel de cession la transfère (RB) ; la mémoire suit le journal (PU 7) | « auprès du capitaine » (position, SC 7), pas un rattachement | RB, PU 7, SC 3 |
| Journal | JB : « transmis au successeur » ; PU 2, 5 : transmis au successeur du joueur | OC 3 : « lié au vaisseau et au capitaine » | contradiction C2 |
| Vaisseau | aucune source | PU 5 : « reste à l'ancien personnage » ; IV : propriétaire | contradiction C1 |

### 4.2 PU 5 face à OC 1 : où est l'original après un abandon ?

**Tranché par JF le 2026-11-22 : lecture (a)** (RV 3). Le texte ci-dessous est conservé pour trace.

- OC 1 : l'original est **dans le vaisseau**, accessible par le tableau de bord ou un terminal.
- PU 5 : le journal est **transmis** au successeur ; le vaisseau **reste** à l'ancien personnage.
- SC 6 : l'abandon est sans acceptation du successeur.

Lectures possibles, **non tranchées** : (a) l'original reste dans le vaisseau de l'ancien personnage ; le successeur ne détient que des **droits** et la copie du robot ; il lit l'original seulement par un chemin d'interfaces (AI 5), sans y avoir accès s'il n'en a pas ; (b) l'original est déplacé avec le journal (alors OC 1 et OC 3 sont à réviser) ; (c) l'original est dupliqué (contredit OC 2 : la copie est celle du robot). Aucune source ne désigne la bonne.

## 5. Questions pour JF

### 5.1 Contradictions

- **C1.** *Tranchée : lecture (a), RV 3.* PU 5 (vaisseau à l'ancien personnage) contre OC 1 et OC 3 (original dans le vaisseau, journal lié au vaisseau et au capitaine), alors que PU 5 et SC 1 transmettent le journal au successeur : où est l'original après un abandon, et qui y accède ? (section 4.2).
- **C2.** *Tranchée : droits = personnage ; emplacement = vaisseau, RV 2.* OC 3 (journal lié au vaisseau et au capitaine) contre JB, PU 2 et PU 7 (journal lié au joueur, transmis avec son successeur) : le journal est-il rattaché au vaisseau, au capitaine (personnage) ou au joueur ?
- **C3.** *Tranchée : robot fidèle au personnage détenteur des droits, RV 4.* RB (robot fidèle au **joueur**) contre SC 7 (robot capturé **avec le capitaine**) et PU 7 (mémoire liée au journal) : à qui est rattaché le robot quand le capitaine est captif et que le joueur change de personnage ?
- **C4.** SC 3 (robot transmis « complet, sans perte ») contre SC 7 (robot capturé avec l'ancien capitaine) : que reçoit le successeur si le robot est détenu ?
  *Déclencheur : la règle de succession avec robot détenu (`succession.feature`, SC 3 et SC 7), au codage de la succession.*
- **C5.** JB (falsification par second journal secret) contre OC 3 et OC 8 (journal unique par vaisseau, entrées non modifiables) : le second journal est-il une entité de même type, avec quels droits ?
  *Déclencheur : la règle « le joueur peut ajouter une entrée fausse » et la règle de falsification par second journal (JB, point 2) ; Q4.*
- **C6.** EN-E18 : `player.control.reassigned` ne porte que des identifiants de personnages ; la transmission du journal et du robot exige un fait de droits (`logbook.rights.transferred`, `robot.memory.transferred`). Faut-il un fait unique ou trois, et dans quel ordre ?
  *Déclencheur : la première règle de succession codée (PU 7) ; la fidélité du robot étant déduite des droits (RV 4), aucun fait de fidélité n'est à ordonner.*
- **C7.** « Capitaine » (OC 3) : rôle défini par les statuts (GS, PU 4) ou lien direct Vaisseau–Personnage ? Le glossaire ne définit pas « capitaine ».
  *Déclencheur : la règle de succession et de statuts (GS, PU 4) ; le terme « capitaine » entre au glossaire avant tout code qui l'utilise.*
- **C8.** « Tableau de bord » (OC 1) et « panneau d'alarmes » (MD 2) : un seul panneau de contrôle ou deux objets ?
  *Déclencheur : la spécification de l'accès au tableau de bord (OC 1), c'est-à-dire la règle de lecture de l'original par chemin d'interfaces (Q-I du `.feature`).*
- **C9.** Le code existant et les `.feature` utilisent « le vaisseau avec son capitaine et son robot » : cette phrase suppose le lien Robot–Vaisseau annulé ; elle devra être reformulée.
  *Déclencheur : acceptation de RV par JF, puis demande de reprise du code et des `.feature` (un `.feature` validé ne se modifie pas sans son accord, règle anti-conflit).*

### 5.2 Cardinalités sans source

- **Q1.** *Tranchée : personnage, RV 2.* Détenteur des droits sur le journal (DÉTENIR_DROITS).
- **Q2.** *Tranchée : un robot par personnage dans la tranche verticale, RV 4.* Nombre de robots par personnage (SERVIR_JOURNAL).
- **Q3.** Nombre de capitaines par vaisseau (COMMANDER), et vaisseaux par capitaine.
  *Déclencheur : règle de succession (qui est capitaine après abandon ou mort).*
- **Q4.** Nombre de journaux par vaisseau (PLACER_ORIGINAL, C5) ; copie : une par robot, une par journal ?
  *Déclencheur : règle de falsification (C5) et règle de synchronisation de la copie (point ouvert de OC).*
- **Q5.** Appartenance d'un personnage à plusieurs équipages (APPARTENIR_ÉQUIPAGE) ; équipages par vaisseau (EXPLOITER).
  *Déclencheur : règles d'admission et d'exclusion (GS) ; en attendant, un seul équipage par personnage dans les exemples.*
- **Q6.** Nombre de titulaires d'une même fonction d'autorité (DÉTENIR_AUTORITÉ).
  *Déclencheur : règle d'intérim et de succession de l'autorité (GS, PU 4).*
- **Q7.** Pièces déclaratives : source des types fixée par JF (RV 6) ; reste le rattachement au journal, à l'entrée ou au vaisseau (PIÈCE) et la durée de vie.
  *Déclencheur : règle sur les échanges avec les autorités (OC 4, OC 6), qui dépend de Q12.*
- **Q8.** Panneau de contrôle : nombre par vaisseau, relation aux terminaux (COMPORTER_PANNEAU).
  *Déclencheur : même que C8.*
- **Q9.** *Tranchée : le vaisseau est un lieu mobile ; « à bord » = se trouver dans le lieu du vaisseau, RV 5.*
- **Q10.** Propriétaire d'un vaisseau : personnage seulement, ou organisation aussi (POSSÉDER_VAISSEAU) ?
  *Déclencheur : règle de cession ou de perte d'un vaisseau (IV, PU 5) ; au plus tard la règle de juridiction (Q12).*
- **Q11.** Faits créateurs et terminateurs « non nommés » (création de CONTRÔLER, et les associations à fait « non nommé » de la section 3) : lesquels doivent exister dans la tranche verticale ?
  *Déclencheur : la règle qui porte chaque lien, au moment où elle est codée (les noms sont alors figés, workflow Gherkin, section 9). Noms proposés : section 3 et RV, section « Faits proposés ».*
- **Q12.** Juridiction : aucune entité dans ce MCD ; OC 6 en dépend, son schéma est un point ouvert.
  *Déclencheur : première règle sur un contrôle, une saisie ou une interrogation par des autorités (OC 6 ; Q-E du `.feature`).*
