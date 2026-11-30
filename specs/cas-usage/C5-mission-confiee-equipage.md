# C5 — Mission confiée à l'équipage

- Statut : validé par JF (logique ; sources non vérifiées) ; conservé avec la fixture ramenée à une station par `docs/decisions/2026-11-30-revue-des-cas-usage.md` : la planète et les deux zones réseau sortent du cas, le reste fait foi
- Date : 2026-11-20
- Porte visée : G3 (feuille de route, phase 3, avec C2 et C3 ; décision `2026-11-20-arbitrages-cas-usage.md`, §5)
- Exigences éprouvées : A1, A2, A3, A6, A7, A8, A9, A11, A12 ; variante A13 ; budget B2 pour les PNJ exécutants ; variante B6 (arbitre, réservé)
- Décision de référence : `docs/decisions/2026-11-20-delegation-ordres.md` ; tableau des situations de `docs/experience-joueur.md`, section 2.5
- Cas liés : C1 (le renseignement recueilli prépare un coup que C1 réalise), C2 (l'amélioration du moteur est de même nature que celle de C2). Aucune dépendance d'exécution : C5 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés n'ont pas été contrôlés sur les ouvrages ; aucune clé citée n'a le statut `verifiee` dans `docs/sources.bib`. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`), « intention du commandement » (`CommanderIntent`) le but d'un ordre (`Order`) ; « compte rendu » : `Report` ; « compte rendu de compréhension » : `ConfirmationBrief` ; « robot » désigne le robot assistant (`CompanionRobot`) ; « compte de crédits » désigne un compte de crédits (`CreditAccount`) et « compte utilisateur » le compte d'un joueur (`Account`) ; une affaire (`Affair`) est identifiée par un `correlation_id`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`). N_max désigne le nombre maximal d'entrées par solde ou par stock dans la provenance par montants entiers par affaire (décision `2026-11-20-provenance-etiquetage.md`) : paramètre de conception, 8 proposé, à confirmer par le banc d'essai.

## 1. Résumé

Le capitaine J confie à deux membres d'équipage, par deux ordres de nature différente, une mission de renseignement sur une planète et l'achat d'une pièce de moteur dès qu'une somme sera réunie ; ils exécutent seuls, avec leurs croyances, compétences et intérêts, loin de J. Le cas éprouve tout ce qui peut mal tourner : échec, pièce non conforme, capture, fuite avec les crédits, compte rendu absent.

## 2. Situation de départ

### Lieu

- **Planète P**, avec deux zones de réseau : P1 (couverte : station orbitale, marché, fournisseur Y) et P2 (hors couverture : site de la cible T), qui forme une région isolée, au journal propre, créée à la demande (décision `2026-11-20-regions-et-bulles.md`). Au départ, V est amarré à la station de P1, avec J, A et B à bord.
- **Station S**, zone couverte, où J se rend après avoir donné ses ordres. S et P sont deux zones reliées par une liaison : délai de la lumière selon la distance (paramètre de fixture ; pour mémoire, Terre–Mars : de 3 à 22 minutes selon les positions, soit de 7 à 55 secondes réelles à k = 24, décision `2026-11-20-valeur-de-k.md`).
- Les trajets suivent t = 2√(d/a) avec a = 0,1 g ; pour mémoire, Terre–Mars (distance moyenne) : environ 11 jours du monde, environ 11 h réelles.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine de V |
| A | Membre d'équipage, PNJ ; destinataire de l'ordre de mission ; compétence, loyauté et intérêts propres (paramètres de fixture, cachés à J) |
| B | Membre d'équipage, PNJ ; destinataire de l'ordre détaillé ; mêmes attributs |
| Équipage restant | Membres M1 … Mn, PNJ, restent avec J ; statuts de l'équipage : partage des gains |
| Y | Fournisseur de pièces à P1, PNJ ; honnêteté en paramètre caché |
| E1 … Ep | Employeurs ou clients de P1 qui paient les tâches de B |
| T, SFT | Cible du coup envisagé, à P2, et service de sécurité de son organisation |
| PP | Population de P, cohorte ; marché de P1 |

### Avoirs et état initial

- Un compte de crédits de mission alimenté par J, avec des crédits de frais pour A et des crédits de départ pour B ; somme cible S* au-delà de laquelle B doit acheter (paramètre de fixture).
- Une pièce de moteur de référence X, dont la conformité est définie en données (Q5).
- Le robot R reste avec V.

### Ce que chacun sait au départ

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | Ce qu'il veut ; une croyance, à confiance limitée, sur la compétence et la loyauté de A et B | Leurs vrais paramètres, la situation sur P2, l'honnêteté de Y |
| A | Son ordre, ce que J lui a dit de T | Les desseins de J au-delà de l'ordre |
| B | Son ordre, l'existence de Y | Ce que fait A |
| Y | Son catalogue | Que B est mandaté |
| SFT | Ses routines | A, J |

## 3. Déroulement nominal

1. **E1 — Rédaction des ordres.** J compose deux ordres dans l'éditeur structuré.
   - **Ordre de mission à A** : intention du commandement (`CommanderIntent` : recueillir des informations sur les possibilités d'un coup contre T), contraintes (discrétion, budget de frais, aucun acte violent), moyens (crédits de frais, équipement d'observation), comptes rendus (fréquence, canal, ce qui doit être signalé immédiatement).
   - **Ordre détaillé à B** : étapes (mener une série de tâches ; quand le solde du compte de crédits de mission atteint S*, acheter l'amélioration X chez Y ; la rapporter), contraintes (aucun vol, budget, échéance), moyens (crédits de départ), comptes rendus.
2. **E2 — Compte rendu de compréhension.** Avant d'agir, A et B reformulent leur ordre à J (compte rendu de compréhension, `ConfirmationBrief`). J voit les malentendus et corrige. Nominal : aucun écart.
3. **E3 — Départ de J.** V quitte P pour S (Se déplacer). Les comptes rendus ne parviendront plus qu'à travers les canaux, avec délais.
4. **E4 — Exécution de A.** A gagne P2 (Se déplacer), observe T discrètement (Observer, sous une couverture : Dissimuler) selon un plan que son planificateur construit à partir de ses croyances, et rend compte quand il retrouve une couverture ou par un messager ; les faits de P2 ne rejoignent les autres régions que par ces canaux physiques.
5. **E5 — Exécution de B.** B mène les tâches (Contracter avec E1 … Ep ; recevoir des paiements : Transférer une valeur) ; ses gains portent les montants par affaire des soldes payeurs, prélevés au prorata dans le moteur (décision `2026-11-20-provenance-etiquetage.md`).
6. **E6 — Achat.** Dès que le solde atteint S*, B achète la pièce X chez Y (Contracter ; Transférer une valeur) ; Y la remet (transfert de biens). Le paiement prélève sur le solde de B, pour chaque affaire, la part x·a/b arrondie par la méthode du plus fort reste : Y reçoit ces montants par affaire.
7. **E7 — Retour et montage.** B rapporte la pièce à V ; l'équipage restant la monte (Transformer).
8. **E8 — Comptes rendus.** A et B rendent compte aux échéances de l'ordre, par des canaux qui transmettent avec délai ; les comptes rendus peuvent être incomplets ou faux.
9. **E9 — Clôture.** J évalue : renseignement exploitable, pièce conforme, crédits justifiés. Les ordres prennent fin (`completed`) ; la confiance de J envers A et B évolue, de même que la loyauté de ceux-ci.

## 4. Variantes et échecs

- **V1 — Échec de la mission de A.** La compétence de A ne suffit pas à la difficulté (tirage reproductible) : renseignement vague, erroné ou nul. A peut en rendre compte honnêtement, ou embellir. J peut réessayer, envoyer quelqu'un d'autre ou changer de plan.
- **V2 — Pièce non conforme.** Trois causes distinctes, chacune reconstituable depuis le journal : (a) **erreur de connaissance** de B (il croit la pièce compatible) ; (b) **ordre ambigu** (un terme de l'ordre permet deux lectures ; le compte rendu de compréhension aurait pu l'exposer) ; (c) **fraude du vendeur** (Y livre une pièce non conforme en prétendant le contraire). La non-conformité se découvre au montage ou lors d'une panne ultérieure. J peut retourner chez le vendeur, faire expertiser, enquêter (C5-T07, C5-T11).
- **V3 — Capture de A et interrogatoire.** SFT capture A. Les ravisseurs décident selon leurs intérêts : rançon, interrogatoire, exécution (fait grave, avec témoins et conséquences pour son auteur), retournement, libération. Ce que A sait (dont le projet de J) alimente le graphe d'assertions de SFT. J l'apprend par une demande de rançon, une rumeur ou le silence. Options : payer, monter un sauvetage, négocier, nier le connaître (C5-T13, C5-T14).
- **V4 — Fuite de B avec les crédits.** B garde les crédits (aléa moral) : intérêt, ancienneté, part statutaire, autres options. J l'apprend quand B ne revient pas et que ses comptes rendus cessent. Options : le rechercher, payer un chasseur de primes, renoncer (C5-T15).
- **V5 — Compte rendu absent.** Un compte rendu manque à l'heure convenue : hors couverture, capture, trahison, échec ou simple délai. Le moteur ne produit aucun fait « compte rendu manquant » : J interprète le silence (C5-T09).
- **V6 — Situation changée.** Après le départ, le prix de X change ou Y ferme. B, qui a un ordre détaillé, applique ses étapes tant qu'aucune n'est impossible, avec le risque d'un mauvais achat ; A, qui a un ordre de mission, adapte son plan à l'intention et peut improviser (nouvelle occasion). J approuve ou sanctionne l'improvisation (C5-T06).
- **V7 — Joueur hors ligne.** J se déconnecte pendant l'exécution. Selon la décision `2026-11-20-deconnexion.md`, son personnage reste dans le monde, ne peut être ni arrêté ni tué avant d'avoir pu réagir, et la situation est résolue après un délai long selon les ordres permanents de l'équipage et du robot. Le cas suppose, d'après la piste de `docs/experience-joueur.md` 1.7, que les ordres en cours de A et de B continuent de s'exécuter (Q3). À son retour, J lit les comptes rendus arrivés (C5-T23).
- **V8 — Abandon d'un capturé.** J renonce à sauver A. Les autres membres perçoivent le traitement réservé à A ; leur loyauté évolue en conséquence (C5-T16).
- **V9 — Ordre en texte libre (arbitre, réservé).** J écrit l'ordre en texte libre ; l'arbitre le traduit en plan structuré, montré à J avant exécution. À exécuter quand l'arbitre existera, en phase 6 ; le nominal passe par l'éditeur structuré (décision `2026-11-20-delegation-ordres.md`, `docs/experience-joueur.md` §3.5) ; l'arbitre reste en phase 6 (décision `2026-11-20-arbitrages-cas-usage.md`, §4). Critère réservé : C5-T25.

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions, validées par le validateur d'intentions (un PNJ qui exécute un ordre émet une intention avec le champ `order`). Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 ordres | `order.issued` | à définir | world | validateur d'intentions |
| E2 compte rendu de compréhension | `report.sent` | à définir | world | validateur d'intentions (intention de PNJ) |
| E2 lecture par J | `assertion.learned` (observateur J, canal compte rendu) | existant | perception | moteur du monde |
| E3, E4, E7 déplacements | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E4 observation de T | `assertion.learned` (observateur A, canal observation) | existant | perception | moteur du monde |
| E4 présence de A repérée | `assertion.learned` (observateur : organisation de T) | existant | perception | moteur du monde |
| E5 tâches | `contract.proposed`, `contract.accepted` | à définir | world | validateur d'intentions |
| E5 paiements reçus | `value.transferred` (consent = true ; provenance : montants entiers par affaire, prélevés au prorata) | existant | world | validateur d'intentions ou moteur du monde |
| E6 achat | `contract.accepted` ; `value.transferred` (provenance : montants entiers par affaire, prélevés au prorata) ; `goods.transferred` (quantités entières par affaire) | à définir ; existant ; à définir | world | validateur d'intentions |
| E7 montage | `vessel.modified` | à définir | world | validateur d'intentions (début), moteur du monde (achèvement) |
| E8 comptes rendus | `report.sent` | à définir | world | validateur d'intentions (intention de PNJ) |
| E8 lecture par J | `assertion.learned` (observateur J, canal compte rendu) | existant | perception | moteur du monde |
| E9 état d'un ordre | `order.status_changed` (accepté, en cours, terminé, échoué, abandonné) | à définir | world | moteur du monde |
| V1 échec d'une étape | `action.failed` | à définir | world | validateur d'intentions |
| V2 pièce défectueuse | `goods.transferred` (attribut de conformité vrai, caché) ; `assertion.learned` (J découvre) | à définir ; existant | world ; perception | validateur d'intentions ; moteur du monde |
| V2 fraude | `contract.breached` ; `message.sent` (affirmation fausse de Y) | à définir | world | validateur d'intentions |
| V3 capture, interrogatoire | `character.state_changed` ; `coercion.applied` | à définir | world | validateur d'intentions (intention de PNJ de SFT) |
| V3 apport au graphe adverse | `assertion.learned` (observateur SFT, canal interrogatoire) | existant | perception | moteur du monde |
| V3 demande de rançon | `message.sent` | à définir | world | validateur d'intentions |
| V4 détournement | `value.transferred` (consent = false ; la totalité de la valeur détournée est étiquetée de l'affaire du détournement par la table de données) | existant | world | validateur d'intentions (intention de PNJ B hors ordre : Q1) |
| V7 déconnexion, reconnexion de J | `character.connection_changed` | à définir | system | passerelle de sessions, seule habilitée à émettre ce type ; aucun identifiant de compte utilisateur, de session ni d'appareil |
| V6 improvisation | `order.status_changed` ; `report.sent` | à définir | world | moteur du monde ; validateur d'intentions |
| V8 abandon d'un capturé | `assertion.learned` (observateurs : les autres membres) | existant | perception | moteur du monde |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (la mission). Les comptes rendus et messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| J | Ce que A et B lui rapportent, dans l'état où c'est rapporté (peut être incomplet, faux, absent) | Compte rendu | Pour B (P1, couverte) : délai de la lumière entre P et S plus délai organisationnel (paramètre à sourcer). Pour A (P2, hors couverture) : au retour de A en zone couverte ou par messager (durée de transport selon t = 2√(d/a)), puis délai de la lumière | Individu |
| A, B | Ce qu'ils voient, leurs échanges | Témoin | Nul dans leur zone | Individu (PNJ exécutant un ordre) |
| SFT | Une présence inhabituelle à P2 | Témoin, capteurs | Quasi instantané dans la zone ; délai organisationnel d'analyse (paramètre à sourcer) | Organisation |
| SFT (après capture) | Ce que A sait et accepte de dire | Interrogatoire | Selon la durée de l'interrogatoire (paramètre à sourcer) | Organisation ; individu pour l'interrogateur qui exécute un ordre |
| Y | Montant, identité et solvabilité de B | Écritures comptables | Nul | Organisation |
| PP | Rumeur d'étrangers actifs | Rumeur | Délai social (paramètre à sourcer) | Cohorte, pour les seuls faits notables (seuil défini en données ; `2026-11-20-format-des-faits.md` §4, point 2) |
| Équipage restant | Le sort de A ou B ; la décision de J | Rapport, rumeur | Selon le canal | Individu (PNJ proches d'un joueur) |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Risques et gains de A et B ; capture, rançon, interrogatoire ; exactitude des croyances de J | Croyances : fonction des faits de perception |
| Équipage | Loyauté de chacun ; confiance de J ; signal du traitement d'un capturé ; partage selon les statuts | Loyauté et confiance : accumulation par fait |
| Station et planète | Marché de P1 (achats de B, stock de pièces) ; capacité de V après montage ; vigilance accrue de SFT | Choc de prix : dissipation |
| Faction | L'organisation de T apprend qu'un équipage s'intéresse à elle ; renforcement ; représailles éventuelles | Graphe d'assertions de SFT |
| Géopolitique | Faible : un incident si la capture implique deux factions | — |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Ordre de mission ou ordre détaillé | Adaptabilité contre contrôle | Compétence et loyauté de l'agent | Style de commandement ; autonomie donnée |
| Qui envoyer | Compétence contre loyauté contre coût | Valeurs cachées des paramètres | Confiance et loyauté de chacun |
| Crédits confiés | Rapidité contre risque de détournement | Intérêt de B | Perte éventuelle ; réputation de J auprès de l'équipage |
| Régime des comptes rendus | Fréquence (exposition, interception) contre silence | Couverture, surveillance adverse | Traces interceptables |
| Précision de l'ordre | Rigidité contre ambiguïté | Interprétation de B | Cause (b) de non-conformité |
| Réaction à un silence | Attendre, envoyer du secours, tenir pour perdu | Raison réelle du silence | Perte d'un homme ou d'un temps précieux |
| Traitement d'un capturé | Payer, sauver, nier, abandonner | Coût réel, ce que A a dit | Loyauté des autres, réputation |
| Vérification de la pièce | Coût d'une expertise contre risque de panne | Honnêteté de Y | Fiabilité du moteur |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Théorie de l'agence : aléa moral, compte rendu déformé, incompétence | V1, V4 | `jensen1976theory` (a-verifier ; page à préciser ; pertinence à confirmer par JF pour « aléa moral, compte rendu déformé, incompétence ») |
| Ordre détaillé et ordre de mission ; intention du commandement ; compte rendu de compréhension | E1, E2, V6 | `usarmy2019adp60` (a-verifier ; page à préciser) ; le contenu attribué vient de la décision `2026-11-20-delegation-ordres.md`, qui le marque « à vérifier » |
| Planification hiérarchique de tâches (HTN) | Planificateur du PNJ ; choix HTN ou GOAP non fait | `erol1994htn` (a-verifier) |
| Planification par objectifs (GOAP) | Idem | `orkin2006three` (a-verifier) |
| Traitement des hommes, reddition, indemnités | V3, V8 | `leeson2009invisible` (a-verifier ; page à préciser) |
| Réputation d'un agent et sanction collective | V4 | Pertinence de `greif1993contract` (a-verifier) à confirmer par JF ; `axelrod1984evolution` (a-verifier) |
| Rapport entre blessés, capturés et tués | V3 | Pertinence de `dupuy1990attrition` (a-verifier) à confirmer par JF |
| Provenance du moteur (vérité) : montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste | E5, E6 : gains de B, paiement à Y | Choix de conception (décisions `2026-11-20-arbitrages-cas-usage.md` §1 et `2026-11-20-provenance-etiquetage.md` §3) ; nombre maximal d'entrées : 8 proposé, paramètre à confirmer par le banc d'essai |
| Régimes temporels (loyauté, rumeur, alerte) | Évolution des variables | `sterman2000business` (a-verifier) |
| Partage des gains selon les statuts d'équipage | V4 | Décision `2026-11-20-gouvernance-statuts.md` ; modèle historique non choisi (Q9), `leeson2009invisible` (a-verifier) y figure parmi les candidats « à vérifier » |
| Compétence face à une difficulté | V1 | Pertinence de `williams1986heart`, `swain1983therp` (a-verifier), citées par la décision `2026-11-20-postes-competences-organisations.md`, à confirmer par JF |
| Fraude d'un vendeur, asymétrie d'information sur la qualité | V2(c) | Pertinence de `akerlof1970market` (a-verifier), citée par la décision `2026-11-20-postes-competences-organisations.md`, à confirmer par JF |
| Conformité d'une pièce et essais | V2 | Pertinence de `faa-ac21-29` (a-verifier), citée par la décision `2026-11-20-systemes-vaisseau.md` pour les pièces non approuvées, à confirmer par JF |
| Capture, rançon, interrogatoire, retournement | V3 | Source à trouver |
| Loyauté, ancienneté, tentation de la fuite | V4 | Pertinence de `hirschman1970exit`, `shils1948cohesion`, `colquitt2001dimensionality` (a-verifier), citées par la décision `2026-11-20-moral-loyaute-remuneration.md`, à confirmer par JF |
| Détection d'un observateur par une organisation de sécurité | E4 | Source à trouver |
| Prix et marché des pièces de moteur | E6 | Paramètres à sourcer |
| Durée et effet d'un montage | E7 | Paramètres à sourcer |
| Délais d'information entre zones | E8 | Décision `2026-11-20-reseaux-portee-limitee.md` (physique) ; délais organisationnels : paramètres à sourcer |
| Diffusion des rumeurs | §6 | Source à trouver |
| Chasseur de primes | V4 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E3, E4, E7 |
| Observer | E4 |
| Transmettre | E8 (comptes rendus), V3 (rançon) |
| Transférer une valeur | E5, E6, V4 |
| Transformer | E7 |
| Contracter | E5, E6 |
| Contraindre (subi) | V3 |
| Dissimuler | E4 (couverture de A) |
| A1 hasard à compteur | Compétence, fraude, détection, décisions des ravisseurs ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Crédits, stocks, pièce |
| A3 multi-résolution | PP et marché de P1 en cohorte ; A, B, ravisseurs, Y en individus (matérialisés depuis leur cohorte) |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Planificateur, comptes rendus, silence |
| A9 provenance | Gains de B : montants entiers par affaire |
| A11 ordres et délégation | Tout le cas |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | V8 (loyauté des membres), V4 (décision de fuir) |
| B2 budget de calcul | PNJ exécutants toujours simulés individuellement |
| B6 arbitre (variante, réservé) | V9 ; C5-T25 |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les intentions de J sont rejouées depuis un jeu d'intentions enregistré (donnée de la fixture) ; les PNJ émettent les leurs par leurs propres règles.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C5-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C5-T02 | A6 | L'état reconstruit depuis un instantané pris après le départ de J, puis rejoué, est identique à celui du rejeu complet. |
| C5-T03 | A2 | Les crédits et les biens sont conservés séparément, par monnaie et par bien, jamais additionnés : le solde du compte de crédits de mission, les gains, le prix payé et le stock de Y varient seulement par des faits de transfert. La conservation exacte par affaire n'a que trois causes de variation de la répartition d'un solde ou d'un stock : (a) la pose d'étiquette dans les circonstances de la décision `2026-11-20-provenance-etiquetage.md` (transfert sans consentement, finalité déclarée illégale par la juridiction) ; (b) la propagation au prorata lors d'un transfert ; (c) le regroupement au-delà de N_max, transformation explicite qui fusionne les entrées les plus faibles dans l'affaire nulle (C5-T19). Pour chaque monnaie et chaque bien, la somme d'une affaire sur l'ensemble des comptes de crédits et des stocks ne varie que par (a) ou (c), jamais par (b). |
| C5-T04 | A11 | Tout fait produit par A ou B porte le PNJ comme exécutant et J comme ordonnateur ; toute intention de PNJ référençant un ordre inexistant ou non destiné à ce PNJ est refusée (test négatif). |
| C5-T05 | A8 | Test métamorphique : modifier la vérité (prix réel, conformité de la pièce, position de T) sans modifier les faits de perception de A ou B ne change aucune de leurs intentions ; modifier leurs croyances les change. |
| C5-T06 | A11, types d'ordres | Face à la même perturbation (V6), le plan de B n'est révisé que si une étape devient impossible ; celui de A est révisé dès qu'un changement affecte l'intention. |
| C5-T07 | A11, compte rendu de compréhension | Avant la première action, chaque PNJ émet un compte rendu de compréhension dont les paramètres reflètent son interprétation ; si J corrige un terme ambigu avant le départ, la cause (b) de non-conformité devient impossible. |
| C5-T08 | Délais | Aucun fait de perception de J issu d'un compte rendu n'est daté avant l'émission du compte rendu, augmentée du délai de la lumière entre zones si les zones sont reliées, ou de la durée de transport physique sinon ; un compte rendu de A depuis P2 n'est émis qu'au retour en couverture ou par messager ; la région de P2 est créée à la demande, avec un identifiant déterministe dérivé du lieu, et ses faits ne rejoignent les autres régions que par ces canaux physiques. |
| C5-T09 | A8, silence | Le moteur n'émet aucun fait « compte rendu manquant » ; les croyances de J ne changent qu'à l'arrivée d'un fait de perception. L'alerte « en retard » éventuelle est une fonction d'interface (Q4). |
| C5-T10 | A8, fiabilité | À contenu égal, un compte rendu vrai et un compte rendu faux produisent la même confiance chez J (qui dépend du canal et de la fiabilité attribuée au rapporteur, non de la vérité). |
| C5-T11 | Causes | Toute pièce non conforme a exactement l'une des trois causes, reconstituable par `causation_id` : (a) une croyance fausse de B tracée à des faits de perception, (b) un terme ambigu de l'ordre et le compte rendu de compréhension associé, (c) une rupture de contrat de Y avec son affirmation fausse. Pour des paramètres non extrêmes (à fixer par JF), les trois causes apparaissent sur N graines. |
| C5-T12 | A1 | Les tirages (compétence, fraude, détection, décision des ravisseurs) sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C5-T13 | Contraindre, capture | Toute issue de capture (rançon, interrogatoire, exécution, retournement, libération) provient d'une intention validée d'un PNJ ravisseur fondée sur ses données d'intérêts ; aucune issue n'est scriptée ; une mort n'intervient qu'après incapacité ou par acte délibéré tracé (décision `2026-11-20-mort-et-persistance.md`). |
| C5-T14 | A8, interrogatoire | L'ensemble des assertions que l'interrogatoire apporte au graphe de SFT est inclus dans l'ensemble des assertions détenues par A à cet instant ; chaque apport est tracé jusqu'à un fait de perception de canal interrogatoire. |
| C5-T15 | Aléa moral | Le détournement est un fait de transfert sans consentement exécuté par B hors ordre, dont la totalité de la valeur est étiquetée de l'affaire du détournement par la table de données (décisions `2026-11-20-provenance-etiquetage.md`, §2, et `2026-11-20-etiquetage-sans-marque-secrete.md`) ; il résulte de ses données (intérêt, ancienneté, part, options). Avec des données où la fuite est dominée, elle n'apparaît sur aucune graine ; avec des données où elle domine, elle apparaît. |
| C5-T16 | A13, loyauté | Après l'abandon d'un capturé, la loyauté des autres membres change uniquement par des faits de perception qu'ils ont reçus ; un membre qui ne l'a pas perçu n'est pas modifié. |
| C5-T17 | A3, B2 | À chaque tick, tout PNJ qui exécute un ordre est dans l'ensemble des entités simulées individuellement, même loin de tout joueur ; aucune cohorte ne l'absorbe. |
| C5-T18 | A3, A2 | Le marché de P1 en cohorte et ses stocks respectent la conservation lors de l'achat de B ; la matérialisation d'un individu depuis une cohorte (Y, E1 … Ep) puis son retour conservent les effectifs : un individu matérialisé est retiré de sa cohorte. |
| C5-T19 | A9, A2 | Tout `value.transferred` des gains de B et du paiement à Y porte `provenance.by_affair` : de 1 à N_max entrées (affaire ou nulle, montant entier au moins égal à 1), de somme exactement `amount_minor_units`. Le paiement à Y prélève sur le solde de B, pour chaque affaire, la part x·a/b arrondie par la méthode du plus fort reste, égalité départagée par l'identifiant d'affaire croissant ; la somme des parts vaut x exactement (décision `2026-11-20-provenance-etiquetage.md`, §3). Un détournement par B (V4) est un transfert sans consentement dont la totalité est étiquetée de l'affaire du détournement. Au-delà de N_max entrées sur un solde, le regroupement dans l'affaire nulle est la cause (c) de C5-T03 : une transformation explicite qui ne change ni le solde ni le total de la monnaie ou du bien. Les montants par affaire ne modifient aucun montant total (C5-T03). |
| C5-T20 | Contraintes d'un ordre | Hypothèse de conception (Q2) : une intention de PNJ qui enfreint une contrainte de son ordre mais respecte les règles est validée ; les conséquences passent par le monde. |
| C5-T21 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; la passerelle de sessions ne peut émettre que `character.connection_changed`. |
| C5-T22 | A12 | Aucun fait ne contient de texte affichable ; ordres, comptes rendus et messages sont des identifiants et des paramètres typés. |
| C5-T23 | Hors ligne | V7 : aucun fait de mort ni de privation de liberté ne vise le personnage de J avant sa reconnexion (décision `2026-11-20-deconnexion.md`) ; sous l'hypothèse de la piste 1.7 (Q3), aucun fait d'ordre de A ou de B ne dépend de la présence de J ; à son retour, les comptes rendus arrivés sont lisibles dans l'ordre de leur arrivée ; les faits `character.connection_changed` (kind system, passerelle de sessions) datent la déconnexion et la reconnexion et ne portent aucun identifiant de compte utilisateur, de session ni d'appareil. |
| C5-T24 | Montage | Après `vessel.modified`, la capacité de V ne varie que si la pièce est conforme ; la variation est un entier ou une valeur en virgule fixe. |
| C5-T25 | B6 (réservé, phase 6) | V9, à exécuter quand l'arbitre existera (phase 6), avec le même critère que C4-T15 : la traduction ne produit que des intentions structurées ; un corpus de textes hostiles ne produit aucune intention hors de l'ensemble permis et aucune intention non validée ; l'arbitre n'émet aucun fait. Critère réservé : non exécuté avant la phase 6. |

## 12. Questions ouvertes

Les points tranchés par `2026-11-20-arbitrages-cas-usage.md` (porte de C5, A11 à A14 en phase 3, arbitre en phase 6, glossaire), `2026-11-20-provenance-etiquetage.md`, `2026-11-20-regions-et-bulles.md`, `2026-11-20-faits-systeme-et-securite.md` et `2026-11-20-deconnexion.md`, ainsi que la matrice de couverture mise à jour, sont consignés sous la forme « Qn — fermée par <décision> » quand une question portait leur objet ; la numérotation est conservée pour que les renvois entre cas restent valides. Les points tranchés par `2026-11-20-arbitrages-cas-usage.md` et `2026-11-20-deconnexion.md` ont été retirés de la liste avant cette règle.

- **Q1 — Ordonnateur d'un acte hors ordre.** Quand B détourne les crédits, le fait a-t-il pour `orderer` J (dont B abuse la délégation), B lui-même, ou rien ?
- **Q2 — Contraintes d'un ordre.** Les contraintes sont-elles seulement sociales (le PNJ peut les enfreindre, avec conséquences) ou le validateur les applique-t-il ? Le cas suppose la première option.
- **Q3 — Ordres en cours pendant la déconnexion.** La décision `2026-11-20-deconnexion.md` ne parle que de la résolution par les ordres permanents de l'équipage et du robot, après un délai long. Les ordres en cours donnés à A et B (non permanents) continuent-ils de s'exécuter ? La piste de `docs/experience-joueur.md` 1.7 le dit ; la décision ne le dit pas.
- **Q4 — Alerte de retard.** Une alerte « compte rendu en retard » est une fonction d'interface déduite des croyances de J et de l'échéance de l'ordre, pas un fait. À confirmer.
- **Q5 — Conformité d'une pièce.** Comment la conformité est-elle définie en données (spécification, qualité) et par quel moyen un acteur la constate (essai, expertise) ? Le type de transfert de biens doit porter l'attribut.
- **Q6 — Planète et tranche verticale.** La tranche verticale se limite à une station et deux factions ; C5, qui passe à G3 avant la tranche verticale, exige une planète et deux zones de réseau dans sa fixture (la décision `2026-11-20-regions-et-bulles.md` fait de P2 une région créée à la demande ; la question de la tranche verticale reste ouverte).
- **Q7 — fermée par `2026-11-20-regions-et-bulles.md`.** P2, zone sans couverture, est une région au journal propre, créée à la demande ; ses faits rejoignent les autres régions par les canaux physiques.
- **Q8 — Choix du planificateur.** HTN ou GOAP n'est pas tranché ; les critères ne dépendent que des entrées et des sorties du planificateur.
- **Q9 — Statuts d'équipage.** Quel modèle historique, parmi ceux de `2026-11-20-gouvernance-statuts.md`, règle le partage des gains de l'équipage ?
- **Q10 — Termes absents de `docs/glossaire.md`.** Ordre de mission, ordre détaillé, agent, fournisseur, conformité, interrogatoire, rançon.
- **Q11 — Actes graves.** L'exécution d'un capturé est un fait grave ; sa représentation relève de la décision ouverte sur les actes graves (architecture §15, PEGI).
- **Q12 — Paramètres à sourcer.** Compétence et difficulté, loyauté, intérêts, ancienneté, parts, honnêteté de Y, seuil de détection, délais organisationnels et sociaux, seuil des faits notables (défini en données ; `2026-11-20-format-des-faits.md` §4, point 2), durée d'interrogatoire, prix des pièces, effet du montage, somme cible S*, délai long de résolution sans le joueur, effectifs de la fixture, nombre de graines N. N_max (nombre maximal d'entrées de provenance par solde ; 8 proposé, à confirmer par le banc d'essai) est un paramètre de conception, non un paramètre à sourcer.
