# C2 — Améliorer le vaisseau avec l'argent d'un braquage

- Statut : validé par JF (logique ; sources non vérifiées)
- Date : 2026-11-20
- Porte visée : G3 (feuille de route, phase 3)
- Exigences éprouvées : A1, A2, A6, A7, A8, A9, A10, A12 ; variante A11
- Mécanismes éprouvés : provenance par montants entiers par affaire (prélèvement au prorata dans le moteur, plus fort reste ; méthode de traçage propre à chaque juridiction chez les enquêteurs), blanchiment en trois étapes (placement, empilement, intégration), registres, signature
- Cas liés : C1 (c'est le type de butin que ce cas blanchit), C4 (une enquête peut exploiter les registres produits ici), C5 (achat d'une pièce de moteur). Aucune dépendance d'exécution : C2 doit passer à G3, avant que les bulles, donc C1, existent. L'état initial est une fixture, pas le résultat d'une exécution de C1.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés n'ont pas été contrôlés sur les ouvrages ; aucune clé citée n'a le statut `verifiee` dans `docs/sources.bib`. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`) ; « robot » désigne le robot assistant (`CompanionRobot`) ; « compte de crédits » désigne un compte de crédits (`CreditAccount`) et « compte utilisateur » le compte d'un joueur (`Account`) ; une affaire (`Affair`) est identifiée par un `correlation_id`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`). N_max désigne le nombre maximal d'entrées par solde ou par stock dans la provenance par montants entiers par affaire (décision `2026-11-20-provenance-etiquetage.md`) : paramètre de conception, 8 proposé, à confirmer par le banc d'essai.

## 1. Résumé

Le capitaine J détient des biens et des crédits issus d'un braquage ; il les convertit, les fait circuler, puis les investit dans l'amélioration de son vaisseau chez un chantier de la station S. Chaque étape laisse des écritures et des entrées de registre que la sécurité de la faction lésée peut exploiter plus tard.

## 2. Situation de départ

### Lieu

- **Station S** : zone couverte, sous une juridiction JS ; elle abrite un chantier Y, une banque B, un registre des vaisseaux RG tenu par l'autorité AS, et un milieu où opère un receleur RC.
- **Station S2** (variante V6) : autre zone, autre juridiction, avec ses propres seuils et son propre registre.
- Les durées de trajet entre S et S2 suivent t = 2√(d/a), a = 0,1 g (décision `2026-11-20-valeur-de-k.md`) ; d : paramètre de fixture.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine du vaisseau V |
| Équipage | Membres PNJ de V (effectif : paramètre de fixture) |
| R | Robot de V, journal de bord fidèle |
| RC | Receleur, PNJ, achète des biens volés avec une décote |
| B | Banque, organisation PNJ qui tient des comptes de crédits et applique des seuils de vigilance |
| Y | Chantier, organisation PNJ qui transforme les vaisseaux |
| AS, RG | Autorité de S et son registre des vaisseaux et des modifications |
| CF | Cellule de l'autorité qui reçoit les déclarations de soupçon |
| F2, SS | Faction lésée par le braquage d'origine, et son service de sécurité, qui tient un graphe d'assertions partiel |

### Avoirs au départ (fixture)

- Des biens G0 dans la soute de V (quantités entières), issus d'une affaire antérieure identifiée par un `correlation_id` de fixture, noté A0.
- Des crédits K0 sur un compte de crédits de J, dont la provenance est une liste de montants entiers par affaire (par exemple un montant étiqueté A0 et le reste sans origine illicite enregistrée ; valeurs : paramètres de fixture).
- Des crédits Kc sur un autre compte de crédits de J, issus d'une activité légale (provenance : un seul montant, affecté à l'affaire nulle).

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | Que K0 et G0 sont compromettants ; ses propres avoirs | Les seuils de B, les obligations de Y, qui déclare quoi à CF |
| RC | Les prix du marché noir et sa propre décote | D'où viennent exactement les biens |
| B | Ses seuils de vigilance, les écritures qu'elle tient | La provenance réelle des fonds |
| Y | Son carnet de commandes, ses obligations de conformité | La provenance réelle des fonds |
| AS, CF | Les registres, les déclarations reçues | Le braquage d'origine |
| SS (F2) | Quelques indices sur le braquage d'origine | L'identité des auteurs, l'existence des comptes de crédits de J |

## 3. Déroulement nominal

1. **E1 — Choix de la filière.** J se renseigne (Observer, Transmettre) sur les contreparties disponibles à S et propose un contrat à RC (Contracter).
2. **E2 — Placement, première forme.** J vend les biens à RC (Contracter, Transférer une valeur) ; RC paie en crédits avec une décote (paramètre à sourcer). Les biens quittent la soute de V ; les crédits arrivent sur un compte de crédits de J. L'étiquette reste attachée à l'objet qui la porte : RC détient désormais les biens étiquetés, et les crédits reçus portent la composition par affaire du solde de RC, prélevée au prorata, non celle des biens vendus (décision `2026-11-20-provenance-etiquetage.md`, §3, acceptée). Le placement n'efface donc rien dans la vérité du moteur : il ne modifie que la piste observable (écritures, registres).
3. **E3 — Placement, seconde forme.** J dépose des crédits sur des comptes de crédits de B. B peut appliquer un seuil de vigilance (paramètre à sourcer).
4. **E4 — Empilement.** J fait circuler les fonds entre plusieurs comptes de crédits (nombre minimal de transferts successifs entre comptes de crédits distincts : paramètre de conception à fixer par JF), éventuellement en les mélangeant à des fonds propres (Dissimuler). Dans le moteur, chaque solde porte des montants entiers par affaire dont la somme égale le solde ; un transfert de x depuis un solde b prélève, pour chaque affaire, la part x·a/b arrondie par la méthode du plus fort reste (choix de conception, pas règle juridique). Les enquêteurs ne lisent pas cette vérité : chaque juridiction reconstitue la piste par sa propre méthode de traçage.
5. **E5 — Intégration.** J commande l'amélioration du moteur à Y (Contracter), paie (Transférer une valeur) ; Y transforme le vaisseau (Transformer). Une entrée est inscrite au registre RG. La signature de V change si la règle de signature le prévoit.
6. **E6 — Mise en service.** V dispose de sa nouvelle capacité (effet de l'amélioration : paramètre à sourcer). Le robot R consigne les arrivées et départs au chantier.
7. **E7 — Examen ultérieur.** B et Y détiennent des écritures ; si l'une des deux juge l'opération anormale, elle déclare un soupçon à CF. SS, de son côté, peut obtenir des fragments de registre. Le cas s'arrête quand l'état de la connaissance de chaque organisation est établi ; l'issue (non détecté, détecté en partie, détecté jusqu'à J) est le résultat de la simulation, pas du scénario. Deux autorités de méthodes différentes peuvent conclure différemment à partir du même argent.

## 4. Variantes et échecs

- **V1 — Le chantier refuse.** Y applique un devoir de vigilance et refuse la commande. J doit fractionner, chercher un chantier moins regardant (prix plus élevé, qualité moindre : paramètres à sourcer) ou renoncer. Vérifie que le refus est un fait et que la cause du refus est une croyance de Y, pas la vérité (C2-T07).
- **V2 — La banque gèle.** B déclare un soupçon à CF ; le compte de crédits est gelé. La valeur n'est pas détruite, elle est immobilisée ; les transferts depuis ce compte de crédits sont refusés, chaque refus étant un fait (C2-T12).
- **V3 — Le receleur escroque.** RC rompt le contrat ou paie moins que convenu. Le contrat étant illégal, J n'a aucun recours légal ; il peut accepter la perte, rompre à son tour, ou menacer (Contraindre). La réputation de RC auprès du public concerné évolue. Aucune compensation n'est scriptée (C2-T13).
- **V4 — Le mélange dilue la part de l'affaire.** J mélange K0 à de gros fonds propres. Dans le moteur, la part du solde étiquetée A0 baisse au prorata ; selon sa méthode de traçage (premier entré-premier sorti, prorata ou autre), un enquêteur retrouve le lien ou le perd (C2-T04, C2-T20).
- **V5 — L'amélioration rend V plus reconnaissable.** La nouvelle signature est rare : elle aide à rapprocher V de la scène du braquage d'origine (lien avec l'attribution de C1). Vérifie que la signature n'est lue par un tiers que par des faits de perception (C2-T09).
- **V6 — Autre juridiction.** J fait les travaux à S2 : seuils, registre, obligations et méthode de traçage diffèrent ; la coopération entre registres est un paramètre. À partir du même argent, S et S2 peuvent conclure à des pistes différentes. Vérifie le cloisonnement des registres et la méthode de traçage par juridiction (C2-T10, C2-T20).
- **V7 — Prête-nom parmi l'équipage.** J charge un membre d'équipage d'ouvrir des comptes de crédits et d'exécuter des transferts (A11). Le membre peut garder les crédits (aléa moral, voir C5). Chaque fait distingue exécutant et ordonnateur (C2-T18).
- **V8 — Plus de N_max affaires dans un compte de crédits.** Un compte de crédits reçoit des fonds de nombreuses affaires. Au-delà de N_max entrées, les plus faibles sont regroupées dans l'affaire nulle : la vérité du moteur perd la distinction entre les petites affaires. N_max n'a d'effet que sur les lecteurs de la vérité (tests, règles d'instruments) ; les enquêteurs n'en sont pas affectés (décision `2026-11-20-provenance-etiquetage.md`, §4) (C2-T19).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 proposition et acceptation de contrat | `contract.proposed`, `contract.accepted` | à définir | world | validateur d'intentions |
| E1 renseignement sur les contreparties | `assertion.learned` (observateur J) | existant | perception | moteur du monde |
| E1, E2, E5 déplacements de J et de V (receleur, banque, chantier ; S2 en V6) | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E2 biens remis au receleur | `goods.transferred` (quantités entières par affaire) | à définir | world | validateur d'intentions ou moteur du monde |
| E2 paiement par RC | `value.transferred` (consent = true) | existant | world | validateur d'intentions ou moteur du monde |
| E3 dépôt | `value.transferred` ; `account.opened` si nouveau compte de crédits | existant ; `account.opened` à définir | world | validateur d'intentions |
| E3 seuil de vigilance franchi | `assertion.learned` (observateur B, canal écritures comptables) | existant | perception | moteur du monde |
| E4 transferts en chaîne | `value.transferred` (provenance : montants entiers par affaire, prélevés au prorata ; regroupement au-delà de N_max entrées) | existant | world | validateur d'intentions |
| E4 masquage | `trace.concealed` | à définir | world | validateur d'intentions |
| E5 commande de travaux | `contract.accepted` | à définir | world | validateur d'intentions |
| E5 paiement du chantier | `value.transferred` | existant | world | validateur d'intentions |
| E5 transformation du vaisseau | `vessel.modified` | à définir | world | validateur d'intentions (début), moteur du monde (achèvement) |
| E5 inscription au registre | `registry.entry_recorded` | à définir | world | validateur d'intentions (intention de PNJ de AS) ou moteur du monde |
| E5 changement de signature | `signature.changed` | à définir (état dérivé ou fait : Q5) | world | moteur du monde |
| E6 consignation du robot | `journal.entry_written` (auteur : robot) | à définir | world | moteur du monde |
| E7 anomalie reconnue par B ou Y | `assertion.learned` | existant | perception | moteur du monde |
| E7 déclaration de soupçon | `suspicion.declared` | à définir | world | validateur d'intentions (intention de PNJ de B ou Y) |
| E7 informations transmises à SS | `assertion.learned` (observateur SS, canal rapport ou registre) | existant | perception | moteur du monde |
| V2 gel | `account.frozen` | à définir | world | validateur d'intentions (intention de PNJ de CF) ou moteur du monde |
| V2, V1 refus | `action.failed` | à définir | world | validateur d'intentions |
| V3 rupture de contrat | `contract.breached` | à définir | world | validateur d'intentions ou moteur du monde |
| V7 ordre de gestion des comptes de crédits | `order.issued` | à définir | world | validateur d'intentions |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id`. Le `correlation_id` de l'affaire d'origine est porté par les entrées de provenance (champ `affair` de `provenance.by_affair` dans `value.transferred`).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| RC | Que J vend des biens ; une croyance sur leur origine, fondée sur la réputation de J et le prix | Témoin direct | Nul | Individu (PNJ proche d'un joueur) |
| B | Montants, comptes de crédits, fréquence des transferts | Écritures comptables | Quasi instantané pour la tenue ; délai d'analyse organisationnel (paramètre à sourcer) pour l'anomalie | Organisation |
| Y | Montant payé, identité du payeur, écart avec le profil de J | Écritures comptables, observation | Idem | Organisation |
| CF | Les soupçons déclarés | Rapport | Délai organisationnel (paramètre à sourcer) | Organisation |
| AS | L'entrée de registre | Registre | Nul à S | Organisation |
| SS (F2) | Fragments de la chaîne de transferts, remontés selon la méthode de traçage de la juridiction de l'enquêteur | Rapport, registre, coopération entre autorités | Entre zones : délai de la lumière ou transport, plus délai organisationnel (paramètre à sourcer) ; en cas de non-coopération : jamais | Organisation ; individu pour l'enquêteur qui exécute un ordre |
| Population de S | Rumeur sur une richesse soudaine | Rumeur | Délai social (paramètre à sourcer) | Cohorte, avec part de la cohorte informée, pour les seuls faits notables (seuil défini en données ; `2026-11-20-format-des-faits.md` §4, point 2) |
| J | L'état de ses comptes de crédits et de son vaisseau ; les refus ; **pas** les déclarations de soupçon qui le visent | Interface, journal de R | Selon le canal | Individu |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Richesse et exposition de J ; risque de RC ; réputation de RC et de J | Contamination des avoirs : accumulation (modifiée uniquement par un fait) |
| Équipage | Connaissance de l'amélioration ; part de l'équipage ; tentation d'un prête-nom (V7) | Loyauté : accumulation |
| Station S | Biens volés absorbés par le marché noir ; charge de travail de Y ; surveillance de B ; nouvelle signature au registre | Choc de prix : dissipation |
| Faction | Faction lésée : indices supplémentaires pour SS ; autorité de S : déclarations à traiter, éventuel gel ; relation entre juridictions (V6) | Enquête : graphe d'assertions |
| Géopolitique | Effet limité ; sert à éprouver les juridictions et la coopération entre autorités | — |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Quoi vendre, à qui | Décote contre confiance dans le receleur | Honnêteté de RC | Réputation auprès du milieu |
| Rythme des transferts | Vitesse contre discrétion | Seuils de B, moment de l'enquête de SS | Traces comptables permanentes |
| Nombre et profondeur des étapes d'empilement | Coût et lenteur contre brouillage de la piste | Capacité de SS à remonter | Comptes de crédits ouverts, prête-noms |
| Mélange avec des fonds propres | Dilution contre exposition des fonds propres | Règle de propagation appliquée par l'enquêteur | Fonds propres entachés |
| Choix du chantier et de la juridiction | Prix et qualité contre vigilance | Obligations réelles de Y | Registre et signature durables |
| Ampleur de l'amélioration | Gain de capacité contre visibilité | Reconnaissance de V | Signature rare, plus facile à rapprocher |
| Recours à un prête-nom | Distance contre aléa moral | Loyauté du membre d'équipage | Dette de confiance ou trahison |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Provenance du moteur (vérité) : montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste | Provenance après mélange | Choix de conception (décisions `2026-11-20-arbitrages-cas-usage.md` §1 et `2026-11-20-provenance-etiquetage.md` §3) ; nombre maximal d'entrées : 8 proposé, paramètre à confirmer par le banc d'essai |
| Méthode de traçage propre à chaque juridiction (croyances des enquêteurs) | Reconstitution de la piste par SS et par les autorités de S et S2 ; la note de la bibliographie associe `clayton1816` à une règle « premier entré, premier sorti » | `clayton1816` (a-verifier), `moser2014towards` (a-verifier) ; pages à préciser ; autres méthodes (dont le prorata) : source à trouver |
| Conversion de la provenance à la vente d'un bien | E2 | Décision `2026-11-20-provenance-etiquetage.md`, §3 (acceptée ; choix de conception) : l'étiquette reste attachée à l'objet ; vendre un bien étiqueté ne salit pas les crédits reçus |
| Blanchiment en trois étapes | Structure placement, empilement, intégration | `gafi2026blanchiment` (a-verifier ; publication officielle à retrouver) |
| Arrondi des montants par affaire | Somme exacte, aucune création ni perte (A2) : plus fort reste, égalité départagée par l'identifiant d'affaire croissant | Décision `2026-11-20-provenance-etiquetage.md`, §3 (choix de conception) |
| Instrument d'audit (audit d'un compte de crédits, analyse d'une marchandise) | Règle qui lit la vérité de provenance et émet un fait de perception avec une probabilité de détection tirée dans les données | Décision `2026-11-20-provenance-etiquetage.md`, §4 (choix de conception) ; probabilités : source à trouver |
| Enquête financière et attribution | Reconstitution de la chaîne par SS | `rid2015attributing` (a-verifier ; page à préciser ; l'extension aux enquêtes financières est à confirmer par JF) |
| Recel : décote, marché noir | Prix de E2 | Source à trouver ; pertinence de `gambetta2009codes` (a-verifier) pour la recherche d'une contrepartie de confiance à confirmer par JF |
| Contrat illégal sans recours, réputation du milieu | V3 | Pertinence de `gambetta1993sicilian` (a-verifier) à confirmer par JF ; `greif1993contract` (a-verifier) |
| Seuils de vigilance bancaire et déclaration de soupçon | E3, E7 | Source à trouver |
| Devoir de vigilance du chantier | V1 | Source à trouver |
| Gel et confiscation | V2 | Source à trouver |
| Anomalie patrimoniale (dépenses incompatibles avec les revenus connus) | E7 | Source à trouver |
| Registre des vaisseaux et des modifications | E5 | Décision `2026-11-20-identite-vaisseau.md` §5 (le registre est une croyance officielle) ; clés `solas-xi1`, `unclos1982` (a-verifier ; pertinence à confirmer par JF) ; sinon source à trouver |
| Signature d'un vaisseau et effet d'une modification | E5, V5 | Décision `2026-11-20-identite-vaisseau.md` §4 (signature physique, « à vérifier ») ; source à trouver |
| Coût et durée d'une amélioration ; effet sur les performances | E5, E6 | Paramètres à sourcer ; propulsion par fusion : `bond1978daedalus` (a-verifier ; la notice ne couvre pas le coût ni la durée de travaux : paramètres à sourcer) ; accélération de référence de la décision `2026-11-20-valeur-de-k.md` |
| Coopération entre juridictions | V6 | Source à trouver |
| Légalité par juridiction (vente de biens volés, contrats) | Toutes les étapes | Source à trouver |
| Aléa moral d'un prête-nom | V7 | Pertinence de `jensen1976theory` (a-verifier) à confirmer par JF ; voir C5 |
| Diffusion des rumeurs | §6 | Source à trouver |
| Régimes temporels (contamination, loyauté, choc de prix) | §7 | `sterman2000business` (a-verifier) |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | J et V vers RC, B, Y ; V6 |
| Transférer une valeur | E2 à E5 |
| Transformer | E5 |
| Contracter | E1, E5, V3 |
| Dissimuler | E4, V5 |
| Observer, Transmettre | E1, E7 (déclaration de soupçon) |
| Contraindre | V3 (variante) |
| A1 hasard à compteur | Vigilance de B, honnêteté de RC ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Tous les transferts ; plus fort reste sur les montants par affaire, arithmétique entière large |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Ce que B, Y, RC, CF, SS savent |
| A9 provenance | Tout le cas : montants entiers par affaire, prélèvement au prorata dans le moteur, vérité lue par les seuls tests et instruments d'audit, traçage par juridiction chez les enquêteurs |
| A10 primitives composables | Aucun type « blanchiment » |
| A11 (variante V7) | Prête-nom |
| A12 | Messages en identifiants |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les intentions de J sont rejouées depuis un jeu d'intentions enregistré (donnée de la fixture) ; les PNJ émettent les leurs par leurs propres règles. La propagation de la provenance dans le moteur est décidée (montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste, au plus N_max entrées par solde, paramètre de conception dont 8 est la valeur proposée) ; ce qui varie est la méthode de traçage de chaque juridiction, donnée de la fixture. Les méthodes à tester sont à fixer par JF (au moins premier entré-premier sorti et prorata).

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C2-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C2-T02 | A6 | L'état reconstruit depuis un instantané, après le placement, après l'empilement et après l'intégration, est identique à l'état du rejeu complet. |
| C2-T03 | A2 | Crédits et biens sont vérifiés séparément, par monnaie et par bien, jamais additionnés. Pour chaque monnaie, la somme des soldes de tous les comptes de crédits, gelés compris, est constante pendant le cas, aux revenus et dépenses explicites près. Pour chaque bien, les quantités ne changent que par un fait de transfert ou de transformation. La conservation exacte par affaire n'a que trois causes de variation de la répartition d'un solde ou d'un stock : (a) la pose d'étiquette dans les circonstances de la décision `2026-11-20-provenance-etiquetage.md` (transfert sans consentement, finalité déclarée illégale par la juridiction) ; (b) la propagation au prorata lors d'un transfert ; (c) le regroupement au-delà de N_max, transformation explicite qui fusionne les entrées les plus faibles dans l'affaire nulle (C2-T19). Pour chaque monnaie et chaque bien, la somme d'une affaire sur l'ensemble des comptes de crédits (ou des soutes et stocks) ne varie que par (a) ou (c), jamais par (b). |
| C2-T04 | A9 | Tout `value.transferred` porte `provenance.by_affair` : de 1 à N_max entrées (affaire ou nulle, montant entier au moins égal à 1), de somme exactement `amount_minor_units`. Un transfert de x depuis un solde b prélève, pour chaque affaire, la part x·a/b arrondie par la méthode du plus fort reste ; une égalité est départagée par l'identifiant d'affaire croissant ; la somme des parts vaut x. Après un mélange, le solde récepteur est la somme, affaire par affaire, de ses montants et des montants reçus. Hors circonstances d'étiquetage (transfert sans consentement, finalité déclarée illégale par la juridiction), un transfert depuis un solde entièrement d'affaire nulle ne crée aucun montant d'une autre affaire ; un transfert intégral transmet les montants à l'identique. Les parts en parties par million sont une vue dérivée. |
| C2-T05 | A2 | Pour toute répartition d'un montant entre plusieurs comptes de crédits, testée avec des montants premiers entre eux, la somme des montants est conservée exactement et la somme des montants par affaire de chaque solde égale ce solde. Pour chaque monnaie et chaque affaire, la somme des montants sur tous les comptes de crédits est conservée exactement, aux causes (a) et (c) de C2-T03 près : hors pose d'étiquette et hors regroupement au-delà de N_max (C2-T19), la borne de l'écart est 0 (décision `2026-11-20-provenance-etiquetage.md`, §3). L'arithmétique entière large est testée avec des produits montant par montant dépassant 64 bits. |
| C2-T06 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; l'écriture d'un fait par un composant non autorisé est refusée et laisse le journal inchangé. |
| C2-T07 | A8 | Test métamorphique : modifier la provenance réelle d'un transfert sans modifier aucun fait de perception ne change aucune intention de RC, B ou Y ; modifier une perception (soupçon) change leurs intentions. |
| C2-T08 | A9, blanchiment | La chaîne causale (`causation_id`) relie le bien volé initial au fait de transformation du vaisseau en passant par les trois étapes : un fait de placement, le nombre minimal de transferts d'empilement entre comptes de crédits distincts fixé par la fixture (paramètre à fixer par JF), un fait d'intégration. |
| C2-T09 | Registres, signature | Après E5, une entrée de registre datée existe ; la signature de V après modification diffère de la précédente si la règle l'impose ; un tiers n'en prend connaissance que par un fait de perception. |
| C2-T10 | A8, cloisonnement | Tout transfert connu de SS est tracé jusqu'à un fait de perception dont SS ou un de ses enquêteurs est l'observateur ; un transfert effectué dans une juridiction sans coopération n'apparaît dans aucun graphe de SS. |
| C2-T11 | Délais | Aucune anomalie ni déclaration de soupçon n'est datée avant le transfert qui la déclenche augmenté du délai d'analyse (paramètre) ; aucune connaissance de SS n'est datée avant le délai entre zones (délai de la lumière ou transport : décision `2026-11-20-reseaux-portee-limitee.md`). |
| C2-T12 | A2, gel | V2 : un gel ne modifie aucun solde ; tout transfert depuis le compte de crédits gelé est refusé par un fait de refus ; la somme des soldes reste constante. |
| C2-T13 | A10 | V3 : la rupture de contrat est un fait avec sa cause ; aucune compensation n'est produite sans fait causal ; la réputation de RC évolue uniquement par des faits de perception. |
| C2-T14 | A10 | L'ensemble des types d'intentions du cas est inclus dans les intentions des primitives (contracter, transférer une valeur, transformer, dissimuler, transmettre, observer, se déplacer) ; aucune intention ni aucun type de fait n'est propre au blanchiment. |
| C2-T15 | A12 | Aucun fait ne contient de texte affichable ; messages et entrées du robot sont des identifiants et des paramètres typés. |
| C2-T16 | A1 | Les tirages (vigilance de B, honnêteté de RC) sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. Pour des paramètres non extrêmes (à fixer par JF), les deux issues, détecté et non détecté, apparaissent sur l'ensemble des N graines. |
| C2-T17 | A2 | La capacité de V après transformation varie d'un entier ou d'une valeur en virgule fixe conforme au contrat ; aucun flottant ne porte une capacité, une quantité ou un montant. |
| C2-T18 | A11 | V7 : chaque fait exécuté par le prête-nom a pour exécutant celui-ci et pour ordonnateur J ; le prête-nom ne perçoit que ce que ses canaux lui apportent. |
| C2-T19 | A9, plafond d'étiquettes | V8 : aucun solde ne porte plus de N_max entrées ; lors d'un regroupement (cause (c) de C2-T03, transformation explicite), les entrées les plus faibles sont fusionnées dans l'affaire nulle : la somme égale toujours le solde, le total de la monnaie ou du bien est inchangé, la somme de chaque affaire fusionnée diminue exactement de la part fusionnée et celle de l'affaire nulle augmente exactement de la même somme (par monnaie et par bien, séparément) ; l'ordre de fusion est déterministe (même graine, même résultat) ; le regroupement ne modifie aucun fait de perception : les assertions de provenance d'un enquêteur, construites à partir des écritures, sont identiques avant et après ; seuls les lecteurs de la vérité (tests, règles d'instruments) voient la différence. |
| C2-T20 | A8, A9, traçage | Test métamorphique : deux juridictions de méthodes de traçage différentes (par exemple premier entré-premier sorti et prorata), recevant les mêmes faits de perception sur le même argent, produisent des assertions de provenance différentes sans qu'aucun fait du monde change ; aucune projection d'enquêteur ne lit les montants par affaire des faits `world`, seulement les faits de perception (écritures comptables, registres). |
| C2-T21 | A9, vente d'un bien | E2 : après la vente d'un bien étiqueté A0 à RC, les crédits reçus par J portent la composition par affaire du solde de RC, prélevée au prorata, sans aucun montant d'affaire A0 venu du bien ; RC détient le bien avec son étiquette A0 ; aucune étiquette ne passe du bien aux crédits. |
| C2-T22 | A8, A9, lecteurs de la vérité | Aucune règle autre que les tests et les règles d'instruments ne lit les montants par affaire des faits `world` (audit d'accès : liste fermée de lecteurs) ; juges, enquêteurs et autorités agissent sur leurs croyances. |
| C2-T23 | A1, A9, instrument d'audit | Une règle d'instrument lit la vérité de provenance et émet un fait de perception avec une probabilité de détection tirée par hasard à compteur dans les données ; sans détection, aucun fait de perception n'est produit ; avec une probabilité nulle, l'instrument ne produit jamais de perception de l'affaire. |

## 12. Questions ouvertes

Les points tranchés par `2026-11-20-arbitrages-cas-usage.md`, `2026-11-20-provenance-etiquetage.md` et `2026-11-22-personnage-unique-et-journal-transmis.md` sont consignés sous la forme « Qn — fermée par <décision> » quand une question portait leur objet ; la numérotation est conservée pour que les renvois entre cas restent valides. Les points tranchés plus tôt par `2026-11-20-arbitrages-cas-usage.md` et `2026-11-22-personnage-unique-et-journal-transmis.md` ont été retirés de la liste avant cette règle.

- **Q1 — Comptes de crédits.** Comment un compte de crédits naît, a un propriétaire, peut être prête-nom, être gelé ? Aucun type de fait ne le décrit.
- **Q2 — fermée par `2026-11-20-provenance-etiquetage.md` §3 (décision acceptée).** `goods.transferred` porte la même structure en quantités entières par affaire ; l'étiquette reste attachée à l'objet, vendre un bien étiqueté ne salit pas les crédits reçus. La décision prévoit de reconfirmer ce point à la validation de C2, E2.
- **Q3 — fermée par `2026-11-20-provenance-etiquetage.md`.** Montants entiers par affaire ; plus fort reste, égalité départagée par l'identifiant d'affaire croissant ; conservation exacte par affaire.
- **Q4 — Juridictions.** Comment la légalité par juridiction, les seuils de vigilance, la méthode de traçage et la coopération entre registres sont-ils représentés en données ?
- **Q5 — Signature et registre.** La décision `2026-11-20-identite-vaisseau.md` fait de la signature une propriété physique mesurable, modifiée par certaines transformations (C2), et du registre une croyance officielle ; elle distingue l'identité modifiable (nom, pavillon, propriétaire), le transpondeur et la signature physique. Reste à décider : `signature.changed` est-il un fait ou une projection de la configuration du vaisseau ? Le registre RG est-il une projection des faits de perception de l'autorité ou un ensemble de faits `registry.entry_recorded` écrits par intention d'un PNJ de AS ? Le cas, qui parle de « signature » sans distinguer transpondeur et identité, est à réécrire une fois ces points confirmés.
- **Q6 — Termes absents de `docs/glossaire.md`.** Blanchiment, placement, empilement, intégration, chantier, prête-nom, déclaration de soupçon, gel de compte de crédits.
- **Q7 — fermée par `2026-11-20-provenance-etiquetage.md`.** La vérité de provenance est lue par les tests et par les règles d'instruments (audit, analyse d'une marchandise) ; aucune autre règle ne la lit.
- **Q8 — Paramètres à sourcer.** Décote du receleur, seuils de vigilance, délais d'analyse organisationnels, délais sociaux, seuil des faits notables (défini en données ; `2026-11-20-format-des-faits.md` §4, point 2), coût et durée des travaux, effet de l'amélioration, probabilités de détection, effectifs de la fixture, nombre de graines N, méthodes de traçage à tester. N_max (nombre maximal d'entrées de provenance par solde ; 8 proposé, à confirmer par le banc d'essai) est un paramètre de conception, non un paramètre à sourcer.
