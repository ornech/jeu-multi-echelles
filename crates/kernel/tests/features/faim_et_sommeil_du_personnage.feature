# language: fr
# Origine : specs/noyau/survie-du-personnage.md (proposée).
# Les durées sont celles des fixtures : gêne après 100 ticks sans dormir et 60 sans manger,
# état critique après 120 et 90. Un tick de sommeil efface 10 ticks de fatigue.
Fonctionnalité: Faim, sommeil et rétablissement du personnage joué

  Contexte:
    Étant donné un personnage joué, éveillé et rassasié

  Plan du scénario: La faim et la fatigue montent avec le temps passé éveillé
    Quand <ticks> ticks passent
    Alors sa faim est <faim> et sa fatigue est <fatigue>

    Exemples:
      | ticks | faim     | fatigue  |
      | 59    | nulle    | nulle    |
      | 60    | gênante  | nulle    |
      | 90    | critique | nulle    |
      | 100   | critique | gênante  |
      | 5000  | critique | critique |

  Plan du scénario: Les jauges donnent ce qui reste de chaque besoin
    Quand <ticks> ticks passent
    Alors ses jauges sont santé 100, faim <faim> et sommeil <sommeil>

    Exemples:
      | ticks | faim | sommeil |
      | 0     | 100  | 100     |
      | 45    | 50   | 63      |
      | 89    | 2    | 26      |
      | 5000  | 0    | 0       |

  Scénario: La faim et la fatigue n'enlèvent jamais de point de vie
    Quand 5000 ticks passent
    Alors il lui reste 3 points de vie

  @simplification
  Scénario: Un repas pris à bord efface la faim, pas la fatigue
    Quand 100 ticks passent
    Et il mange à bord
    Alors sa faim est nulle et sa fatigue est gênante

  @simplification
  Scénario: Un café retarde la fatigue une seule fois par intervalle
    Quand 110 ticks passent
    Et il boit un café à bord
    Alors sa faim est critique et sa fatigue est nulle
    Quand 10 ticks passent
    Et il boit un café à bord
    Alors sa faim est critique et sa fatigue est gênante

  Scénario: Le sommeil efface la fatigue, et la faim continue de monter
    Quand 100 ticks passent
    Et il mange à bord
    Et il s'endort
    Et 10 ticks passent
    Alors il est reposé
    Quand il se réveille
    Et 49 ticks passent
    Alors sa faim est nulle et sa fatigue est nulle
    Quand 1 ticks passent
    Alors sa faim est gênante et sa fatigue est nulle

  Scénario: Un dormeur n'agit pas, et peut toujours se réveiller
    Quand il s'endort
    Et il mange à bord
    Alors l'action est refusée pour "character.asleep"
    Quand il se réveille
    Et il mange à bord
    Alors l'action est acceptée

  @simplification
  Scénario: En l'absence du joueur, le personnage dort et mange seul
    Quand 5000 ticks passent
    Et le joueur s'absente
    Et 12 ticks passent
    Et il se réveille
    Alors sa faim est nulle et sa fatigue est nulle

  Scénario: Le sommeil rend des points de vie
    Étant donné qu'il a perdu 2 points de vie
    Quand il s'endort
    Et 20 ticks passent
    Et il se réveille
    Alors il lui reste 2 points de vie

  Scénario: Un blessé n'est reposé qu'une fois ses points de vie rendus
    Étant donné qu'il a perdu 2 points de vie
    Quand il s'endort
    Et 39 ticks passent
    Alors il n'est pas encore reposé
    Quand 1 ticks passent
    Alors il est reposé

  Scénario: Le ventre vide, le sommeil ne soigne pas
    Étant donné qu'il a perdu 2 points de vie
    Quand 90 ticks passent
    Et il s'endort
    Et 20 ticks passent
    Alors il est reposé
    Quand il se réveille
    Alors il lui reste 1 points de vie

  Scénario: Mis hors de combat, il se relève après le délai avec un point de vie
    Étant donné qu'il a perdu 3 points de vie
    Quand 23 ticks passent
    Et il se relève
    Alors l'action est refusée pour "character.still_down"
    Quand 1 ticks passent
    Et il se relève
    Alors l'action est acceptée
    Et il lui reste 1 points de vie

  Scénario: Un personnage debout n'a pas à se relever
    Quand il se relève
    Alors l'action est refusée pour "character.not_down"
