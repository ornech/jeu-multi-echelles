# C3 — Financer secrètement une grève sur une station

- Statut : brouillon, à valider par JF
- Date : 2026-11-20
- Porte visée : G3 (feuille de route, phase 3)
- Exigences éprouvées : A1, A2, A3, A4, A5, A6, A7, A8, A9, A11, A12, A13
- Mécanismes éprouvés : seuils de mobilisation, régime d'amplification, cloisonnement d'une chaîne d'intermédiaires, provenance par montants entiers par affaire et traçage par juridiction, révélation, désaveu
- Cas historique de référence : `frus1969v21d339` (statut consultee ; notice de la bibliographie : financement et grève des camionneurs chiliens, 1973). Le motif du cas (commanditaire extérieur, financement par intermédiaires) est celui que JF a retenu pour le nominal ; il n'est pas établi par la notice, qui ne donne que le thème. Les passages du document à utiliser et au moins deux motifs à reproduire restent à extraire par JF.
- Cas liés : C2 (provenance et blanchiment des fonds), C4 (enquête sur une affaire où le joueur est impliqué). Aucune dépendance d'exécution : C3 doit passer à G3, sans bulle.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`), « intention du commandement » (`CommanderIntent`) le but d'un ordre ; « compte rendu de compréhension » : `ConfirmationBrief` ; une affaire (`Affair`) est identifiée par un `correlation_id`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. Les clés `jervis1978cooperation` n'apparaissent dans aucune décision ni dans l'architecture : leur emploi est une proposition, pertinence à confirmer par JF. N_max désigne le nombre maximal d'entrées par solde ou par stock dans la provenance par montants entiers par affaire (décision `2026-11-20-provenance-etiquetage.md`) : paramètre de conception, 8 proposé, à confirmer par le banc d'essai.

## 1. Résumé

Le capitaine J, agent de la faction F1, finance par une chaîne d'intermédiaires cloisonnée la caisse de grève des travailleurs de la station S, exploitée par une compagnie de la faction F2. La grève naît par seuils de mobilisation ; une révélation du financement ferait de J une cible, de F1 un désaveu possible et de la grève un mouvement discrédité.

## 2. Situation de départ

### Lieu

Station S, zone couverte, exploitée par la compagnie O de la faction F2. La fixture se tient dans le périmètre de la tranche verticale (une station, deux factions, un vaisseau). F1 est la faction mandante ; son siège est à un délai de communication paramétré (délai de la lumière entre zones, paramètre de fixture).

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine du vaisseau V, amarré à S, agent de F1 |
| H | Officier de liaison de F1, PNJ ; ordonnateur de J |
| F1 | Faction mandante, avec ses statuts ; décide du désaveu |
| I1, I2 | Intermédiaires, PNJ ; maillons de la chaîne entre J et le comité de grève |
| U | Comité de grève, organisation naissante avec ses statuts ; dirigeants L1 … Lm |
| W | Main-d'œuvre de S, cohorte ; chaque membre a un seuil de ralliement tiré de la distribution de la fixture (donnée cachée) |
| O | Compagnie exploitante, organisation de F2 avec ses statuts ; direction D |
| SS | Service de sécurité de S ; ses enquêteurs exécutent les ordres de D |
| F2 | Faction visée |
| PS | Population de S, cohorte (opinion publique) |

### Avoirs et état initial

- Un conflit du travail latent oppose W à O : des griefs existent (paramètre à sourcer), sans grève.
- U détient une petite caisse de grève (paramètre de fixture).
- J détient, sur un compte, des crédits confiés par F1, d'affaire nulle (un seul montant). L'ordre de mission de H est marqué secret : la table de données du moteur désigne cette circonstance, et le moteur appose l'étiquette de l'affaire de la mission (`correlation_id`) sur la totalité de la valeur transférée sous cet ordre, dès le premier transfert (décision `2026-11-20-provenance-etiquetage.md`, §2). Cette marque n'est pas prévue par la décision `2026-11-20-delegation-ordres.md` (Q11). L'origine politique (F1) n'est pas une étiquette : elle se remonte par la chaîne des comptes.
- H a émis un ordre de mission à J : intention du commandement (`CommanderIntent` : soutenir la caisse de grève de S sans que F1 apparaisse), contraintes (aucun lien traçable, budget maximal, échéance ; marque « secret » : Q11), moyens (les crédits), comptes rendus (canal sécurisé et fréquence).
- Variable d'escalade F1–F2 sous son seuil d'amplification (valeur et seuil : paramètres à sourcer).

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | L'ordre de H, l'existence de griefs | La distribution des seuils de W, les contre-mesures de O, la loyauté de I1 et I2 |
| I1 | Qui l'a engagé (J) et à qui il doit transmettre (I2) | L'origine F1 |
| I2 | Qui lui remet les fonds (I1) et à qui les remettre (le trésorier de U) | J, F1 |
| U, W | La situation des salaires et des griefs ; l'existence éventuelle de la caisse | L'origine des fonds |
| O, D, SS | Ses finances, le conflit du travail | Tout financement extérieur |
| F1, H | Le mandat donné à J | Les décisions des intermédiaires |

## 3. Déroulement nominal

1. **E0 — Ordre de mission.** H ordonne à J (A11 : H ordonnateur, J exécutant). J reformule ce qu'il a compris dans un compte rendu de compréhension ; H corrige au besoin.
2. **E1 — Reconnaissance.** J observe le conflit : dirigeants, humeur, caisse, attitude de O (Observer). Il ne voit pas la distribution des seuils.
3. **E2 — Constitution de la chaîne.** J engage I1 (Contracter) et lui ordonne par un ordre de mission d'acheminer des fonds ; I1 engage I2. Chaque maillon connaît le suivant et le précédent seulement. La profondeur de la chaîne est un choix de J.
4. **E3 — Transferts.** Les crédits circulent de J à I1, de I1 à I2, de I2 à la caisse de U (Transférer une valeur). Dans le moteur, chaque transfert sous l'ordre marqué secret porte l'étiquette de l'affaire de la mission sur la totalité de sa valeur (montants entiers par affaire) ; à l'arrivée dans la caisse de U, ces montants se mélangent à ceux de la caisse, d'affaire nulle, et la part étiquetée n'est plus que partielle. SS reconstitue la piste par la méthode de traçage de sa juridiction (croyance).
5. **E4 — Annonce.** Les dirigeants de U annoncent que la caisse existe (Transmettre), sans en donner l'origine. La caisse réduit le coût individuel de la grève pour les membres de W.
6. **E5 — Mobilisation.** U appelle à la grève selon ses statuts (Mobiliser : création du groupe). Les membres de W rejoignent le groupe quand la part des participants atteint leur seuil.
7. **E6 — Amplification.** Au-delà d'un seuil de participation, la grève s'auto-renforce ; le moteur la suit activement. Les services de S se dégradent (retards, stocks), les pertes de O s'accumulent.
8. **E7 — Réponse de O.** D négocie, cède, ou contre-attaque (remplaçants, fermeture, appel à une force de F2) ; D peut aussi ordonner à SS de rechercher l'origine de la caisse.
9. **E8 — Remontée éventuelle.** SS lit les écritures de U et remonte la chaîne, maillon par maillon, selon les écritures, les délais et la méthode de traçage de sa juridiction. La remontée s'arrête à un maillon ou atteint J ; ce résultat vient de la simulation.
10. **E9 — Compte rendu et décision de F1.** J rend compte à H par un canal avec délai. Si le financement est découvert, F1 maintient ou désavoue J, selon ses statuts et ses intérêts. J a choisi de garder ou non des preuves écrites de ses ordres.
11. **E10 — Issue.** La grève s'achève par un accord, un effondrement ou une prolongation ; les conséquences s'étendent à la relation F1–F2.

## 4. Variantes et échecs

- **V1 — Un intermédiaire est retourné.** I1 vend ce qu'il sait à O. La remontée saute les maillons intermédiaires : J est identifié sans passer par I2. Vérifie qu'un fait de perception d'informateur est nécessaire (C3-T12).
- **V2 — Désaveu par F1.** À la révélation, F1 nie tout (démenti plausible). J peut produire ses preuves écrites pour compromettre F1, au risque qu'elles soient saisies lors d'une inspection ; il peut aussi avoir tout détruit et assumer seul. Vérifie que la décision de F1 est une intention de PNJ selon ses statuts (C3-T14, C3-T15).
- **V3 — Financement trop visible.** Une somme inhabituelle apparaît ; la rumeur d'argent étranger gagne W. Le récit d'ingérence fait baisser la légitimité de U et la participation : des membres quittent le groupe, l'amplification s'inverse. F2 trouve un motif de représailles contre F1 (C3-T08, C3-T16).
- **V4 — Fonds insuffisants.** Le seuil de participation n'est pas franchi ; la grève ne s'amorce pas. Les crédits engagés restent dans la caisse, sans effet visible.
- **V5 — La grève échappe au contrôle.** Elle s'étend au-delà des intentions de U ; des actes violents ou du sabotage apparaissent ; D requiert la force. J ne peut pas retirer ses fonds ni arrêter le mouvement (régime d'amplification).
- **V6 — Intérêt propre.** J agit sans mandant : aucun ordre de H, aucun désaveu, aucune dimension géopolitique. Il supporte seul les conséquences d'une révélation.
- **V7 — Intermédiaire d'un tiers anonyme.** J relaie des fonds d'un commanditaire qu'il ne connaît pas ; il est le maillon que la remontée atteint, sans savoir pour qui il travaille. J ne détient qu'une croyance, à confiance limitée, sur le commanditaire.
- **V8 — Les dirigeants de U refusent.** Ils découvrent l'origine des fonds ; leurs normes (A13) déterminent s'ils refusent, acceptent ou exigent plus.

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E0 ordre de H à J | `order.issued` | à définir | world | validateur d'intentions (intention de PNJ de F1) |
| E0 compte rendu de compréhension | `report.sent` | à définir | world | validateur d'intentions |
| E1 observation | `assertion.learned` (observateur J) | existant | perception | moteur du monde |
| E2 engagement des intermédiaires | `contract.proposed`, `contract.accepted` | à définir | world | validateur d'intentions |
| E2 ordres aux intermédiaires | `order.issued` | à définir | world | validateur d'intentions |
| E3 transferts de la chaîne | `value.transferred` (consent = true ; provenance : montants entiers par affaire, étiquette de la mission sur la totalité) | existant | world | validateur d'intentions |
| E3 comptes | `account.opened` | à définir | world | validateur d'intentions |
| E4 annonce de la caisse | `message.sent` | à définir | world | validateur d'intentions (intention de PNJ de U) |
| E4 rumeur dans W | `assertion.learned` (observateur : cohorte W, part de la cohorte) | existant | perception | moteur du monde |
| E5 création du groupe de grève | `group.created` | à définir | world | validateur d'intentions (intention de PNJ de U) |
| E5 ralliements et départs | `group.membership_changed` | à définir | world | validateur d'intentions (individus) ; moteur du monde (effectifs de la cohorte) |
| E6 franchissement du seuil | `regime.threshold_crossed` | à définir | world | moteur du monde |
| E6 services suspendus | `activity.suspended` | à définir | world | moteur du monde |
| E7 concessions, accord | `contract.accepted` | à définir | world | validateur d'intentions |
| E7 force requise | `coercion.applied` | à définir | world | validateur d'intentions |
| E7, E8 lecture des écritures de U | `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ de SS) |
| E8 remontée | `assertion.learned` (observateur : SS, canal écritures comptables ou informateur) | existant | perception | moteur du monde |
| E9 compte rendu de J | `report.sent` | à définir | world | validateur d'intentions |
| E9 désaveu public | `message.sent` | à définir | world | validateur d'intentions (intention de PNJ de F1) |
| E9 conservation de preuves | `journal.entry_written` (auteur : joueur) | à définir | world | validateur d'intentions |
| E10 franchissement du seuil d'escalade F1–F2 | `regime.threshold_crossed` | à définir | world | moteur du monde |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « grève »). Les messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| J | Humeur de W, état de la caisse, rapports de I1 | Observation, rapports | Selon le canal | Individu |
| I1, I2 | Leur ordre, leur voisin dans la chaîne | Ordre, témoin | Nul dans la zone | Individu (PNJ exécutant un ordre) |
| U (dirigeants) | Dons reçus, pas leur origine | Écritures comptables | Quasi instantané | Organisation |
| W | Existence de la caisse, appel à la grève, rumeur d'argent étranger (V3) | Annonce, rumeur | Délai social (paramètre à sourcer) | Cohorte, avec part de la cohorte informée |
| O, D | Grève, perte, hypothèse d'un financement extérieur | Rapports internes, écritures | Délai organisationnel (paramètre à sourcer) | Organisation |
| SS (enquêteurs) | Écritures de U, maillons de la chaîne, informateur | Écritures comptables, informateur | Un maillon à la fois, délai organisationnel par maillon (paramètre à sourcer) | Individu pour l'enquêteur qui exécute un ordre de D ; organisation sinon |
| F1, H | Compte rendu de J, découverte éventuelle | Rapport | Délai de la lumière entre zones ou transport, plus délai organisationnel | Organisation |
| F2 | Que F1 est impliquée | Rapport de O, de SS | Délai entre zones | Organisation |
| PS | Grève, rumeur d'ingérence | Rumeur, presse | Délai social | Cohorte, au-delà du seuil de notoriété |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Choix de rallier ou non selon le seuil ; risque des intermédiaires ; exposition de J ; décision de D | Seuils individuels : données ; peur et rumeur : dissipation |
| Équipage | L'équipage de J voit ses rencontres ; risque de fuite ; loyauté | Loyauté : accumulation |
| Station S | Services dégradés (dont ceux que J utilise), stocks, prix, pertes de O | Pertes et retards : accumulation ; choc de prix : dissipation |
| Faction | F2 : contre-mesures, représailles ; F1 : maintien ou désaveu selon ses statuts | Réponses : décisions de PNJ dirigeants |
| Géopolitique | Si le financement est révélé : récit d'ingérence, représailles de F2 contre F1, montée de l'escalade | Amplification de la grève ; amplification de l'escalade au-delà de son seuil |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Montant et calendrier | Franchir le seuil de participation contre ne pas se faire remarquer | Distribution des seuils de W | Fonds engagés irrécupérables (V4, V5) |
| Profondeur de la chaîne | Cloisonnement contre perte de contrôle et risque de trahison | Loyauté de chaque maillon | Chaque maillon est une fuite possible |
| Conservation de preuves de l'ordre de F1 | Protection contre désaveu contre risque de saisie | Inspection, désaveu éventuel | Pièce à conviction contre F1 ou contre J |
| Alimenter ou non un récit | Soutenir la mobilisation contre exposition | Réaction de la population | Légitimité de U |
| Rester ou quitter S | Surveiller contre s'exposer | Remontée de SS | Exposition personnelle |
| Réaction à un désaveu | Se taire, se venger, se protéger | Réaction de F1 | Réputation par public, ennemis |
| Arrêter ou poursuivre | Gaspillage contre risque | Évolution de la grève | Irréversibilité d'une amplification |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Seuils de ralliement | E5, E6 | `granovetter1978threshold` (a-verifier ; page à préciser) |
| Action collective et incitations | Effet d'une caisse sur le coût individuel | `olson1965logic` (a-verifier ; rôle proposé, à confirmer par JF) |
| Mobilisation des ressources | Rôle du financement extérieur | `mccarthy1977resource` (a-verifier ; rôle proposé, à confirmer par JF) |
| Grève et négociation | Griefs, asymétrie d'information, durée | `hicks1932theory`, `ashenfelter1969bargaining` (a-verifier ; rôle proposé, à confirmer par JF) |
| Cas historique de validation | Motifs à reproduire | `frus1969v21d339` (consultee ; passages à extraire par JF) |
| Régimes temporels (amplification, dissipation, accumulation) | Grève, rumeur, pertes | `sterman2000business` (a-verifier) |
| Délégation et aléa moral d'un agent | E2 | `jensen1976theory` (a-verifier) |
| Ordre de mission, compte rendu de compréhension | E0 | `usarmy2019adp60` (a-verifier) |
| Traçage des fonds et attribution | E8 | `gafi2026blanchiment`, `rid2015attributing` (a-verifier ; pages à préciser ; le rôle financier de la seconde est à confirmer par JF) |
| Provenance du moteur (vérité) : montants entiers par affaire, prélèvement au prorata par la méthode du plus fort reste | E3 : provenance de la chaîne et de la caisse | Choix de conception, sans source (décisions `2026-11-20-arbitrages-cas-usage.md` §1 et `2026-11-20-provenance-etiquetage.md` §3) ; nombre maximal d'entrées : 8 proposé, paramètre à confirmer par le banc d'essai |
| Méthode de traçage propre à chaque juridiction (croyances des enquêteurs) | E8 | `clayton1816`, `moser2014towards` (a-verifier ; pages à préciser) ; autres méthodes (dont le prorata) : source à trouver |
| Étiquetage d'une opération de financement | Fixture, E3 : une opération marquée secrète par l'ordre de mission est étiquetée sur la totalité de la valeur transférée | Décision `2026-11-20-provenance-etiquetage.md`, §2 (choix de conception, sans source) ; la marque « secret » n'est pas prévue par `2026-11-20-delegation-ordres.md` (Q11) |
| Légitimité d'un mouvement | V3 | `weber1922wirtschaft` (a-verifier ; édition à préciser ; l'extension de la légitimité des statuts à un mouvement est à confirmer par JF) |
| Décision de désaveu selon les soutiens de F1 | E9, V2 | Pertinence de `bueno2003logic` (a-verifier) à confirmer par JF |
| Escalade F1–F2 | E10 | Pertinence de `jervis1978cooperation` (a-verifier) à confirmer par JF ; seuil : paramètre à sourcer |
| Statuts d'un comité de grève ou syndicat | Décision d'appeler à la grève | Source à trouver ; aucun modèle historique de la décision `2026-11-20-gouvernance-statuts.md` ne décrit un syndicat ; évaluation possible par `ostrom1990governing` (a-verifier) |
| Cloisonnement d'une chaîne d'intermédiaires, démenti plausible | E2, V2 | Source à trouver |
| Droit de grève par juridiction | E5 | Source à trouver |
| Contre-mesures de l'employeur | E7 | Source à trouver |
| Récit d'ingérence et effet sur la légitimité | V3 | Source à trouver |
| Retournement d'un intermédiaire | V1 | Source à trouver |
| Diffusion des rumeurs et de la presse | E4, V3 | Source à trouver |
| Tirages binomiaux ou de Poisson pour les cohortes | E5, C3-T06 (exigence A5) | `gillespie1977exact`, `gillespie2001approximate`, `gibson2000efficient` (a-verifier ; pages à préciser) |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Transmettre | E4, E9 |
| Transférer une valeur | E3 |
| Contracter | E2, E7 |
| Dissimuler | Cloisonnement, effacement de preuves (V2) |
| Mobiliser | E5 |
| Observer | E1 |
| Signaler | V2 (désaveu public) |
| Contraindre | V5 (variante) ; E7 (option de D) |
| A1 hasard à compteur | Retournement, ralliements, détection ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Transferts, effectifs |
| A3 multi-résolution | W en cohorte, matérialisation d'individus |
| A4 évaluation paresseuse | Rumeur, participation sous le seuil |
| A5 événements à la demande, tirages de cohorte | Ralliements de W |
| A8 vérité et croyances | Cloisonnement, remontée |
| A9 provenance | Montants par affaire de la chaîne et de la caisse ; traçage par juridiction |
| A11 ordres et délégation | H, J, I1, I2 |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | V8 (normes des dirigeants de U face à l'argent étranger) |
| Régime d'amplification | Grève, escalade |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF).

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C3-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C3-T02 | A6 | L'état reconstruit depuis un instantané pris avant l'appel à la grève, puis rejoué, est identique à celui du rejeu complet. |
| C3-T03 | A2 | Aucun crédit n'est créé ni perdu le long de la chaîne ; la rémunération d'un intermédiaire est un transfert explicite ; pour chaque affaire, la somme des montants par affaire sur tous les comptes est conservée exactement. |
| C3-T04 | A2, A3 | À tout tick, la somme des effectifs de W dans tous ses états (en grève, non gréviste, autres) est égale à l'effectif initial, aux départs et arrivées explicites près. |
| C3-T05 | A3, A2 | La matérialisation d'individus depuis W quand J s'en approche, puis leur retour en cohorte, conserve les effectifs (un individu matérialisé est retiré de sa cohorte) et la distribution des seuils dans une tolérance à fixer par JF. |
| C3-T06 | A5 | Le nombre de ralliements d'un tick suit la loi binomiale ou de Poisson paramétrée par la règle ; un test d'ajustement sur N graines est satisfait au niveau à fixer par JF ; aucun tirage par membre de W n'est effectué hors de la résolution individuelle. |
| C3-T07 | A1, seuils | Pour la distribution de seuils de la fixture, un fonds sous le minimum paramétré n'atteint pas le seuil d'amplification et un fonds au-dessus l'atteint ; la fréquence de franchissement sur N graines est non décroissante avec le fonds (propriété attendue, à confirmer une fois les règles sourcées). |
| C3-T08 | Amplification, A4 | Le franchissement du seuil produit exactement un fait `regime.threshold_crossed` par franchissement et par sens ; sous le seuil, la valeur lue paresseusement est identique à un calcul à chaque tick ; au-dessus, la variable est tenue à jour activement. |
| C3-T09 | A8, cloisonnement | Avant toute révélation, le graphe d'assertions de U ne contient ni J, ni F1, ni un maillon non adjacent ; toute assertion sur un maillon est tracée jusqu'à un fait de perception. |
| C3-T10 | A11 | Pour chaque transfert de la chaîne, l'ordonnateur du maillon n est l'exécutant du maillon n − 1, de H à I2 ; aucun fait n'a un exécutant sans ordre ou intention validée. |
| C3-T11 | A8, A9 | Test métamorphique : modifier la provenance réelle des fonds sans modifier aucun fait de perception ne change aucune intention de O ou de SS. |
| C3-T12 | A8, remontée | SS n'atteint un maillon qu'en produisant un fait de perception par maillon (écritures ou informateur) ; sans fait d'informateur, aucun maillon n'est sauté ; chaque remontée respecte le délai organisationnel par maillon. |
| C3-T13 | Statistique | Sur N graines, la fréquence de révélation de J est non croissante avec la profondeur de la chaîne (propriété attendue, à confirmer). |
| C3-T14 | A11, statuts | Le désaveu de F1 est une intention d'un PNJ dirigeant selon les statuts de F1 (`produced_by` : intention de PNJ) ; aucun désaveu n'est imposé par le moteur. |
| C3-T15 | Journal de bord | Les preuves conservées par J sont des entrées dont il est l'auteur ; une inspection n'en révèle le contenu que si la loi de la juridiction le permet ; les assertions produites ne portent que sur le contenu inspecté. |
| C3-T16 | A8, V3 | La baisse de participation après une rumeur d'ingérence passe uniquement par des faits de perception de la cohorte et par la variable de légitimité de U ; aucune écriture directe de la participation. |
| C3-T17 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé. |
| C3-T18 | A12 | Aucun fait ne contient de texte affichable. |
| C3-T19 | Délais | J ne prend connaissance d'une décision de F1 ou de F2 qu'après le délai du canal : au moins le délai de la lumière entre zones si les zones sont reliées. |
| C3-T20 | A1 | Les tirages (ralliement, retournement, détection) sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C3-T21 | A9, A2 | Tout `value.transferred` de la chaîne porte `provenance.by_affair` : de 1 à N_max entrées (affaire ou nulle, montant entier au moins égal à 1), de somme exactement `amount_minor_units`. Après le versement dans la caisse de U, le solde de la caisse est la somme, affaire par affaire, de ses montants et des montants versés ; l'arrondi d'un prélèvement suit la méthode du plus fort reste, égalité départagée par l'identifiant d'affaire croissant (décision `2026-11-20-provenance-etiquetage.md`, §3). Les montants par affaire ne modifient aucun montant total (C3-T03). |
| C3-T22 | A8, A9, traçage | Test métamorphique : deux juridictions de méthodes de traçage différentes, recevant les mêmes faits de perception sur la même chaîne, produisent des assertions de provenance différentes sans qu'aucun fait du monde change ; aucune projection d'enquêteur ne lit les montants par affaire des faits `world`, que seuls les tests et les règles d'instruments lisent. |
| C3-T23 | A9, pose de l'étiquette | Sous l'ordre marqué secret (hypothèse Q11), le premier transfert de J à I1 porte la totalité de son montant étiqueté de l'affaire de la mission ; après versement dans la caisse de U, la part étiquetée de la caisse est inférieure à la totalité si la caisse contenait des montants d'affaire nulle ; sans la marque de secret, aucune étiquette n'est posée par la table de données. |

## 12. Questions ouvertes

Les points tranchés par `2026-11-20-arbitrages-cas-usage.md`, `2026-11-20-provenance-etiquetage.md`, `2026-11-20-transmission-journal.md` et `2026-11-20-authentification.md` (frontière de sécurité de la tromperie entre joueurs) figurent sous la forme « Qn — fermée par » ou n'apparaissent plus ; la numérotation est conservée pour que les renvois entre cas restent valides.

- **Q1 — Statuts d'un syndicat.** Aucun modèle historique envisagé dans `2026-11-20-gouvernance-statuts.md` ne décrit un syndicat ou un comité de grève ; quelle source pour la décision d'appeler à la grève ?
- **Q2 — fermée par `2026-11-20-provenance-etiquetage.md`.** Le moteur appose l'étiquette d'après une table de données (opération marquée secrète par l'ordre de mission), sur la totalité de la valeur transférée ; l'origine politique d'un financement n'est pas une étiquette. La marque « secret » fait l'objet de Q11.
- **Q3 — Distribution des seuils.** Comment la distribution des seuils de W est-elle représentée en données, et comment la matérialisation d'individus la conserve-t-elle (tolérance de C3-T05) ?
- **Q4 — Cas historique.** La note FRUS (consultee) doit être lue par JF pour en extraire au moins deux motifs à reproduire ; le cas ne les décrit pas.
- **Q5 — Décisions d'organisation.** O, U et F1 décident par l'intention d'un PNJ dirigeant selon leurs statuts : le moteur doit-il modéliser la sélection du PNJ qui décide ?
- **Q6 — Ordres donnés à des PNJ extérieurs à l'équipage.** La décision `2026-11-20-deconnexion.md` prévoit qu'après un délai long la situation est résolue selon les ordres permanents de l'équipage et du robot ; elle ne dit pas ce que deviennent les ordres de J à I1, hors équipage, pendant sa déconnexion.
- **Q7 — Documents comme objets.** Une preuve écrite d'un ordre est-elle une entrée du journal de bord ou un autre objet du monde ? Aucune décision ne définit d'autre type de document.
- **Q8 — Localisation de F1.** F1 est-elle dans la zone de S (tranche verticale) ou dans une autre ? Le délai des comptes rendus en dépend.
- **Q9 — Termes absents de `docs/glossaire.md`.** Comité de grève, caisse de grève, intermédiaire, cloisonnement, mandant, désaveu, ordre de mission.
- **Q10 — Paramètres à sourcer.** Griefs, distribution et seuils de ralliement, fonds minimal, montant étiqueté de la fixture, délais sociaux et organisationnels, demi-vies (rumeur), seuil de l'escalade, seuil de notoriété, probabilités de retournement et de détection, effectifs de la fixture, nombre de graines N, tolérances et niveaux de test, nombre maximal d'étiquettes de provenance (8 proposé).
- **Q11 — Marque « secret » d'un ordre.** La décision `2026-11-20-provenance-etiquetage.md` (§2) désigne, parmi les circonstances d'étiquetage, « une opération marquée secrète par l'ordre de mission ». La décision `2026-11-20-delegation-ordres.md` décrit un ordre comme un plan structuré (intention, étapes éventuellement conditionnelles, contraintes, moyens confiés, comptes rendus) et ne définit ni marque « secret » ni contrainte typée que le moteur puisse lire ; `docs/experience-joueur.md` (section 2.3) ne cite comme contraintes que le budget, les interdits et l'échéance. Le cas suppose qu'une telle marque existe dans l'ordre de H. Sans elle, aucune des circonstances de la table ne s'applique à C3 : les transferts de la chaîne sont consentis et leur légalité dépend du droit de grève de la juridiction (source à trouver). À trancher : un attribut typé de contrainte dans les ordres (cela exigerait de modifier `2026-11-20-delegation-ordres.md`, ce que ce cas ne fait pas), ou une autre circonstance de la table.
