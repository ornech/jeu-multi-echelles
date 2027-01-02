# Composant : avance du monde par le serveur

- Statut : validée par JF le 2026-12-04 (« valider », tranches de 60 ticks, arrêt du serveur sur une erreur de l’avance)
- Date : 2026-12-04
- Porte visée : G3
- Origine : `docs/feuille-de-route.md`, étape « le monde vivant, vu par le joueur », brique 1 ; `docs/decisions/2026-12-03-perception-et-radar.md` (acceptée, PR1 : le temps du monde s'arrête avec le serveur)
- Suppose : `specs/noyau/serveur-sur-le-monde-de-depart.md` (validée), `specs/noyau/temps-logique-et-ticks.md`, `specs/noyau/marche-de-station.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/ravitaillement-du-monde-de-depart.md` (validée)

## 1. Objet

Faire vivre le monde quand aucun joueur n'agit. Aujourd'hui, le serveur n'appelle jamais `Kernel::advance_to` : les échéances (marchés, vols, ravitaillement, secours) ne sont traitées qu'au passage d'une intention. Le cargo de Kourou ne part donc que si quelqu'un agit. Avec ce composant, une tâche du serveur fait avancer le monde au rythme de l'horloge, tick de région après tick de région.

Hors périmètre : la perception et l'envoi aux clients (briques 2 à 4) ; la persistance du FactLog du monde de départ ; plusieurs régions.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| Le monde vit sans les joueurs | `CLAUDE.md`, « Contexte » ; `docs/architecture.md`, temps du monde | `2026-12-03-perception-et-radar.md` (PR1) |
| Noyau déterministe, horloge lue hors du noyau | `CLAUDE.md`, règles non négociables | `valeur-de-k` (k et durée du tick de région sont des données) |

## 3. Fonctionnement

### 3.1 Tick courant

Le tick courant est celui que donne déjà le serveur pour une intention : l'horloge monotone du serveur, convertie par k puis divisée par la durée du tick de région (`WorldTime::tick_at`). Les deux valeurs viennent des données (`temps.json`) ; depuis la décision du 30 décembre 2026, k = 1 et un tick de région dure 60 000 ms réels et simulés.

### 3.2 Tâche d'avance

Une seule tâche par serveur, lancée après le chargement du monde et avant l'écoute :

1. elle se réveille à la prochaine frontière du tick de région ou à une échéance physique précise, et se réveille aussi lorsqu'une commande modifie cette échéance ;
2. elle lit le tick courant ;
3. s'il dépasse le dernier tick atteint, elle prend le verrou unique du monde, appelle `advance_to` jusqu'au tick courant, au plus jusqu'à la fin d'une **tranche de rattrapage**, puis rend le verrou ;
4. si le tick courant n'est pas atteint, elle recommence au point 3 sans attendre le réveil suivant.

La tranche de rattrapage compte 60 ticks de région. C'est un paramètre technique du serveur, pas une valeur du monde : il borne la durée pendant laquelle une session attend le verrou. Entre deux tranches, une intention ou une requête peut passer.

L'horloge est lue par le serveur, jamais par le noyau : le noyau reçoit des ticks.

### 3.3 Intentions et requêtes

- Une intention est déjà précédée, dans le noyau, du traitement des échéances de son tick (`submit_intent` appelle la même avance). Rien ne change : l'intention et la tâche passent par le même verrou, dans l'ordre où elles le prennent.
- Une intention dont le tick est antérieur au dernier tick atteint par la tâche reçoit le tick atteint. Elle n'est jamais refusée pour un retour en arrière du temps, qui ne vient que de l'ordre d'arrivée au verrou.
- Si une intention acceptée avance le noyau au-delà de la tranche de rattrapage courante, le serveur publie ce tick atteint sous le même verrou avant la tranche suivante. Celle-ci ne peut pas demander un tick antérieur aux faits déjà enregistrés.
- Une requête (position, Logbook, vaisseau) lit l'état au dernier tick atteint, sans avancer le monde.

### 3.4 Échecs signalés par l'avance

`advance_to` rend les échecs survenus sur les échéances (`Reactions` : erreurs d'évaluation, refus de marché). La tâche les écrit dans le log `world` du serveur, au niveau `info`, avec leur code stable et leur tick, sans texte affichable (A12). Un échec n'arrête ni la tâche ni le serveur : le noyau a déjà décidé de ses conséquences.

Une erreur de l'avance elle-même (FactLog refusant l'écriture) arrête le serveur, avec son motif sur la sortie d'erreur : un monde qui ne peut plus avancer ne doit pas continuer à servir des sessions comme s'il vivait.

### 3.5 Arrêt et redémarrage (PR1)

Le temps du monde s'arrête avec le serveur. Tant que le FactLog du monde de départ n'est pas persisté, un redémarrage réimporte l'état zéro et repart du tick 0 : c'est le comportement actuel, conforme à PR1.

Le FactLog persistant conserve les faits et le dernier tick atteint. Un arrêt propre conserve aussi l'instant simulé sous la minute ; une ancienne sauvegarde ou une interruption sans arrêt propre reprend au tick enregistré. Le temps ne progresse pas pendant l'arrêt du serveur.

### 3.6 Cadences indépendantes après le passage au temps réel

- Les commandes reçues sont traitées immédiatement sous le verrou du monde, sans attendre le réveil du tick métier.
- La trajectoire physique est projetée à l'instant simulé courant, entre les ticks métier, sans modifier le FactLog.
- Les vues réseau sont publiées au plus tard toutes les 2,5 secondes réelles, ainsi qu'aux changements de tick ; cette cadence ne lance aucun traitement économique.
- Les événements métier et leurs échéances conservent le tick de région de 60 secondes. L'affichage Godot garde sa cadence de rendu propre.
- La fin d'un vol, l'amarrage, la fin d'une transition de navigation et l'émergence sont déclenchés à leur échéance physique en millisecondes simulées. Le fait porte `event_ms` et le premier tick qui atteint cet instant (arrondi supérieur, JF, 2027-01-02) : rien ne réagit à l'événement avant qu'il ait eu lieu ; si un point de contrôle a fermé ce tick, il prend le suivant. Une commande reçue ensuite dans la même minute prend ce tick : ses traitements économiques sont alors exécutés jusqu'à 60 s en avance, sans qu'aucun événement de vol à venir soit inscrit ; les événements économiques restent soumis au tick de 60 s. Une reprise ne réémet pas une transition déjà inscrite dans le FactLog.

## 4. Invariants

- **AV-I1.** Le monde avance sans intention : à tout instant où la tâche a rendu le verrou, le dernier tick atteint est le tick courant ou en retard d'au plus une tranche en cours de rattrapage.
- **AV-I2.** Avancer jusqu'au tick T d'un seul saut ou par sauts quelconques donne le même FactLog et le même état.
- **AV-I3.** Le noyau ne lit aucune horloge ; le serveur lit l'horloge injectée (`Clock`), jamais l'heure système directement.
- **AV-I4.** Le verrou du monde n'est jamais tenu plus d'une tranche de rattrapage par la tâche.
- **AV-I5.** La présence ou l'absence de joueurs ne change pas les faits du monde jusqu'au tick T, hors faits de leurs propres intentions.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| AV-T01 | AV-I2 | Sur le monde de départ, avancer de 0 au tick de la fin des chargements du cargo de Kourou d'un seul saut, tick par tick, ou par sauts tirés au hasard à compteur sur 5 racines donne le même FactLog. | métamorphique |
| AV-T02 | AV-I1 | Avec une horloge factice placée au-delà de la première échéance et de la fin des chargements, un pas de la tâche, sans aucune intention, fait partir le cargo de Kourou : il n'est plus à quai. | propriété |
| AV-T03 | AV-I4 | Avec une horloge factice placée à 200 ticks, le premier pas de la tâche atteint 60 ticks ; il faut quatre pas pour atteindre 200, et le verrou est libre entre deux pas. | propriété |
| AV-T04 | AV-I1 | Si l'horloge n'a pas changé de tick, un pas de la tâche n'écrit aucun fait. | négatif |
| AV-T05 | 3.3 | Après une avance jusqu'au tick 10, une intention lue au tick 8 est traitée au tick 10, sans refus de retour en arrière. | propriété |
| AV-T06 | 3.4 | Un échec signalé par l'avance est écrit dans le log `world` avec son code et son tick, et la tâche continue. | propriété |
| AV-T07 | AV-I5 | Deux serveurs sur le même monde et la même horloge factice, l'un avec une session ouverte qui ne fait que des requêtes, l'autre sans session, ont les mêmes faits au tick T, hors présence du joueur (`survie-du-personnage.md`). | métamorphique |
| AV-T08 | AV-I3 | Aucun fichier du serveur hors `clock.rs` n'appelle `Instant::now` ni `SystemTime`. | négatif |

Les tests passent par une fonction « un pas de la tâche », appelée directement avec l'horloge factice ; la boucle de réveil n'en est que la répétition.

## 6. Cas limites

- Horloge au-delà du temps du monde représentable : `tick_at` sature à `u64::MAX`. La tâche refuse alors d'avancer et arrête le serveur avec le motif `world.time_overflow`, plutôt que de rattraper sans fin.
- Arrêt pendant un rattrapage : rien n'est à sauvegarder (3.5).
- Monde sans aucune échéance : la tâche avance sans écrire de fait (AV-T04 couvre le cas où le tick ne change pas ; ici le tick change mais rien n'est dû).

## 7. Questions ouvertes

- **Q1** (persistance, ne bloque pas ce composant) : au redémarrage avec FactLog conservé, le monde reprend au dernier fait écrit, ou au dernier tick atteint par la tâche (qui peut être plus tardif, sans fait) ? Proposition : enregistrer le tick atteint à l'arrêt propre seulement, et sinon reprendre au dernier fait.

## 8. Sources

Composant technique : aucune source de règle de jeu.
