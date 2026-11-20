# C1 — Raid sur un avant-poste isolé, puis fuite

- Statut : validé par JF (logique ; sources non vérifiées)
- Date : 2026-11-20
- Porte visée : G4 (feuille de route, phase 4)
- Exigences éprouvées : A1, A2, A3, A4, A6, A7, A8, A9, A10, A12, A13 ; variante A11
- Mécanismes éprouvés : bulle tactique, régime d'amplification, attribution progressive
- Cas liés : C2 (le butin y est blanchi), C4 (enquête sur ce raid), C5 (renseignement préalable sur un coup). Aucune dépendance d'exécution : C1 part de son propre état initial (section 2).

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés pour eux suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Une règle cite sa clé de `docs/sources.bib` avec son statut ; aucune clé n'a le statut `verifiee`, donc aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés n'ont pas été contrôlés sur les ouvrages ; aucune clé citée n'a le statut `verifiee` dans `docs/sources.bib`. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`), « intention du commandement » (`CommanderIntent`) le but d'un ordre ; « robot » désigne le robot assistant (`CompanionRobot`) ; « compte de crédits » désigne un compte de crédits (`CreditAccount`) et « compte utilisateur » le compte d'un joueur (`Account`) ; une affaire (`Affair`) est identifiée par un `correlation_id`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`). Les clés `jervis1978cooperation`, `lanchester1916aircraft` et `dupuy1979numbers` n'apparaissent dans aucune décision ni dans l'architecture : leur emploi est une proposition, pertinence à confirmer par JF. N_max désigne le nombre maximal d'entrées par solde ou par stock dans la provenance par montants entiers par affaire (décision `2026-11-20-provenance-etiquetage.md`) : paramètre de conception, 8 proposé, à confirmer par le banc d'essai.

## 1. Résumé

Le capitaine J et son équipage attaquent l'avant-poste A de la faction F2, emportent des biens et des crédits, puis fuient vers la station S. L'opérateur d'A et la faction F2 reconstituent progressivement qui a fait le coup, et leurs réactions se propagent de l'individu à la relation entre factions.

## 2. Situation de départ

### Lieu

- **Avant-poste A** : installation de la faction F2, éloignée de la station S. Nominal : A est **couvert** par un réseau de données (zone de réseau propre, liaison avec S au délai de la lumière). Variante V1 : A est hors couverture ; elle forme alors une région isolée, au journal propre, créée à la demande à la première présence d'une entité ou d'un événement, avec un identifiant déterministe dérivé du lieu (décision `2026-11-20-regions-et-bulles.md`).
- **Station S** : zone couverte, avec une autorité d'amarrage AS (contrôle, inspection).
- **Trajet S–A** : durée t = 2√(d/a) avec a = 0,1 g (décision `2026-11-20-valeur-de-k.md`) ; distance d : paramètre de la fixture. Valeur de référence pour une distance de l'ordre de 10 000 km : environ 1 h 50 du monde, environ 4 min 30 réelles.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine du vaisseau V (position supposée déjà acquise : le cas teste l'architecture, il ne décrit pas un point de départ de joueur) |
| M1 … Mn | Membres d'équipage de V, PNJ (n : paramètre de fixture), régis par les statuts de l'équipage (partage des gains) |
| R | Robot de V, modèle de base : tient un journal de bord fidèle |
| D1 … Dq | Défenseurs d'A, PNJ (q : paramètre de fixture) |
| G | Gestionnaire d'A, PNJ, responsable d'un compte de crédits local et d'un entrepôt de biens |
| F2 | Faction propriétaire d'A ; son service de sécurité SS tient un graphe d'assertions |
| F1 | Autre faction, rivale de F2 ; sert à la variante de fausse piste et à l'escalade |
| AS | Autorité d'amarrage de S |
| P2, PS | Cohortes : population de F2 dans la zone d'A, population de S |

### Ce que chacun sait au départ

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | La position d'A, l'existence d'un entrepôt et d'un compte de crédits local | L'effectif réel des défenseurs, leur routine, le calendrier des patrouilles de F2 |
| Équipage | Le plan que J leur a communiqué | Ce que J a gardé pour lui |
| R | Ce que son protocole de consignation l'oblige à enregistrer (décollages, appontages, trajectoire, perturbations) | Les intentions de J |
| D1 … Dq, G | Leur routine ; aucune menace connue | Le raid |
| F2 / SS | Qu'A existe et contient de la valeur ; son propre calendrier de patrouilles | Le raid, son auteur |
| AS | La signature enregistrée de V à S | Le raid |
| F1 | Rien sur le raid | Le raid |

### État du monde

- Variable d'escalade entre F1 et F2 sous son seuil d'amplification (valeur et seuil : paramètres à sourcer).
- Le compte de crédits local d'A et l'entrepôt d'A (biens) ont des soldes et des stocks entiers ; leur provenance est entièrement « sans origine illicite enregistrée » (un seul montant par solde ou par stock, affecté à l'affaire nulle).
- La loi de la juridiction de S précise si le journal de bord peut être exigé ou saisi (décision `2026-11-20-journal-de-bord.md`).

## 3. Déroulement nominal

1. **E1 — Reconnaissance.** J observe A à distance (Observer) pour réduire l'incertitude sur la garnison. Chaque observation laisse une trace possible : les capteurs d'A peuvent repérer V (présence repérée).
2. **E2 — Préparation de la signature.** J modifie la signature de V et masque l'identité de l'équipage (Dissimuler). Le coût et le risque d'anomalie dépendent de la règle de signature.
3. **E3 — Approche.** V se déplace de S vers A (Se déplacer) pendant la durée t définie en section 2. Le robot R consigne départ et trajectoire dans le journal de bord.
4. **E4 — Ultimatum.** J exige la reddition d'A et menace (Contraindre) ; il peut y ajouter un geste visible adressé à un public (Signaler), par exemple revendiquer l'action ou la signer d'une marque.
5. **E5 — Ouverture de la bulle.** La scène jouée en personne s'ouvre en bulle : le temps du monde ralentit localement à vitesse humaine ; la bulle prend la propriété des entités engagées (J, les membres présents, D1 … Dq, G) et déclare son lookahead. La bulle a son propre compteur de ticks (tick local) : ses tirages sont clés par (graine, entité, bulle, tick local, type de tirage).
6. **E6 — Résolution.** Les défenseurs se rendent, fuient ou sont mis hors de combat. Une blessure grave produit une incapacité, jamais une mort instantanée (décision `2026-11-20-mort-et-persistance.md`) ; la fenêtre de secours s'ouvre. La bulle émet elle-même les faits de perception de ses observateurs (défenseurs et membres d'équipage présents), qu'elle possède.
7. **E7 — Butin.** L'équipage prend des biens (entrepôt) et des crédits (compte de crédits local) sans le consentement du propriétaire (Transférer une valeur). Le moteur étiquette le butin : un transfert sans consentement est une circonstance désignée par la table de données, et l'étiquette de l'affaire du raid porte sur la totalité de la valeur transférée (décisions `2026-11-20-provenance-etiquetage.md`, §2, et `2026-11-20-etiquetage-sans-marque-secrete.md`). Chaque fait de transfert porte des montants entiers par affaire, prélevés sur le solde ou le stock source au prorata (méthode du plus fort reste).
8. **E8 — Fermeture de la bulle.** Les entités sont restituées au moteur du monde ; les faits de la bulle sont intégrés au journal de la région de la bulle (une bulle appartient à une seule région) ; le temps du monde reprend.
9. **E9 — Effacement des traces.** J peut écrire de fausses entrées ou tenir un second journal (décision `2026-11-20-journal-de-bord.md`) ; le robot de base, lui, n'écrit que le vrai. J peut aussi modifier la signature de V à nouveau.
10. **E10 — Fuite.** V rejoint S ou une autre destination (Se déplacer). À l'amarrage, AS peut inspecter le vaisseau et, si la loi le prévoit, exiger le journal de bord.
11. **E11 — Découverte et alerte.** Le vol est connu de l'opérateur d'A (nominal : immédiatement, A étant couvert). F2 diffuse une alerte et ouvre une enquête.
12. **E12 — Attribution progressive.** Le graphe d'assertions de F2 s'enrichit par étapes : témoignages (fiabilité variable), signature de V observée à l'approche, traces du butin sur les marchés (remontées selon la méthode de traçage propre à la juridiction de l'enquêteur : une croyance, pas la vérité du moteur), anomalies de comportement. L'attribution va d'« auteurs inconnus » à « un vaisseau de telle classe », puis à V, puis à J, ou se fige, ou se trompe.
13. **E13 — Réactions.** F2 renforce la sécurité d'A, peut annoncer une prime, exerce une pression diplomatique ; la population réagit (peur, rumeur) ; si F2 impute le raid à F1, la variable d'escalade monte.

## 4. Variantes et échecs

- **V1 — Avant-poste hors couverture.** Le compte de crédits local d'A n'est resynchronisé qu'au retour d'une liaison ; l'opérateur ne connaît le vol qu'à ce moment, ou à l'arrivée d'un messager physique. La découverte est différée et laisse à J une fenêtre pour disparaître. Les faits de la région isolée ne rejoignent les autres régions que par les canaux physiques (liaison rétablie, messager), avec le délai correspondant. Vérifie les délais d'information et la conservation lors de la resynchronisation (C1-T10, C1-T11, C1-T12).
- **V2 — Résistance imprévue.** Un défenseur ou un membre d'équipage est mis hors de combat. J choisit : porter secours (temps, risque) ou abandonner le blessé (le traitement des hommes est un signal vu par les autres membres). Vérifie l'incapacité, la fenêtre et l'absence de mort instantanée (C1-T15).
- **V3 — Témoin qui reconnaît J.** Un défenseur survivant a vu le visage ou la voix de J (hasard à compteur, type de tirage « reconnaissance », clé : graine, entité, bulle, tick local). L'attribution progresse plus vite ; la conséquence passe par un rapport au graphe de F2 avec une confiance donnée (C1-T09).
- **V4 — Raid délégué (A11).** J confie le raid à ses membres d'équipage par un ordre et reste à bord. Aucune bulle ne s'ouvre pour J ; les PNJ exécutants sont simulés individuellement ; chaque fait porte exécutant et ordonnateur distincts. J ne sait que ce que lui apportent les canaux de la section 6 : comptes rendus de l'équipage, journal de R, rumeurs (C1-T20).
- **V5 — Fausse piste vers F1.** J fait paraître le raid comme l'œuvre de F1 (Dissimuler, Transmettre). Si F2 le croit, la variable d'escalade monte vers le seuil d'amplification ; sinon, l'anomalie devient un indice contre J (C1-T16).
- **V6 — Raid avorté avant la bulle.** Les capteurs d'A repèrent V à l'approche. J n'en est informé que par un fait de perception : par ses propres capteurs (ceux de V ou de R, qui détectent le balayage ou l'illumination par les capteurs d'A), ou par la réaction d'A (alerte, changement de posture, interception), observée par J ; sans l'un de ces faits, J ne renonce pas pour ce motif. J renonce alors. Le résultat de la détection est un fait, y compris sans conséquence visible ; V a pourtant été repérée et la signature est enregistrée dans le graphe de F2.
- **V7 — Patrouille pendant la bulle.** Une patrouille de F2 arrive pendant la scène. La bulle doit intégrer une entité nouvelle sans qu'une entité non possédée soit modifiée (C1-T06) ; les tirages de l'entité entrante sont clés par la bulle tant qu'elle y reste (C1-T22).
- **V8 — Joueur déconnecté pendant la fuite.** Selon la décision `2026-11-20-deconnexion.md` : le personnage reste dans le monde ; une arrestation éventuelle est suspendue jusqu'à la reconnexion (mandat en attente) ; il ne peut pas être tué avant que le joueur ait pu réagir, la fenêtre de secours commençant à la reconnexion ; se déconnecter face à un danger immédiat ne protège pas, le personnage restant présent un certain temps (paramètre à sourcer). Après un délai long (paramètre à sourcer), la situation est résolue sans le joueur selon les ordres permanents de son équipage et de son robot (C1-T23).

## 5. Faits produits

Rappel : aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions, validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 observation par J | `assertion.learned` (canal d'observation, observateur J) | existant | perception | moteur du monde |
| E1 présence de V repérée par les capteurs d'A | `assertion.learned` (observateur : organisation d'A) | existant | perception | moteur du monde |
| V6 J apprend qu'il a été repéré | `assertion.learned` (observateur J, canal : capteurs de V ou de R, ou observation de la réaction d'A) | existant | perception | moteur du monde |
| E2 modification de signature, masquage d'identité | `signature.changed` | à définir | world | validateur d'intentions |
| E3, E10 départ, arrivée, amarrage | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E3 consignation du trajet | `journal.entry_written` (auteur : robot) | à définir | world | moteur du monde |
| E4 menace | `coercion.applied` | à définir | world | validateur d'intentions ; bulle si les entités sont possédées |
| E4 geste visible | `signal.emitted` | à définir | world | validateur d'intentions |
| E5 ouverture de la bulle | `bubble.opened` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| E6 reddition, incapacité, fuite | `character.state_changed` | à définir | world | bulle (entités possédées) |
| E6 perception des témoins dans la bulle | `assertion.learned` | existant | perception | bulle (pour les seuls observateurs qu'elle possède) |
| E7 vol de crédits | `value.transferred` (consent = false ; provenance : montants entiers par affaire) | existant | world | validateur d'intentions ou moteur du monde |
| E7 vol de biens | `goods.transferred` (quantités entières par affaire) | à définir | world | validateur d'intentions ou moteur du monde |
| E8 fermeture de la bulle | `bubble.closed` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| V7 entrée d'une entité dans une bulle, sortie | `bubble.ownership_changed` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| V8 déconnexion, reconnexion du personnage | `character.connection_changed` | à définir | system | passerelle de sessions, seule habilitée à émettre ce type ; aucun identifiant de compte utilisateur, de session ni d'appareil |
| E9 fausses entrées de journal | `journal.entry_written` (auteur : joueur ; représentation d'une note libre : Q11) | à définir | world | validateur d'intentions |
| E10 inspection à l'amarrage | `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ d'AS) |
| E11 découverte du vol | `assertion.learned` (observateur : organisation d'A, canal : écritures comptables) | existant | perception | moteur du monde |
| E11 alerte, annonce de prime | `message.sent` ; `signal.emitted` | à définir | world | validateur d'intentions (intention de PNJ de F2) |
| E12 attribution | `assertion.learned` (observateur : SS, plusieurs canaux) | existant | perception | moteur du monde |
| E13 rumeur | `assertion.learned` (observateur : cohorte, avec part de la cohorte) | existant | perception | moteur du monde |
| E13 franchissement du seuil d'escalade | `regime.threshold_crossed` | à définir | world | moteur du monde |
| V1 resynchronisation du compte de crédits local | `account.synchronised` | à définir | world | moteur du monde |
| V4 ordre de raid | `order.issued` | à définir | world | validateur d'intentions |

Tous les faits portent `executor`, `orderer`, `causation_id` et `correlation_id` (identifiant de l'affaire « raid »). Les messages d'alerte et les entrées du robot sont stockés en identifiant de message et paramètres typés (A12). La bulle ne possède ni le compte de crédits ni l'entrepôt d'A : elle n'émet pas les faits de transfert de E7, qui sont émis par le validateur d'intentions (intentions des membres de l'équipage) ou par le moteur du monde.

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| Défenseurs présents, équipage présent | Ce qu'ils voient et subissent pendant la scène | Témoin | Nul (dans la bulle, à vitesse humaine) | Individu (PNJ proches d'un joueur) |
| Opérateur d'A, puis F2 | Le vol de crédits et de biens | Écritures comptables | Nominal : quasi instantané (zone couverte). V1 : au retour de la liaison ou à l'arrivée d'un messager (durée de transport selon t = 2√(d/a)), plus délai organisationnel (paramètre à sourcer) | Organisation |
| SS (sécurité de F2) | Descriptions des assaillants, signature de V, traces du butin | Rapports, témoins, signature, marchés | Délai physique entre zones (lumière) ou transport, plus délai organisationnel (paramètre à sourcer) | Organisation ; individu pour l'enquêteur qui exécute un ordre |
| AS (autorité de S) | Alerte de F2 ; signature de V à l'amarrage | Rapport, observation directe | Délai de la liaison A–S pour l'alerte (lumière), nul pour l'observation à S | Organisation |
| P2, PS | Rumeur sur le raid et ses auteurs possibles | Rumeur | Délai social (paramètre à sourcer) | Cohorte, avec part de la cohorte informée ; seulement si le fait est notable (seuil défini en données ; `2026-11-20-format-des-faits.md` §4, point 2) |
| F1 | Qu'on l'accuse (V5) | Rumeur, canal diplomatique | Délai social et diplomatique (paramètre à sourcer) | Organisation |
| J | L'état de l'affaire ; qu'il a été repéré (V6) | Journal de R, rapports de l'équipage, rumeurs ; capteurs de V ou de R, réaction d'A (V6) | Selon le canal | Individu |

Les faits de perception des observateurs possédés par la bulle sont émis par la bulle ; ceux des autres observateurs, par le moteur du monde. Aucun PNJ éloigné et sans ordre ne reçoit de perception individuelle ; les perceptions de masse passent par les cohortes.

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Blessures et fenêtre de secours des défenseurs ; peur des témoins ; exposition de J (réputation, risque d'arrestation) | Peur : dissipation ; blessures : accumulation |
| Équipage | Partage du butin selon les statuts ; loyauté mise à l'épreuve par l'abandon éventuel d'un blessé ; complicité | Loyauté et dettes : accumulation |
| Station S | Inspection à l'amarrage ; biens volés sur le marché ; vigilance accrue | Choc de prix : dissipation |
| Faction F2 | Pertes d'A ; enquête ; sécurité renforcée ; prime ; représailles | Pertes et infrastructure : accumulation ; enquête : graphe d'assertions |
| Géopolitique | Si F2 impute le raid à F1 : montée de l'escalade F1–F2 | Amplification au-delà du seuil (suivi actif près du seuil) |

Les effets montent (actes individuels agrégés en pertes de faction, puis en tension entre factions) et descendent (la décision de F2 de renforcer la sécurité contraint les patrouilles individuelles).

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Durée de la reconnaissance | Information contre exposition aux capteurs | Effectif réel, routine, patrouilles | Signature déjà enregistrée si repérée |
| Dissimulation de la signature et de l'identité | Coût et anomalie contre anonymat | Qualité de la règle de détection de F2 | Une anomalie devient un indice |
| Violence, sort des témoins | Rapidité et silence contre gravité morale et représailles | Qui reconnaîtra J | Réputation par public ; ennemis transmis |
| Biens ou crédits | Liquidité contre traçabilité | Valeur de revente, présence d'un receleur | Provenance à blanchir (C2) |
| Signer ou non | Réputation par public contre attribution | Réaction des publics | Réputation durable, prime |
| Où et quand réapparaître | Rapidité contre prudence | Moment où F2 découvre le vol (V1) | Statut de J dans chaque juridiction |
| Que consigner dans le journal | Fidélité contre falsification | Inspection légale, saisie | Une entrée falsifiée découverte pèse sur la crédibilité |
| Partage du butin | Loyauté contre gain personnel | Seuil de défection de l'équipage | Statuts, loyauté |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Attribution progressive | Passage de « inconnu » à « J » par accumulation de preuves | `rid2015attributing` (a-verifier ; page à préciser) |
| Provenance du moteur (vérité) : montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste | Provenance du butin, base de C2 | Choix de conception (décisions `2026-11-20-arbitrages-cas-usage.md` §1 et `2026-11-20-provenance-etiquetage.md` §3) ; nombre maximal d'entrées : 8 proposé, paramètre à confirmer par le banc d'essai |
| Étiquetage d'une valeur volée | Table de données : un transfert sans consentement porte l'affaire du raid sur la totalité de la valeur transférée | Choix de conception (décisions `2026-11-20-provenance-etiquetage.md` §2 et `2026-11-20-etiquetage-sans-marque-secrete.md`) |
| Méthode de traçage propre à chaque juridiction (croyances des enquêteurs) | Reconstitution de la piste du butin par SS | `clayton1816` (a-verifier), `moser2014towards` (a-verifier) ; pages à préciser ; autres méthodes (dont le prorata) : source à trouver |
| Reddition, capture, rançon | Choix des défenseurs : résister ou se rendre | `leeson2009invisible` (a-verifier ; page à préciser) |
| Incapacité et fenêtre de secours | Durée entre blessure grave et mort : `goldenhour` (a-verifier ; source d'origine à retrouver) ; rapports entre blessés, capturés et tués : `dupuy1990attrition` (a-verifier) | Voir le rôle de chaque clé ; pages à préciser |
| Signal coûteux et réputation par public | Effet de signer ou non | `spence1973job` (a-verifier), `gambetta2009codes` (a-verifier) ; pages à préciser |
| Réputation par public et par trait | Évolution après le raid | `axelrod1984evolution` (a-verifier), `greif1993contract` (a-verifier) |
| Régimes temporels (dissipation, accumulation, amplification) | Peur, rumeur, escalade | `sterman2000business` (a-verifier), `granovetter1978threshold` (a-verifier) ; page à préciser |
| Escalade entre factions | Montée de la tension au-delà d'un seuil | Pertinence de `jervis1978cooperation` (a-verifier) à confirmer par JF ; seuil : paramètre à sourcer |
| Partage du butin selon les statuts | Répartition entre membres | `leeson2009invisible` (a-verifier) ; décision `2026-11-20-gouvernance-statuts.md` |
| Résolution hors bulle d'un affrontement entre PNJ (V4) | Raid délégué | Pertinence de `lanchester1916aircraft` et `dupuy1979numbers` (a-verifier) à confirmer par JF |
| Diffusion des rumeurs | Cohortes informées, demi-vie | Source à trouver |
| Peur des témoins | Effet sur le comportement | Source à trouver |
| Détection de présence et signature du vaisseau | Capteurs d'A, anomalie de signature | Source à trouver |
| Fiabilité du témoignage et reconnaissance | V3 | Source à trouver |
| Réponse sécuritaire de la faction (patrouilles, renforcement) | E13 | Source à trouver |
| Inspection et saisie du journal selon la juridiction | E10 | Source à trouver (droit par juridiction) |
| Resynchronisation d'un compte de crédits local hors couverture | V1 | Source à trouver |
| Normes des défenseurs (A13) : seuil de résistance, loyauté envers l'opérateur | E6 | Source à trouver |
| Loyauté et défection de l'équipage, seuil de défection | §7, §8, V2 | Pertinence de `hirschman1970exit`, `shils1948cohesion`, `colquitt2001dimensionality` (a-verifier), citées par la décision `2026-11-20-moral-loyaute-remuneration.md`, à confirmer par JF |
| Prime et pression diplomatique d'une faction | E13 | Source à trouver |
| Marché des biens volés et choc de prix | §7 | Source à trouver |
| Arrestation et détention | §7 | Source à trouver |
| Anomalie de comportement comme preuve | E12, V5 | `usfa2003firefighter` (consultee ; passages à extraire par JF) |
| Inspection du vaisseau à l'amarrage (compare registre et vaisseau réel) | E10 | Décision `2026-11-20-identite-vaisseau.md` §5 ; clé : source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E3, E10 |
| Observer | E1, E12 |
| Transférer une valeur | E7 |
| Contraindre | E4, E6 |
| Dissimuler | E2, E9, V5 |
| Signaler | E4, E13 (prime de F2) |
| Transmettre | E11 (alertes de F2), V5 (fausse piste) |
| Bulle | E5 à E8 |
| A1 hasard à compteur | Détection, reconnaissance, reddition, résistance ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Soldes, stocks, resynchronisation |
| A3 multi-résolution | Cohortes P2, PS ; matérialisation d'individus près de J |
| A4 évaluation paresseuse | Peur, rumeur, escalade sous le seuil |
| A6 journal versionné | Rejeu, instantanés |
| A7 simulation en lot | Tous les critères |
| A8 vérité et croyances | Attribution, graphes d'assertions |
| A9 provenance | Butin : montants entiers par affaire |
| A10 primitives composables | Aucune action scriptée « raid » (C1-T25) |
| A11 ordres (variante V4) | Raid délégué |
| A12 internationalisation | Messages et entrées du robot en identifiants |
| A13 normes et valeurs en données | Normes des défenseurs (résister ou se rendre), E6 (C1-T26) |
| Régime d'amplification | Escalade F1–F2 |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture décrite en section 2, pour N graines (N à fixer par JF). Les intentions de J sont rejouées depuis un jeu d'intentions enregistré (donnée de la fixture) ; les PNJ émettent les leurs par leurs propres règles. Chaque critère vaut pour chaque graine, sauf mention.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C1-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques : mêmes identifiants de faits et même empreinte de fin pour chaque région. |
| C1-T02 | A6 | L'état reconstruit depuis un instantané pris avant la bulle, puis rejoué, est identique à l'état du rejeu complet après la fuite. |
| C1-T03 | A2 | Pour chaque monnaie et pour chaque bien, séparément (crédits et biens ne sont jamais additionnés), la somme des soldes des comptes de crédits ou des stocks des entrepôts et soutes est identique avant et après le raid, aux transformations et destructions explicites près. La conservation exacte par affaire n'a que trois causes de variation de la répartition d'un solde ou d'un stock : (a) la pose d'étiquette dans les circonstances de la décision `2026-11-20-provenance-etiquetage.md` (transfert sans consentement, finalité déclarée illégale par la juridiction) ; (b) la propagation au prorata lors d'un transfert ; (c) le regroupement au-delà de N_max, transformation explicite qui fusionne les entrées les plus faibles dans l'affaire nulle (C1-T04). Pour chaque monnaie et chaque bien, la somme d'une affaire sur l'ensemble des comptes de crédits, entrepôts et soutes ne varie que par (a) ou (c), jamais par (b). |
| C1-T04 | A9 | Tout fait `value.transferred` porte `provenance.by_affair` : de 1 à N_max entrées, chacune avec une affaire (ou nulle) et un montant entier au moins égal à 1, dont la somme vaut exactement `amount_minor_units`. Le prélèvement d'un transfert de x sur un solde b donne à chaque affaire la part x·a/b arrondie par la méthode du plus fort reste, une égalité étant départagée par l'identifiant d'affaire croissant ; la somme des parts vaut x exactement. L'arithmétique entière large est testée : un produit montant par montant dépassant 64 bits donne le même résultat. Au-delà de N_max entrées sur un solde ou un stock, les plus faibles sont regroupées dans l'affaire nulle dans un ordre déterministe : c'est la cause (c) de C1-T03, une transformation explicite qui ne change ni le solde ni le total de la monnaie ou du bien, et qui modifie la somme de chaque affaire fusionnée et celle de l'affaire nulle exactement de la même somme. Un transfert sans consentement étiquette la totalité du montant transféré de l'affaire du raid (circonstance de la table de données). Une vue en parties par million, dérivée, sert à l'affichage et aux tests. Les montants par affaire ne modifient aucun montant total (C1-T03). |
| C1-T05 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; pour chaque fait, l'émetteur et le kind sont autorisés par les `x-emitters` et `x-kinds` de son type. Test négatif : l'écriture d'un fait par un composant non autorisé est refusée et le journal reste inchangé. Les faits `bubble.opened`, `bubble.closed` et `bubble.ownership_changed` (kind system) ne peuvent être émis que par le moteur du monde, jamais par une bulle ni par un acteur ; la passerelle de sessions ne peut émettre que `character.connection_changed`. |
| C1-T06 | Bulle | Test négatif : une tentative de la bulle de modifier une entité qu'elle ne possède pas est refusée ; de même, l'émission par la bulle d'un `assertion.learned` pour un observateur qu'elle ne possède pas est refusée, et le journal reste inchangé. À la fermeture, tous les faits de la bulle sont intégrés au journal de l'unique région de la bulle, encadrés par `bubble.opened` et `bubble.closed`, sans précéder l'ouverture et sans contredire ce qu'un joueur a vu. |
| C1-T07 | A8 | Toute assertion sur J ou V dans le graphe de SS est tracée jusqu'à un fait `assertion.learned` dont SS est l'observateur ; aucune assertion n'existe sans fait de perception. |
| C1-T08 | A8 | Test métamorphique : si l'on change dans les faits `world` l'identité des assaillants sans modifier aucun fait de perception, les intentions émises par F2 sont identiques. |
| C1-T09 | A8, attribution | La confiance attribuée à V puis à J par SS ne varie qu'aux instants des faits de perception ; elle ne dépasse le seuil d'attribution (paramètre à sourcer) qu'après un nombre minimal de preuves distinctes (paramètre à sourcer). |
| C1-T10 | Délais, réseaux | Nominal : le fait de perception « vol connu » de l'opérateur d'A date au plus du temps du vol plus le délai intra-zone (négligeable : « quasi instantané » selon la décision `2026-11-20-reseaux-portee-limitee.md` ; seuil : paramètre à sourcer). |
| C1-T11 | Délais, réseaux | V1 : aucun fait de perception de l'opérateur sur le vol avant le premier de la resynchronisation et de l'arrivée d'un messager ; la fenêtre entre le vol et ce moment est strictement positive ; le journal de la région d'A est créé à la demande, avec un identifiant déterministe dérivé du lieu, et ses faits ne rejoignent les autres régions que par les canaux physiques. |
| C1-T12 | A2 | V1 : après resynchronisation, aucun crédit n'est créé ni perdu entre le compte de crédits local et le compte de crédits central, et aucun montant par affaire n'est créé ni perdu, hors regroupement au-delà de N_max (cause (c) de C1-T03). |
| C1-T13 | A3, granularité | Aucun fait de perception individuelle n'existe pour un PNJ éloigné sans ordre ; le nombre de faits de perception est borné par le nombre d'individus proches, d'organisations et de cohortes, pas par la population. |
| C1-T14 | Faits notables | Un fait non notable (sous le seuil défini en données ; `2026-11-20-format-des-faits.md` §4, point 2) ne génère aucune perception en dehors des témoins directs. |
| C1-T15 | Mort rare | Aucun passage à l'état « mort » sans passage antérieur par « incapacité », sauf acte délibéré tracé (exécution, avec témoins et conséquences pour son auteur) ; toute mort a pour cause un acte délibéré ou l'expiration de la fenêtre sans soins, tracé par `causation_id` (décision `2026-11-20-mort-et-persistance.md`). |
| C1-T16 | Amplification, A4 | La valeur de l'escalade lue paresseusement est identique à celle d'un calcul à chaque tick ; le franchissement du seuil produit exactement un fait `regime.threshold_crossed`. |
| C1-T17 | Dissipation | Lire une variable à décroissance (peur, rumeur) à t1 puis à t2 donne la même valeur que lire directement à t2. |
| C1-T18 | Journal de bord | Chaque entrée du robot correspond à un fait du monde ; chaque entrée falsifiée a pour auteur le joueur ; une inspection ne produit d'assertions que sur le contenu inspecté. |
| C1-T19 | A12 | Aucun fait ne contient de texte affichable : messages et entrées du robot sont des identifiants et des paramètres typés. |
| C1-T20 | A11 | V4 : chaque fait exécuté par un PNJ porte l'identifiant du PNJ comme exécutant et celui de J comme ordonnateur. Toute perception de J sur le raid est un fait `assertion.learned` d'observateur J dont le canal est l'un de ceux de la section 6 pour J (compte rendu de l'équipage, journal de R, rumeur) ; aucune perception de J sur le raid n'existe sans l'un de ces canaux, et aucune n'est datée avant l'émission du compte rendu, de l'entrée de journal ou du fait de rumeur qui la porte, augmentée du délai du canal. |
| C1-T21 | A3, A2 | La matérialisation d'individus depuis une cohorte quand J s'approche, puis leur retour dans la cohorte, conserve les effectifs : un individu matérialisé est retiré de sa cohorte. |
| C1-T22 | A1 | Permuter l'ordre de traitement des entités ne change pas l'état final : chaque tirage dépend de (graine, entité, région ou bulle, tick local, type de tirage) seulement. Dans une bulle, le tick local compte les ticks de la bulle : le résultat d'un tirage de bulle ne dépend pas du nombre de ticks du monde écoulés pendant la scène, et la clé de tirage d'une bulle contient l'identifiant de la bulle (deux bulles de même tick local ont des clés distinctes). |
| C1-T23 | Déconnexion | V8 : aucun fait de mort ni de privation de liberté ne vise le personnage déconnecté avant sa reconnexion ; la fenêtre de secours commence à la reconnexion ; un mandat éventuel reste en attente ; après le délai long (paramètre), la résolution suit les ordres permanents et produit des faits d'intentions de PNJ. Les faits `character.connection_changed` (kind system, passerelle de sessions) datent la déconnexion et la reconnexion ; ils ne portent aucun identifiant de compte utilisateur, de session ni d'appareil. |
| C1-T24 | A8, traçage | Test métamorphique : deux juridictions de méthodes de traçage différentes (par exemple premier entré-premier sorti et prorata), recevant les mêmes faits de perception sur le même butin, produisent des assertions de provenance différentes sans qu'aucun fait du monde change ; la vérité des montants par affaire du moteur n'est lue que par les tests et les règles d'instruments (audit, analyse d'une marchandise) ; aucun enquêteur, juge ni autorité ne la lit. |
| C1-T25 | A10 | Aucune action scriptée « raid » : l'ensemble des types d'intentions émises dans C1 est inclus dans les intentions des primitives de l'architecture (§9) ; aucun type de fait ni d'intention n'est propre au scénario (aucun type dont le nom ou la structure désigne le raid, le butin ou l'avant-poste). Une intention qui ne se compose pas de primitives est refusée et journalisée comme action non couverte (décision `2026-11-20-arbitrages-cas-usage.md`, §4). Le raid se lit dans le journal comme une suite de faits de primitives reliés par `causation_id` et `correlation_id`. |
| C1-T26 | A13 | Les normes des défenseurs (seuil de résistance, loyauté envers l'opérateur) sont des données de la fixture, lues par la règle de décision de E6 ; aucune norme ni aucun seuil n'est codé dans le moteur. Pour des normes où la résistance est dominée (paramètre de fixture, à fixer par JF), la résistance n'apparaît sur aucune graine ; pour des normes où elle domine, elle apparaît sur au moins une graine du lot ; la décision de chaque défenseur ne dépend que de ses croyances (faits de perception) et de ses normes. |

## 12. Questions ouvertes

Les points tranchés par `2026-11-20-arbitrages-cas-usage.md`, `2026-11-20-provenance-etiquetage.md`, `2026-11-20-faits-systeme-et-securite.md`, `2026-11-20-regions-et-bulles.md` et `2026-11-20-deconnexion.md` sont consignés sous la forme « Qn — fermée par <décision> » quand une question portait leur objet ; la numérotation est conservée pour que les renvois entre cas restent valides. Les points tranchés plus tôt par `2026-11-20-arbitrages-cas-usage.md` et `2026-11-20-deconnexion.md` ont été retirés de la liste avant cette règle.

- **Q1 — fermée par `2026-11-20-regions-et-bulles.md`.** Toute zone sans couverture est une région, au journal propre, créée à la demande.
- **Q2 — fermée par `2026-11-20-faits-systeme-et-securite.md`.** `bubble.opened`, `bubble.closed` et `bubble.ownership_changed` sont des faits system, émis par le moteur du monde.
- **Q3 — Interaction en bulle.** Temps réel, tours simultanés ou ralenti : décision 3.8 non prise. Le cas est écrit pour ne pas en dépendre.
- **Q4 — Monnaie hors réseau.** Comment un compte de crédits local d'un avant-poste hors couverture se tient-il et se resynchronise-t-il ? Quelle règle en cas de conflit entre deux versions du compte de crédits ? La décision `2026-11-20-regions-et-bulles.md` fixe seulement le canal (liaison rétablie, messager) et laisse la règle de resynchronisation d'un compte de crédits local à spécifier.
- **Q5 — fermée par `2026-11-20-regions-et-bulles.md`.** Une bulle appartient à une seule région ; ses faits vont dans le journal de cette région ; à la sortie d'une bulle, l'entité reprend la clé de sa région.
- **Q6 — Représentation des actes graves.** Décision ouverte (architecture §15, PEGI) ; elle conditionne l'affichage de E6, pas la simulation.
- **Q7 — fermée par `2026-11-20-provenance-etiquetage.md`.** Le moteur appose l'étiquette sur la totalité d'un transfert sans consentement ; montants entiers par affaire, plus fort reste.
- **Q8 — Identité et signature de V.** La décision `2026-11-20-identite-vaisseau.md` distingue l'identité modifiable (nom, pavillon, propriétaire), le transpondeur (éteint, falsifié) et la signature physique, mesurable et difficile à dissimuler. E2, E9 et le type `signature.changed` parlent de « signature » sans cette distinction ; à réécrire une fois confirmé.
- **Q9 — Termes absents de `docs/glossaire.md`.** Incapacité, inspection, arrestation, enquête et enquêteur, anomalie, fausse piste.
- **Q10 — Paramètres à sourcer.** Seuil d'escalade, seuil d'attribution, nombre minimal de preuves, délais organisationnels, délais sociaux, demi-vies (peur, rumeur), seuil des faits notables (défini en données ; `2026-11-20-format-des-faits.md` §4, point 2), taux de détection, durée de présence d'un personnage qui se déconnecte face à un danger, délai long de résolution sans le joueur, effectifs de la fixture, nombre de graines N. N_max (nombre maximal d'entrées de provenance par solde ; 8 proposé, à confirmer par le banc d'essai) est un paramètre de conception, non un paramètre à sourcer.
- **Q11 — Notes libres du journal de bord.** La décision `2026-11-20-journal-de-bord.md` prévoit que le joueur remplit son journal de « notes libres, hypothèses, ambitions », alors qu'aucun fait ne porte de texte affichable (A12). Comment une note libre du joueur est-elle représentée ? Question non résolue ici.
