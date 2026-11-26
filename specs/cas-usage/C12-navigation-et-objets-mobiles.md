# C12 — Navigation et déplacement des objets

- Statut : proposition de cas d'usage ; décisions de conception à valider
- Date : 2026-11-25
- Porte visée : à déterminer avec le module navigation
- Exigences éprouvées : temps du monde, déterminisme, évaluation paresseuse, trajectoires, déplacements entre régions ; coût de calcul minimal
- Décisions de référence : `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`, `docs/decisions/2026-11-22-methode-juste-a-temps.md`
- Références de structure : `specs/noyau/mcd/2b-vaisseau-equipements-trajectoire.mcd`, `specs/noyau/temps-logique-et-ticks.md`, C6 (départ sous menace), C9 (engagement de flottes)
- Données astronomiques possibles : SsODNet ssoBFT pour les propriétés et éléments orbitaux des petits corps ; Miriade pour les éphémérides. Utilisation et époque des données à spécifier avant intégration.

Les noms de faits ci-dessous sont provisoires. Ce cas décrit un comportement attendu, pas un algorithme numérique final. Les règles de navigation qui ont des conséquences de jeu restent à sourcer dans leurs spécifications.

## 1. Résumé

Une capitaine prépare un rendez-vous avec un astéroïde exploité par une autre faction. L'astéroïde poursuit son orbite pendant le trajet du vaisseau. La capitaine choisit une fenêtre de départ et un régime de poussée ; le moteur estime l'arrivée à partir de l'état orbital à l'instant utile. Le serveur ne simule pas chaque petit corps à chaque tick : il calcule la position seulement lorsqu'une action, une observation ou une projection de jeu en a besoin.

Le cas vérifie qu'un monde mobile reste jouable et déterministe sans faire évoluer en permanence des millions d'objets ni simuler leur attraction mutuelle.

## 2. Situation de départ

| Entité | État initial |
| --- | --- |
| Vaisseau V | Amarré à la station A, équipage à bord, propulsion en état ; possède un plan de vol vers l'astéroïde X |
| Astéroïde X | Corps de référence avec une orbite définie à une époque donnée ; exploitation et présence de la faction F sont des faits du monde |
| Station B | Point d'arrivée possible, dans une autre région |
| Faction F | A des intérêts sur X ; ses agents n'en savent que ce que leurs observations et communications leur ont appris |

L'orbite de X est une donnée de départ, pas un fait recalculé à chaque tick. Les paramètres de navigation du vaisseau viennent de son catalogue et des faits de départ, poussée comprise. Le temps du monde est celui du noyau ; une heure réelle correspond à un jour du monde selon k = 24.

Pour une fixture de calcul, X suit une orbite képlérienne simplifiée autour de son corps primaire. Les perturbations par les autres corps, les collisions spontanées et les interactions gravitationnelles entre tous les objets sont hors de cette fixture.

## 3. Déroulement nominal

1. **E1 — Préparer la navigation.** La capitaine sélectionne X comme destination, indique le régime de poussée (rapide ou économique) et choisit une fenêtre de départ. L'interface peut présenter une estimation de durée, de carburant et d'incertitude.
2. **E2 — Calculer le rendez-vous.** À la demande, le moteur évalue l'état orbital de X au temps de départ et au temps d'arrivée estimé, puis calcule un segment de trajectoire pour V. Une estimation n'écrit aucun fait et ne réveille pas les autres corps.
3. **E3 — Partir.** Si le vaisseau peut physiquement partir, le fait de départ ferme l'amarrage et crée un segment de trajectoire. Le segment porte les paramètres cinématiques et la manœuvre ; départ et destination réelle sont portés par les faits de mouvement, selon le MCD.
4. **E4 — Transit.** Entre les événements qui affectent le trajet, la position de V et celle de X sont des valeurs calculées à la lecture à partir de leur état et du temps du monde. Le moteur n'écrit pas une nouvelle position par tick.
5. **E5 — Arriver ou manquer le rendez-vous.** Au temps d'arrivée, le moteur évalue la position de X. Si le vaisseau atteint effectivement le lieu prévu, il arrive et s'amarre. Si X a changé de position au-delà de la tolérance de rendez-vous, le vaisseau arrive dans la région sans pouvoir s'amarrer ; la capitaine choisit une correction de trajectoire ou un nouveau plan.
6. **E6 — Synchroniser les régions.** Les faits de départ, d'arrivée et les communications ne sont transmis aux autres régions qu'après le délai physique prévu. L'identifiant du vaisseau reste stable lors du transfert de région.

## 4. Variantes et échecs

- **V1 — Le joueur attend avant de partir.** Une nouvelle estimation utilise le temps de départ choisi ; l'ancienne estimation ne modifie pas l'état du monde.
- **V2 — La cible est observée depuis une région éloignée.** Le joueur reçoit une position datée de son observation, éventuellement déjà périmée à cause du délai de communication. Le moteur distingue la position vraie à l'instant courant de la croyance du joueur.
- **V3 — Changement de poussée en transit.** Une intention acceptée crée un nouveau segment à son temps effectif ; les segments précédents restent dans l'historique. Le changement a un coût en carburant et peut modifier la durée.
- **V4 — Rencontre ou interception.** Seuls les objets candidats dans la région du trajet sont évalués pour vérifier la rencontre. Les objets hors de portée ne sont pas parcourus à chaque tick.
- **V5 — Objet non catalogué ou données orbitales insuffisantes.** L'interface indique que la position ou l'incertitude ne peut pas être calculée avec les données disponibles ; elle ne fabrique pas une position précise.
- **V6 — Objet immobile pour le scénario.** Un lieu fixé à une station ou à une surface n'a pas d'orbite à évaluer ; il reste représenté par son rattachement spatial.

## 5. Faits produits

Les évaluations d'état et les estimations de trajectoire ne sont pas des faits. Seuls les actes et les changements qui ont une conséquence durable sont inscrits au journal.

| Étape | Fait (nom provisoire) | Genre | Émetteur proposé |
| --- | --- | --- | --- |
| E3 départ | `vessel.departure.occurred` | world | validateur d'intentions |
| E3 création de segment | portée par le fait de départ ou fait associé à définir | world | moteur du monde |
| E5 arrivée | `vessel.arrival.occurred` | world | moteur du monde |
| E5 nouveau plan / changement de poussée | fait de manœuvre à définir | world | validateur d'intentions |
| E6 transfert de région | fait de transfert d'entité à définir | world | moteur du monde |

La position calculée à l'instant courant, une estimation de rendez-vous, un cache et une lecture d'orbite ne produisent pas de fait.

## 6. Perceptions

- Le moteur détient l'état réel et peut évaluer une position à un instant demandé.
- Un acteur ne connaît que les positions reçues par observation, capteur, rapport ou canal de communication ; chacune a une date et une provenance.
- Une position calculée pour une interface ne devient pas automatiquement une connaissance du personnage.
- La précision affichée dépend de l'incertitude des données orbitales et de leur âge ; une extrapolation lointaine ne doit pas être présentée comme une mesure exacte.

## 7. Échelles touchées et conséquences

- **Vaisseau et équipage** : durée, consommation, fatigue pour les pointes d'accélération, manœuvres et risques de rendez-vous.
- **Région** : propriété du vaisseau en transit, arrivée différée et synchronisation conservatrice.
- **Faction** : accès à X, délai avant qu'une autre faction apprenne le départ ou l'arrivée.
- **Système solaire** : objets en mouvement, avec une fidélité dépendant de leur importance et des données disponibles.

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage |
| --- | --- |
| Fenêtre de départ | Attendre une meilleure géométrie ou partir maintenant |
| Régime de poussée | Arriver plus tôt ou économiser du carburant |
| Tolérance du rendez-vous | Approche précise et coûteuse ou passage plus large |
| Partager le plan de vol | Coordination plus simple ou discrétion réduite |
| Corriger en transit | Probabilité de rendez-vous accrue contre carburant et exposition |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Source |
| --- | --- | --- |
| Propagation orbitale des corps de référence | Position d'un corps à partir de ses éléments et d'une date | SsODNet / Miriade à vérifier ; fidélité à long terme à décider |
| Navigation à poussée continue | Durée et trajectoire selon distance, accélération et régime | Décision `2026-11-25-acceleration-des-vaisseaux.md` ; modèle de carburant à spécifier |
| Rendez-vous et tolérance de capture | Décider si le vaisseau peut atteindre et rejoindre la cible | Source et paramètres à trouver |
| Information de position | Date, incertitude, capteurs et délai de communication | Règles d'information à spécifier |
| Transfert entre régions | Départ, transit, propriété et arrivée | `specs/noyau/entites-propriete.md` ; questions encore ouvertes |

## 10. Primitives et exigences sollicitées

| Élément | Usage |
| --- | --- |
| Se déplacer | Départ, transit, arrivée et transfert de région |
| Observer | Mesurer une position avec date et incertitude |
| Transmettre | Faire parvenir un plan, un rapport ou une observation avec délai |
| Temps du monde | Entrée de toute évaluation de position ; aucune horloge système |
| Déterminisme | Même catalogue, état orbital, temps et manœuvres donnent le même résultat |
| Évaluation paresseuse | Une position non demandée n'est pas recalculée ni journalisée |

## 11. Critères d'acceptation

Ces critères cadrent le futur scénario de comportement et le banc de performance ; ils ne fixent pas encore les paramètres physiques.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C12-T01 | Position calculée à la demande | Lire la position au même temps avant ou après d'autres lectures donne le même résultat et ne produit aucun fait. |
| C12-T02 | Pas de mise à jour par tick | Avancer le temps sans lire une position ne crée ni fait de position ni évaluation orbitale pour les corps non sollicités. |
| C12-T03 | Coût proportionnel aux demandes | Dans une fixture avec beaucoup de corps catalogués, évaluer un seul objet ne parcourt ni ne met à jour tous les autres corps. |
| C12-T04 | Déterminisme | Même état initial, mêmes manœuvres et même temps produisent les mêmes positions, segments et faits, indépendamment de l'ordre des lectures. |
| C12-T05 | Trajectoire immuable et datée | Une manœuvre acceptée crée un nouveau segment au temps effectif ; les segments antérieurs restent inchangés. |
| C12-T06 | Corps en mouvement | La position du corps à l'arrivée est évaluée à l'heure d'arrivée, pas reprise de l'heure de départ. |
| C12-T07 | Connaissance séparée de la vérité | Une mise à jour de position vraie sans perception correspondante ne modifie pas la croyance ni la projection envoyée au joueur. |
| C12-T08 | Incertitude explicite | Des données absentes ou trop anciennes ne sont pas présentées comme une position exacte. |
| C12-T09 | Pas de gravitation générale | La fixture nominale ne calcule pas les interactions de chaque corps avec tous les autres ; toute simulation détaillée est limitée aux objets explicitement engagés dans une scène. |

## 12. Questions ouvertes

- **Q1 — Portée des objets mobiles.** Quels corps sont des entités de jeu navigables (planètes, lunes, astéroïdes sélectionnés) et lesquels restent des agrégats de région ?
- **Q2 — Fidélité future.** Le cadre se situe plusieurs générations après les premières colonies. Les éléments orbitaux réels de l'époque actuelle servent-ils seulement de distribution initiale, ou une source/projection adaptée à l'époque du jeu est-elle requise ?
- **Q3 — Modèle de propagation.** Pour les objets sans rencontre active, valide-t-on une orbite à deux corps évaluée directement à la date demandée ? Quelle précision et quelle limite temporelle accepte-t-on ?
- **Q4 — Corrections de trajectoire.** Quelles manœuvres sont accessibles au joueur et comment leurs consommations sont-elles calculées ?
- **Q5 — Densité des rencontres.** Quelle méthode candidate réduit les objets à vérifier près d'un trajet sans parcourir tout le catalogue ? À décider au module de navigation et à mesurer.
- **Q6 — Transfert et bulles.** Comment un vaisseau en transit entre régions garde-t-il une position et une propriété cohérentes pendant qu'aucune région ne le simule activement (`specs/noyau/entites-propriete.md`, J1–J5) ?
- **Q7 — Éphémérides externes.** Miriade est-il utilisé seulement pour préparer les données de référence, ou le serveur de jeu l'interroge-t-il ? Le monde ne doit pas dépendre d'une réponse réseau imprévisible pendant le rejeu.
