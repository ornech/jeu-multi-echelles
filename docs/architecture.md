# Dossier d'architecture — jeu de stratégie multi-échelles

Version : 2026-11-20 (intègre toutes les décisions de `docs/decisions/` à cette date)

Ce dossier est la référence de conception que l'agent IA doit lire avant toute proposition. Il résume les décisions ; en cas de doute, la décision elle-même fait foi (`docs/decisions/README.md`, seules les décisions au statut « acceptée » s'appliquent).

Les références sont citées par leur clé de `docs/sources.bib`, où chacune porte son statut de vérification (`a-verifier`, `consultee`, `verifiee`).

Documents liés :

- `docs/experience-joueur.md` : rôle du joueur, délégation, interaction ;
- `docs/feuille-de-route.md` : phases et portes ;
- `docs/decisions/` : décisions détaillées ;
- `specs/_gabarit-regle.md` : gabarit de spécification de règle.

---

## 1. Vision

Un jeu de stratégie géopolitique avec une dimension tactique, massivement multijoueur, où chaque échelle agit concrètement sur les autres et où les règles viennent de sources réelles.

- **Échelles couplées** : individu, équipage ou vaisseau, station, faction, géopolitique. Les effets remontent (des actions individuelles s'agrègent) et descendent (une décision politique contraint les individus).
- **Réalisme sourcé des comportements** : militaire, social, économique, politique, criminel.
- **Liberté d'action complète** : mentir, voler, escroquer, ou être honnête et loyal ; toute action a des conséquences.
- **Monde ouvert, persistant et autonome.**
- **Graphisme** : sobre, mais beau et immersif.

## 2. Cadre

| Élément | Décision | Fichier |
| --- | --- | --- |
| Lieu | tout le système solaire ; la tranche verticale se limite à une station et deux factions | `2026-11-20-cadre-etendue-epoque.md` |
| Époque | plusieurs générations après les premières colonies ; institutions actuelles transposables | idem |
| Propulsion | fusion à poussée continue, accélération maximale continue 1 g, pointes à 3 g (décision de conception provisoire, acceptée) | `2026-11-25-acceleration-des-vaisseaux.md` |
| Espèces | aucune espèce extraterrestre intelligente ; vie extraterrestre possible sous des formes peu élaborées | `2026-11-20-cadre-especes.md` |
| Peuples et langues | populations humaines divergentes (autochtones, créoles), langages de machines | idem |
| Communications | réseaux de données à portée limitée ; entre zones, délai de la lumière ; zones sans couverture | `2026-11-20-reseaux-portee-limitee.md` |
| Longévité | traitements de longévité coûteux et inégalement accessibles (hypothèse technologique) | `2026-11-20-valeur-de-k.md` |
| Matériaux | durables : usure négligeable sauf réacteur à fusion (flux de neutrons) ; dégradations par dommages externes et erreurs humaines | `2026-11-20-materiaux-et-reparations.md` |

**Portée du réalisme** : les comportements sont sourcés. La physique ne comporte aucune exception ; les seules hypothèses technologiques admises sont celles consignées (propulsion par fusion, longévité, matériaux durables).

Point de départ historique des juridictions : traité de 1967 sur l'espace extra-atmosphérique [@onu1967traite].

## 3. Méthode : développement piloté par spécifications

L'agent IA code ; JF écrit et valide les spécifications, les sources et les tests [@github2025speckit].

1. **Constitution** : `CLAUDE.md` et ce dossier.
2. **Spécification par règle ou fonctionnalité** : gabarit `specs/_gabarit-regle.md`.
3. **Plan puis tâches**, validés par JF avant tout code.
4. **Tests comme contrat** : chaque exigence devient un test.

Principes :

- Règles de jeu (source, données, validation) : `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`.
- La logique est séparée de l'affichage.
- Toute activité du joueur spécifiée nomme ses décisions intéressantes (arbitrage, incertitude, conséquences durables) ; sinon, elle est déléguée ou automatisée.
- L'IA ne décide pas de la conception : une ambiguïté se résout par une question.
- Une décision n'est jamais effacée : elle est remplacée (`/changer-decision`).

## 4. Architecture technique

```mermaid
flowchart TB
    C["Clients (Godot 4, GDScript)<br/>affichage, saisie des intentions"]
    subgraph S["Serveur faisant autorité"]
        B["Bulles<br/>(scènes jouées à vitesse humaine)"]
        F["Canal de faits<br/>faits horodatés, format versionné"]
        A["Arbitre<br/>(réservé, propose sans décider)"]
        M["Moteur du monde (noyau Rust, déterministe)<br/>temps logique · régimes temporels · cohortes et individus<br/>vérité et croyances · provenance · normes"]
        R["Règles sourcées<br/>(données)"]
        J["Journal de faits<br/>+ instantanés"]
        L["Lots Monte-Carlo<br/>sans interface"]
    end
    C -- intentions --> F
    F -- état visible --> C
    B -- faits --> F
    A -. faits proposés .-> F
    F -- faits validés --> M
    M <-- entités engagées --> B
    R --> M
    M --> J
    L --> M
```

- **Noyau** : bibliothèque Rust déterministe, sans interface, testable seule (`docs/decisions/2026-11-21-langage-du-noyau.md`).
- **Serveur** : exécute le noyau ; monde découpé en régions.
- **Client** : client mince ; ne consomme que des projections et des fiches définies par des schémas JSON ; Godot 4, GDScript (`docs/decisions/2026-11-20-frontiere-client.md`, `docs/decisions/2026-11-26-client-godot.md`).
- **Écartés** : Unreal, Unity, Stride, Bevy (`docs/decisions/2026-11-20-frontiere-client.md`).

## 5. Canal de faits et journal

- Toute action passe par un canal qui transporte des **faits horodatés**, jamais des coefficients. Seul le moteur du monde calcule les conséquences.
- Raisons : une seule source de vérité ; traçabilité (*event sourcing*) ; sécurité (on ne fait jamais confiance au client).
- Format des faits versionné dès le premier jour ; instantanés périodiques ; toute décision non déterministe (arbitrage) est elle-même un fait.

## 6. Régimes temporels des variables

Chaque variable déclare en données son régime, ses paramètres et sa source.

| Régime | Exemples | Comportement | Calcul |
| --- | --- | --- | --- |
| Dissipation | peur, rumeur, choc de prix | décroît selon une demi-vie | valeur exacte à la lecture |
| Accumulation | morts, dettes, infrastructures détruites | persiste | modifiée uniquement par un fait |
| Amplification | escalade, grève, révolte | s'auto-renforce au-delà d'un seuil | suivi actif près du seuil |

Références : [@sterman2000business], [@braudel1949mediterranee], [@nunn2008long], [@granovetter1978threshold].

## 7. Temps et synchronisation

- **k = 24** : une heure réelle = un jour du monde, pour tout le monde. Toutes les durées sourcées sont converties avec ce même k.
- **Bulles** : les scènes jouées en personne (combat, négociation, infiltration) ralentissent localement le temps du monde, à vitesse humaine. Une bulle prend la propriété des entités engagées et déclare un lookahead [@wikipedia2026alsp], [@fujimoto1996hlatm].
- **Synchronisation conservatrice**, jamais optimiste : on n'annule pas ce qu'un joueur a vu [@fujimoto2000parallel], [@chandy1979distributed].
- **Lookahead entre régions** : fourni par les délais physiques de communication (délai de la lumière) et de transport.
- **Dilatation locale du temps** en surcharge [@ccp2011tidi].
- **Délais d'information** : règle de jeu. Entre zones, délais physiques ; partout, délais organisationnels et sociaux.

Durées de référence (1 g, poussée continue, t = 2 √(d / a) ; `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`, acceptée ; ligne Terre–Lune : `docs/decisions/2026-11-28-correction-duree-terre-lune.md`, acceptée) :

| Trajet | Temps du monde | Temps réel |
| --- | --- | --- |
| Terre–Mars (distance moyenne) | environ 3,5 jours | environ 3,5 h |
| Terre–Lune | environ 3 h 30 | environ 8 min 40 |
| Stations voisines (environ 10 000 km) | environ 34 min | environ 1 min 25 |

## 8. Connaissance, provenance, langues

### Vérité et croyances (A8)

- Le moteur connaît la vérité ; chaque acteur ne connaît que ce qu'il a appris.
- Chaque organisation tient un **graphe d'assertions** (qui a fait quoi, confiance, sources).
- L'**attribution** est un processus, pas un état binaire [@rid2015attributing].
- Les croyances se propagent par des canaux (rapports, rumeurs, médias, informateurs, réseaux), chacun avec délai, déformation et fiabilité.
- Une anomalie de comportement est une preuve.

### Provenance (A9)

- Toute valeur porte une provenance : pour chaque solde ou stock, des montants entiers par affaire dont la somme égale le solde (au plus N_max entrées, le reste regroupé dans l'affaire nulle). Le moteur appose l'étiquette d'une affaire d'après une table de données ; un transfert prélève sur chaque affaire la part x·a/b par la méthode du plus fort reste, et l'étiquette reste attachée à l'objet qui la porte. Cette vérité n'est lue que par les tests et par les règles d'instruments (audit, analyse d'une marchandise) ; les enquêteurs appliquent la méthode de traçage de leur juridiction [@clayton1816], [@moser2014towards]. Détail : `docs/decisions/2026-11-20-provenance-etiquetage.md`.
- Blanchiment en trois étapes : placement, empilement, intégration [@gafi2026blanchiment].

### Journal de bord

- Document du monde, rempli par le joueur ou, à défaut, par son robot selon un protocole de consignation qui dépend du modèle de robot.
- Chaque entrée porte son auteur. Les entrées du robot sont stockées en identifiant de message et paramètres (A12).
- Peut être exigé ou saisi là où la loi le prévoit ; le joueur peut y ajouter de fausses entrées (mensonge par ajout), mais une entrée existante n'est ni modifiable ni supprimable : elle est seulement annotable (`docs/decisions/2026-11-21-journal-original-copie-acces.md`, point 8) ; le robot de base n'ajoute pas de fausses entrées.
- Contient la mémoire du robot. Se transmet ; sa transmission est le seul moyen de changer de personnage.

### Langues du monde (A14)

- Percevoir un message n'implique pas de le comprendre. Une traduction est une croyance de qualité variable.
- Exception : la traduction fournie par le robot assistant est fidèle et de qualité constante (`docs/decisions/2026-11-21-complement-robot-assistant.md`) ; elle reste une croyance de son destinataire, étiquetée par le protocole de communication, et le robot peut refuser de traduire.
- Distinct de A12 (traduction de l'interface).

## 9. Système d'actions

Les actions sont des combinaisons de primitives appliquées à des propriétés, jamais des actions scriptées [@gdc2017zelda], [@salen2003rules].

| Primitive | Ce qu'elle fait | Traces typiques |
| --- | --- | --- |
| Se déplacer | change la position d'une entité | passage observé, signature |
| Observer | collecte une information | présence repérée |
| Transmettre | envoie une information, vraie ou fausse | message, rumeur |
| Transférer une valeur | paie, vole, donne ; propage la provenance | écriture, déclaration de soupçon |
| Transformer | fabrique, répare, modifie, détruit | registres, débris |
| Contracter | propose, accepte, rompt un accord | contrat, témoins |
| Contraindre | force ou menace | victimes, témoins |
| Dissimuler | masque une trace, change une signature | anomalie si repérée |
| Mobiliser | rejoint, quitte, crée un groupe | effectifs, seuils franchis |
| Signaler | geste visible et coûteux adressé à des publics | réputation par public [@spence1973job], [@gambetta2009codes] |

Propriétés communes : visibilité, coût, légalité par juridiction, gravité morale, publics touchés.

### Délégation et ordres (A11)

- Toute primitive peut être exécutée par un autre acteur que celui qui l'ordonne ; le système distingue toujours l'exécutant de l'ordonnateur.
- Un ordre est un plan structuré : intention, étapes conditionnelles, contraintes, moyens, comptes rendus.
- Ordre détaillé ou ordre de mission [@usarmy2019adp60] ; compte rendu de compréhension avant exécution.
- Ordres permanents pour la routine.
- Le PNJ exécute avec ses croyances, compétences et intérêts (théorie de l'agence [@jensen1976theory]) ; planificateur HTN ou GOAP [@erol1994htn], [@orkin2006three].
- Les comptes rendus passent par les canaux d'information ; ils peuvent être absents, incomplets ou faux.

### Arbitre (réservé, catégorie B)

- Traduit une intention en texte libre en faits proposés ; le moteur valide. Ne crée jamais de règle.
- Le texte libre d'un joueur est une entrée hostile (injection d'instructions).
- Ses décisions sont des faits ; les actions non couvertes sont journalisées pour enrichir les règles.

## 10. Acteurs, normes et organisations

- **Aucune jauge morale** : le moteur ne juge pas, ce sont les autres acteurs qui jugent.
- **Normes et valeurs en données (A13)**, propres à chaque culture, organisation ou individu, sourcées.
- **Réputation par public et par trait** (honnêteté, loyauté, fiabilité, violence), faite des croyances des autres [@axelrod1984evolution], [@greif1993contract].
- **Organisations gouvernées par des statuts en données** : décision, désignation et destitution du chef, intérim, partage des gains, admission, révision. Modèles historiques paramétrables [@leeson2009invisible], [@ostrom1990governing]. Les statuts peuvent être enfreints ; leur respect dépend de la reconnaissance légale, de la légitimité [@weber1922wirtschaft] et du rapport de force [@gambetta1993sicilian].
- **Pouvoir** : s'acquiert par nomination, sélection, fondation, achat ou force [@bueno2003logic], [@mousnier1945venalite].
- **Établissements** (avant-postes, colonies, villes, stations orbitales) : droit écrit et droit appliqué, délinquance située, prix locaux, contrebande émergente, persistance des PNJ matérialisés [@cohen1979social], [@weisburd2015law], [@bhagwati1973theory]. Voir `docs/decisions/2026-11-20-etablissements.md`.
- **Génération des lieux** : un lieu jamais vu reste une simple statistique ; sa fiche est générée au premier besoin de détail, de façon déterministe, sous contrainte des faits établis, par assemblage de modules faits main ; elle est enregistrée comme un fait et le lieu reste ensuite fixe, sans jamais être régénéré. Voir `docs/decisions/2026-11-20-generation-des-lieux.md`.

## 11. Internationalisation (A12)

- Le noyau et le serveur ne produisent jamais de texte affichable : identifiant de message et paramètres typés.
- Format gettext (`.pot`, `.po`), dossier `locale/` du client retenu [@godot2026gettext].
- Pluriels gettext, `msgctxt`, genre grammatical des entités en données, formats régionaux.
- Chaînes sources (`msgid`) en anglais ; français en première traduction.

## 12. Exigences de calcul

### Catégorie A : non négociables

| # | Exigence | Problème évité | Références |
| --- | --- | --- | --- |
| A1 | Hasard à compteur : tirage = f(racine de hasard, entité, région ou bulle, tick local, type de tirage) | parties non rejouables | [@salmon2011parallel] |
| A2 | Entiers ou virgule fixe pour ce qui se compte ; invariants de conservation testés | création ou perte par arrondi | [@kahan1965further] |
| A3 | Multi-résolution : cohortes loin des joueurs, individus à proximité | coût, incohérence entre échelles | [@davis1998multiresolution] |
| A4 | Évaluation paresseuse des régimes temporels | mises à jour inutiles | — |
| A5 | Événements tirés à la demande ; tirages binomiaux ou de Poisson pour les cohortes | un jet par agent et par tick | [@gillespie1977exact], [@gillespie2001approximate], [@gibson2000efficient] |
| A6 | Journal de faits versionné + instantanés | rejeu impossible | — |
| A7 | Simulation sans interface, accélérée, en lot | validation impossible | — |
| A8 | Séparation vérité / croyances | PNJ omniscients | [@rid2015attributing] |
| A9 | Provenance des biens et de l'argent | recel, blanchiment, enquête impossibles | [@gafi2026blanchiment] |
| A10 | Actions par primitives composables, dont « signal » | idées imprévues bloquées | [@gdc2017zelda] |
| A11 | Ordres et délégation | jeu réduit à l'exécution personnelle | [@jensen1976theory] |
| A12 | Internationalisation | traduction impossible après coup | [@godot2026gettext] |
| A13 | Normes et valeurs des acteurs en données | jugement unique et artificiel | [@axelrod1984evolution] |
| A14 | Langues du monde : perception ≠ compréhension | communication universelle irréaliste | — |
| A15 | Le client ne reçoit que les croyances du personnage, jamais la vérité | triche par lecture de la mémoire du client | — |

PNJ exécutant un ordre d'un joueur : toujours simulés individuellement (budget B2).

Coordonnées spatiales : double précision ou origine flottante.

### Catégorie B : interfaces réservées

| # | Mécanisme | Rôle | Références |
| --- | --- | --- | --- |
| B1 | Modèles de substitution calibrés sur le moteur détaillé | résoudre à bas coût sans contredire le détail | [@kennedy2001bayesian] |
| B2 | Budget de calcul par tick, mises à jour multi-fréquences | prioriser ce qui est proche des joueurs | — |
| B3 | Gestion de la zone d'intérêt | bande passante du jeu massif | — |
| B4 | Organisation mémoire orientée données (ECS) | performances | — |
| B5 | Analyse de sensibilité | savoir où précision et sources comptent | [@morris1991factorial], [@sobol2001global] |
| B6 | Arbitre des actions non couvertes | actions incongrues | — |

## 13. Cas d'usage de référence

Tests d'acceptation de l'architecture. Rédaction détaillée : `specs/cas-usage/`.

| # | Cas | Ce qu'il éprouve |
| --- | --- | --- |
| C1 | Raid sur un avant-poste isolé, puis fuite | attribution progressive ; réactions à toutes les échelles |
| C2 | Améliorer le vaisseau avec l'argent d'un braquage | provenance, blanchiment, registres, signature |
| C3 | Financer secrètement une grève sur une station | seuils de mobilisation, cloisonnement, révélation [@frus1969v21d339] |
| C4 | Proposer ses services pour enquêter sur son propre raid | action incongrue, fausses pistes, anomalie comme preuve [@usfa2003firefighter] |
| C5 | Mission confiée à l'équipage (renseignement sur une planète ; achat d'une pièce de moteur après réunion d'une somme) | délégation ; échec, pièce non conforme, capture, fuite avec les crédits, compte rendu absent |
| C6 | Départ sous menace : vaisseau endommagé, alarme peut-être fausse, poursuivant en approche, second qui conteste | vie à bord, liste minimale d'équipements, réparation de fortune, fatigue, quarts, gradient d'autorité, modèle de Reason [@reason1997managing] |
| C7 | Une faction décrète un embargo | influence descendante entre échelles, économie légale, pénuries, moral des équipages, contrebande |
| C8 | Deux joueurs dans la même organisation, l'un conteste le commandement de l'autre | multijoueur, statuts, destitution par vote, mutinerie, tromperie entre joueurs, frontière de sécurité de l'authentification [@leeson2009invisible] |
| C9 | Engagement de flottes : un amiral joueur et des capitaines joueurs dans plusieurs bulles simultanées | militaire avec doctrine, plusieurs échelles jouées en même temps, synchronisation des bulles [@usarmy2019adp60] |
| C10 | Pénurie d'eau sur une station qui dégénère en émeute, sans aucun joueur, simulée en lot | monde autonome, régime d'amplification, calibrage [@granovetter1978threshold] |
| C11 | Capitaine arrêté (y compris à la reconnexion), procès, transmission du journal à un membre d'équipage, tentative d'évasion | succession, transmission, déconnexion, statuts |

### Matrice de couverture

| Primitive ou mécanisme | C1 | C2 | C3 | C4 | C5 | C6 | C7 | C8 | C9 | C10 | C11 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Se déplacer | oui | oui | | oui | oui | oui | oui | var. | oui | oui | oui |
| Observer | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui |
| Transmettre | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui |
| Transférer une valeur | oui | oui | oui | | oui | | oui | oui | | | oui |
| Transformer | | oui | | | oui | oui | | | | | |
| Contracter | | oui | oui | oui | oui | | oui | oui | | | oui |
| Contraindre | oui | var. | var. | | var. (subi) | | oui | var. | oui | oui | oui |
| Dissimuler | oui | oui | oui | oui | oui | | oui | var. | | | oui |
| Mobiliser | | | oui | | | | var. | oui | | oui | |
| Signaler | oui | | var. | oui | | | oui | oui | | oui | |
| Bulle | oui | | | | | | | var. | oui | | var. |
| Plusieurs bulles simultanées, synchronisation conservatrice | | | | | | | | | oui | | |
| Vérité / croyances (A8) | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui | oui |
| Provenance (A9) | oui | oui | | | oui | | oui | | | | |
| Ordres et délégation (A11) | var. | var. | oui | var. | oui | oui | var. | var. | oui | oui | oui |
| Régime amplification | oui | | oui | oui | | | var. | var. | | oui | |
| Multi-résolution (A3) | oui | | oui | | oui | | oui | | oui | oui | oui |
| Tirages de cohorte (A5) | | | oui | | | | oui | | oui | oui | |
| Normes et valeurs (A13) | oui | | var. | oui | var. | oui | oui | oui | oui | oui | oui |
| Le client ne reçoit que des croyances (A15) | | | | | | oui | | oui | oui | | oui |
| PNJ exécutants simulés individuellement (B2) | | | | | oui | | | | | | oui |
| Arbitre (B6, réservé) | | | | var. | var. | | | | | | |
| Vie à bord : fatigue, quarts, gradient d'autorité, liste minimale d'équipements, réparation de fortune | | | | | | oui | | | var. | | |
| Économie légale : marchés, prix, stocks, flux | | | | | | | oui | | | oui | |
| Statuts et décisions d'organisation | | | oui | oui | | | oui | oui | var. | oui | oui |
| Authentification et rattachement compte–personnage | | | | | | | | oui | | | oui |
| Transmission du journal de bord, succession | | | | | | | | var. | | | oui |
| Personnage déconnecté | var. | | | var. | var. | | | var. | var. | | oui |
| Doctrine et commandement militaires | | | | | | | | | oui | | |
| Monde autonome (aucun joueur) | | | | | | | | | | oui | |
| Calibrage et analyse de sensibilité (B5, réservé) | | | | | | | | | | oui | |

« oui » : employé dans le déroulement nominal du cas (y compris ses issues probabilistes) ; « var. » : employé seulement dans une variante ; « (subi) » : la primitive est subie par le personnage ou l'équipage du joueur. Les exigences A1, A6, A7 et A12 sont éprouvées par les critères communs des onze cas ; A2 par C1, C2, C3, C5, C6, C7, C9, C10 et C11 ; A10 par C1, C2 et C4 ; A15 par C6, C8, C9 et C11. C10 se joue sans aucun joueur. Détail : `specs/cas-usage/`, sections 10 de chaque cas.

## 14. Rôle du joueur (résumé)

Détail : `docs/experience-joueur.md`.

- Un seul personnage incarné. Changement de personnage uniquement par transmission du journal de bord, à un PNJ lié, consentant, par un canal disponible.
- Accès aux échelles supérieures par la position acquise ; point de départ : capitaine d'un petit vaisseau, avec 2 à 4 équipiers PNJ et son robot, au milieu d'une situation en cours (`docs/decisions/2026-11-25-point-de-depart-capitaine.md`, proposée).
- Mort rare, jamais instantanée (incapacité, fenêtre de secours, acte délibéré ou abandon) [@dupuy1990attrition].
- Personnage déconnecté : reste dans le monde ; arrestation suspendue jusqu'à la reconnexion ; ne peut pas être tué avant d'avoir pu réagir.
- Objectifs nés de la situation : obligations, attentes, occasions, menaces, ambitions déclarées ; le répétitif se délègue.
- Robot personnel fidèle : accompagnateur, guide, interprète, informateur, tâches simples ; respecte la loi locale sans gêner le joueur ; modifiable, y compris illégalement.

## 15. Décisions ouvertes

- Interaction : dialogue avec les PNJ (3.6), déroulement d'une bulle tactique (3.8) ; direction artistique, 2D ou 3D orthographique (prototypes en phase 5).
- Prix d'un robot de base ; calibrage des obligations périodiques au rythme k = 24.
- Représentation des actes graves (PEGI). La frontière de sécurité de la tromperie entre joueurs est décidée (`docs/decisions/2026-11-20-authentification.md`).
- Accès au client par navigateur : souhaitable, non obligatoire ; export navigateur sous GDScript non vérifié.
- Cibles du banc d'essai de charge (porte G1).
- Nombre maximal d'étiquettes de provenance (paramètre de conception, 8 proposé).

## 16. Format des faits, émission, authentification

- Format v1 des faits : `docs/decisions/2026-11-20-format-des-faits.md` ; schémas dans `schemas/facts/` et `schemas/intents/`.
- Aucun acteur du jeu n'émet de faits : joueurs, PNJ et arbitre émettent des intentions ; seuls des composants serveur émettent des faits, selon les émetteurs autorisés par type (`x-emitters`).
- Journal par région, calé sur les zones de réseau ; chaînage par empreintes ; perceptions individuelles limitées ; lectures par projections ; archivage.
- Authentification : `docs/decisions/2026-11-20-authentification.md` (clé d'appareil, WebAuthn, sessions liées à la clé, TLS 1.3).
