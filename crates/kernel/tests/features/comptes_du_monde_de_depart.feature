# language: fr
Fonctionnalité: Personnages des comptes dans le monde de départ
  Chaque compte de la partie reçoit un membre d'équipage d'un vaisseau à l'établissement que
  nomme le fichier de la partie, à quai ou en attente près de lui selon la situation du compte,
  tiré par le hasard à compteur, sans changer aucun total.
  Source : specs/noyau/serveur-sur-le-monde-de-depart.md (validée par JF le 2026-12-03),
  garanties SM-T02 à SM-T05. SM-T01, SM-T06 et SM-T07 (démarrage du serveur, contrôles du noyau,
  requête de position) sont des garanties techniques : tests Rust, pas de scénario.
  Valeurs : DÉCISION DE CONCEPTION (réponses de JF du 2026-12-03) ; les comptes sont des données d'essai.
  Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
  Validé par JF le 2026-12-03 (« je valide ») : ne se modifie plus sans son accord.
  Modifié avec l'accord de JF le 2026-12-04 (« en attente près de Kourou ») : situation par compte.
  Modifié avec l'accord de JF le 2026-12-10 : le compte de test commence à quai (partie.toml du 2026-12-06).

  Règle: Un compte reçoit un membre d'équipage dans sa situation à son établissement (SM-T02, SM-T04)

    Exemple: le compte de test commence à quai à Kourou
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé
      Alors le compte "compte-test" contrôle un membre d'équipage d'un vaisseau à quai à la Station capitale de Kourou
      Et les équipages totalisent 25000 personnages
      Et les personnages et les effectifs agrégés totalisent 300000 habitants

    Exemple: un compte à quai
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-b" à quai à la Station capitale de Kourou
      Quand le monde de départ est créé
      Alors le compte "compte-b" contrôle un membre d'équipage d'un vaisseau à quai à la Station capitale de Kourou

  Règle: L'attribution est reproductible et sans doublon (SM-T03)

    Exemple: mêmes fichiers, même racine, même personnage
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Quand le monde de départ est créé deux fois
      Alors le compte "compte-test" contrôle le même personnage dans les deux mondes

    Exemple: deux comptes au même établissement
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-b" en attente près de la Station capitale de Kourou
      Quand le monde de départ est créé
      Alors les comptes "compte-test" et "compte-b" contrôlent deux personnages distincts

  Règle: Un fichier de la partie fautif refuse la genèse (SM-T05)

    Exemple: compte présent deux fois
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-test" à quai à la Station capitale de Kourou
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.duplicate_account"

    Exemple: établissement inconnu
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-b" à quai à la Station de Nulle Part
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.unknown_place"

    Exemple: aucun vaisseau à quai
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-b" à un établissement où aucun vaisseau n'est à quai
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.no_character_available"

    Exemple: situation inconnue
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un compte "compte-b" dans une situation inconnue à la Station capitale de Kourou
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.game_file_malformed"

    Exemple: racine absente
      Étant donné les fichiers de départ et la racine de hasard "r1"
      Et un fichier de la partie sans racine
      Quand le monde de départ est créé
      Alors la genèse est refusée avec le motif "genesis.game_file_malformed"
