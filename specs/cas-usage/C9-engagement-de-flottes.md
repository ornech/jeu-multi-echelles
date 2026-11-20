# C9 — Engagement de flottes

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte)
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G4 (bulles, propriété des entités, lookahead, rejeu déterministe) ; le jeu à plusieurs de ce cas se joue à G5
- Exigences éprouvées : A1, A2, A3, A5, A6, A7, A8, A11, A12, A13, A15
- Mécanismes éprouvés : plusieurs bulles simultanées, synchronisation conservatrice, lookahead entre régions, dilatation locale du temps, propriété exclusive des entités, multi-résolution flotte / individu, doctrine, ordre de mission, plusieurs échelles jouées en même temps
- Cas historique de validation : une doctrine et un engagement de flottes documentés, **source à trouver** (aucune clé de `docs/sources.bib` n'en désigne un ; les motifs à reproduire restent à extraire)
- Cas liés : C1 (une bulle isolée), C5 (ordres), C6 (gradient d'autorité), C8 (statuts et commandement). Aucune dépendance d'exécution : C9 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Les clés `hughes1986fleet`, `clausewitz1832vomkriege`, `lanchester1916aircraft`, `dupuy1979numbers`, `jervis1978cooperation`, `weatherly1996alsp` et `jefferson1985virtual` n'apparaissent dans aucune décision ni dans l'architecture : leur emploi est une proposition, pertinence à confirmer par JF. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`), « intention du commandement » (`CommanderIntent`) le but d'un ordre ; « compte rendu de compréhension » : `ConfirmationBrief` ; « bulle » : `Bubble` ; « lookahead » : `Lookahead` ; « matérialisation » : `Materialization`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`). Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`.

## 1. Résumé

Un amiral joueur commande, par des ordres de mission, des capitaines joueurs qui s'engagent en même temps dans plusieurs bulles, pendant que d'autres combats se résolvent à l'échelle de la flotte. Le cas éprouve la synchronisation conservatrice des bulles, la doctrine et le commandement à distance, et la cohérence entre flotte statistique et individus.

## 2. Situation de départ

### Lieu

- **Zones d'engagement** : X1 et X2 appartiennent à deux régions distinctes, séparées par un délai de la lumière et un temps de transport (distances : paramètres de fixture ; durées t = 2√(d/a) avec a = 0,1 g) ; X2 et X3 appartiennent à la même région et partagent son journal.
- **Poste de commandement** : l'amiral est dans une région sûre (station ou vaisseau amiral), relié à chaque zone par une liaison de réseau avec son délai, ou sans couverture dans la variante V6.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| PA, AD | Joueur amiral et son personnage, titulaire du poste d'amiral de F1 par position acquise |
| P1, P2, P3 ; K1, K2, K3 | Joueurs capitaines et leurs personnages, chacun à la tête d'un vaisseau à équipage PNJ |
| C | Capitaines PNJ de F1 et leurs vaisseaux, simulés à l'échelle de la flotte (statistique) tant qu'aucun joueur n'est proche |
| AD2 | Amiral PNJ de F2, qui décide avec ses seules croyances |
| E1 … Em | Détachements de F2 aux zones X1, X2, X3 |
| Équipages | PNJ ; moral et loyauté propres ; matérialisés en individus près d'un joueur |
| O1, O2 | Organisations de F1 et de F2 : statuts, fiche d'organisation et **doctrine** (données) |

### Doctrine (données de la fiche d'organisation)

- Style de commandement : ordre de mission (intention du commandement, contraintes, moyens, comptes rendus) par défaut ; ordre détaillé possible.
- Formations, règles d'engagement, signaux, seuils de retraite : paramètres à sourcer.
- Ordres permanents de la flotte : réserve, repli, routes de ravitaillement.
- Référence de doctrine : ordre de mission et commandement (`usarmy2019adp60`, a-verifier) ; tactique de flotte (`hughes1986fleet`, a-verifier) ; les rôles attribués sont des propositions à confirmer par JF.

### État du monde

- F1 et F2 sont en conflit ouvert : un seuil d'escalade a été franchi avant le cas (fait de la fixture).
- Chaque vaisseau proche d'un joueur est simulé composant par composant ; les autres le sont au niveau de la flotte (cohésion, effectifs, ravitaillement).
- Les bulles ont chacune leur compteur de ticks local (décision `2026-11-20-arbitrages-cas-usage.md`, §3).

### Ce que chacun sait au départ

| Acteur | Sait | Ignore |
| --- | --- | --- |
| AD | Sa propre flotte (rapports en retard), une carte de croyances de l'adversaire | Les positions réelles de F2, l'état réel de chaque vaisseau |
| K1, K2, K3 | Leur vaisseau, leur zone, leur ordre | Ce qui se passe dans les autres zones |
| AD2 | Ses détachements, ses croyances sur F1 | Le plan de AD |
| Clients | Seulement les croyances de leur personnage (A15) | La vérité du moteur |

## 3. Déroulement nominal

1. **E1 — Plan.** AD compose un plan : intention du commandement, ordres de mission à K1, K2, K3 (A11 : AD ordonnateur, chaque capitaine exécutant), ordres aux capitaines PNJ, moyens, comptes rendus. Chaque destinataire renvoie un compte rendu de compréhension.
2. **E2 — Déploiement.** Les flottes se déplacent (Se déplacer) ; les capteurs produisent des croyances avec incertitude et délai ; la carte stratégique de AD est une carte de croyances.
3. **E3 — Premier contact à X1.** Quand des entités sont en portée d'engagement (paramètre), une bulle B1 s'ouvre : propriété des entités de K1 et de l'adversaire, déclaration de son lookahead, compteur de ticks local, ralentissement local du temps.
4. **E4 — Contact à X2.** Une bulle B2, de la même région que X3, s'ouvre pour K2 et K3 ; elle a son propre compteur de ticks local. Chaque bulle appartient à une seule région (décision `2026-11-20-regions-et-bulles.md`).
5. **E5 — Combat à X3 à l'échelle de la flotte.** Les capitaines PNJ s'y affrontent sans joueur : l'issue est calculée statistiquement par un modèle de données, avec tirages de cohorte, sans bulle.
6. **E6 — Commandement pendant l'engagement.** AD reçoit les comptes rendus des bulles avec le délai de la liaison ; il émet des ordres (renforcer, replier, tenir) qui atteignent chaque bulle après le délai physique. Les bulles tournent à vitesse humaine : un ordre arrivé se traite quand le temps local de la bulle l'atteint.
7. **E7 — Initiative des capitaines.** Chaque capitaine suit l'intention du commandement, improvise si l'ordre de mission le permet, ou désobéit. L'ordre est un fait social, non un script.
8. **E8 — Effets entre zones.** Un vaisseau qui se replie de B1 (région de X1) vers X2 (autre région) est rendu au monde par B1, se déplace pendant le temps de transport, puis est pris par B2 à son arrivée dans la région de X2. Le changement de propriété de bulle à bulle ne vaut que dans une même région (X2 et X3), où il se fait au point de synchronisation. Un événement de B1 (destruction d'un ravitailleur) n'a d'effet dans B2 qu'après le lookahead.
9. **E9 — Fermeture.** Les bulles se ferment (reddition, retraite, destruction) ; leurs faits sont intégrés aux journaux de région ; les pertes se consolident dans l'état de la flotte.
10. **E10 — Bilan.** La carte de AD se met à jour ; le contrôle des zones, les pertes et les réputations changent ; les comptes rendus de combat nourrissent les graphes d'assertions des deux factions.

## 4. Variantes et échecs

- **V1 — Un capitaine improvise ou désobéit.** K2 s'écarte de l'ordre de mission : AD ne le sait que par le compte rendu ; la sanction, éventuelle, est une intention de AD selon les statuts de O1, avec le gradient d'autorité de l'organisation (C9-T11).
- **V2 — Ordre détaillé périmé.** L'ordre détaillé envoyé à K3 arrive quand la situation a changé : il s'exécute tel quel tant qu'une étape n'est pas impossible ; l'ordre de mission s'adapte (C9-T10).
- **V3 — Un capitaine se déconnecte en pleine bulle.** Son personnage reste ; son équipage PNJ continue sous ordres permanents ; il ne peut être ni tué ni arrêté avant d'avoir pu réagir ; la bulle ne s'arrête pas pour autant (C9-T15). Sa déconnexion et sa reconnexion sont des faits `character.connection_changed`.
- **V4 — Surcharge d'une bulle.** B2 contient beaucoup d'entités : sa dilatation locale du temps augmente ; B1 et le reste du monde ne sont pas touchés (C9-T07).
- **V5 — Double revendication.** Deux bulles de la même région (X2 et X3, par exemple) réclament la même entité qui fuit : une règle déterministe tranche (C9-T03). Entre deux régions, il n'y a pas de double revendication : l'entité se déplace d'abord.
- **V6 — Pas de couverture.** Un ordre de AD ne parvient pas à une bulle : le capitaine agit en autonomie ; le silence est une information pour AD (C9-T05).
- **V7 — Adversaire aux croyances limitées.** AD2 décide avec ses seules croyances : une feinte de F1 est crue ou non selon ce que AD2 a perçu (C9-T09).
- **V8 — Matérialisation d'un combat statistique.** K3 rejoint X3 : l'engagement de flotte devient une bulle ; effectifs et force globale se conservent à la matérialisation et à la consolidation (C9-T12).
- **V9 — Reddition et capture.** Un vaisseau de F2 se rend ; la mort reste rare et jamais instantanée : incapacité, fenêtre de secours, capture, rançon (C9-T14).
- **V10 — L'amiral est absent.** AD se déconnecte ; son poste suit les statuts : intérim désigné, ordres permanents ; détenir son journal de bord ne confère aucune autorité (C9-T17).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Une bulle émet des faits pour les seules entités qu'elle possède, dans son lookahead, y compris des faits de perception pour les observateurs qu'elle possède. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 ordres | `order.issued` | à définir | world | validateur d'intentions |
| E1 comptes rendus de compréhension | `report.sent` | à définir | world | validateur d'intentions |
| E2 déplacements | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E2 détection | `assertion.learned` (canal : capteur) | existant | perception | moteur du monde ; bulle pour ses observateurs |
| E3, E4 ouverture d'une bulle | `bubble.opened` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| E3, E4, E8 propriété des entités | `bubble.ownership_changed` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| E3, E4 combat | `damage.applied` ; `component.failed` | à définir | world | bulle (entités possédées) |
| E3, E4 états de personnages | `character.state_changed` | à définir | world | bulle (entités possédées) |
| E5 résolution de flotte | `engagement.resolved` (pertes, effectifs, cohésion de chaque camp) | à définir | world | moteur du monde |
| E6 comptes rendus de combat | `report.sent` ; `message.sent` | à définir | world | validateur d'intentions ; bulle |
| E6 ordres en cours d'engagement | `order.issued` | à définir | world | validateur d'intentions |
| E7 refus, improvisation | `order.status_changed` | à définir | world | moteur du monde |
| E7 sanction | `sanction.applied` | à définir | world | validateur d'intentions (intention de PNJ ou de joueur titulaire du poste) |
| E9 fermeture | `bubble.closed` | à définir | system | moteur du monde (`executor` et `orderer` nuls) |
| V3, V10 déconnexion, reconnexion d'un joueur | `character.connection_changed` | à définir | system | passerelle de sessions, seule habilitée à émettre ce type ; aucun identifiant de compte, de session ni d'appareil |
| E9 vaisseau détruit | `entity.destroyed` | à définir | world | bulle (entités possédées) |
| E10 bilan perçu | `assertion.learned` (observateurs : organisations, individus) | existant | perception | moteur du monde |
| V10 intérim | `post.assigned` | à définir | world | moteur du monde (selon les statuts) |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « campagne »). Les ordres, comptes rendus et messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| AD | Positions, états et pertes de sa flotte ; positions supposées de l'ennemi | Comptes rendus, capteurs distants | Délai de la lumière ou de transport entre la zone et son poste, plus délai organisationnel (paramètre à sourcer) ; jamais si la zone est sans couverture | Organisation (flotte) ; individu pour AD |
| K1, K2, K3 | Leur voisinage tel que leurs capteurs le donnent ; les ordres reçus | Capteurs, messages | Nul dans la bulle (temps local) ; délai du réseau pour les ordres | Individu |
| Équipages | Ce qu'ils voient à bord | Témoin | Nul | Individu (PNJ proches d'un joueur) |
| AD2 | Ses détachements, ses croyances sur F1 | Capteurs, comptes rendus | Idem pour F2 | Organisation |
| Flottes statistiques | Cohésion, ravitaillement | Rapports agrégés | Délai organisationnel | Organisation (cohorte de vaisseaux) |
| Publics des deux factions | Issue des combats | Rumeur, presse | Délai social (paramètre à sourcer) | Cohorte, au-delà du seuil de notoriété |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Blessures, capture, mort rare des capitaines et équipages ; fatigue | Incapacité d'abord ; fenêtre de secours |
| Équipage / vaisseau | Dommages par composant près d'un joueur ; cohésion et moral | Accumulation ; moral : dissipation |
| Flotte | Effectifs, cohésion, ravitaillement, doctrine appliquée | Accumulation ; conditions de l'ordre de mission |
| Faction | Contrôle des zones, pertes, pouvoir de l'amiral ; promotions et sanctions | Statuts ; soutiens |
| Géopolitique | Suite du conflit, réaction des tiers | Escalade déjà franchie ; amplification possible |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| AD : concentrer ou disperser | Masse contre couverture des zones | Positions et force réelles de F2 | Pertes, contrôle |
| AD : ordre de mission ou ordre détaillé | Adaptabilité contre contrôle, avec le délai du réseau | Compétence et loyauté des capitaines | Autonomie accordée, culture de commandement |
| AD : engager la réserve | Renforcer contre se découvrir | Où est l'effort adverse | Réserve perdue |
| K : suivre l'ordre, improviser ou désobéir | Initiative contre discipline | Situation locale connue de lui seul | Sanction, confiance, promotion |
| K : tenir, replier, se rendre | Honneur et mission contre vies | État réel de son vaisseau et de son équipage | Réputation, traitement des hommes |
| Rendre compte souvent ou rarement | Information contre exposition | Interception | Silence interprété par AD |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Ordre de mission et compte rendu de compréhension | E1 | `usarmy2019adp60` (a-verifier ; le contenu attribué vient de la décision `2026-11-20-delegation-ordres.md`, qui le marque « à vérifier ») |
| Tactique de flotte | E3, E4, E6 | `hughes1986fleet` (a-verifier ; pertinence à confirmer par JF) |
| Brouillard et frottement de la guerre | Incertitude, décisions de AD | `clausewitz1832vomkriege` (a-verifier ; pertinence à confirmer par JF) |
| Pertes par attrition à l'échelle de la flotte | E5 | `lanchester1916aircraft`, `dupuy1979numbers` (a-verifier ; pertinence à confirmer par JF) |
| Rapports entre blessés, capturés et tués | V9 | `dupuy1990attrition` (a-verifier ; pertinence à confirmer par JF) |
| Reddition, capture, traitement des hommes | V9 | `leeson2009invisible` (a-verifier) |
| Cohésion de l'unité au combat | Cohésion, moral | `shils1948cohesion` (a-verifier ; pertinence à confirmer par JF) |
| Gradient d'autorité et désobéissance | V1 | `helmreich1999evolution`, `helmreich1998culture`, `hofstede1980culture` (a-verifier ; extension à un capitaine envers un amiral à confirmer par JF) |
| Planification des PNJ | Capitaines PNJ et AD2 | `erol1994htn`, `orkin2006three` (a-verifier ; choix HTN ou GOAP non fait) |
| Dilemme de sécurité, escalade | Suite du conflit | `jervis1978cooperation` (a-verifier ; pertinence à confirmer par JF) |
| Dommages et réparations de combat | Dégâts de composants | `usaf-abdr`, `usn-nstm079` (a-verifier ; extension aux dommages de combat en bulle à confirmer par JF) |
| Synchronisation conservatrice, lookahead, bulles (exigence de conception, non règle de jeu) | Toutes les bulles | `fujimoto2000parallel` (a-verifier), `chandy1979distributed` (a-verifier), `fujimoto1996hlatm` (consultee), `wikipedia2026alsp` (consultee ; source secondaire) ; `jefferson1985virtual` (a-verifier ; synchronisation optimiste, écartée par l'architecture : rôle de contre-exemple à confirmer par JF) |
| Couplage d'un niveau agrégé et d'un niveau détaillé | E5, V8 | `davis1998multiresolution` (a-verifier ; exigence A3), `weatherly1996alsp` (consultee ; rôle proposé, à confirmer par JF) |
| Dilatation locale du temps | V4 | `ccp2011tidi` (consultee) |
| Cas historique de validation : doctrine et engagement de flottes | Motifs à reproduire | Source à trouver |
| Règles d'engagement, formations, signaux, seuils de retraite | Doctrine | Source à trouver |
| Détection, portée d'engagement, brouillage | E2, E3 | Source à trouver |
| Logistique et ravitaillement d'une flotte | Cohésion, effectifs | Source à trouver |
| Résolution d'un affrontement dans une bulle entre PNJ | Capitaines PNJ en bulle | Source à trouver |
| Moral au combat et reddition | V9 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E2, E8 |
| Observer | E2, E6 |
| Transmettre | E1, E6 (ordres, comptes rendus) |
| Contraindre | E3, E4 (combat, force) |
| Signaler | Aucune dans le nominal (les signaux de la doctrine sont des données) |
| Transférer une valeur | Aucune dans le nominal (ravitaillement en données) |
| Mobiliser | Aucune |
| Bulle | E3, E4, E8, E9 |
| A1 hasard à compteur | Combat, détection, décisions ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Vaisseaux, effectifs, consommables, force globale |
| A3 multi-résolution | Flotte statistique et individus ; matérialisation (V8) |
| A5 tirages de cohorte | Résolution de flotte |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Carte de AD, croyances de AD2 |
| A11 ordres et délégation | Plan de AD, ordres aux capitaines, compte rendu de compréhension |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Doctrine, discipline, traitement des hommes |
| A15 le client ne reçoit que des croyances | Carte stratégique, cartes de bulle |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les intentions des joueurs sont rejouées depuis un jeu d'intentions enregistrées. Le nombre de bulles simultanées et d'entités par bulle sont des paramètres de conception à fixer par JF.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C9-T01 | A1, A6, A7, synchronisation | Deux exécutions de même graine produisent des journaux identiques ; permuter l'ordre d'exécution des bulles simultanées ne change aucun journal de région ni l'état final. |
| C9-T02 | A6 | L'état reconstruit depuis un instantané pris pendant que deux bulles sont ouvertes (propriétés, compteurs locaux, files d'événements compris), puis rejoué, est identique à celui du rejeu complet ; les faits system `bubble.opened`, `bubble.closed` et `bubble.ownership_changed` suffisent à reconstruire qui possède quelle entité. |
| C9-T03 | Propriété | À tout temps du monde, une entité appartient à une bulle au plus ; test négatif : une bulle qui écrit sur une entité non possédée est refusée ; en cas de double revendication, une règle déterministe tranche et le fait de décision est tracé ; une double revendication n'existe que dans une même région. |
| C9-T04 | Synchronisation conservatrice | Aucun événement n'est livré à une bulle avec un horodatage antérieur à son temps local (aucun rejeu en arrière) ; aucune bulle n'avance au-delà de l'horizon sûr fourni par les lookaheads des autres régions. Ce que le joueur a vu n'est jamais annulé. |
| C9-T05 | Lookahead, délais | Tout message entre régions est horodaté à l'émission augmentée du délai de la lumière ou du transport ; un ordre de AD n'arrive à une bulle ni avant ce délai ni avant que le temps local de la bulle l'atteigne ; une zone sans couverture ne reçoit rien tant qu'aucun transport physique n'arrive. |
| C9-T06 | A1, bulles | Les tirages de bulle sont des fonctions de (graine, entité, bulle, tick local, type de tirage) ; deux bulles de même tick local ont des clés distinctes ; le résultat d'un tirage ne dépend pas du nombre de ticks du monde écoulés ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C9-T07 | Dilatation locale | La surcharge de B2 augmente sa dilatation locale du temps ; les rapports entre temps local et temps réel de B1 et du reste du monde sont inchangés ; aucun état n'est modifié rétroactivement. |
| C9-T08 | A15, A8 | La projection de croyances de AD contient des positions et des états perçus, avec l'âge de l'information et son incertitude, jamais la vérité ; modifier un état réel non perçu ne change pas la projection d'un octet ; chaque client ne reçoit que les croyances de son personnage. |
| C9-T09 | A8, adversaire | Test métamorphique : modifier la vérité du terrain sans modifier aucun fait de perception de AD2 ne change aucune de ses intentions, hors tirages ; une feinte perçue modifie ses intentions. |
| C9-T10 | A11, types d'ordres | Chaque ordre porte AD comme ordonnateur et le capitaine comme exécutant ; un compte rendu de compréhension précède l'exécution par un PNJ ; face à la perturbation V2, l'ordre détaillé n'est révisé que si une étape devient impossible, l'ordre de mission dès qu'un changement affecte l'intention du commandement. |
| C9-T11 | Ordres sociaux, gradient | Une intention de capitaine non conforme à son ordre est validée si elle respecte les règles ; la sanction est une intention de AD selon les statuts, jamais automatique ; la fréquence de désobéissance dépend des données de gradient d'autorité. |
| C9-T12 | A3, A2 | La matérialisation d'un engagement statistique en bulle puis sa consolidation conservent les effectifs de vaisseaux et de personnels, et la force globale dans une tolérance à fixer par JF ; un individu matérialisé est retiré de sa cohorte. |
| C9-T13 | A5 | Le nombre de tirages d'une résolution de flotte ne dépend pas du nombre de vaisseaux ; la loi (binomiale ou de Poisson) est celle des données. |
| C9-T14 | Mort rare | Aucun personnage n'est mort sans passage par l'incapacité, sauf acte délibéré tracé ; la reddition et la capture sont offertes à chaque camp ; la fenêtre de secours est celle des données. |
| C9-T15 | Déconnexion | V3 : aucun fait de mort ni de privation de liberté ne vise le capitaine déconnecté avant sa reconnexion ; son vaisseau reste en bulle et son équipage PNJ agit sous ordres permanents ; la bulle ne s'interrompt pas ; les faits `character.connection_changed` (kind system, passerelle de sessions) datent la déconnexion et la reconnexion. |
| C9-T16 | Émission des bulles | Une bulle n'émet de faits (dont `assertion.learned`) que pour les entités et observateurs qu'elle possède et dans son lookahead ; test négatif : émission pour un observateur non possédé refusée ; une bulle n'émet aucun fait system : `bubble.opened`, `bubble.closed` et `bubble.ownership_changed` sont émis par le moteur du monde seul. |
| C9-T17 | Statuts, intérim | V10 : le poste d'amiral absent est attribué selon les statuts de O1 ; détenir le journal de bord de AD ne confère aucun poste. |
| C9-T18 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; la passerelle de sessions ne peut émettre que `character.connection_changed`. |
| C9-T19 | A12 | Aucun fait ne contient de texte affichable ; ordres, comptes rendus et signaux sont des identifiants et des paramètres typés. |
| C9-T20 | A2, conservation | Pour chaque catégorie (vaisseaux, personnels, consommables), le total sur toutes les bulles, la flotte statistique et les stocks varie seulement par pertes, captures et destructions explicites. |

## 12. Questions ouvertes

- **Q1 — Interaction dans une bulle.** Temps réel, tours simultanés ou ralenti : décision 3.8 non prise. Le cas est écrit pour ne pas en dépendre ; il suppose seulement qu'une bulle a son temps local.
- **Q2 — Règle d'arbitrage d'une double revendication.** La décision définit la propriété exclusive, pas le choix entre deux bulles qui réclament la même entité. Le cas exige une règle déterministe sans la fixer.
- **Q3 — Rapport entre tick local et temps du monde.** La décision d'arbitrage donne un compteur de ticks local à chaque bulle ; elle ne dit pas combien de temps du monde représente un tick local, ni comment le ralentissement évolue (dilatation locale).
- **Q4 — fermée par `2026-11-20-regions-et-bulles.md`.** Une bulle appartient à une seule région ; ses faits vont dans le journal de cette région ; le passage d'une entité d'une bulle à une autre dans la même région est un changement de propriété.
- **Q5 — Ordres à un joueur.** L'ordre est conçu pour un exécutant PNJ (A11) ; un capitaine joueur n'est pas forcé de l'exécuter. Quelle représentation (accusé, compte rendu de compréhension par un joueur) et quelles conséquences ? Le cas suppose un fait social non bloquant.
- **Q6 — Doctrine comme donnée.** La fiche d'organisation (`specs/_gabarit-organisation.md`) n'a pas de champ de doctrine militaire (formations, règles d'engagement, signaux). À étendre ou à créer.
- **Q7 — Modèle agrégé de résolution.** Les modèles de substitution calibrés (B1) sont une interface réservée de la phase 6 ; le cas suppose qu'une règle de données (attrition) résout les combats de flotte dès la phase 4. À confirmer.
- **Q8 — Source de doctrine.** Aucune clé de `docs/sources.bib` ne décrit un engagement de flottes avec sa doctrine ; `hughes1986fleet` (tactique de flotte, a-verifier) est citée comme analogue naturel, sans passage ni motif historique extrait.
- **Q9 — Termes absents de `docs/glossaire.md`.** Amiral, flotte, doctrine, règles d'engagement, escadre, engagement, vaisseau amiral, dilatation locale du temps, horizon sûr.
- **Q10 — Paramètres à sourcer.** Portée d'engagement, formations, seuils de retraite, cohésion initiale, taux de pertes, nombre de bulles simultanées et d'entités par bulle (paramètres de conception), délais organisationnels, distances et délais des liaisons, effectifs de la fixture, tolérance de C9-T12, nombre de graines N.
