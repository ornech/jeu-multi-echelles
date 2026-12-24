# language: fr
Fonctionnalité: Genèse du monde de départ (état zéro)
  Les fichiers de départ et la racine de hasard donnent l'état zéro du monde, importé au tick 0
  sans fait de création, puis le monde évolue par des faits.
  Source : specs/noyau/genese-du-monde-de-depart.md (validée par JF le 2026-12-03), garanties GE-T01 à GE-T08 ;
  docs/decisions/2026-12-03-etat-zero-du-monde.md, 2026-12-03-attente-et-docks.md, 2026-12-03-lieux-et-classes-du-depart.md.
  GE-T09 (starting_world ne produit que des lignes de tables) est une garantie technique : test Rust, pas de scénario.
  Valeurs du monde : CHOIX FICTIF ou DÉCISION DE CONCEPTION, selon les décisions citées.
  Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
  Validé par JF le 2026-12-03 (« je valide les scénarios de la genèse ») : ne se modifie plus sans son accord.
  Modifié avec l'accord de JF le 2026-12-10 : 118 vaisseaux à quai (vaisseau du joueur, lieux.toml du 2026-12-06).
  Modifié avec l'accord de JF le 2026-12-24 : 8 marines, une par État.

  Règle: La genèse est reproductible et vérifiable (GE-T01, GE-T08)

    Exemple: mêmes fichiers, même racine, même empreinte
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé deux fois
      Alors les deux points de contrôle du tick 0 portent la même empreinte

    Exemple: l'audit retrouve l'état zéro
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Quand l'état zéro est vérifié avec les mêmes fichiers et la même racine
      Alors la vérification est acceptée

    Exemple: l'audit refuse des fichiers modifiés depuis la genèse
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Et un fichier de départ modifié depuis
      Quand l'état zéro est vérifié avec les mêmes fichiers et la même racine
      Alors la vérification est refusée avec le motif "genesis.zero_state_mismatch"

  Règle: La genèse n'inscrit aucun fait de création d'objet du monde (GE-T02)

    Exemple: le FactLog après la genèse
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors le FactLog contient les faits de définition du catalogue puis un seul "region.checkpointed" au tick 0
      Et le FactLog ne contient aucun fait de création

    Exemple: un second état zéro est refusé
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Quand un état zéro est de nouveau importé
      Alors l'import est refusé avec le motif "genesis.already_initialized"

  Règle: L'état zéro compte toute la population une seule fois (GE-T03)

    Exemple: États, organisations et habitants
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors l'état zéro contient 8 États, 8 marines et 2339 organisations engendrées
      Et les personnages et les effectifs agrégés totalisent 300000 habitants
      Et aucun habitant n'est à la fois personnage et compté dans un effectif agrégé

    Exemple: total de population incohérent
      Étant donné des fichiers de départ dont les établissements totalisent 299999 habitants
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.population_total_mismatch"

    Exemple: organisation sans établissement de siège
      Étant donné un type d'organisation sans établissement de siège
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.seat_missing"

  Règle: Les établissements et leurs docks sont ceux des décisions de départ (2026-12-03-lieux-et-classes-du-depart.md)

    Exemple: établissements, docks et populations
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors l'état zéro contient 59 établissements et 365 docks
      Et la Colonie de Tycho compte 29400 habitants
      Et la Colonie de Clavius compte 9800 habitants
      Et l'Habitat de Vesta compte 6250 habitants
      Et aucun établissement ne s'appelle "En vaisseau"

    Exemple: station rattachée à un État inconnu
      Étant donné une station rattachée à un État qui n'existe pas
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.unknown_state"

  Règle: Chaque vaisseau a une classe, une immatriculation et une position (GE-T04)

    Exemple: vaisseaux de l'état zéro
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors chaque vaisseau a une classe et un préréglage du catalogue
      Et chaque vaisseau a une immatriculation qu'aucun autre ne porte
      Et 118 vaisseaux sont à quai, au plus un par dock
      Et les autres vaisseaux sont en attente près de l'établissement de leur propriétaire
      Et aucun vaisseau de classe non amarrable n'est à quai
      Et chaque vaisseau a son réservoir plein

    Exemple: immatriculation en double
      Étant donné deux vaisseaux de départ portant la même immatriculation
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.duplicate_registration"

    Exemple: plus de vaisseaux à quai que de docks
      Étant donné un établissement de 6 docks auquel la répartition de départ affecte 7 vaisseaux à quai
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.dock_capacity_exceeded"

  Règle: Les classes sont tirées selon la taille de l'équipage, dans les limites de l'équipage et du plafond (2026-12-03-lieux-et-classes-du-depart.md, points 6 à 8)

    Exemple: classes compatibles et plafond respecté
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors chaque vaisseau a une classe dont l'équipage minimal ne dépasse pas l'effectif de son organisation
      Et aucun État n'a plus de 6 vaisseaux des classes Copernic et Terechkova, marine comprise
      Et seuls des États et leurs marines possèdent un Copernic

    Exemple: organisation trop petite pour armer ses vaisseaux
      Étant donné une organisation de 3 membres qui possède un vaisseau dont aucune classe compatible n'a un équipage minimal de 3 ou moins
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.crew_insufficient"

  Règle: Les équipages sont des personnages à bord de leur vaisseau (GE-T05)

    Exemple: équipages de l'état zéro
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors les équipages totalisent 25000 personnages
      Et chaque vaisseau a un équipage entre le minimum et le maximum de sa classe
      Et chaque équipage indépendant a 6 membres
      Et chaque membre d'équipage a un métier du profil de son organisation et un nom sans chiffre
      Et chaque membre d'équipage se trouve dans le lieu de son vaisseau

    Exemple: équipage indépendant sans vaisseau
      Étant donné un équipage indépendant sans vaisseau
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.independent_crew_without_vessel"

    Exemple: liste de noms inutilisable
      Étant donné une liste de noms de personnages contenant un chiffre
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.unusable_names"

  Règle: Les attitudes et les règles d'engagement de départ sont posées sans conflit ouvert (specs/noyau/etats-marines-et-attitudes-de-depart.md)

    Exemple: attitudes asymétriques
      Étant donné une rivalité de Tharsis envers Hellas et une méfiance de Hellas envers Tharsis
      Quand le monde de départ est créé
      Alors l'attitude de Tharsis envers Hellas est "rivalité"
      Et l'attitude de Hellas envers Tharsis est "méfiance"
      Et aucune attitude n'est "conflit ouvert"

    Exemple: attitude d'une organisation envers elle-même
      Étant donné une attitude de Tycho envers Tycho
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.attitude_towards_self"

    Exemple: riposter à un tir reçu
      Étant donné une règle de la Garde de Tycho : riposter à un tir reçu, quelle que soit l'attitude
      Quand le monde de départ est créé
      Alors la règle d'engagement est posée

    Exemple: ouvrir le feu face à la neutralité
      Étant donné une règle de la Garde de Tycho : ouvrir le feu face à toute organisation en neutralité
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.posture_exceeds_attitude"

  Règle: Un import refusé laisse le noyau vide (GE-T06)

    Exemple: refus sans monde partiel
      Étant donné des fichiers de départ dont les établissements totalisent 299999 habitants
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.population_total_mismatch"
      Et le noyau ne contient aucun objet du monde
      Et le FactLog est vide

  Règle: Après la genèse, un objet de l'état zéro évolue par des faits comme un objet créé par un fait (GE-T07)

    Exemple: un vaisseau à quai de l'état zéro part
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Et un vaisseau à quai de l'état zéro, à destination d'un autre établissement
      Quand sa destination est programmée à 9810 mm/s²
      Alors ce vaisseau est en vol vers cet établissement
      Et le fait de départ est dans le FactLog après le point de contrôle du tick 0

    Exemple: un départ hors des bornes reste refusé
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Et un vaisseau à quai de l'état zéro, à destination d'un autre établissement
      Quand sa destination est programmée à 0 mm/s²
      Alors la programmation est refusée avec le motif "flight_bad_acceleration"
      Et ce vaisseau est toujours à quai
