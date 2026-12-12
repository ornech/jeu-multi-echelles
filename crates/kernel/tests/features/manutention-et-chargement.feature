# language: fr
# Validée par JF le 2026-12-11.
# Origine : specs/noyau/manutention-et-chargement.md

@validated @simplification
Fonctionnalité: Manutention et chargement

  Contexte:
    Étant donné le monde de départ
    Et le personnage du joueur à bord de son vaisseau amarré
    Et un conteneur du joueur sur la zone de dépôt
    Et la rampe du vaisseau fermée

  Règle: La rampe ne se commande que depuis son lieu, à bord

    Scénario: Commande hors du lieu de la rampe
      Étant donné le personnage du joueur hors du lieu de la rampe
      Quand le joueur commande l'ouverture de la rampe
      Alors la commande est refusée avec le motif "ramp_not_reachable"

    Scénario: Ouverture
      Quand le joueur commande l'ouverture de la rampe
      Alors la rampe est en ouverture
      Et la rampe est ouverte à la fin de la durée de mouvement du catalogue, pas avant

    Scénario: Commande pendant un mouvement
      Étant donné la rampe en ouverture
      Quand le joueur commande la fermeture de la rampe
      Alors la commande est refusée avec le motif "ramp_moving"

    Scénario: Le départ ferme la rampe et attend
      Étant donné la rampe ouverte
      Quand le joueur demande le départ du vaisseau
      Alors la rampe est en fermeture
      Et le vaisseau n'est pas parti tant que la rampe n'est pas fermée
      Et le vaisseau part à la fermeture effective

  Règle: Le joueur transfère un conteneur par un seul fait, sans rampe ni tâche

    Scénario: Chargement par transfert
      Quand le joueur transfère le conteneur vers l'emplacement 1
      Alors le transfert est accepté sans tâche
      Et le conteneur est dans l'emplacement 1
      Et le conteneur n'est plus sur la zone de dépôt
      Quand 1 tick passe
      Alors l'emplacement est occupé verrouillé

    Scénario: Déchargement par transfert
      Étant donné un conteneur transféré à l'emplacement 1
      Quand le joueur décharge le conteneur par transfert
      Alors le transfert est accepté sans tâche
      Et le conteneur est sur la zone de dépôt
      Et l'emplacement est libre

    Scénario: Emplacement invalide au transfert
      Quand le joueur transfère le conteneur vers l'emplacement 0
      Alors le transfert est refusé avec le motif "handling_slot_invalid"

    Scénario: Emplacement occupé au transfert
      Étant donné un conteneur transféré à l'emplacement 1
      Quand le joueur transfère un autre conteneur vers l'emplacement 1
      Alors le transfert est refusé avec le motif "handling_slot_busy"

    Scénario: Déchargement d'un conteneur qui n'est pas à bord
      Quand le joueur décharge le conteneur par transfert
      Alors le transfert est refusé avec le motif "cargo_unknown_container"

  Règle: Un chargement réserve, pose puis verrouille

    Scénario: Chargement complet
      Étant donné la rampe ouverte
      Quand le joueur commence le chargement du conteneur
      Alors l'exosquelette est utilisé par le joueur
      Et un emplacement est réservé par la tâche
      Quand le joueur pose le conteneur sur cet emplacement
      Et 1 tick passe
      Alors l'emplacement est occupé verrouillé
      Et le conteneur n'est plus sur la zone de dépôt
      Et le joueur termine la tâche
      Alors l'exosquelette est libre

    Scénario: Emplacement invalide
      Étant donné la rampe ouverte
      Et le joueur a commencé le chargement du conteneur
      Quand le joueur pose le conteneur sur l'emplacement 0
      Alors la pose est refusée avec le motif "handling_slot_invalid"

  Règle: Un déverrouillage volontaire dure jusqu'à la fin de la tâche

    Scénario: Pas de reverrouillage pendant la tâche
      Étant donné un chargement où le conteneur est posé et verrouillé
      Quand le joueur déverrouille le conteneur
      Et 5 ticks passent
      Alors le conteneur reste déverrouillé

    Scénario: Verrouillage refusé si déjà déverrouillé
      Étant donné un chargement où le conteneur est posé et déverrouillé
      Quand le joueur déverrouille le conteneur
      Alors la commande est refusée avec le motif "container_not_locked"

  Règle: Une ressource n'est tenue que par une tâche à la fois

    Scénario: Exosquelette occupé
      Étant donné la rampe ouverte
      Et le joueur a commencé le chargement du conteneur
      Quand un équipier commence le chargement d'un autre conteneur avec le même exosquelette
      Alors la tâche est refusée avec le motif "handling_equipment_busy"

    Scénario: Conteneur occupé
      Étant donné la rampe ouverte
      Et le joueur a commencé le chargement du conteneur
      Quand un équipier commence le chargement du même conteneur
      Alors la tâche est refusée avec le motif "handling_container_busy"

    Scénario: Emplacement occupé
      Étant donné la rampe ouverte
      Et le joueur a commencé le chargement du conteneur
      Et un second exosquelette libre
      Quand un équipier pose un autre conteneur sur l'emplacement réservé
      Alors la pose est refusée avec le motif "handling_slot_busy"

    Scénario: Vaisseau sans exosquelette
      Étant donné la rampe ouverte
      Et un vaisseau sans exosquelette installé
      Quand le joueur commence le chargement du conteneur
      Alors la tâche est refusée avec le motif "handling_no_exoskeleton"

  Règle: Les ordres groupés forment une file exécutée dans l'ordre

    Scénario: Charger tous les conteneurs disponibles
      Étant donné la rampe ouverte
      Et 3 conteneurs du joueur sur la zone de dépôt
      Quand le joueur ordonne de charger tous les conteneurs disponibles
      Alors 3 tâches sont créées pour le même acteur
      Et une seule est en cours à la fois, dans l'ordre des identifiants

  Règle: Une annulation ne perd ni ne duplique

    Scénario: Annulation après la réservation
      Étant donné la rampe ouverte
      Et le joueur a commencé le chargement du conteneur
      Quand le joueur annule la tâche
      Alors le conteneur est sur la zone de dépôt
      Et l'emplacement est libre
      Et l'exosquelette est libre

    Scénario: Annulation après la pose
      Étant donné un chargement où le conteneur est posé
      Quand le joueur annule la tâche
      Alors le conteneur est à un seul lieu
      Et l'exosquelette est libre

    Scénario: Tâche inconnue
      Quand le joueur annule une tâche qui n'existe pas
      Alors l'annulation est refusée avec le motif "handling_task_unknown"

  Règle: Le déchargement est le chargement inversé

    Scénario: Déchargement complet
      Étant donné la rampe ouverte
      Et un conteneur verrouillé dans la soute
      Quand le joueur décharge le conteneur
      Et le joueur termine la tâche
      Alors le conteneur est sur la zone de dépôt
      Et l'emplacement est libre
      Et le conteneur a été déchargé de l'emplacement libéré

  Règle: Un décollage non arrimé peut abîmer la marchandise

    @simplification
    Scénario: Conteneur verrouillé, aucun tirage perdant
      Étant donné un conteneur verrouillé dans la soute
      Quand le vaisseau part
      Alors aucune quantité n'est perdue

    @simplification
    Scénario: Conteneur déverrouillé, tirage perdant
      Étant donné un conteneur déverrouillé dans la soute portant 10000 kg de "sugar"
      Et une probabilité de dommage de 1000 millièmes et une fraction perdue de 100 millièmes
      Quand le vaisseau part
      Alors le conteneur porte 9000 kg de "sugar"
      Et 1000 kg de "sugar" sont inscrits comme détruits
      Et le bilan de "sugar" reste nul

    @simplification
    Scénario: Reproductibilité du tirage
      Étant donné un conteneur déverrouillé dans la soute
      Quand le vaisseau part deux fois depuis la même racine de hasard
      Alors les deux tirages donnent le même résultat

    Scénario: Aucun dommage au vaisseau
      Étant donné un conteneur déverrouillé dans la soute
      Quand le vaisseau part
      Alors aucun fait de dommage au vaisseau n'est émis
