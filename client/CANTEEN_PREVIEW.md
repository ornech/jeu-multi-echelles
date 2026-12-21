# Essai : repas des passants à la cantine

Cet essai tourne entièrement dans le client Godot. Il ne contacte aucun serveur,
consomme zéro stock et ne crée aucun objet persistant. Il réutilise les scènes de
cantine et les avatars du jeu. Le même contrôleur est raccordé aux passants des ports.

## Voir le résultat

```sh
godot --path /tmp/codex-canteen-passers/client res://canteen_preview.tscn
```

La scène montre quatre passants dans une cantine compacte et sa galerie. Seules
les banquettes réellement accessibles sont utilisées : la décoration existante
n’offre pas un passage jusqu’à chaque banquette. Les autres passants poursuivent
leur circuit si toutes les places sont réservées.

Le cycle est : rejoindre le service, prendre un plateau, rejoindre une banquette
réservée, s’asseoir pour manger, se relever, rapporter le plateau et repartir.
Le service est occupé par une personne à la fois ; un autre convive attend près
de sa place réservée. Cette première version ne dessine pas de file physique.

Commandes de l’essai : pause, vitesse ×1/×4, interruption par un tir, recommencer ;
molette pour zoomer et flèches pour déplacer la vue. L’aperçu affiche l’étape de
chaque passant. Il ne charge ni le cockpit ni une partie sauvegardée.

## Ajuster les durées

`client/data/canteen_activity.json` porte les durées de service, repas, attente,
débarrassage et abandon d’un trajet bloqué. Ces valeurs sont des choix de
présentation locale, sans effet sur les règles du monde. Les points sont calculés
à partir du comptoir, des banquettes et des tables des scènes existantes ; les
positions ne sont pas dupliquées dans un autre catalogue.

Le contrôleur réserve les banquettes localement. Un tir, un combat, un KO, un
décès, la disparition du passant ou une reconstruction de navigation annulent
l’activité et libèrent les réservations. Un acteur assis rejoint son point
d’accès avant de reprendre une marche ou une fuite. Un changement de vue reprend
le passant debout, sans sauvegarder un repas côté serveur.

## Vérification ciblée

```sh
godot --headless --path /tmp/codex-canteen-passers/client --script res://tests/passer_canteen.gd
```

Ce test vérifie les deux tailles de cantine dans les quatre rotations, les
accès aux banquettes, les réservations distinctes, le plateau visible, le repas
assis, le retour du plateau et l’interruption par un tir. La scène d’essai reste
sur cette branche, à consolider avant une intégration dans main.
