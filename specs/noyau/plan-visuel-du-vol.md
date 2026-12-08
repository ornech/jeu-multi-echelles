# Composant : page PLAN visuelle du vol

- **Statut** : validée par JF le 2026-12-07
- **Date** : 2026-12-07
- **Porte visée** : travaux du client Godot sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- **Origine** : choix A de JF du 2026-12-07 : rendre visuellement réel le MVP de navigation sans modifier encore les états du noyau
- **Suppose** : `specs/noyau/mfd-pilote.md`, `specs/noyau/ordre-de-depart.md`, `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/vue-pilote.md`
- **Modifie à validation** : `specs/noyau/mfd-pilote.md`, section 3.2 et la page PLAN de `client/pilot/mfd/plan_page.gd`
- **Source des règles** : aucune règle du monde ajoutée ; affichage client seulement

## 1. Objet

La page PLAN prépare le départ et rend visible le déroulement du vol déjà
calculé par le noyau. Elle ne simule pas un second vol et n'ajoute pas d'état
au monde. Elle transforme les données reçues dans `pilot.flight` en une
timeline lisible, une trajectoire miniature et des indicateurs de temps et de
carburant.

Le serveur reste l'autorité. Le client peut interpoler et calculer des
grandeurs d'affichage, mais ne peut ni modifier la trajectoire, ni confirmer
un état du monde, ni inventer une phase opérationnelle.

La présente brique ne met pas encore en œuvre `HOLD`, `RETREAT` ou `ABORT` :
ces commandes feront l'objet d'une spécification du noyau et du protocole.
La page ne doit pas afficher de faux contrôles pour ces commandes.

## 2. Périmètre

### Inclus

- préparation d'une destination et d'une accélération ;
- affichage de l'ETO du départ, de la bascule et de l'arrivée ;
- timeline visuelle du trajet ;
- phase active déduite du temps affiché et des données du vol ;
- carburant au départ, estimé brûlé et restant estimé ;
- trajectoire nominale, position actuelle et marqueur de bascule ;
- indication visuelle de l'inversion des réacteurs ;
- état d'arrivée, d'amarrage automatique ou de panne sèche ;
- animation client du marqueur du vaisseau et de la poussée.

### Exclus

- nouveaux faits ou nouvelles intentions ;
- planification de plusieurs burns indépendants ;
- autorisation de station, file d'attente et contrôle d'approche ;
- états persistants `HOLD`, `RETREAT`, `ABORT` ;
- modification de `pilot`, du schéma de protocole ou du calcul du noyau ;
- simulation de gravité, de collision ou de docking progressif.

## 3. Données autorisées

La page utilise uniquement :

- `sky` pour les corps et leurs positions d'affichage ;
- `pilot` pour l'heure, la position et la vitesse du vaisseau ;
- `pilot.flight` pour :
  - `from`, `to` ;
  - `departure_ms` ;
  - `switch_at_ms` ;
  - `arrival_ms` ;
  - `end_ms` ;
  - `runs_dry` ;
  - `arrival_x_m`, `arrival_y_m` ;
  - les valeurs de masse et de carburant déjà transmises par le bloc
    `vessel` lorsque présentes ;
- les réglages de présentation de `client/data/pilote.json` ;
- les textes de `client/locale/fr.po`.

Les valeurs calculées uniquement pour l'affichage portent le préfixe visuel
« ≈ » lorsqu'elles ne sont pas directement reçues du serveur.

## 4. Présentation de PLAN

L'écran carré de 600 unités conserve la charte du MFD existant.

### En-tête

L'en-tête conserve le nom du vaisseau et l'heure du monde. Sous l'en-tête :

- destination ;
- état visuel courant ;
- message « aucun plan de vol » lorsqu'aucun vol n'est programmé.

### Timeline

La timeline montre, dans l'ordre :

```text
DÉPART → ACCÉLÉRATION → INVERSION → FREINAGE → ARRIVÉE → AMARRAGE
```

Les éléments qui correspondent à un instant reçu affichent leur ETO. Un
élément passé est marqué comme terminé, l'élément courant est mis en évidence
et les éléments futurs restent atténués.

`INVERSION` est un événement ponctuel au `switch_at_ms`, et non un état
durable : aucune durée fictive ne doit lui être attribuée. Le texte et le
symbole indiquent l'inversion des réacteurs, jamais un retournement du
vaisseau (`docs/decisions/2026-12-04-inversion-des-reacteurs.md`).

`AMARRAGE` est une conséquence de l'arrivée dans le modèle actuel. Il est
affiché comme jalon terminé lorsque le temps atteint `arrival_ms`; la page ne
prétend pas montrer une procédure de capture détaillée.

Si `runs_dry` est vrai, le dernier jalon devient `PANNE SÈCHE` et
`AMARRAGE` n'est pas marqué comme réussi.

### Bloc de vol

Pour le vol choisi, PLAN affiche :

- ETO départ ;
- ETO inversion ;
- ETO arrivée ;
- durée totale ;
- temps restant jusqu'au prochain jalon ;
- carburant au départ ;
- carburant estimé brûlé ;
- carburant estimé à l'arrivée ;
- statut de la marge : positive, nulle ou panne sèche prévue.

Les nombres reçus du serveur sont affichés tels quels après formatage. Les
estimations de carburant reprennent le calcul de présentation déjà admis par
`ordre-de-depart.md`, section 3.4, et ne déclenchent aucune conséquence.

### Vue trajectoire

La vue miniature reprend le calcul de trajectoire de `nav_page.gd` :

- origine ;
- destination ;
- portion parcourue ;
- portion restant à parcourir ;
- position actuelle ;
- marqueur d'inversion ;
- flèche de poussée ;
- flèche de vitesse.

La destination reste visible pendant tout le vol. Le vaisseau ne pivote pas à
la bascule ; seul le sens de poussée affiché change.

## 5. Phases d'affichage

La phase est une fonction pure des données déjà reçues :

| Condition | Phase affichée |
|---|---|
| aucun `flight` et départ non demandé | `READY` |
| aucun `flight` après un ordre accepté, avant le prochain message de vol | `DEPARTING` si la réponse le signale, sinon état précédent |
| temps < `switch_at_ms` | `ACCELERATING` |
| temps autour de `switch_at_ms` | `INVERSION` comme événement visuel |
| `switch_at_ms` ≤ temps < `arrival_ms` | `BRAKING` |
| temps ≥ `arrival_ms` et `runs_dry` faux | `DOCKED` |
| temps ≥ `end_ms` et `runs_dry` vrai | `FUEL_EXHAUSTED` |

Le client ne crée pas de phase `CRUISING`, `HOLDING`, `APPROACHING` ou
`ABORTING` tant que le serveur ne les expose pas. La propulsion continue du
modèle actuel ne comporte pas de croisière sans poussée : la timeline montre
donc l'accélération puis le freinage.

## 6. Réalité visuelle

Pendant un vol :

- le marqueur du vaisseau avance sur la trajectoire ;
- la portion parcourue et la portion restante changent progressivement ;
- l'indicateur de poussée change de direction à la bascule ;
- l'indicateur de carburant diminue selon la valeur reçue et le calcul
  d'affichage ;
- le jalon courant pulse lentement ;
- le jalon d'inversion produit un bref changement visuel, sans ajouter de
  durée au vol ;
- à l'arrivée, l'animation s'arrête sur le point d'arrivée et le statut passe
  à `DOCKED` ou `FUEL_EXHAUSTED`.

L'animation ne doit jamais avancer le monde ni remplacer un message `pilot`.
Lorsqu'un nouveau message arrive, l'affichage est recalé sur celui-ci.
Lorsque le flux s'arrête, le dernier état reste affiché avec l'indication
existante `client.feed_ended`.

## 7. Touches

Les touches existantes restent :

- `RECH.` ;
- `DEST ▲` et `DEST ▼` ;
- `ACC −` et `ACC +` ;
- `DÉPART`.

La page ne crée pas encore de touches `HOLD`, `RETREAT` ou `ABORT`. Elles
seront ajoutées seulement lorsque leurs intentions et leurs projections
auront été spécifiées et validées.

## 8. Invariants

- **PV-I1.** PLAN n'affiche aucune grandeur de vol absente de `pilot`, `sky` ou
  d'un calcul d'affichage explicitement défini ici.
- **PV-I2.** La trajectoire affichée est celle que `nav_page.gd` reconstruit
  depuis les données reçues ; PLAN ne possède pas de calcul de trajectoire
  concurrent.
- **PV-I3.** L'animation ne modifie ni le monde, ni `pilot`, ni le FactLog.
- **PV-I4.** La bascule est affichée comme inversion des réacteurs ; aucun
  retournement graphique du vaisseau n'est effectué.
- **PV-I5.** PLAN n'affiche pas d'état de commande que le serveur n'expose pas.
- **PV-I6.** Aucun nom d'astre, de station, de classe ou de phase affichable
  n'est écrit dans le script ; les textes viennent du catalogue de traduction.
- **PV-I7.** Hors vol, la page conserve le comportement actuel de recherche,
  d'estimation et de départ.

## 9. Critères d'acceptation

| Id | Exigence | Test |
|---|---|---|
| PV-T01 | PV-I1 | Avec un message `pilot` en vol, PLAN affiche les ETO, la destination et les carburants disponibles dans les données reçues. |
| PV-T02 | Timeline | La timeline affiche les jalons dans l'ordre et marque le jalon courant selon l'heure affichée. |
| PV-T03 | PV-I4 | À `switch_at_ms`, le marqueur de poussée change de sens sans rotation du vaisseau et sans modification de la durée du vol. |
| PV-T04 | PV-I2 | La position et la trajectoire du marqueur PLAN concordent avec celles de NAV pour les mêmes messages. |
| PV-T05 | PV-I3 | Une animation complète de PLAN ne produit aucune intention, requête ou modification du message reçu. |
| PV-T06 | Panne | Un vol à sec affiche `FUEL_EXHAUSTED`, n'affiche pas un amarrage réussi et allume l'état d'alerte prévu. |
| PV-T07 | Arrivée | Un vol arrivé affiche `DOCKED` et arrête le marqueur au point d'arrivée. |
| PV-T08 | PV-I5 | PLAN ne propose aucune touche `HOLD`, `RETREAT` ou `ABORT` et n'affiche aucun de ces états comme état confirmé. |
| PV-T09 | PV-I7 | Hors vol, la recherche, la sélection de destination, le choix d'accélération et l'estimation actuels restent inchangés. |
| PV-T10 | PV-I6 | Les scripts et tests ne contiennent aucun nom de donnée du monde ni chaîne affichable non traduite. |

## 10. Étape suivante

Après validation de cette spécification :

1. adapter `client/pilot/mfd/plan_page.gd` ;
2. compléter les messages de `client/locale/fr.po` ;
3. ajouter les tests de dessin et de transition dans `client/tests/` ;
4. lancer la vérification Godot et `python3 tools/check_docs.py`.

Les commandes `HOLD`, `RETREAT` et `ABORT` feront l'objet d'une spécification
ultérieure séparée, avec états du noyau, intentions, projections et tests
Gherkin.
