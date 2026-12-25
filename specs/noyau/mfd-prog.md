# Composant du noyau : page PROG, progression du trajet

- Statut : validée par JF le 2026-12-18 (choix des quatre éléments ; détail délégué ; clairance reportée et Logbook du trajet retenu le 2026-12-18)
- Date : 2026-12-18
- Code : client : `client/pilot/mfd/prog_page.gd`, `client/deck/aboard_view.gd` (accesseur de l'équipage à bord)
- Suppose : `specs/noyau/mfd-pilote.md`, `specs/noyau/mfd-nav.md`, `specs/noyau/saut-et-emergence.md`, `specs/noyau/profils-de-trajet.md`, `specs/noyau/mfd-cargo.md`
- Source des règles : réponses de JF du 2026-12-17 (« les pages NAV et PROG n'indiquent rien de pertinent »), éléments choisis parmi les propositions

## 1. Objet

La page PROG répétait les heures de PLAN et restait vide hors du vol. Elle doit dire au pilote où il en est du trajet et ce qui manque avant de partir :

1. les **étapes du trajet**, avec leur heure et leur état ;
2. la **liste avant départ**, cochée automatiquement, qui avertit sans bloquer ;
3. le **bilan de carburant** prévu et réel, et la réserve de saut ;
4. le Logbook du trajet (section 6, en attente).

Tout est calculé par le client à partir du message pilote, du ciel et de la vue de bord ; rien n'a de conséquence sur le monde. PROG ne programme rien : la route se choisit sur PLAN.

## 2. Périmètre

Inclus : étapes, liste avant départ (sans clairance), bilan. Exclus : la clairance de départ et le Logbook du trajet (section 6), les points de route choisis par le joueur (spécification du noyau à venir).

## 3. Règles

### 3.1 Situation affichée

La page suit l'ordre de priorité de NAV :

- en saut : étapes du saut et bilan de la réserve ;
- en vol (dégagement compris) : étapes du vol et bilan ;
- sinon (à quai ou en attente) : liste avant départ pour la station choisie sur PLAN.

### 3.2 Étapes du trajet

Chaque étape porte son nom, son heure de jeu et son état : passée (●), en cours (▶), à venir (∘). L'étape en cours est la dernière dont l'heure est passée ; le temps restant jusqu'à l'étape suivante est affiché à côté d'elle.

- Vol ordinaire : départ, inversion, arrivée.
- Dégagement : départ, inversion, fin du dégagement, puis « saut » sans heure (il dépend du pilote).
- Saut : début du saut, émergence.
- Panne sèche (vol qui `runs_dry`) : l'étape « fin de poussée » remplace l'arrivée à l'heure `end_ms`, en ambre.

### 3.3 Liste avant départ

Elle porte sur la station choisie sur PLAN. Sans station choisie, la page invite à en choisir une sur PLAN. Chaque ligne est cochée (✓, vert) ou signalée (!, ambre) ; rien n'est bloqué, l'ordre de départ reste au pilote. En tête, « PRÊT » ou le nombre d'avertissements.

1. **Carburant**. Station atteinte par un vol : l'estimation de PLAN au profil choisi (`trip`, `profils-de-trajet.md` 4.2) ne tombe pas en panne sèche. Station atteinte par un saut : le carburant suffit au dégagement à la distance choisie sur PLAN, s'il y a dégagement (vaisseau à quai) ; sinon la ligne est cochée.
2. **Réserve de saut** (saut seulement). Cochée si la réserve couvre la distance multipliée par la surcharge choisie ; sinon « à recharger », ou « insuffisante » si la capacité elle-même ne la couvre pas (`saut-et-emergence.md`, règles 3 et 4).
3. **Équipage à bord**. Les membres d'équipage en vie connus de la vue de bord, comptés à bord quand leur pièce appartient au plan du vaisseau. Cochée si tous sont à bord ; sinon « n / m à bord ». Sans vue de bord, la ligne dit que l'équipage est inconnu, en gris.
4. **Cargaison arrimée**. Cochée si chaque conteneur de la soute est verrouillé dans son emplacement (`mfd-cargo.md`) ; sinon le nombre de conteneurs non arrimés. Soute vide : cochée. Sans vue de bord : inconnue, en gris.

Une ligne inconnue n'est ni cochée ni comptée dans les avertissements.

### 3.4 Bilan

En vol, deux colonnes :

- **Carburant** : au départ, prévu maintenant, réel, écart (réel moins prévu, signé), à l'arrivée prévu. La poussée et le débit étant constants pendant la poussée, le carburant prévu à l'heure t vaut `départ − (départ − fin) × part`, où `part` est la fraction écoulée entre `departure_ms` et `end_ms`, bornée à [0 ; 1].
- **Réserve de saut** : charge actuelle en pour cent et distance couverte en ua.

En saut, seule la colonne de la réserve est affichée.

## 4. Intentions et faits

Aucun.

## 5. Tests

- PG-1 (client) : en vol avant la bascule, le départ est l'étape en cours (▶), l'inversion et l'arrivée sont à venir (∘), chacune avec son heure ; le temps restant jusqu'à l'inversion est affiché.
- PG-2 (client) : un dégagement montre l'étape « fin du dégagement » puis « saut » sans heure ; un saut montre le début et l'émergence.
- PG-3 (client) : à quai avec une station choisie atteinte par un vol, équipage tout à bord et soute arrimée, la liste affiche « PRÊT » ; avec un membre hors du vaisseau et un conteneur non verrouillé, elle affiche « 1 / 2 à bord », « 1 non arrimé » et deux avertissements.
- PG-4 (client) : pour un saut dont la distance × surcharge dépasse la réserve mais pas la capacité, la ligne de réserve dit « à recharger » ; au-delà de la capacité, « insuffisante ».
- PG-5 (client) : à mi-poussée d'un vol de 20 000 kg à 12 000 kg, le carburant prévu est 16 000 kg ; avec 15 900 kg réels, l'écart affiché est −100 kg.

## 6. Suites tranchées par JF (2026-12-18)

- **Clairance de départ** : reportée. Elle viendra avec le contrôle des stations ; d'ici là, la liste n'a pas de ligne de clairance.
- **Logbook du trajet** : retenu. Le robot consigne le départ, le saut, l'émergence et l'arrivée ; la règle relève d'une spécification du noyau distincte, et PROG les affichera ensuite depuis le Logbook.
