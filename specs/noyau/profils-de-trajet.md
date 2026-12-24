# Composant : profils de trajet, Δv et marge de retour

- Statut : **proposée**, à valider par JF
- Date : 2026-12-17
- Porte visée : aucune en propre ; dérogation de phase à ajouter dans `docs/feuille-de-route.md` (« Portée des vaisseaux »)
- Origine : JF juge les paramètres de vol « à revoir totalement » et retient le 2026-12-17 quatre propositions : profils de trajet (4), Δv et masse (3), le g se paie en corps (1), la poussée se voit (2). Ce document couvre 4 et 3 ; 1 et 2 auront chacun leur spécification.
- Cadre : `specs/noyau/vol-et-carburant.md` (sections 3.4 et 3.5), `specs/noyau/trajectoire-a-bascule-libre.md`, `specs/noyau/pilotage-auto-manuel.md`, `specs/noyau/mfd-pilote.md`, `docs/decisions/2026-12-17-roles-client-et-moteur.md`
- Source des règles : `aucune` ; la physique (trajet à bascule, loi de consommation du noyau) découle des spécifications citées. Statut des choix nouveaux : DÉCISION DE CONCEPTION, provisoire

## 1. Objet

Aujourd'hui, la page PLAN fait choisir une accélération dans une liste de valeurs en mm/s². Le carburant est affiché en tonnes. Le joueur ne voit ni ce que coûte son choix, ni s'il pourra rentrer. Il remplit un champ ; il ne prend pas de décision.

Ce composant remplace ce choix par trois **profils de trajet** dont le coût est annoncé avant l'engagement, et exprime la réserve du vaisseau en **Δv** (changement de vitesse encore possible, en km/s).

Exemple : Polo, à quai sur Phobos, soute pleine, vise Deimos. La page PLAN montre :

| Profil | Durée | Carburant brûlé | Δv restant à l'arrivée | Retour |
| --- | ---: | ---: | ---: | --- |
| Économe | 2 h 01 | 0,8 t | 1 240 km/s | possible |
| Standard | 1 h 25 | 1,1 t | 1 210 km/s | possible |
| Pressé | 1 h 00 | 1,6 t | 1 170 km/s | possible |

Les chiffres de l'exemple sont illustratifs, pas des valeurs du monde.

Hors périmètre : effet de l'accélération sur l'équipage (proposition 1) ; signature et détection de la poussée (proposition 2) ; phase de roue libre (voir section 6) ; sauts, déjà décrits par `specs/noyau/saut-et-emergence.md`.

## 2. Principes

1. **L'ordinateur de bord estime, le noyau tranche.** La durée, le carburant brûlé et la faisabilité du retour sont estimés par le client, en local, avec les grandeurs de la projection pilote et la loi de consommation du noyau (choix de JF, 2026-12-17). L'estimation est un affichage : au départ, le noyau calcule le trajet réel et c'est lui qui fait foi.
2. **Le Δv est un affichage.** Le client le calcule à partir de grandeurs que le noyau projette ; il n'entre dans aucune règle.
3. **Un profil est un préréglage de l'ordinateur de bord**, pas une règle du monde : il choisit une accélération parmi celles que le vaisseau permet. L'ordre envoyé au noyau reste l'ordre de départ existant, avec une accélération.
4. **La masse n'intervient pas.** Consigne de JF du 2026-12-11 (`docs/decisions/2026-12-11-masse-sans-effet.md`) : la cargaison ne change ni le plafond, ni la consommation. Le volet « masse » de la proposition 3 est donc écarté ; seul le Δv est affiché.

## 3. Profils

### 3.1 Définition

Un profil est défini dans `client/data/pilote.json`, liste `trip_profiles`, par :

- une clé de libellé (`client.mfd.profile.<clé>`) ;
- une part de l'accélération maximale permise au vaisseau, en pour mille.

| Clé | Part de l'accélération maximale | Statut |
| --- | ---: | --- |
| `thrifty` (Économe) | 250 ‰ | DÉCISION DE CONCEPTION, provisoire |
| `standard` (Standard) | 500 ‰ | DÉCISION DE CONCEPTION, provisoire |
| `hurried` (Pressé) | 1 000 ‰ | DÉCISION DE CONCEPTION, provisoire |

L'accélération du profil vaut *a_max* × part / 1 000, arrondie vers le bas au mm/s², où *a_max* est le `max_acceleration` de la projection pilote (plafond de la classe, borné par la limite de vol). Si le résultat est nul, le profil est grisé.

Avec une poussée constante, la durée varie comme 1/√*a* et le Δv dépensé comme √*a* : diviser l'accélération par quatre double la durée et divise par deux le carburant d'un trajet sans panne sèche. Les trois profils couvrent donc un vrai arbitrage, sans phase de roue libre.

### 3.2 Page PLAN

- Les touches latérales qui faisaient défiler la liste des accélérations font défiler les trois profils.
- Pour la station choisie, la page affiche le tableau de la section 1, une ligne par profil, le profil choisi en surbrillance.
- DÉPART envoie l'ordre de départ avec l'accélération du profil choisi.
- Le profil choisi par défaut est `standard`.
- Une ligne dont l'estimation annonce une panne sèche affiche « panne sèche » en rouge à la place du Δv ; DÉPART reste possible (le joueur peut vouloir partir quand même, la règle de `vol-et-carburant.md` s'applique).
- Le retour impossible s'affiche en orange ; il n'empêche pas le départ.

La liste `accelerations_mm_s2` de `pilote.json` n'est plus utilisée par la page PLAN. En mode MANUEL (`pilotage-auto-manuel.md`), la manette des gaz garde la commande libre de la poussée.

## 4. Estimation par l'ordinateur de bord

### 4.1 Grandeurs

Le client utilise ce que la projection pilote donne déjà : distance à la station choisie, `fuel`, `fuel_flow` (débit à plein régime) et `max_acceleration` (plafond). Aucune requête nouvelle au noyau.

### 4.2 Calcul

Pour chaque profil d'accélération *a* et une distance *L* :

- durée = 2 √(*L* / *a*) (`trajectoire-a-bascule-libre.md`) ;
- carburant brûlé = débit × min(*a* / plafond, 1) × durée (`vol-et-carburant.md`, 3.5) ;
- panne sèche si le carburant brûlé dépasse le carburant à bord ;
- retour possible si le carburant d'un second trajet identique (même distance, même accélération) ne dépasse pas le carburant restant à l'arrivée.

L'estimation suppose la même cargaison au retour, sans ravitaillement ni attente à quai, et une distance en ligne droite au moment du calcul.

### 4.3 Moment du calcul

Le client recalcule à chaque rafraîchissement de la page PLAN : le calcul est local et peu coûteux.

## 5. Δv à bord

### 5.1 Formule

La consommation du noyau ne dépend que du débit et de la part de poussée utilisée (`vol-et-carburant.md`, 3.5) : à plein régime, le vaisseau brûle `fuel_flow` par seconde et gagne `max_acceleration` par seconde de vitesse. Le Δv cohérent avec cette loi est donc :

    Δv = carburant × plafond / débit

L'équation de Tsiolkovski supposerait une masse, que le jeu exclut (principe 4). Aucun champ nouveau dans la projection pilote. Statut : DÉCISION DE CONCEPTION, provisoire.

### 5.2 Affichage

- **Page PROP** : le bloc BILAN remplace « Autonomie » par le Δv restant, en km/s.
- **Page PLAN** : colonne « Δv restant » à l'arrivée, calculée avec le carburant restant de l'estimation ; elle est précédée de la vitesse maximale du trajet, atteinte à la bascule (2026-12-24 : le Δv, plus petit pour le profil pressé, se lisait comme une vitesse).

Le calcul est en virgule flottante dans le client : c'est de l'affichage (principe 2). Le noyau n'en dépend pas.

## 6. Simplifications provisoires

| Simplification | Phénomène qui la remplacera |
| --- | --- |
| Pas de phase de roue libre : un profil ne change que l'accélération. | Profil avec poussée, roue libre, freinage ; demande de changer `docs/decisions/2026-11-28-trajectoire-a-bascule-libre.md` par `/changer-decision`. |
| Le retour estimé suppose la même cargaison, sans ravitaillement. | Planification d'un aller-retour avec livraison et plein prévus. |
| Les trois parts (250, 500, 1 000 ‰) sont des préréglages sans source. | Préréglages ajustés après essai ; colonnes « équipage » (proposition 1) et « signature » (proposition 2) quand leurs composants existent. |
| Gravité ignorée dans l'estimation, comme dans le trajet. | Celle de `trajectoire-a-bascule-libre.md` quand elle sera levée. |
| Estimation locale en ligne droite, sur la distance du moment ; le noyau tranche au départ. | Estimation du trajet réel avec le mouvement des astres. |
| Δv linéaire (carburant × plafond / débit), fidèle à une consommation indépendante de la masse. | Équation de Tsiolkovski, si la masse revient dans le jeu (changement de `2026-12-11-masse-sans-effet.md`). |

## 7. Invariants et critères d'acceptation

- **PT-I1** L'estimation est une lecture locale : elle n'envoie rien au serveur.
- **PT-I2** L'estimation applique la loi de consommation du noyau (`vol-et-carburant.md`, 3.5).
- **PT-I3** À accélération croissante, la durée ne croît pas et le carburant brûlé ne décroît pas.
- **PT-I4** Aucun nom de profil, part ou unité dans le code : ils viennent de `pilote.json`.

| Test | Renvoi | Garantie | Nature |
| --- | --- | --- | --- |
| PT-T07 | 3.1 | accélération d'un profil arrondie vers le bas, profil nul grisé | Godot |
| PT-T08 | 5.1 | Δv affiché selon carburant, plafond et débit | Godot |
| PT-T09 | 3.2 | DÉPART envoie l'accélération du profil choisi | Godot |
| PT-T10 | 4.2 | durée, brûlé, panne sèche et retour selon la loi du noyau (PT-I2, PT-I3) | Godot |

## 8. Termes à ajouter au glossaire avec le code

- **Profil de trajet** : préréglage de l'ordinateur de bord qui fixe l'accélération d'un départ comme part de l'accélération maximale.
- **Δv** : changement de vitesse que le carburant à bord permet encore : carburant × plafond / débit.
- **Marge de retour** : écart entre le carburant restant à l'arrivée et celui qu'exigerait le retour.

## 9. Sources

Aucune source nouvelle. Le Δv et l'estimation découlent de la consommation de `vol-et-carburant.md`, section 3.5.
