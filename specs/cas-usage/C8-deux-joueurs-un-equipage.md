# C8 — Deux joueurs, un équipage

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte)
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G5 (multijoueur ; l'authentification est mise en œuvre en phase 5)
- Exigences éprouvées : A1, A6, A7, A8, A12, A13, A15 ; variante A11
- Mécanismes éprouvés : multijoueur, statuts en données (modèle des articles de pirates), destitution par vote, mutinerie, tromperie entre joueurs, frontière de sécurité de l'authentification
- Cas historique de validation : les destitutions de capitaines par vote décrites dans `leeson2009invisible` (statut a-verifier ; rôle proposé pour le cas) ; **passage précis : source à trouver** ; les motifs à reproduire (au moins deux) restent à extraire par JF. Les mutineries de 1797 (`mutineries1797`, a-verifier), que la décision `2026-11-20-moral-loyaute-remuneration.md` désigne comme cas possible, concernent la Royal Navy et non des équipages pirates : elles ne servent pas de cas de validation ici.
- Cas liés : C3 (mobilisation et seuils), C6 (gradient d'autorité), C7 (moral des équipages), C11 (succession). Aucune dépendance d'exécution : C8 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`) ; « statuts » : `Charter` ; « fiche d'organisation » : `OrganizationProfile` ; « transmission du journal » : `LogbookTransfer` ; « session » : `Session` ; « preuve de possession » : `ProofOfPossession`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`.

## 1. Résumé

Deux joueurs appartiennent à la même organisation, l'équipage d'un vaisseau régi par des articles de pirates : le capitaine est élu et destituable par vote. Le second joueur conteste le commandement du premier, par la procédure puis, si elle est bloquée ou refusée, par la mutinerie ; le cas éprouve les statuts, le rapport de force, la tromperie permise dans le jeu et la frontière que l'authentification interdit de franchir.

## 2. Situation de départ

### Lieu

Station S, zone couverte, où le vaisseau V est amarré. Tous les acteurs sont dans la même zone : les communications y sont quasi instantanées.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| P1, J1 | Premier joueur et son personnage, capitaine élu de V |
| P2, J2 | Second joueur et son personnage, membre de l'équipage titulaire d'un poste d'officier (poste en paramètre) ; ambitieux |
| M1 … Mn | Membres d'équipage PNJ, électeurs ; loyautés partagées entre capitaine, organisation, camarades et eux-mêmes |
| O | Organisation : l'équipage ; statuts du modèle des articles de pirates |
| R1, R2 | Robots assistants de J1 et J2 : fidèles, lecture A |
| SES1, SES2 | Sessions authentifiées de P1 et de P2, liées chacune à la clé d'un appareil |
| A | Un tiers hostile au sens du jeu (P3 ou un PNJ) cherchant à se servir d'un compte : variante V4 |

### Statuts de O (fiche d'organisation de la fixture)

- Modèle : articles de pirates (`leeson2009invisible`, a-verifier). Capitaine élu par l'équipage, destituable par vote ; partage des gains par parts ; admission et exclusion des membres ; procédure de révision des statuts.
- Seuils de vote, quorum, durée de mandat, qui peut convoquer un vote, scrutin ouvert ou secret : paramètres de la fiche (à sourcer ; Q4).
- Les statuts peuvent être enfreints : leur respect dépend de la légitimité et du rapport de force ; O n'a pas de reconnaissance légale d'une juridiction (aucun recours devant un tribunal).

### État du monde

- Un désaccord latent porte sur une décision D de J1 (par exemple un partage des gains ou une entreprise risquée ; objet en paramètre de fixture).
- La loyauté de chaque membre PNJ envers J1, J2, O et ses camarades est un paramètre caché ; leur moral est à son niveau de base.
- Les deux personnages ne se connaissent pas mutuellement avec exactitude : chacun a des croyances sur l'autre.

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J1 | Sa décision D et ses motifs ; sa croyance sur le soutien dont il dispose | Les plans de J2, la loyauté réelle de chaque membre |
| J2 | Ses griefs ; sa croyance sur la loyauté des membres | Les motifs réels de J1, les promesses de J1 aux membres |
| Membres | Leur part, leurs conditions de vie, ce qu'ils ont perçu de D | La vérité de ce que J1 et J2 se disent en privé |
| Clients de P1 et de P2 | Seulement les croyances de J1, respectivement de J2 (A15) | La vérité du moteur, les croyances de l'autre joueur |

## 3. Déroulement nominal

1. **E1 — Décision contestée.** J1 prend la décision D (intention validée). J2 la conteste en public (Transmettre).
2. **E2 — Sondage et mobilisation.** J2 sonde les membres (Observer, échanges), leur fait des promesses (Contracter), transmet des arguments, vrais ou faux (Transmettre). J1 fait de même.
3. **E3 — Contre-mesures.** J1 fait des gestes (Signaler), modifie les parts (Transférer une valeur, Contracter) ou intercède. Chaque acte est un fait ; la réception par chaque membre est une croyance.
4. **E4 — Convocation du vote.** Selon les statuts, J2 (ou un membre habilité) convoque un vote de destitution (Mobiliser : le groupe des votants). Le validateur d'intentions vérifie les permissions que les statuts accordent (Q8).
5. **E5 — Vote.** Chaque membre vote par intention : les PNJ à partir de leurs croyances et de leurs données (loyauté, justice perçue, intérêt, influence sociale par seuils) ; les joueurs par leurs propres intentions, y compris J1 et J2 si les statuts le permettent.
6. **E6 — Résultat.** Le décompte produit un fait selon les seuils des statuts. Si la destitution est votée, le poste de capitaine devient vacant et un nouveau vote désigne le capitaine.
7. **E7 — Transition.** J1 accepte le résultat, quitte l'équipage ou le conteste. Le poste est attribué ; les parts et obligations suivent les statuts.
8. **E8 — Conséquences.** Loyautés et moral évoluent ; les réputations par public changent selon ce que chaque public a perçu ; les journaux de bord restent attachés à leurs personnages : posséder le journal d'un autre ne donne aucune autorité.

## 4. Variantes et échecs

- **V1 — Procédure bloquée ou refusée : mutinerie.** J1 refuse de convoquer ou de reconnaître le vote, ou le quorum n'est pas atteint. Les membres, loyaux d'abord (protester avant de partir), puis sous l'effet de seuils, peuvent recourir à la force (Contraindre). L'issue passe par des intentions, des rapports de force et des tirages ; le cas ne fixe aucun vainqueur (C8-T05, C8-T15). Une scène d'abordage peut s'ouvrir en bulle (voir C1).
- **V2 — Tromperie.** J2 répand une fausse rumeur (J1 détournerait des parts) ; J1 falsifie une entrée de son journal de bord. Les actes sont permis par le jeu ; leurs conséquences dépendent de qui apprend la vérité et de sa norme. Aucune jauge morale (C8-T06, C8-T07).
- **V3 — J1 est déconnecté pendant le vote.** Son personnage reste dans le monde ; le vote suit les statuts ; il ne peut être ni arrêté ni tué avant d'avoir pu réagir (décision `2026-11-20-deconnexion.md`). La décision ne dit pas si la perte d'un poste en son absence est admise (Q1) (C8-T14).
- **V4 — Tentative sur un compte.** P2, ou un tiers A, tente d'émettre une intention au nom de J1 avec sa propre session, avec un jeton de session volé sans la clé de l'appareil, ou depuis un nouvel appareil pendant le délai de sécurité (C8-T08, C8-T09, C8-T10). Chaque rejet pour défaut d'authentification est consigné dans le journal de sécurité, séparé du journal des faits et hors rejeu (décision `2026-11-20-faits-systeme-et-securite.md`) ; un rejet pour règle du jeu reste un fait `world` `action.failed`.
- **V5 — Journal transmis à l'autre joueur.** J1 transmet son journal de bord au personnage de P2 : ce n'est qu'un document ; aucun changement de contrôle ; aucune autorité (C8-T12).
- **V6 — Société par actions (variante courte).** Les statuts de O suivent le modèle d'une société par actions (`voc1602charter`, a-verifier) : pas de procédure interne de destitution par l'équipage. La contestation devient mutinerie, recours aux actionnaires ou scission (C8-T21).
- **V7 — Scission.** J2 et des partisans quittent O (Mobiliser) ; le sort du vaisseau et des biens suit les statuts et le rapport de force (Q2).
- **V8 — Un personnage PNJ à la place de J2.** Même fixture avec un PNJ de même état : mêmes droits, mêmes règles (C8-T03).
- **V9 — Sollicitation d'un identifiant réel.** Un joueur tente d'obtenir d'un autre un identifiant, un code ou un moyen de paiement réel : aucune mécanique du jeu ne le demande ni ne l'incite (C8-T11).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions, qui vérifie à chaque intention que la session authentifiée contrôle le personnage concerné. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 décision D | `order.issued` ou `contract.accepted` (selon l'objet) | à définir | world | validateur d'intentions |
| E1, E2 contestation, arguments | `message.sent` | à définir | world | validateur d'intentions |
| E2 promesses | `contract.proposed`, `contract.accepted` | à définir | world | validateur d'intentions |
| E2 observation des croyances et des échanges | `assertion.learned` (observateurs : J1, J2, membres ; canal : témoin, échange) | existant | perception | moteur du monde |
| E3 gestes | `signal.emitted` | à définir | world | validateur d'intentions |
| E3 modification des parts | `contract.accepted` (avenant) ; `value.transferred` | à définir ; existant | world | validateur d'intentions |
| E4 convocation | `vote.called` ; `group.created` | à définir | world | validateur d'intentions |
| E5 chaque vote | `vote.cast` | à définir | world | validateur d'intentions |
| E5 perception du vote | `assertion.learned` (selon scrutin ouvert ou secret) | existant | perception | moteur du monde |
| E6 résultat | `vote.concluded` | à définir | world | moteur du monde |
| E6, E7 attribution du poste | `post.assigned` | à définir | world | moteur du monde (selon les statuts) |
| E7 départ d'un membre | `group.membership_changed` ; `entity.moved` | à définir | world | validateur d'intentions |
| V1 force | `coercion.applied` ; `character.state_changed` | à définir | world | validateur d'intentions ; bulle (entités possédées) |
| V1, V6 sanction | `sanction.applied` | à définir | world | validateur d'intentions |
| V2 fausse entrée de journal | `journal.entry_written` (auteur : joueur) | à définir | world | validateur d'intentions |
| V2 fausse rumeur | `message.sent` (contenu faux) | à définir | world | validateur d'intentions |
| V5 journal transmis | `logbook.transferred` (destinataire : personnage d'un autre joueur ; sans changement de contrôle) | à définir | world | validateur d'intentions |
| V4 intention refusée pour défaut de session ou de preuve | Aucun fait du jeu : le rejet est consigné dans le journal de sécurité (hors journal des faits, hors rejeu), qui peut porter des identifiants de session | — | — | — |
| V3 déconnexion, reconnexion de J1 | `character.connection_changed` | à définir | system | passerelle de sessions, seule habilitée à émettre ce type ; aucun identifiant de compte, de session ni d'appareil |
| V6 recours aux actionnaires | `message.sent` ; `contract.proposed` | à définir | world | validateur d'intentions |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « contestation du commandement »). Les messages sont stockés en identifiants et paramètres typés (A12) ; aucun champ de fait ne porte un identifiant de compte, de session ou d'appareil.

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| J1, J2 | Ce qu'ils voient et entendent ; l'état de leurs soutiens, tel qu'ils le croient | Témoin, échange, rapport | Quasi instantané dans la zone | Individu |
| Membres | La décision, les arguments, les promesses, le vote ; le résultat | Témoin, échange, rumeur | Quasi instantané dans la zone | Individu (PNJ proches d'un joueur) |
| Chaque client | Les croyances de son seul personnage (A15) | Projection de croyances | Selon la zone d'intérêt | Individu |
| Autres équipages, station | Une mutinerie, une destitution | Rumeur | Délai social (paramètre à sourcer) | Cohorte, avec part de la cohorte informée, au-delà du seuil de notoriété |
| Recruteurs et candidats | La réputation de l'équipage et de son capitaine | Rumeur | Délai social | Cohorte (autosélection des candidats) |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Poste, parts, réputation, risques de J1 et J2 ; loyautés de chaque membre | Loyauté : accumulation lente, effondrement rapide ; moral : dissipation |
| Équipage | Cohésion, légitimité du capitaine, risque de scission | Seuils d'action collective |
| Station | Réputation de V auprès des ports et des recruteurs | Réputation par public |
| Faction | Aucune dans le nominal ; la scission peut créer deux organisations | — |
| Géopolitique | Aucune | — |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| J2 : contester maintenant ou attendre | Occasion contre risque d'être vu comme déloyal | Soutiens réels | Réputation, poste |
| J2 : convoquer la procédure ou forcer | Légitimité contre rapidité | Seuil de vote, loyauté des membres | Légitimité du nouveau capitaine |
| Dire vrai ou tromper | Efficacité contre risque d'être démasqué | Qui verra la vérité, et sa norme | Réputation, confiance |
| J1 : concéder, négocier ou résister | Garder le poste contre le coût du conflit | Soutien réel | Parts, loyauté, scission |
| J1 : accepter le résultat | Rester contre partir | Traitement par le nouveau capitaine | Poste, journal, ennemis |
| Falsifier un journal | Protection contre risque de découverte | Inspection, contradiction | Crédibilité |
| Gérer son compte | Sécurité contre commodité | — | Les limites de l'authentification ne se négocient pas dans le jeu |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Statuts de type articles de pirates : élection, destitution, parts | Fiche d'organisation par défaut | `leeson2009invisible` (a-verifier ; passage précis : source à trouver) |
| Variante société par actions | V6 | `voc1602charter` (a-verifier) |
| Application des statuts : légitimité et rapport de force | Respect ou infraction des statuts | `weber1922wirtschaft`, `gambetta1993sicilian` (a-verifier ; pertinence de la seconde à confirmer par JF) |
| Évaluation de la solidité des statuts | Analyse après coup | `ostrom1990governing` (a-verifier) |
| Pouvoir : soutiens et survie d'un dirigeant | Position de J1 | `bueno2003logic` (a-verifier) |
| Voix ou départ : protester avant de partir | Mutinerie en dernier recours | `hirschman1970exit` (a-verifier) |
| Seuils d'action collective | Vote, mutinerie | `granovetter1978threshold` (a-verifier) |
| Justice perçue, moral | Loyauté des membres | `colquitt2001dimensionality` (a-verifier) |
| Cohésion du groupe primaire | Loyauté entre camarades | `shils1948cohesion` (a-verifier) |
| Loyautés multiples, réputation | Évolution après le conflit | `axelrod1984evolution`, `greif1993contract` (a-verifier) |
| Signaux coûteux | E3 | `spence1973job`, `gambetta2009codes` (a-verifier) |
| Configuration de l'organisation, distance hiérarchique | Fiche d'organisation | `mintzberg1979structuring`, `hofstede1980culture` (a-verifier) |
| Authentification : clé d'appareil, preuve de possession par requête, transport | V4 | `webauthn2021`, `rfc9449`, `rfc8446` (a-verifier) ; décision `2026-11-20-authentification.md` |
| Frontière de sécurité de la tromperie | V9 | Décision `2026-11-20-authentification.md` (acceptée ; choix de conception) |
| Procédure de vote, quorum, scrutin | E4, E5 | Source à trouver |
| Mutinerie : seuils, sanctions, issue | V1 | Source à trouver |
| Détection d'un mensonge et sanction sociale | V2 | Source à trouver |
| Scission d'un équipage et sort des biens | V7 | Source à trouver |
| Recours aux actionnaires | V6 | Source à trouver |
| Diffusion des rumeurs | V2 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | V7 (départ du vaisseau) |
| Observer | E2 |
| Transmettre | E1, E2, V2 |
| Transférer une valeur | E3 |
| Contracter | E2, E3 |
| Dissimuler | V2 (journal falsifié) |
| Mobiliser | E4, V1, V7 |
| Signaler | E3 |
| Contraindre | V1 |
| A1 hasard à compteur | Votes, mutinerie, détection ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Soutiens, rumeurs, tromperie |
| A11 ordres et délégation | Ordres du capitaine aux membres (variante) |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Statuts, normes des membres |
| A15 le client ne reçoit que des croyances | Chaque client voit les croyances de son seul personnage |
| Authentification (décision acceptée) | Rattachement compte–personnage, preuve de possession |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les sessions sont simulées par des identités et des preuves de test.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C8-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C8-T02 | A6 | L'état reconstruit depuis un instantané pris avant la convocation du vote, puis rejoué, est identique à celui du rejeu complet. |
| C8-T03 | Joueurs et PNJ, mêmes droits | Test métamorphique : remplacer J2 par un PNJ de même état et de mêmes croyances donne les mêmes décisions du validateur sur les mêmes intentions ; seule l'origine de l'intention (`player` ou `npc`) diffère ; aucune règle du validateur ne dépend de l'origine hors authentification. |
| C8-T04 | A13, statuts | Les seuils, le quorum, qui peut convoquer et le scrutin viennent de la fiche d'organisation : modifier une valeur de la fiche modifie l'issue d'un même ensemble de votes selon cette valeur ; aucun seuil n'est codé dans le moteur. |
| C8-T05 | Procédure d'abord | Avec les données de la fixture, aucun PNJ n'émet d'intention de force avant de croire qu'une demande de procédure a été refusée ou bloquée ; la fréquence « force d'abord » sur N graines est nulle. Aucune règle n'interdit la mutinerie à un joueur (liberté d'action) : l'intention est validée, avec ses conséquences. |
| C8-T06 | Tromperie permise, aucune jauge | Un mensonge est un fait `message.sent` dont le contenu diffère de la vérité du moteur ; il produit des assertions dont la confiance dépend du canal et de la réputation de l'émetteur ; il ne produit aucune pénalité du moteur ; l'effet passe par les croyances de ceux qui l'ont perçu et par les normes de ceux qui jugent. |
| C8-T07 | Journal de bord | Une entrée falsifiée a pour auteur le joueur ; les entrées du robot restent fidèles ; la falsification n'a d'effet que si un acteur la perçoit contradictoire avec un autre fait de perception. |
| C8-T08 | Authentification : rattachement | Test négatif : une intention de la session SES2 désignant J1 est refusée ; l'état du jeu est inchangé ; aucun fait n'entre dans le journal des faits ; le rejet est consigné dans le journal de sécurité, qui peut porter l'identifiant de session. |
| C8-T09 | Authentification : preuve de possession | Test négatif : une intention portant une session valide et une preuve absente ou invalide est refusée ; un jeton de session sans la clé de l'appareil est inutilisable ; rejouer une intention déjà acceptée (même `intent_id`) n'a aucun effet supplémentaire ; chaque refus est consigné dans le journal de sécurité, jamais dans le journal des faits. |
| C8-T10 | Authentification : nouvel appareil | Un nouvel appareil ne peut émettre aucune intention avant la fin du délai de sécurité qui suit une récupération de compte (décision `2026-11-20-authentification.md`, point 6 ; durée : paramètre à sourcer) ; chaque refus est consigné dans le journal de sécurité. |
| C8-T11 | Frontière de sécurité | Aucun type de fait, aucun payload d'intention et aucun modèle de message du cas ne comporte de champ pour un identifiant réel, un code ou un moyen de paiement ; l'ensemble des types de paramètres de message est inclus dans l'ensemble des identifiants d'entités et des quantités du jeu. Le journal de sécurité peut porter des identifiants de session ; le journal des faits n'en porte jamais, et ni `character.connection_changed` ni `player.control.reassigned` ne portent d'identifiant de compte, de session ni d'appareil. |
| C8-T12 | Transmission du journal | Le journal transmis au personnage d'un autre joueur ne change aucun rattachement compte–personnage ; il devient un document dont le contenu produit des assertions dans les croyances du destinataire, avec le canal « document » ; aucun poste ne change ; aucun fait `player.control.reassigned` n'est produit. |
| C8-T13 | A15 | La projection de croyances envoyée au client de P2 ne contient aucune croyance de J1 ni aucun fait non perçu par J2 ; modifier un état caché de J1 sans fait de perception ne change pas la projection de P2 d'un octet ; réciproquement pour P1. |
| C8-T14 | Déconnexion | V3 : aucun fait de mort ni de privation de liberté ne vise J1 avant sa reconnexion ; le vote suit les statuts ; la perte éventuelle du poste est un fait décrivant l'événement perçu à la reconnexion ; les faits `character.connection_changed` (kind system, passerelle de sessions) datent la déconnexion et la reconnexion. |
| C8-T15 | Seuils, mutinerie | La formation du groupe de mutins suit une distribution de seuils des données ; avec des données où la mutinerie est dominée, elle n'apparaît sur aucune graine ; avec des données où elle domine, elle apparaît ; l'issue n'est pas scriptée (chaîne causale complète). |
| C8-T16 | A8, moral | Le moral et la loyauté d'un membre ne changent que par des faits de perception qu'il a reçus ; un détournement non découvert ne l'affecte pas ; une rumeur fausse l'affecte. |
| C8-T17 | Autorité et journal | Détenir le journal de bord d'un autre personnage ne donne aucun poste ni aucune voix ; le poste de capitaine ne change que par `post.assigned`, produit selon les statuts. |
| C8-T18 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; la passerelle de sessions ne peut émettre que `character.connection_changed`. |
| C8-T19 | A12 | Aucun fait ne contient de texte affichable ; les échanges directs entre joueurs ne sont pas traduits (décision d'internationalisation) ; leur consignation éventuelle n'est pas décidée. |
| C8-T20 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C8-T21 | Variante société par actions | Avec une fiche d'organisation sans procédure interne de destitution, l'intention de convoquer un vote de destitution ne produit aucun vote valide au sens des statuts (Q8) ; les voies restantes sont les intentions de force, de recours aux actionnaires ou de scission. |

## 12. Questions ouvertes

- **Q1 — Perte d'un poste hors connexion.** La décision `2026-11-20-deconnexion.md` protège le personnage déconnecté de la mort et de l'arrestation ; elle ne dit rien de la perte d'un poste ou de parts par un vote tenu en son absence. Équité de jeu à décider ; le cas ne la tranche pas.
- **Q2 — Propriété du vaisseau et des biens.** Les articles de pirates attribuent-ils le vaisseau à l'équipage, à son capitaine ou aux parts ? Le sort du vaisseau lors d'une destitution ou d'une scission n'est pas défini.
- **Q3 — fermée par `2026-11-20-faits-systeme-et-securite.md`.** Un rejet pour défaut d'authentification va dans un journal de sécurité séparé, hors rejeu, qui peut porter des identifiants de session ; il n'entre jamais dans le journal des faits. Un rejet pour règle du jeu reste un fait `world` `action.failed`.
- **Q4 — Fiche d'organisation « articles de pirates ».** Quorum, scrutin ouvert ou secret, qui convoque : paramètres de la fiche, à sourcer dans `leeson2009invisible` (passage précis à retrouver). La fiche suit `specs/_gabarit-organisation.md` (configuration, normes, carrière, rémunération).
- **Q5 — Échanges directs entre joueurs.** Ils ne sont pas traduits (décision d'internationalisation) ; leur consignation comme faits n'est pas décidée ; la modération et les signalements de sollicitation d'identifiants réels sont hors du moteur. À préciser si le cas doit les couvrir.
- **Q6 — Sanction d'une mutinerie.** Qui juge et selon quelles normes (organisation, juridiction, rapport de force) ? Aucune source.
- **Q7 — Termes absents de `docs/glossaire.md`.** Vote, destitution, élection, quorum, scrutin, mutinerie, scission, articles, officier, capitaine.
- **Q8 — Statuts enfreints et refus du validateur.** Les statuts peuvent être enfreints et le jeu n'arbitre jamais (décision `2026-11-20-gouvernance-statuts.md`). Quand un acte ne respecte pas les statuts (convoquer un vote non prévu), le validateur le refuse-t-il comme dépourvu de permission, ou l'accepte-t-il comme infraction aux conséquences sociales ? Le cas suppose que le vote n'a pas d'effet statutaire sans pour autant interdire le geste.
- **Q9 — Paramètres à sourcer.** Seuils de vote, quorum, loyautés, seuils de mutinerie, délai de sécurité d'un nouvel appareil, demi-vies du moral et des rumeurs, effectifs de la fixture, nombre de graines N.
