# language: fr
Fonctionnalité: Ravitaillement du monde de départ
  Un cargo fait la navette entre la Station capitale de Kourou et la Colonie de Tycho, achète et
  livre des marchandises sans joueur, avec les marchés et les caisses du monde de référence.
  Source : specs/noyau/ravitaillement-du-monde-de-depart.md (validée par JF le 2026-12-04),
  garanties RM-T01 à RM-T07.
  Valeurs : DÉCISION DE CONCEPTION (réponses de JF du 2026-12-04) et CHOIX FICTIF repris du monde de référence.
  Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
  Validé par JF le 2026-12-04 (« je valide ») : ne se modifie plus sans son accord.
  Modifié avec l'accord de JF le 2026-12-10 : au moins 3 lignes de marché par station (la cartographie économique T0 en ajoute : 13 à Kourou, 17 à Tycho).
  Modifié le 2026-12-23 (grille des prix validée par JF le 2026-12-22) : le premier chargement dépend des prix, il n'est plus fixé au métal.

  @simplification
  Règle: Le cargo, les marchés et les caisses sont dans l'état zéro (RM-T01 à RM-T04)

    Exemple: le cargo de Kourou
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors un service de ravitaillement relie la Station capitale de Kourou et la Colonie de Tycho
      Et son cargo est un vaisseau de classe "polo" à quai à la Station capitale de Kourou, au réservoir plein
      Et ce cargo a 3 caissons vides
      Et aucun membre d'équipage de ce cargo n'est contrôlé par un compte
      Et la Station capitale de Kourou et la Colonie de Tycho ont chacune au moins 3 lignes de marché et une caisse
      Et la première échéance de ces lignes est à 3600000 ms
      Et le FactLog contient les faits de définition du catalogue puis un seul "region.checkpointed" au tick 0
      Et les équipages totalisent 25000 personnages
      Et les personnages et les effectifs agrégés totalisent 300000 habitants

    Exemple: même racine, même cargo
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé deux fois
      Alors le cargo est le même dans les deux mondes

  Règle: Le cargo part sans joueur (RM-T05, RM-T07)

    Exemple: premier départ vers Tycho
      Étant donné un monde de départ créé avec la racine de hasard "r1"
      Quand le monde avance de 3 heures
      Alors le cargo a chargé à Kourou des caissons de biens consommés à Tycho payés par sa caisse
      Et le cargo est en vol vers la Colonie de Tycho
      Et la somme des soldes des caisses est inchangée

  Règle: Un fichier de ravitaillement fautif refuse la genèse (RM-T06)

    Exemple: établissement inconnu
      Étant donné un service de ravitaillement dont le premier établissement est "Station de Nulle Part"
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.unknown_place"

    Exemple: classe inconnue
      Étant donné un service de ravitaillement de classe "inconnue"
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.unknown_class"

    Exemple: aucun cargo à quai
      Étant donné un service de ravitaillement d'une classe dont aucun vaisseau n'est à quai au premier établissement
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.no_carrier_available"

    Exemple: classe sans soute
      Étant donné un service de ravitaillement d'une classe sans place de caissons
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.carrier_without_hold"

    Exemple: champ manquant
      Étant donné un fichier de ravitaillement sans accélération
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.supply_file_malformed"
