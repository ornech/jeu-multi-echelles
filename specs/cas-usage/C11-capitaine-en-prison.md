# C11 — Capitaine en prison

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte) ; réduit au transfert du journal de bord et au changement de personnage par `docs/decisions/2026-11-30-revue-des-cas-usage.md` : la justice (mandat, procès, peine, prison, évasion) est hors du cas ; texte à réécrire à l'approche de G5
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G5 (jeu à plusieurs, déconnexion, rattachement compte–personnage) ; la part sans joueur (variante V1) peut être rejouée dès G3
- Exigences éprouvées : A1, A2, A3, A6, A7, A8, A11, A12, A13, A15 ; B2 pour les PNJ exécutants
- Mécanismes éprouvés : arrestation à la reconnexion (mandat en attente), procès, transmission du journal de bord, succession par les statuts, tentative d'évasion, personnage déconnecté, ancien personnage devenu PNJ
- Cas historique de validation : une procédure judiciaire, une détention et une évasion documentées, **source à trouver** (aucune clé de `docs/sources.bib` ne les désigne ; les motifs à reproduire restent à extraire)
- Cas liés : C1 et C4 (l'affaire qui vaut le mandat), C5 (ordres à l'équipage), C8 (statuts et commandement). Aucune dépendance d'exécution : C11 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`) ; « journal de bord » : `Logbook` ; « transmission du journal » : `LogbookTransfer` ; « robot » désigne le robot assistant (`CompanionRobot`) ; « statuts » : `Charter` ; « juridiction » : `Jurisdiction` ; « ordre permanent » : `StandingOrder` ; « session » : `Session`. Une année du monde dure environ 15 jours réels (décision `2026-11-20-valeur-de-k.md`). Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`.

## 1. Résumé

Le capitaine J, joueur déconnecté, est visé par un mandat en attente ; à sa reconnexion il est arrêté, jugé et condamné. Indisponible durablement, il transmet son journal de bord à un membre d'équipage, que le joueur incarne désormais, tandis que J devient un PNJ en détention ; une évasion est tentée.

## 2. Situation de départ

### Lieu

Station S, zone couverte, sous une juridiction JS. Le vaisseau V est à quai ; une prison PR se trouve à S. Les communications y sont quasi instantanées.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| P, J | Joueur et son personnage, capitaine de V, déconnecté au départ ; sa session est liée à la clé d'un appareil |
| M1, M2 … Mn | Membres d'équipage PNJ ; M1 est le second, lié à J ; loyautés propres |
| R | Robot de J ; sa mémoire est liée au journal de bord ; sa synchronisation suit les réseaux à portée limitée |
| O | Organisation : l'équipage ; statuts (fiche d'organisation) qui désignent l'intérim et la succession |
| JS, SJ | Juridiction de S et son service de police, PNJ ; détient l'affaire A0 et ses assertions |
| JU, PS, LW | Juge, procureur, avocat de J, PNJ ; décident selon leurs croyances, leurs normes et leurs statuts |
| GD, DT | Gardiens (individus et cohorte) et détenus de PR (cohorte) |
| F | Un faussaire, intermédiaire de passage frauduleux de messages (variante V4) |

### État du monde

- L'affaire A0 est antérieure au cas (fixture) ; l'autorité de JS tient dans son graphe d'assertions des assertions sur J dont la confiance dépasse son seuil d'arrestation (valeurs : paramètres à sourcer) ; un mandat est en attente.
- Les avoirs de J (comptes, vaisseau, biens) sont à son nom ; une procuration préalable existe ou non selon la variante (V5).
- Le journal de bord de J contient des entrées du robot, fidèles, et des entrées de J, éventuellement falsifiées ; une copie existe ou non (paramètre de fixture).
- Les statuts de O désignent l'intérim et la succession du capitaine (modèle : articles de pirates, comme C8, par cohérence ; Q6).
- La loi de JS précise si le journal de bord peut être exigé ou saisi, la procédure du procès, le sort des avoirs d'un détenu (données ; sources à trouver).

### Ce que chacun sait au départ

| Acteur | Sait | Ignore |
| --- | --- | --- |
| P / J | Ses actes dans A0 ; que la justice pourrait le chercher | Qu'un mandat est en attente et sa confiance |
| M1 | Une partie des actes de J | Le contenu du journal de J |
| JS, SJ | Leurs assertions sur A0, le mandat | La vérité de A0 |
| JU, PS, LW | Ce que le dossier contient ; leurs normes | La culpabilité réelle |
| Équipage | Que J est absent | Le mandat |

## 3. Déroulement nominal

1. **E1 — J est hors ligne.** Le personnage reste à quai ; il peut être repéré ; l'arrestation est suspendue : le mandat reste en attente. Aucune privation de liberté ni mort ne vise J.
2. **E2 — Reconnexion.** P se reconnecte ; J se retrouve face aux autorités. La fenêtre de secours de la décision sur la mort commence à ce moment. J peut résister, fuir, négocier ou se rendre ; aucune issue n'est scriptée.
3. **E3 — Arrestation.** J se rend. Le mandat s'exécute : J est arrêté (`character.state_changed`) ; ses comptes sont gelés et son vaisseau saisi selon les données de JS ; son journal de bord est exigé ou saisi si la loi le permet.
4. **E4 — Détention et procédure.** Charges, détention provisoire, avocat (Contracter), preuves et témoins. P continue de jouer J : communications, avocat, éventuelle corruption, préparation de la défense.
5. **E5 — Procès et peine.** Le juge décide à partir du graphe d'assertions de l'autorité et de ses normes ; la peine se traduit en durée du monde, convertie avec k = 24.
6. **E6 — Transmission du journal.** Indisponible durablement, J transmet son journal à M1 (lien existant, acceptation selon ses intérêts, canal disponible). Le rattachement compte–personnage change à l'issue d'une intention validée : P contrôle désormais M1 ; J devient un PNJ, avec sa mémoire et ses intérêts.
7. **E7 — Situation du successeur.** M1 reçoit le savoir du journal ; les crédits, le vaisseau et les biens restent à J (gelés ou saisis) ; la réputation de M1 est la sienne ; la loyauté de l'équipage reste attachée à J ; ennemis et dettes restent à J, mais être son proche ou détenir son journal peut suffire à les attirer. L'autorité de M1 sur l'équipage dépend des statuts, jamais de la possession du journal.
8. **E8 — Tentative d'évasion.** P, comme M1, prépare l'évasion de J : ordres à l'équipage (A11), pots-de-vin, repérage (Observer), diversion. J (PNJ) doit y consentir selon ses intérêts. L'issue (réussite, échec, trahison d'un gardien) vient de la simulation.
9. **E9 — Suites.** Réussite : J, évadé, est un fugitif PNJ ; P ne peut le reprendre que par une nouvelle transmission que J doit accepter. Échec : peines aggravées, perte de loyautés, exposition de M1 et de l'équipage.

## 4. Variantes et échecs

- **V1 — J ne se reconnecte pas.** Après un délai long (paramètre à sourcer), la situation est résolue sans le joueur selon les ordres permanents de l'équipage et du robot. Ce que « résolue » signifie pour un mandat est à préciser (Q5) (C11-T16).
- **V2 — J résiste ou fuit à la reconnexion.** Poursuite, éventuelle bulle ; la mort reste rare et jamais instantanée : incapacité, fenêtre de secours, reddition, capture (C11-T05).
- **V3 — M1 refuse.** Ses intérêts s'y opposent : la transmission échoue ; J reste joué en détention, ou un autre destinataire est sollicité (C11-T09).
- **V4 — Aucun canal.** Le robot est saisi, l'avocat n'est pas disponible : la transmission est impossible tant qu'aucun canal n'existe ; un message passé en fraude (Contracter avec F, Transférer une valeur) en ouvre un, avec ses risques (C11-T09).
- **V5 — Procuration préalable.** Un acte légal avant l'arrestation transmet le vaisseau à M1 ou à l'équipage ; sans lui, le vaisseau reste à J, saisi (C11-T10).
- **V6 — Journal saisi, copie.** Le journal saisi devient une pièce du dossier ; une copie a été faite : la faire, et la garder, est un choix avec ses risques (C11-T08).
- **V7 — Marchandage de peine.** J, joué, dénonce des membres de l'équipage en échange d'une peine réduite : la loyauté des autres s'effondre à mesure que la nouvelle se répand (C11-T13).
- **V8 — Évasion ratée ou trahie.** Un gardien corrompu trahit : peine aggravée ; M1 est exposé (C11-T15).
- **V9 — Un autre destinataire joueur.** Le journal est transmis au personnage d'un autre joueur : c'est un document, sans aucun changement de contrôle (C11-T11).
- **V10 — Un autre intérim que M1.** Les statuts désignent M2 : M1, contrôlé par P, détient le journal mais n'a aucun poste (C11-T12).
- **V11 — Mort en détention.** Absence de soins à temps ou acte délibéré, avec témoins et conséquences pour son auteur : succession selon l'avance prise (testament, pacte d'équipage) ou les règles de la juridiction ; dettes transmises avec option pour l'héritier (C11-T17).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| avant E1 mandat en attente | `warrant.issued` | à définir | world | validateur d'intentions (intention de PNJ de JS) |
| E1, E2 déconnexion, reconnexion | `character.connection_changed` | à définir | system | passerelle de sessions, nouvelle entité émettrice qui ne peut émettre que ce type ; aucun identifiant de compte, de session ni d'appareil (décision `2026-11-20-faits-systeme-et-securite.md`) |
| E2 repérage de J | `assertion.learned` (observateur : SJ) | existant | perception | moteur du monde |
| E2, V2 résistance, fuite | `coercion.applied` ; `entity.moved` ; `character.state_changed` | à définir | world | validateur d'intentions ; bulle si une scène s'ouvre |
| E3 arrestation | `character.state_changed` | à définir | world | validateur d'intentions (intention de PNJ de SJ) |
| E3 gel des comptes, saisie du vaisseau | `account.frozen` ; `asset.seized` | à définir | world | validateur d'intentions (intention de PNJ de JS) |
| E3, V6 saisie ou exigence du journal | `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ de JS) |
| E3, V6 contenu du journal connu de l'autorité | `assertion.learned` (observateur : JS, canal : document) | existant | perception | moteur du monde |
| E4 engagement de l'avocat, honoraires | `contract.proposed`, `contract.accepted` ; `value.transferred` | à définir ; existant | world | validateur d'intentions |
| E4 ouverture de la procédure | `proceeding.opened` | à définir | world | validateur d'intentions (intention de PNJ de JS) |
| E5 jugement | `verdict.rendered` | à définir | world | validateur d'intentions (intention de PNJ : le juge) |
| E5 peine | `sanction.applied` | à définir | world | validateur d'intentions (intention de PNJ de JS) |
| E6 transmission du journal | `logbook.transferred` | à définir | world | validateur d'intentions |
| E6 changement de rattachement compte–personnage | `player.control.reassigned` | à définir | system | validateur d'intentions, à l'issue d'une intention validée de transmission ; `causation_id` vers l'intention ; identifiants de personnages seulement |
| E7 savoir du journal chez le successeur | `assertion.learned` (observateur : M1, canal : document) | existant | perception | moteur du monde |
| E7, V10 intérim et succession | `post.assigned` | à définir | world | moteur du monde (selon les statuts) |
| E8 ordres d'évasion | `order.issued` | à définir | world | validateur d'intentions |
| E8 pots-de-vin | `value.transferred` (consent = true, finalité illégale) | existant | world | validateur d'intentions |
| E8 évasion | `entity.moved` ; `character.state_changed` | à définir | world | validateur d'intentions ; bulle si une scène s'ouvre |
| E8 refus de J d'être libéré | `action.failed` | à définir | world | validateur d'intentions (intention de PNJ) |
| V7 dénonciation | `message.sent` | à définir | world | validateur d'intentions |
| V11 mort en détention | `character.state_changed` | à définir | world | validateur d'intentions ou moteur du monde (abandon) |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « arrestation de J »). Messages et entrées de journal sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| SJ, JS | Présence de J ; contenu du journal saisi ; témoignages | Observation, document, témoin | Quasi instantané dans la zone ; délai organisationnel d'analyse (paramètre à sourcer) | Organisation ; individu pour l'agent qui exécute un ordre |
| J (joué) | Charges, preuves, sort de ses avoirs | Notification, avocat, témoin | Quasi instantané dans la zone | Individu |
| M1 puis P | Le contenu du journal reçu (comme document) ; la situation de l'équipage | Document, rapport | À la remise du document | Individu |
| Équipage | L'arrestation, le sort de J, la décision de ne pas le sauver | Rumeur, témoin | Délai social (paramètre à sourcer) | Individu (PNJ proches d'un joueur) |
| Publics | Procès, peine, évasion | Rumeur, presse | Délai social | Cohorte, au-delà du seuil de notoriété |
| Client de P | Les croyances du personnage contrôlé (J puis M1) (A15) | Projection de croyances | Selon la zone d'intérêt | Individu |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Liberté, avoirs, santé de J ; changement de personnage du joueur ; J devient PNJ | Peine : durée du monde ; loyauté : accumulation, effondrement rapide |
| Équipage | Intérim, loyauté attachée à J, gestion par M1, risque de défection | Statuts ; seuils d'action collective |
| Station | Ordre public, saisie du vaisseau, image des autorités | — |
| Faction / juridiction | Application de la loi, réputation de JS | Décisions de PNJ selon leurs statuts |
| Géopolitique | Aucune (sauf juridiction étrangère en cas de fuite) | — |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Résister, fuir, négocier ou se rendre à la reconnexion | Liberté immédiate contre risques et aggravation | Moyens des autorités, mort rare | Dossier, ennemis |
| Corrompre, plaider, dénoncer | Peine contre loyauté et risque | Intégrité des agents, réaction de l'équipage | Réputation, loyauté |
| Transmettre ou continuer de jouer J | Agir librement contre rester attaché à un personnage immobilisé | Acceptation de M1, canal | Un seul personnage ; savoir transmis, avoirs et loyauté laissés |
| Qui choisir comme successeur | Compétence, lien, intérêts | Intérêts réels de M1 | Autorité selon les statuts |
| Préparer une procuration | Protéger le vaisseau contre risque d'abus | Honnêteté du mandataire | Contrôle du vaisseau |
| Faire ou garder une copie du journal | Prudence contre risque de saisie | Perquisition, loi locale | Preuve contre J |
| Tenter l'évasion | Liberté contre peine aggravée et exposition de l'équipage | Gardiens, J consent-il | Fugitif ; reprise par nouvelle transmission |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Mandat en attente et reconnexion | E1, E2 | Décision `2026-11-20-deconnexion.md` (choix de conception) |
| Mort rare, incapacité, fenêtre de secours | V2, V11 | `dupuy1990attrition`, `goldenhour` (a-verifier ; pertinence de la première à confirmer par JF) |
| Transmission du journal : conditions et effets | E6, E7 | Décision `2026-11-22-personnage-unique-et-journal-transmis.md` (acceptée ; choix de conception) |
| Statuts : intérim, succession, autorité | E7, V10 | Décision `2026-11-20-gouvernance-statuts.md` ; légitimité : `weber1922wirtschaft` (a-verifier) |
| Option successorale en cas de mort | V11 | `codecivil-option-successorale` (a-verifier ; pertinence à confirmer par JF) |
| Attribution et preuve, pièce du dossier | E4, E5, V6 | `rid2015attributing` (a-verifier ; page à préciser ; le rôle judiciaire est à confirmer par JF) |
| Société des détenus | E4, E8 | `sykes1958society` (a-verifier ; pertinence à confirmer par JF) |
| Loyauté et effondrement par trahison | V7 | `hirschman1970exit`, `shils1948cohesion` (a-verifier ; pertinence à confirmer par JF) |
| Réputation par public | E9 | `axelrod1984evolution`, `greif1993contract` (a-verifier) |
| Délégation d'ordres à l'équipage | E8 | `jensen1976theory`, `usarmy2019adp60` (a-verifier ; pages à préciser) |
| Authentification : rattachement compte–personnage, preuve de possession | E6, E7 | Décision `2026-11-20-authentification.md` ; `rfc9449`, `webauthn2021` (a-verifier) |
| Cas historique de validation : procédure, détention, évasion | Motifs à reproduire | Source à trouver |
| Procédure judiciaire par juridiction : charges, preuve, jugement, peine | E4, E5 | Source à trouver |
| Gel, saisie et sort des avoirs d'un détenu | E3 | Source à trouver |
| Vie en prison : actions disponibles, communications, sécurité | E4 | Source à trouver |
| Corruption d'un agent public | E4, V7 | Pertinence de `becker1968crime`, `pound1910law` et `ti-cpi` (a-verifier), citées par la décision `2026-11-20-etablissements.md`, à confirmer par JF |
| Marchandage de peine | V7 | Source à trouver |
| Évasion : préparation, probabilité, conséquences | E8 | Source à trouver |
| Procuration et transfert d'un vaisseau par acte légal | V5 | Source à trouver |
| Normes des juges et des gardiens (A13) | E5, E8 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | V2, E8 |
| Observer | E8 (repérage) |
| Transmettre | E6 (le journal), V7 |
| Transférer une valeur | E4, E8 |
| Contracter | E4, V4 |
| Contraindre | E2, V2, E8 |
| Dissimuler | E8 (diversion, passage frauduleux) |
| Signaler | Aucune |
| Mobiliser | Aucune |
| Bulle | V2, E8 (variante) |
| A1 hasard à compteur | Jugement, évasion, repérage ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Avoirs gelés, honoraires, pots-de-vin |
| A3 multi-résolution | Cohortes de gardiens et de détenus ; matérialisation d'individus (gardien corrompu) |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Dossier, verdict, mémoire de l'ancien personnage |
| A11 ordres et délégation | Ordres d'évasion, ordres permanents de l'équipage |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Juges, gardiens, équipage |
| A15 le client ne reçoit que des croyances | Changement de personnage |
| B2 budget de calcul | PNJ exécutants simulés individuellement |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les sessions sont simulées par des identités et des preuves de test.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C11-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C11-T02 | A6 | L'état reconstruit depuis un instantané pris pendant la déconnexion, puis depuis un instantané pris après la transmission, puis rejoué, est identique à celui du rejeu complet. |
| C11-T03 | Déconnexion | Tant que J est déconnecté, aucun fait d'arrestation, de privation de liberté ni de mort ne le vise ; le mandat reste un fait en attente ; aucune autorité n'exécute l'arrestation avant la reconnexion ; la déconnexion et la reconnexion sont datées par des faits `character.connection_changed` (kind system, passerelle de sessions). |
| C11-T04 | Mandat à la reconnexion | La reconnexion produit une situation où les autorités agissent ; l'arrestation est une intention de PNJ validée, jamais un fait automatique ; la fenêtre de secours de la décision sur la mort commence à la reconnexion, datée par le fait `character.connection_changed` correspondant. |
| C11-T05 | Choix du joueur | À la reconnexion, les intentions de résister, fuir, négocier et se rendre sont toutes acceptées par le validateur si elles respectent les règles ; aucune issue n'est scriptée ; une mort n'intervient qu'après incapacité ou par acte délibéré tracé. |
| C11-T06 | A2, gel | Les comptes gelés ne changent aucun solde ; tout transfert depuis un compte gelé est refusé par un fait de refus ; la somme des soldes est conservée ; la saisie d'un bien est un fait avec ses conséquences pour la propriété. |
| C11-T07 | A8, verdict | Test métamorphique : modifier la culpabilité réelle sans modifier aucun fait de perception de l'autorité ne change aucune intention du juge, hors tirages ; le verdict est une fonction du graphe d'assertions de l'autorité et des normes de ses données. |
| C11-T08 | Journal comme pièce | Le contenu d'un journal saisi entre dans le graphe de l'autorité par des faits de perception de canal « document » ; une entrée falsifiée par le joueur est une prétention ; elle n'est démasquée que par un fait de perception contradictoire ; faire une copie et la garder sont des faits. |
| C11-T09 | Transmission : conditions | Tests négatifs : la transmission est refusée sans lien existant, sans acceptation du destinataire selon ses intérêts, ou sans canal disponible ; chaque refus est un fait et ne change aucun rattachement ; avec les trois conditions, la transmission est acceptée. |
| C11-T10 | Transmission : effets | Après transmission : crédits, vaisseau et biens restent à J, sauf acte légal préalable (V5) ; la réputation de M1 est celle de M1 ; la loyauté de l'équipage reste attachée à J ; dettes et ennemis restent attachés à J ; chaque ligne est vérifiée par un test. |
| C11-T11 | Un seul personnage ; destinataire joueur | À tout instant, une session contrôle exactement un personnage ; après transmission à M1, la session de P contrôle M1 et plus J ; une intention de la session de P désignant J est refusée ; avec un destinataire joueur (V9), aucun rattachement ne change, aucun fait `player.control.reassigned` n'est produit et le journal n'est qu'un document. Le changement de rattachement est le fait `player.control.reassigned` (kind system, émis par le validateur d'intentions, `causation_id` vers l'intention de transmission, identifiants de personnages seulement). |
| C11-T12 | Autorité par les statuts | Détenir le journal ne confère aucun poste ; le poste de capitaine ou d'intérim est attribué selon les statuts par `post.assigned` ; avec un autre intérim désigné (V10), M1 n'a aucun poste. |
| C11-T13 | Ancien personnage PNJ | J devient un PNJ dont les croyances au moment de la transmission sont celles de P ; ses décisions suivent son planificateur, ses croyances et ses intérêts ; il peut dénoncer, négocier ou refuser une évasion ; la loyauté de l'équipage se met à jour par les seuls faits de perception reçus (V7). |
| C11-T14 | A15 | Après transmission, la projection de croyances du client de P ne contient que les croyances de M1 et les assertions tirées du document ; aucune croyance restante de J ; modifier l'état caché de J sans fait de perception ne change pas la projection. |
| C11-T15 | Évasion | L'évasion est un enchaînement d'intentions de PNJ et de joueur ; son issue dépend de tirages et de données ; avec des données où J refuse la libération (intérêts), elle n'aboutit sur aucune graine ; avec un gardien corrompu, la trahison est un fait tracé ; aucun résultat n'est scripté. |
| C11-T16 | Résolution sans joueur | V1 : après le délai long, les faits produits viennent d'intentions de PNJ agissant sous ordres permanents ; aucun fait n'a une intention de joueur pour origine ; la situation n'est jamais résolue par une privation de liberté de J pendant sa déconnexion ; l'absence de fait `character.connection_changed` de reconnexion est ce qui laisse le délai long courir. |
| C11-T17 | Mort en détention | V11 : une mort en détention a pour cause un acte délibéré (avec témoins) ou l'expiration de la fenêtre sans soins, tracée par `causation_id` ; la succession suit la désignation à l'avance ou les règles de la juridiction ; dettes transmises avec option pour l'héritier ; connaissances non transmises hors de ce qui est écrit. |
| C11-T18 | Durées, k | La peine, exprimée en durée du monde, est convertie avec k = 24 : une année du monde dure environ 15 jours réels ; la durée réelle d'une peine ne contraint pas P, qui peut jouer J ou transmettre. |
| C11-T19 | A11, B2 | Les ordres d'évasion portent M1 comme ordonnateur ; les PNJ exécutants sont simulés individuellement à chaque tick. |
| C11-T20 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; la passerelle de sessions ne peut émettre que `character.connection_changed` (test négatif) ; `player.control.reassigned` n'est émis que par le validateur d'intentions. |
| C11-T21 | A12 | Aucun fait ne contient de texte affichable : charges, verdict, messages et entrées de journal sont des identifiants et des paramètres typés. |
| C11-T22 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C11-T23 | Frontière de sécurité | Les faits `character.connection_changed` et `player.control.reassigned` ne portent aucun identifiant de compte, de session ni d'appareil (C4-T14, C8-T11) ; seuls des identifiants de personnages y figurent ; les rejets d'authentification éventuels vont dans le journal de sécurité, jamais dans le journal des faits. |

## 12. Questions ouvertes

- **Q1 — fermée par `2026-11-20-faits-systeme-et-securite.md`.** `character.connection_changed` est un fait system, émis par la passerelle de sessions ; il ne porte aucun identifiant de compte, de session ni d'appareil.
- **Q2 — Durée des peines.** Une année du monde dure environ 15 jours réels ; la décision n'indique pas de durée de peine ni la façon dont un joueur en prison joue le temps. Le cas suppose que transmettre ou jouer J en détention suffit ; à confirmer.
- **Q3 — La prison comme lieu.** Les actions disponibles à un détenu (communiquer, corrompre, préparer une évasion), la sécurité et les visites ne sont pas définies.
- **Q4 — Sort des avoirs.** Gel ou saisie, selon la juridiction ; l'ancien personnage conserve ses avoirs, mais leur gestion pendant sa détention (qui peut les mouvementer) n'est pas définie.
- **Q5 — « Résolue sans le joueur ».** La décision `2026-11-20-deconnexion.md` dit qu'après un délai long la situation est résolue selon les ordres permanents de l'équipage et du robot ; ce que cela produit pour un mandat en attente (exécution, prescription, caution) n'est pas défini.
- **Q6 — Modèle de statuts de la fixture.** Le cas reprend les articles de pirates de C8 par cohérence ; l'élection d'un nouveau capitaine après l'indisponibilité de J relève de la fiche d'organisation (à sourcer).
- **Q7 — fermée par `2026-11-20-faits-systeme-et-securite.md`.** `player.control.reassigned` est un fait system, émis par le validateur d'intentions à l'issue d'une intention validée de transmission ; il ne porte que des identifiants de personnages.
- **Q8 — Mémoire de l'ancien personnage.** Il devient un PNJ « avec sa mémoire » : ses croyances sont-elles celles de l'instant de la transmission, qui évoluent ensuite selon ses propres perceptions ? Le cas suppose que oui.
- **Q9 — Copie du journal.** La décision dit qu'une copie est possible et risquée ; sa représentation (nouvelle entité de journal, objet du monde, entrée de journal) n'est pas définie.
- **Q10 — Termes absents de `docs/glossaire.md`.** Mandat, arrestation, procès, verdict, peine, prison, évasion, avocat, caution, saisie, gel de compte, procuration, intérim, successeur.
- **Q11 — Paramètres à sourcer.** Seuil d'arrestation, seuils de preuve du juge, durée de la détention provisoire, délai long de résolution sans le joueur, durée de la fenêtre de secours, probabilités de corruption et d'évasion, honoraires, effectifs de la fixture, nombre de graines N.
