# Décision : complément du robot assistant (rôle, conduite, capacités, langues, tâches, modifications, économie)

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-20-assistant-personnel.md` (acceptée, modifiée par cette fiche : précise et complète, texte intact) ; `docs/decisions/2026-11-20-deconnexion.md` (modifiée par cette fiche, point 7) ; architecture A14 (clause ajoutée, `docs/architecture.md`)
- **Origine** : décisions de JF du 2026-11-21, session de conception menée sur claude.ai (sections 1 à 3, 6 à 9 et 13 à 14 du texte de la session). Arbitrages de JF du 2026-11-22 sur les contradictions avec les décisions du 2026-11-20.

Inspirations de forme : C-3PO (droïde de protocole) et R2-D2 (droïde astromécano). La science-fiction inspire la forme, jamais une règle.

## Contexte

La décision `2026-11-20-assistant-personnel.md` fixe l'essentiel du robot (fidèle, personnage du monde, accompagnateur, guide, interprète, légalité de ses propres actes, modifiable). JF a précisé le 2026-11-21 son rôle, sa conduite, ses capacités, ses langues, ses tâches, ses mises à jour et sa place dans l'économie. Le texte du 2026-11-21 prévaut sur le texte du 2026-11-20 là où ils diffèrent (arbitrages g à k du 2026-11-22). Les sujets traités dans d'autres fiches : protocole commun (`2026-11-21-protocole-commun-robots.md`), journal (`2026-11-21-journal-original-copie-acces.md`), succession et captivité (`2026-11-21-succession-et-captivite.md`), accès par interfaces (`2026-11-21-acces-interfaces-topologie.md`).

## Décision

### 1. Rôle et identité

- Le socle du robot est la **fonction de protocole** : langues, cultures, étiquette. Les autres fonctions (technique, pilotage, etc.) s'ajoutent par **modules**.
- But caché : aider le joueur à apprendre l'univers. Le robot connaît le monde **et les règles du jeu**. Ces règles existent dans le monde sous forme d'une **base « guide »** embarquée (manuel de vie spatiale), avec provenance (A9).
- Forme physique et mode d'expression (parole humaine, signaux machine) : variables selon le modèle.
- Personnalité fixée par le modèle, décrite par des **traits de rôle** (formalisme, prudence, loquacité, etc.). Verbosité réglable par le joueur. Les traits de rôle sont **à sourcer** (voir Points ouverts) ; ils ne relèvent pas de l'exception « fiction documentée ».
- Obtention : selon le point de départ choisi par le joueur (`2026-11-20-acces-aux-echelles.md`).
- Rappel des décisions antérieures, inchangées : accompagnateur, guide, interprète, tâches simples en autonomie ; ne commet pas lui-même d'acte illégal ; exprime sa désapprobation sans s'opposer ; modifiable, y compris illégalement ; n'est pas l'interface entre le joueur et le monde.

### 2. Fidélité et règles de conduite

- Fidèle **au joueur**, pas au personnage ni au propriétaire légal. Volé, il reste fidèle et cherche à revenir. Seul un **acte formel de cession** transfère sa fidélité.
- Légalité : selon le **droit du lieu** où il se trouve, et seulement pour **ses propres actes**. Il peut transporter, se taire, assister passivement.
- Mensonge : jamais, **sauf modification**. Il peut **taire** ses modifications.
- Force physique : **jamais** (il peut s'interposer, fuir, alerter).
- Dénonciation : **jamais spontanée**. Il répond aux contrôles légaux.
- Sa mémoire est **saisissable** par les autorités (mécanisme au point 8 de la présente fiche) et peut servir de preuve contre le joueur.
- Initiatives non demandées : **alerte et conseil uniquement**, jamais d'action.
- Ordre ambigu : demande confirmation si l'enjeu est important, choix prudent sinon.
- L'équipage **ne peut pas** lui donner d'ordres. Un autre joueur peut seulement **lui confier un message** pour son joueur.
- Statut juridique des robots dans le monde : **catégorie spécifique**, ni bien ni personne (le contenu juridique relève du schéma de la juridiction, point ouvert 7).

### 3. Capacités de base (sans module)

- Sens : vision dans le visible, audition, radio et transpondeurs, capteurs étendus (infrarouge, thermique, chimique). Portée **équivalente à celle d'un humain**.
- Mobilité : intérieurs (vaisseau, station) et extérieur planétaire. Ni apesanteur ni vide spatial en base.
- Outil intégré : la **prise d'interface** uniquement (voir `2026-11-21-acces-interfaces-topologie.md`). L'outillage technique (découpe, soudure, extincteur, etc.) passe par des modules.
- Énergie : plusieurs jours d'autonomie, recharge à bord ou en station. Entretien : aucun.
- Dommages : **par composant** (chaque perte retire des capacités précises). Stockage : limité, **extensible par modules**.
- Destruction : voir le point 8 de la présente fiche et `2026-11-21-succession-et-captivite.md`.
- **Bases embarquées par défaut** : cultures et étiquette, droit des juridictions, cartes et navigation, registres publics, guide. Mises à jour : au port, par message (avec les délais du monde), par achat de modules, par piratage (point ouvert a). Elles peuvent contenir des **informations fausses** (périmées, corrompues, piratées) sans que le robot le sache (point ouvert b).
- Enregistrement : il ne consigne durablement que ce que prévoit son **protocole de consignation** (`2026-11-20-journal-de-bord.md`).
- Messages à destinataire unique (comme le message de R2-D2 pour Obi-Wan) : possibles, avec authentification par **biométrie** et **secret partagé**.
- Lieux : le robot peut être détecté par des **scanners**, refusé dans des **zones interdites** par le droit local, refusé par certaines **cultures**.

### 4. Langues et traduction

- Il n'existe pas d'espèce extraterrestre intelligente (`2026-11-20-cadre-especes.md`). Langues non humaines : langues de machines, langues de colonies ayant divergé, communication animale, codes et argots.
- Acquisition d'une langue : **uniquement par les mises à jour du fabricant**.
- Traduction du robot : **fidèle** et de **qualité constante**. Les nuances et risques culturels font l'objet d'un **conseil séparé**. Cette règle est **à sourcer** (source à trouver). Elle n'est pas une « fiction documentée », exception réservée au droit.
- Le **droit du lieu peut interdire** certaines traductions ; une modification lève l'interdit.
- Le robot **traduit les messages entre joueurs** réels de langues différentes, en affichant l'étiquette imposée par le protocole de communication. Il doit pouvoir **refuser** une traduction, notamment si une injection est possible (règle R7, proposée : `2026-11-21-securite-dialogues-generes.md`).
- **Clause A14 (validée par JF le 2026-11-22), ajoutée à `docs/architecture.md`** : « Percevoir un message n'implique pas de le comprendre. Une traduction est une croyance de qualité variable. **Exception : la traduction fournie par le robot assistant est fidèle et de qualité constante (fiche `complement-robot-assistant`) ; elle reste une croyance de son destinataire, étiquetée par le protocole de communication, et le robot peut refuser de traduire.** Distinct de A12 (traduction de l'interface). »

### 5. Tâches et ordres

- Tâches autonomes : réparer et entretenir, garder le vaisseau, reconnaissance, tâches récurrentes simples. Pas d'achat ni de négociation autonome.
- Pilotage : **avec module** uniquement (trajets simples).
- Ordres donnés **par menu et/ou par la voix** (parole libre). Formes : immédiats, conditionnels, enchaînés, permanents (`2026-11-20-delegation-ordres.md`, inchangée : le robot reçoit des ordres du seul joueur).
- Pendant que le joueur dort ou est occupé (1 h réelle = 1 jour du monde) : il exécute les ordres permanents et les tâches récurrentes.
- Capacités **découvertes par l'usage** : aucune fiche n'est affichée au joueur.

### 6. Déconnexion du joueur (modifie `2026-11-20-deconnexion.md`)

Phrase source de JF : « Joueur déconnecté : il poursuit ses tâches à bord. Une mission extérieure est suspendue à la déconnexion. Il ne peut pas être saisi pendant ce temps, par cohérence avec le personnage hors ligne. » Dans cette phrase, **« il » désigne le robot**, non le personnage.

- Le robot poursuit ses **tâches à bord** (ordres permanents à bord, tâches récurrentes).
- Une **mission extérieure est suspendue** à la déconnexion, et le reste **pendant toute la déconnexion** (précision proposée par l'assistant et validée par JF le 2026-11-22).
- Après le « délai long » de `2026-11-20-deconnexion.md`, la mission extérieure est **annulée** et le robot **revient à bord**. Seuls les ordres permanents à bord continuent.
- Le robot **ne peut pas être saisi** pendant la déconnexion, par cohérence avec le personnage hors ligne. La suspension empêche de se déconnecter exprès pour envoyer le robot en mission sans risque.
- Effet sur `2026-11-20-deconnexion.md` : sa ligne « après un délai long, la situation est résolue sans le joueur, selon les ordres permanents de son équipage et de son robot » est précisée par ce qui précède (les ordres permanents du robot ne couvrent plus les missions extérieures). Sa ligne « la vie légale continue (saisie, convocation) » est en friction avec « le robot ne peut pas être saisi » : voir Points ouverts.

### 7. Mises à jour et modifications

- Mises à jour de **sécurité imposables par les autorités** (rappels, conformité).
- Modifications illégales possibles : lever la règle de légalité, autoriser le mensonge, ajouter un module d'intrusion, effacer le traçage (identifiant, numéro de série).
- Toute modification exige **l'accord du joueur**.
- Le robot **sait** qu'il a été modifié et **peut le taire**. Une inspection, un scanner ou une saisie de mémoire peut le révéler.
- **Piratage par un tiers : impossible** (le robot est inviolable). **Effacement de mémoire : impossible.**

### 8. Mémoire : inviolable, saisie par interrogatoire (fiction documentée, provisoire)

Arbitrage de JF du 2026-11-22 (d, e, f), mécanisme proposé par l'assistant et validé par JF :

- La mémoire du robot est **inviolable** et **non effaçable** : ni les ravisseurs ni un tiers ne peuvent la lire ou la détruire par la force informatique. Le texte du 2026-11-21 prévaut sur la condition 3 de `2026-11-20-assistant-personnel.md` (qui prévoyait robot volé, piraté, détruit, mémoire extraite ou saisie) : celle-ci est **modifiée** par la présente fiche.
- Les **autorités obtiennent la mémoire en saisissant le robot**, qui **répond aux contrôles légaux sans mentir** (interrogatoire). Les **ravisseurs ne peuvent pas la lire**. Ce qui distingue les deux : le cadre légal du contrôle, auquel le robot obéit, et non une capacité technique.
- Module de mémoire **intact** : mémoire récupérable et transférable (nouveau corps). Module **détruit** : perte de ce qui n'était pas synchronisé.
- **Fiction documentée, provisoire** : ce mécanisme est une règle juridique sans source disponible. Il est marqué comme tel dans la présente fiche et dans `regles/` (à la création de la règle). Ce qui manque pour le sourcer : prospective juridique sur le statut des robots, la saisie de leurs données, les droits de la personne qui les détient. Il sera remplacé par `/changer-decision` dès qu'une source est trouvée. Cadre : voir « Exception encadrée » ci-dessous.

### 9. Économie et monde

- Marché **fragmenté** entre de nombreux fabricants.
- Marché parallèle : occasion, ferrailleurs (robots récupérés et remis en état), robots volés (un robot assistant volé reste fidèle), contrefaçons de modules.
- Intelligence des robots du monde : **spécialisée**, sans jugement général.
- Les robots ne remplacent pas l'équipage humain, pour quatre raisons cumulées : limites techniques, interdiction légale, coût et fiabilité, méfiance culturelle.
- Perception des robots par les PNJ : **selon la culture**, définie en données avec source.

### 10. Sources et première version

- Robotique : **prospective publiée** ; la hard SF sert d'**inspiration seulement**.
- Droit des robots : **prospective juridique**, complétée par de la **fiction documentée, provisoire**, à remplacer dès qu'une source existe.
- Pistes à vérifier : convention FAL de l'OMI (1965) pour les déclarations à l'arrivée au port [@imo1965fal] ; plan de vol OACI pour les autorisations de survol [@icao2026planvol] ; normes ISO 13482 [@iso13482] et ISO 10218 [@iso10218]. Toutes à vérifier.
- **Première version (tranche verticale)** : fonction de protocole et journal de bord. Plus tard : programmation du robot (ordres), modules, autres robots ordinaires possédés par le joueur. Le modèle de langage n'est **pas retenu** pour la première version : les répliques passent par des modèles de phrase gettext (A12).

## Exception encadrée : fiction documentée, provisoire

Décision de JF : option « droit seulement, marquée, remplaçable ». `CLAUDE.md` n'est pas modifié par l'assistant ; le texte à y ajouter est donné à JF dans la réponse de la session (section « Portée du réalisme »). Contraintes :

1. une règle juridique sans source disponible peut être consignée comme *fiction documentée, provisoire* ;
2. elle est marquée comme telle dans sa fiche et dans `regles/`, et liste ce qui manque pour la sourcer ;
3. elle est remplacée par `/changer-decision` dès qu'une source est trouvée ;
4. l'exception ne s'étend ni aux comportements sociaux, économiques, militaires ou politiques, ni à la physique du cadre.

Proposition, non codée : un contrôle futur de `tools/check_docs.py` refusant toute règle de `regles/` sans source ni marquage « fiction documentée, provisoire ».

## Conséquences

- `2026-11-20-assistant-personnel.md` : passe à « acceptée, modifiée par » cette fiche, texte intact. Sa condition 3 est modifiée (point 8).
- `2026-11-20-deconnexion.md` : passe à « acceptée, modifiée par » cette fiche (point 6).
- `docs/architecture.md` : clause A14 ajoutée (point 4).
- Termes ajoutés au glossaire : fonction de protocole, traits de rôle, base « guide », fiction documentée.
- Les règles nouvelles (conduite, capacités, traduction, mises à jour) deviendront des règles de `regles/` avec source ou marquage, et chaque exigence deviendra un test, après spécification validée dans `specs/`. Aucun code n'est écrit par cette fiche.

## Points ouverts

- **Traits de rôle (zone d'ombre 6)** : source à trouver (prospective ou fiction documentée provisoire). Pour l'instant : à sourcer.
- **Réception radio sans vaisseau (3)** : la radio fait partie des sens de base mais n'est pas retenue parmi ce que le robot conserve sans liaison. Dépend-elle de l'antenne du vaisseau ?
- **Tâches et outillage (4)** : réparer exige l'outillage, qui est un module ; ordres et modules sont reportés après la première version.
- **Schéma de la juridiction (7)** : prochain chantier structurant (légalité, statut des robots, déclarations, valeur du journal, contrôles, saisie de mémoire, traductions interdites, zones interdites, mises à jour imposées).
- **Sources (8)** : rechercher la prospective robotique et juridique ; vérifier les références citées de mémoire. La règle « traduction fidèle et de qualité constante » est à sourcer.
- **Ordres vocaux (9)** : coût côté client d'un modèle de reconnaissance vocale.
- **(a) Piratage comme voie de mise à jour** : le texte liste « par piratage » parmi les voies de mise à jour des bases, alors que le piratage par un tiers est impossible. Lecture retenue : le piratage comme mise à jour est une **modification installée avec l'accord du joueur** (modifications illégales, point 7). Autre lecture possible : un piratage subi à l'insu du joueur, que le point 7 exclut ; ou un piratage de la base (non du robot) à sa source, chez le fabricant ou sur le canal de mise à jour, ce qui ne contredit pas l'inviolabilité du robot mais la rend moins étendue. À trancher par JF.
- **(b) Bases périmées, corrompues ou piratées sans que le robot le sache** : si cela vaut pour les bases de langue, la « qualité constante » de la traduction est en question (une base corrompue produit-elle une traduction fausse, ou la corruption se limite-t-elle aux autres bases ?). Non tranché.
- **Friction avec `deconnexion`** : « la vie légale continue (saisie, convocation) » contre « le robot ne peut pas être saisi pendant la déconnexion ». La phrase source ne parle que du robot ; la saisie du personnage lui-même et la convocation ne sont pas concernées par la phrase. Si la saisie du robot est un acte de la vie légale, la friction demeure. À trancher par JF.
