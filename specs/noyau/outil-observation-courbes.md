# Composant : outil d'observation (version 2, courbes du marché)

- Statut : validée par JF le 2026-11-27 (questions fermées : durée en semaines, courbes de prix et de stock, dessin et tableau, faits du temps dans une section repliée ; refus sans page)
- Date : 2026-11-27
- Porte visée : G2
- Complète : `specs/noyau/outil-observation.md`, dont tout ce qui n'est pas repris ici reste en vigueur
- Suppose : `specs/noyau/marche-au-lancement.md`

## 1. Objet

L'outil d'observation fait avancer le temps du monde jusqu'à une durée demandée et montre, pour chaque ligne de marché, l'évolution du prix et du stock.

Hors périmètre : autres grandeurs (production, demande, consommation, demande non servie), fichier de valeurs séparé, changement de production en cours de route, phrases pour les faits du marché, lots Monte-Carlo, interaction dans la page.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) |
| --- | --- | --- |
| A7 (en partie : simulation sans interface ; ni accélération ni lot) | `docs/architecture.md` §12 | — |
| A12 | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

### 3.1 Durée

Nouvelle option, facultative : `--weeks <n>`, nombre entier de semaines du monde (604 800 000 ms), positif ou nul.

Les intentions sont jouées d'abord, puis le temps avance jusqu'à la fin de la durée. Une intention dont le tick dépasse cette fin fait refuser la liste entière (`observer.error.intent_after_end`, rang de l'intention) : aucune page. Une durée dont le nombre de ticks dépasse la capacité d'un entier est refusée (`observer.error.duration`).

Sans l'option, le temps n'avance pas au-delà des intentions, comme en version 1.

Un échec de règle ou un refus du marché pendant l'avance arrête l'outil avec un message (`observer.error.time_advance`, nombre d'échecs et de refus) : aucune page.

### 3.2 Page

L'ordre devient : résumé, **courbes**, monde initial, chronologie des intentions, **faits du temps qui passe**.

**Courbes.** Un bloc par ligne de marché, par station puis par bien : nom du bien, station, deux dessins (prix, stock) intégrés à la page, et un tableau replié des mêmes valeurs. Les unités sont écrites : kilogrammes pour le stock, millièmes de crédit par kilogramme pour le prix.

- Un point au départ de la ligne, puis un point à chaque tick où un fait modifie son stock ou son prix, après le dernier fait de ce tick.
- Tableau : semaine (semaines entières écoulées), tick, prix, stock.
- Dessin : temps en abscisse, valeur en ordonnée à partir de zéro ; la plus grande valeur, la première et la dernière semaine sont écrites.
- Sans ligne de marché, la section est annoncée vide.

**Chronologie des intentions.** L'élément d'une intention acceptée ne contient que le fait que l'intention a produit.

**Faits du temps qui passe.** Tous les faits postérieurs à la genèse qu'aucune intention n'a produits, dans l'ordre du FactLog, dans un seul bloc replié. Sans tel fait, la section est absente.

### 3.3 Précisions apportées par le code (2026-11-27)

- « Un fait modifie son stock ou son prix » s'entend de tout fait de flux ou de prix de la ligne, même à valeur égale : le textile, presque stable, a un point par échéance.
- Les unités écrites suivent l'unité du bien déclarée en données.
- Sans l'option, un échec survenu sur une échéance atteinte par une intention arrête aussi l'outil.
- Chaque dessin porte un trait au niveau zéro.

## 4. Invariants

Ceux de la version 1, `OBS-I2` se lisant : chaque fait figure une fois, dans le monde initial, la chronologie ou les faits du temps ; dans chacun de ces ensembles, l'ordre est celui du FactLog.

- `OBS-I7` Les courbes se déduisent du seul FactLog.
- `OBS-I8` Les dessins ne se calculent qu'en entiers.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `OBS-T10` | §3.2 | Sur 52 semaines, chaque bien a 53 points ; le dernier prix du textile est 15 007 et celui du sucre 20 977 (démographie comprise, JF, 2026-11-27). | exemple |
| `OBS-T11` | OBS-I2 | Avec une intention après une échéance, chaque fait figure une fois, l'élément de l'intention n'a que son fait, les autres sont dans le bloc du temps, dans l'ordre. | propriété |
| `OBS-T12` | §3.1 | Intention après la fin et durée trop grande : refus traduit, aucune page. | négatif |
| `OBS-T13` | §3.1 | Sans l'option, aucune échéance au-delà des intentions : chaque ligne n'a que son point de départ. | exemple |
| `OBS-T14` | OBS-I3, I5, I7, I8 | Deux pages sur 52 semaines sont identiques, sans script ni adresse externe, avec deux dessins par ligne dont les coordonnées sont entières. | propriété |
| `OBS-T15` | A12 | Sur 52 semaines, tout texte de la page vient du catalogue, d'une donnée ou d'un identifiant, textes des dessins compris. | propriété |
| `OBS-T16` | §3.1 | Une ligne dont le stock dépasse la capacité d'un entier à la première échéance arrête l'outil : message traduit, aucune page. | négatif |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| durée nulle | aucune avance |
| monde sans ligne de marché | section des courbes annoncée vide |
| valeur toujours nulle | trait à zéro |
| un seul point | dessiné comme un point |

## 7. Choix techniques (tranchés par Claude, signalés)

- Dessins en SVG intégré, sans bibliothèque.
- Une semaine est convertie en ticks avec la durée de tick qu'emploie le marché (question ouverte de `specs/noyau/marche-au-lancement.md`).
- Termes à ajouter au glossaire avant le code : courbe (`curve`), durée observée (`horizon`).

## 8. Questions ouvertes

Aucune question ouverte.

## 9. Sources

Aucune : l'outil ne porte ni règle de jeu ni technique à justifier.
