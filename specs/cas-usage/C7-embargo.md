# C7 — Embargo

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte)
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G3, après G2 (marché d'une station, cohortes statistiques) ; voir Q1
- Exigences éprouvées : A1, A2, A3, A4, A5, A6, A7, A8, A9, A12, A13 ; variante A11
- Mécanismes éprouvés : influence descendante entre échelles (décret de faction, loi de juridiction, opérations de station, prix, individus), économie légale, pénuries, moral des équipages, contrebande
- Cas historique de validation : un embargo ou un blocus commercial, **source à trouver** (aucune clé de `docs/sources.bib` ne le désigne ; les motifs à reproduire restent à extraire)
- Cas liés : C1 (une montée de l'escalade entre factions peut motiver l'embargo), C2 (le blanchiment des gains de contrebande), C3 (un conflit du travail peut naître de la pénurie). Aucune dépendance d'exécution : C7 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`) ; une affaire (`Affair`) est identifiée par un `correlation_id` ; « matérialisation » : `Materialization`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`). N_max désigne le nombre maximal d'entrées par solde ou par stock dans la provenance par montants entiers par affaire (décision `2026-11-20-provenance-etiquetage.md`) : paramètre de conception, 8 proposé, à confirmer par le banc d'essai. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`.

## 1. Résumé

La faction F2 décrète un embargo sur une classe de biens E à destination des stations de la faction F1. Le décret descend de la faction à la juridiction, aux ports, aux marchés, puis aux équipages, et remonte par les pénuries, la contrebande et les soutiens de la direction de F2 ; le capitaine J, marchand, doit choisir entre se conformer, se redéployer ou frauder.

## 2. Situation de départ

### Lieu

- **Station S1** (faction F1, juridiction J1) : importatrice de E, avec une population de consommateurs en cohorte.
- **Station S2** (faction F2, juridiction J2) : exportatrice de E, avec ses producteurs en cohorte et un port où J2 exerce ses inspections.
- **Station S3** (port franc, juridiction J3, neutre) : escale possible entre S2 et S1.
- Les trajets suivent t = 2√(d/a) avec a = 0,1 g ; distances en paramètres de fixture. Les zones de réseau sont reliées avec le délai de la lumière ; certaines routes traversent des lieux sans couverture.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine de V, marchand ; à S2 avec une cargaison de E achetée avant le décret |
| Équipage de V | PNJ, rémunérés par parts des gains (fiche d'organisation de la fixture) ; moral et loyauté propres |
| L2 | Direction de F2, PNJ ; décide selon les statuts de F2 et la pression de ses soutiens |
| PG | Guilde des producteurs de F2, organisation dont dépend le pouvoir de L2 (soutiens) |
| AS2 | Autorité d'amarrage et douane de S2, PNJ ; applique l'embargo par des inspections |
| T | Cohorte des marchands (capitaines PNJ) |
| C1 | Cohorte des consommateurs de S1 |
| P2 | Cohorte des producteurs de S2 |
| M3 | Intermédiaires de S3 (receleurs, courtiers), PNJ matérialisés à la demande depuis la cohorte |
| F1 | Faction visée ; peut riposter |

### État du monde au départ

- Chaque station a un marché : stocks de E entiers, flux de production et de consommation, prix issus d'une règle de données ; équilibre initial approché.
- L'escalade F1–F2 est sous son seuil d'amplification ; sa valeur et son seuil sont des paramètres à sourcer. Elle motive le décret dans la fixture (hypothèse de conception : Q2).
- Le moral de l'équipage de V est à son niveau de base ; la rémunération par parts dépend des gains de V.
- La provenance de toutes les valeurs et marchandises est « sans origine illicite enregistrée » (un seul montant par solde ou par stock, affecté à l'affaire nulle).

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | Les prix qu'il a observés (avec leur ancienneté), sa cargaison, ses coûts | Le décret à venir, les stocks réels de S1 |
| L2 | L'état de ses finances, les plaintes de PG, l'escalade perçue | L'état réel du marché de S1 |
| AS2 | Ses consignes et ses moyens d'inspection | Le contenu réel de chaque soute |
| T, C1, P2 | Ce que leurs cohortes perçoivent (prix, rumeurs) | Le décret avant son annonce |
| F1 | Sa situation d'importateur | L'intention de L2 |

## 3. Déroulement nominal

1. **E1 — Décision.** L2 décide selon ses statuts et sous la pression de PG (soutiens) : l'intention de décréter l'embargo est acceptée par le validateur d'intentions ; le décret précise la classe E, la cible (F1), les juridictions qui l'appliquent et une date d'entrée en vigueur.
2. **E2 — Annonce.** Le décret est transmis (Transmettre) et signalé aux publics (Signaler). Il atteint chaque zone avec le délai de la lumière, et un navire sans couverture à son prochain port. Les cohortes de marchands, de producteurs et de consommateurs l'apprennent à travers leurs croyances, à des instants différents.
3. **E3 — Entrée en vigueur.** À la date fixée, J2 applique l'embargo : AS2 contrôle les départs de S2 (Observer, inspection) et peut refuser l'autorisation de cargaison. La juridiction J1 n'est pas tenue de l'appliquer ; J3 décide selon ses données.
4. **E4 — Effets de marché.** Les flux de E de S2 vers S1 chutent ; les stocks de S1 baissent, le prix y monte ; à S2, les stocks s'accumulent, le prix baisse. Les marchands (cohorte) se redéploient (événements tirés à la demande).
5. **E5 — Effets sur les équipages.** La baisse des gains abaisse les parts ; le moral réagit à la justice perçue et aux conditions de vie ; la loyauté retient de partir et pousse à protester d'abord.
6. **E6 — Décision de J.** J choisit : se conformer et vendre sa cargaison à S2 ; se redéployer vers un autre commerce ; ou fraude, par S3 (Se déplacer, Dissimuler le transpondeur, l'identité modifiable du vaisseau ou la cargaison déclarée, Contracter avec M3, corrompre un inspecteur).
7. **E7 — Contrebande.** Des marchands, dont J, transportent E par S3 dans des transferts dont la finalité est déclarée illégale par la juridiction (Q5). Le moteur étiquette de l'affaire « contrebande » la totalité de la valeur de ces transferts, d'après une table de données (décisions `2026-11-20-provenance-etiquetage.md`, §2, et `2026-11-20-etiquetage-sans-marque-secrete.md`) ; le mélange avec des marchandises légales à S3 prélève au prorata, par montants entiers par affaire.
8. **E8 — Application.** AS2, J3 et J1 inspectent et sanctionnent selon leurs données : amende, saisie, interdiction de port, rétention. Les inspections produisent des croyances que les juridictions interprètent selon leur méthode.
9. **E9 — Rétroaction.** Pénuries à S1, perte de revenus de PG, pression des soutiens : L2 révise, assouplit ou maintient l'embargo selon ses statuts ; F1 peut riposter. Le décret peut être révoqué ou modifié.
10. **E10 — État final.** Un nouvel équilibre s'établit : routes déplacées, réseaux de contrebande entretenus, réputations modifiées, équipages réduits ou fidélisés. L'état final résulte de la simulation, pas du scénario.

## 4. Variantes et échecs

- **V1 — Embargo partiel.** Des exceptions (biens médicaux, par exemple) et des quotas : l'application dépend de l'interprétation de chaque inspecteur (C7-T05).
- **V2 — Port franc coopératif.** J3 applique l'embargo : la route par S3 se ferme, la contrebande se déplace vers des zones sans couverture (C7-T07).
- **V3 — Inspecteurs corrompus.** AS2 laisse passer contre paiement ; le paiement est un transfert consenti mais illégal ; son effet passe par l'intention de l'inspecteur selon ses normes, non par une règle codée (C7-T13).
- **V4 — Fuite avant le décret.** Quelques acteurs apprennent la décision à l'avance et stockent ; seuls ceux qui ont perçu la fuite changent de comportement (C7-T19).
- **V5 — Navire en transit.** Un navire quitte S2 avant l'annonce et arrive à S1 sans l'avoir perçue : sa cargaison est légale au départ et le devient en cours de route. La sanction éventuelle dépend de la juridiction (C7-T06).
- **V6 — Contre-embargo de F1.** F1 riposte ; l'escalade monte vers son seuil d'amplification ; les deux marchés se ferment l'un à l'autre (C7-T15).
- **V7 — Désertion et grève.** Le moral s'effondre sur plusieurs navires : défections, puis action collective par seuils (Strike) (C7-T10).
- **V8 — Dénonciation.** Un rival ou un informateur dénonce J ; la dénonciation est un message dont la crédibilité dépend des croyances de l'enquêteur (A8).
- **V9 — Spirale du marché noir.** Les prix du marché noir s'auto-renforcent : amplification suivie de près au franchissement d'un seuil (C7-T08).
- **V10 — L2 maintient l'embargo.** Les soutiens ne suffisent pas à le faire révoquer : l'embargo dure ; les pertes s'accumulent.

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 décret | `decree.issued` | à définir | world | validateur d'intentions (intention de PNJ de L2) |
| E2 annonce | `message.sent` ; `signal.emitted` | à définir | world | validateur d'intentions (intention de PNJ) |
| E2 perception du décret | `assertion.learned` (observateurs : cohortes, organisations, individus ; canal : annonce, rumeur) | existant | perception | moteur du monde |
| E3 refus ou autorisation de cargaison | `authorization.decided` | à définir | world | validateur d'intentions (intention de PNJ d'AS2) |
| E3, E8 inspection | `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ) |
| E4 flux de marché des cohortes | `resource.flow_recorded` | à définir | world | moteur du monde |
| E4 transactions individuelles | `contract.proposed`, `contract.accepted` ; `goods.transferred` (quantités entières par affaire) ; `value.transferred` (provenance : montants entiers par affaire, prélevés au prorata) | à définir ; à définir ; existant | world | validateur d'intentions |
| E4, E5 observation des prix | `assertion.learned` (canal : prix du marché, avec l'ancienneté de l'information) | existant | perception | moteur du monde |
| E5 défection d'un membre | `group.membership_changed` | à définir | world | validateur d'intentions (intention de PNJ) |
| E5 modification des parts | `contract.accepted` (avenant) | à définir | world | validateur d'intentions |
| E6 déplacements | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E6 transpondeur éteint ou falsifié ; nom ou pavillon modifié | `transponder.state_changed` ; `identity.modified` | à définir | world | validateur d'intentions |
| E6 masquage de la cargaison | `trace.concealed` | à définir | world | validateur d'intentions |
| E6 pot-de-vin | `value.transferred` (consent = true, finalité illégale) | existant | world | validateur d'intentions |
| E8 amende, saisie, interdiction | `sanction.applied` ; `goods.transferred` (consent = false, par une autorité) | à définir ; à définir | world | validateur d'intentions (intention de PNJ d'autorité) |
| E9 révision ou levée | `decree.revoked` | à définir | world | validateur d'intentions (intention de PNJ de L2) |
| E9 riposte de F1 | `decree.issued` | à définir | world | validateur d'intentions (intention de PNJ de F1) |
| franchissement de seuil (escalade, désertion, marché noir) | `regime.threshold_crossed` | à définir | world | moteur du monde |
| consignation de J | `journal.entry_written` (auteur : robot ou joueur) | à définir | world | moteur du monde ; validateur d'intentions |
| V7 action collective | `group.created` | à définir | world | validateur d'intentions (intention de PNJ) |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « embargo »). Les messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| Cohortes T, P2, C1 | Le décret, les prix, les pénuries, les rumeurs de fraude | Annonce, marché, rumeur | Délai de la lumière entre zones (physique) ; délai social (paramètre à sourcer) ; un navire sans couverture ne l'apprend qu'au prochain port | Cohorte, avec part de la cohorte informée ; seulement au-delà du seuil de notoriété |
| J | Le décret ; les prix de chaque station, avec l'ancienneté de l'information ; l'état de sa cargaison | Annonce, marché, panneau | Selon le canal | Individu |
| Équipage de V | Les gains, les parts, la conduite de J (transparence des comptes), les risques | Témoin, comptabilité de l'équipage | Nul à bord | Individu (PNJ proches d'un joueur) |
| AS2, J3, J1 | Soutes inspectées, papiers, transpondeurs, dénonciations | Inspection, rapport, registre | Délai organisationnel (paramètre à sourcer) | Organisation ; individu pour l'inspecteur qui exécute un ordre |
| L2, PG | Revenus, plaintes, pénuries à l'étranger | Rapports, rumeurs | Délai organisationnel et de la lumière | Organisation |
| F1 | Pénurie, preuve d'embargo | Marché, rapport | Délai organisationnel | Organisation |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Gains, risques et peine du capitaine ; choix de chaque membre : rester, protester, partir | Moral : dissipation vers un niveau de base ; loyauté : accumulation lente, effondrement rapide |
| Équipage | Parts réduites, justice perçue, désertion ou action collective | Seuils (granovetter) ; moral |
| Station | Stocks et prix, capacité du port, charge d'inspection, marché noir, pénurie | Stocks : accumulation ; choc de prix : dissipation ; spirale : amplification |
| Faction | Décret, application, revenus, soutiens de la direction, riposte | Pouvoir : dépend des soutiens |
| Géopolitique | Escalade, contre-embargo, neutralité de S3 | Amplification au-delà du seuil |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Se conformer, se redéployer ou frauder | Gain contre risque de sanction et d'exposition | Probabilité d'inspection, honnêteté des intermédiaires | Dossier légal, réputation par public |
| Stocker avant l'annonce | Profit contre risque de saisie | Calendrier de l'entrée en vigueur | Stock immobilisé |
| Corrompre | Passage contre dette morale et trace comptable | Intégrité de l'inspecteur | Paiement conservé dans les registres |
| Rémunération et transparence | Parts contre salaire ; comptes ouverts contre secret | Moral de l'équipage | Loyauté, désertion, recrutement futur |
| Réponse à une plainte de l'équipage | Céder, négocier, sanctionner | Seuil de défection | Protestation ou départ |
| Route et escale | Détour contre vitesse | Couverture, inspecteurs | Route connue des autorités |
| Identité du vaisseau | Nom, pavillon, transpondeur contre traces | Qualité de l'inspection | Changement d'identité à assumer |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Formation des prix, stocks et flux | E4, V9 | `sterman2000business` (a-verifier) ; pertinence de `tesfatsion2006handbook` (a-verifier) à confirmer par JF ; pages à préciser |
| Effets d'un embargo ou d'un blocus | Effets de marché, adaptation des routes | Source à trouver ; pertinence de `braudel1949mediterranee` (a-verifier) à confirmer par JF |
| Cas historique de validation | Motifs à reproduire | Source à trouver |
| Pouvoir de la direction : soutiens et survie | E1, E9 | `bueno2003logic` (a-verifier ; page à préciser) |
| Moral, justice perçue | E5 | `colquitt2001dimensionality` (a-verifier) |
| Loyauté et réactions : partir ou protester | E5, V7 | `hirschman1970exit`, `shils1948cohesion` (a-verifier) |
| Seuils de défection et d'action collective | V7 | `granovetter1978threshold` (a-verifier) |
| Rémunération par parts et indemnités | Parts de V | `leeson2009invisible` (a-verifier) |
| Différences compensatrices (prime de risque) et autosélection | Effet de la contrebande sur le recrutement | `rosen1986theory`, `roy1951thoughts` (a-verifier) ; pertinence à confirmer par JF |
| Provenance du moteur (vérité) : montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste | Marchandises de contrebande mélangées | Choix de conception (décisions `2026-11-20-arbitrages-cas-usage.md` §1 et `2026-11-20-provenance-etiquetage.md` §3) |
| Étiquetage d'un transfert de contrebande | Table de données : finalité déclarée illégale par la juridiction ; totalité de la valeur transférée | Choix de conception (décisions `2026-11-20-provenance-etiquetage.md` §2 et `2026-11-20-etiquetage-sans-marque-secrete.md`) ; juridiction qui décide : Q5 |
| Instrument d'inspection de cargaison | Règle qui lit la vérité de la cargaison et émet un fait de perception avec une probabilité de détection tirée dans les données | Décision `2026-11-20-provenance-etiquetage.md`, §4 (choix de conception) ; probabilités : source à trouver |
| Méthode de traçage de chaque juridiction | Inspection de cargaisons suspectes | `clayton1816`, `moser2014towards` (a-verifier ; pages à préciser) ; autres méthodes (dont le prorata) : source à trouver |
| Contrôle des navires par l'État du port, rétention | E8 | `parismou` (a-verifier ; la décision `2026-11-20-mel-et-depart.md` ne l'emploie que pour la rétention d'un vaisseau dangereux : l'extension à la fouille des cargaisons est à confirmer par JF) |
| Transpondeur éteint ou falsifié ; identité modifiable ; pavillon | E6 | Décision `2026-11-20-identite-vaisseau.md` ; clés `solas-ais`, `darkships`, `unclos1982` (a-verifier ; pertinence à confirmer par JF) |
| Communication entre criminels, recherche de contreparties | Réseau de contrebande | Pertinence de `gambetta2009codes` (a-verifier) à confirmer par JF |
| Inspecteurs : fréquence et fiabilité d'une inspection | E3, E8 | Source à trouver |
| Corruption d'un agent public | V3 | Pertinence de `becker1968crime`, `pound1910law` et `ti-cpi` (a-verifier), citées par la décision `2026-11-20-etablissements.md`, à confirmer par JF |
| La contrebande émerge des écarts de prix créés par les taxes, quotas et interdictions, rapportés au risque d'être pris | E4, E6, E7 | Pertinence de `bhagwati1973theory` (a-verifier), citée par la décision `2026-11-20-etablissements.md`, à confirmer par JF |
| Droit applicable à un embargo par juridiction | E3 | Source à trouver |
| Tirages de cohorte | Marchands, producteurs, consommateurs | `gillespie1977exact`, `gillespie2001approximate`, `gibson2000efficient` (a-verifier ; exigence A5) |
| Diffusion des rumeurs | E2 | Source à trouver |
| Normes des inspecteurs (A13) | V3 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E6, V5 |
| Observer | E3, E8 |
| Transmettre | E2 |
| Transférer une valeur | E4, E6 (paiements, pots-de-vin) |
| Contracter | E4, E6 |
| Dissimuler | E6 |
| Signaler | E2 |
| Mobiliser | V7 |
| Contraindre | E8 (saisie et rétention par l'autorité) |
| A1 hasard à compteur | Inspections, corruption, apprentissage du décret ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Stocks, flux, crédits |
| A3 multi-résolution | Cohortes de marchands, producteurs, consommateurs ; matérialisation d'intermédiaires |
| A4 évaluation paresseuse | Moral, prix, rumeur |
| A5 événements à la demande, tirages de cohorte | Redéploiement des marchands, défections |
| A8 vérité et croyances | Cargaisons, prix perçus, inspections |
| A9 provenance | Marchandises de contrebande : montants entiers par affaire |
| A11 ordres et délégation (variante) | Un second de J achemine une cargaison |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Inspecteurs, équipages |
| Régime d'amplification | Escalade, marché noir, désertion |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF).

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C7-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C7-T02 | A6 | L'état reconstruit depuis un instantané pris avant l'entrée en vigueur, puis rejoué, est identique à celui du rejeu complet. |
| C7-T03 | A2 | Pour chaque bien et chaque monnaie, la somme des stocks et des soldes de toutes les stations, cohortes, soutes et comptes varie seulement par production, consommation, destruction ou saisie explicites ; aucune création ni perte par arrondi. La conservation exacte porte sur ces soldes totaux ; la répartition par affaire ne change que par la pose d'étiquette dans les circonstances de la décision `2026-11-20-provenance-etiquetage.md` (transfert sans consentement, finalité déclarée illégale par la juridiction) et par la propagation au prorata. |
| C7-T04 | A3, A5 | Les flux de cohortes suivent la loi binomiale ou de Poisson paramétrée par les données ; le nombre de tirages par tick ne dépend pas de l'effectif des cohortes ; la matérialisation d'un intermédiaire retire l'individu de sa cohorte et la conservation des effectifs tient. |
| C7-T05 | Influence descendante | Chaque effet du décret est relié par `causation_id` au fait `decree.issued` en passant par un fait d'application (autorisation, inspection, sanction) ; aucun marché, prix ni moral n'est modifié directement par le décret ; supprimer le décret de la fixture supprime tous ces effets. |
| C7-T06 | Délais, A8 | Aucun acteur ne change de comportement à cause du décret avant son fait de perception ; un navire en transit sans couverture ne le perçoit qu'à son prochain port ; l'effet légal du décret commence à la date d'entrée en vigueur, non à l'annonce. |
| C7-T07 | Juridictions | À cargaison et route identiques, deux juridictions aux données différentes produisent des issues légales différentes ; aucune juridiction n'est codée dans le moteur. |
| C7-T08 | Prix, amplification | Le prix à S1 est une fonction entière des stocks et flux selon les données ; à demande constante et offre coupée, il monte de façon monotone (propriété attendue, à confirmer) ; la spirale du marché noir franchit un seuil par un seul fait `regime.threshold_crossed` par sens, et la variable est tenue à jour activement près du seuil. |
| C7-T09 | A8, moral | Le moral d'un membre ne change que par des faits de perception qu'il a reçus : un détournement non découvert ne l'affecte pas ; une rumeur, même fausse, l'affecte. |
| C7-T10 | A13, désertion | Une défection est une intention de PNJ fondée sur ses données (loyauté, justice perçue, options extérieures) ; avec des données où partir est dominé, elle n'apparaît sur aucune graine ; avec des données où il domine, elle apparaît ; la protestation précède le départ chez les membres loyaux. |
| C7-T11 | A9 | Tout crédit et toute marchandise de contrebande portent `provenance.by_affair` ou des quantités par affaire : de 1 à N_max entrées (affaire ou nulle, montant ou quantité entière au moins égale à 1), de somme exactement égale au montant ou à la quantité transférés. Un transfert dont la finalité est déclarée illégale par la juridiction désignée par la table porte la totalité de sa valeur étiquetée de l'affaire de contrebande ; le mélange au prorata (plus fort reste, égalité départagée par l'identifiant d'affaire croissant) ne change aucune quantité ; la saisie ne crée aucune quantité. |
| C7-T12 | A8, inspection | Test métamorphique : l'inspection d'une cargaison est une règle d'instrument : elle lit la vérité de la cargaison (dont ses montants par affaire) et émet un fait de perception avec une probabilité de détection tirée dans les données ; modifier la cargaison réelle sans qu'aucun fait de perception de l'inspecteur change ne modifie aucune de ses intentions, hors tirages ; deux juridictions de méthodes de traçage différentes concluent différemment sur les mêmes faits de perception. |
| C7-T13 | A13, corruption | Le paiement à un inspecteur est un transfert consenti ; son effet sur l'inspection passe par l'intention de l'inspecteur, déterminée par ses normes ; avec des normes de l'inspecteur où la corruption est exclue, aucun passage n'est obtenu sur aucune graine. |
| C7-T14 | Statuts, soutiens | La révision ou la levée de l'embargo est une intention de L2 selon les statuts de F2 ; aucune révision n'est imposée par le moteur ; la fréquence de levée sur N graines est non décroissante avec le coût subi par PG (propriété attendue, à confirmer). |
| C7-T15 | Amplification | V6 : le franchissement du seuil d'escalade produit un fait unique ; la valeur lue paresseusement est identique à un calcul à chaque tick. |
| C7-T16 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé. |
| C7-T17 | A12 | Aucun fait ne contient de texte affichable : décrets, annonces et messages sont des identifiants et des paramètres typés. |
| C7-T18 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C7-T19 | A8, fuite | V4 : seuls les acteurs qui ont perçu la fuite stockent avant l'annonce ; la fuite est un fait de perception tracé jusqu'à un message ou une rumeur. |
| C7-T20 | Pas de variable globale | Aucune variable « embargo actif » n'existe hors du fait `decree.issued` et de sa dernière révocation ; l'état d'application dans chaque juridiction est une projection de ces faits. |

## 12. Questions ouvertes

- **Q1 — Porte de C7.** La feuille de route place le marché d'une station en phase 2, mais ne prévoit ni décret de faction, ni juridictions, ni contrebande. À quelle porte C7 doit-il passer ?
- **Q2 — Motif du décret.** La fixture suppose un motif lié à l'escalade F1–F2 ; la décision d'un PNJ dirigeant de décréter un embargo n'a pas de règle. Qu'est-ce qui déclenche l'intention de L2 : un seuil, un soutien, une opportunité ?
- **Q3 — Modèle de production et de consommation d'une station.** Les décisions ne décrivent ni la production, ni la consommation, ni la capacité portuaire d'une station. Les critères les supposent en données.
- **Q4 — Application extraterritoriale.** Un décret lie-t-il les navires de la faction hors de son territoire, les navires étrangers faisant escale, les tiers ? C7-T07 suppose que les données de chaque juridiction le fixent.
- **Q5 — Juridiction qui déclare la finalité illégale.** La part « qui pose l'étiquette, et sur quelle part » est fermée par `2026-11-20-provenance-etiquetage.md` (§2) : le moteur, d'après une table de données, sur la totalité de la valeur transférée. Reste ouverte la question de la juridiction : la table désigne la circonstance « finalité déclarée illégale par la juridiction », mais une même marchandise de contrebande est illégale pour J2 (qui décrète l'embargo) et peut ne pas l'être pour J3 (port franc). Quelle juridiction décide quand deux juridictions divergent : celle du lieu du transfert, celle du pavillon, celle de l'émetteur du décret ?
- **Q6 — Corruption.** Le paiement d'un inspecteur est un transfert à finalité illégale ; la représentation de la finalité (dans le fait ou dans les croyances) n'est pas définie.
- **Q7 — Cohorte ou individu pour les marchands.** Quand un marchand PNJ est matérialisé (intermédiaire, concurrent), quelle distribution de profils est utilisée ? Distribution de population par station : travail de contenu prévu par la décision `2026-11-20-recrutement-autoselection.md`.
- **Q8 — Termes absents de `docs/glossaire.md`.** Embargo, décret, douane, saisie, inspecteur, port franc, marché noir, pénurie, soutiens.
- **Q9 — Paramètres à sourcer.** Valeurs initiales des stocks, flux et prix, élasticités, seuil et valeur d'escalade, probabilités d'inspection, taux de corruption, demi-vies du moral et des rumeurs, seuils de défection, seuil du marché noir, délais organisationnels et sociaux, effectifs de la fixture, nombre de graines N. N_max (nombre maximal d'entrées de provenance par solde ; 8 proposé, à confirmer par le banc d'essai) est un paramètre de conception, non un paramètre à sourcer.
