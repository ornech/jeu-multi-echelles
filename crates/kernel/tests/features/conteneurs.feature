# language: fr
# Validée par JF le 2026-12-11 ; un conteneur par contrat depuis le 2026-12-26 (demande de JF).
# Origine : specs/noyau/conteneurs.md

@validated @simplification
Fonctionnalité: Conteneurs et mise à disposition

  Contexte:
    Étant donné le monde de départ
    Et le format standard de conteneur de 10000 kg préparé en 30 ticks
    Et l'offre de 30000 kg de "sugar" au comptoir d'offre
    Et le personnage du joueur au comptoir d'offre, son vaisseau amarré

  Règle: Le noyau remplit seul les conteneurs, sans destinations mêlées

    Scénario: Une acceptation ouvre le plus petit nombre de conteneurs
      Quand le joueur accepte 10000 kg de l'offre
      Alors 1 conteneur appartenant à la station destinataire est au stockage
      Et il porte une ligne de 10000 kg de "sugar" pour la part acceptée
      Et le stock de "sugar" de la station d'offre a baissé de 10000 kg

    Scénario: Deux parts occupent deux conteneurs, même s'il reste de la place
      Quand le joueur accepte 5000 kg de l'offre
      Et 10 ticks plus tard le joueur accepte 5000 kg de l'offre
      Alors 2 conteneurs portent chacun une ligne de 5000 kg, un par part
      Et le second conteneur est prêt 30 ticks après le premier

    Scénario: Deux transporteurs ne partagent pas un conteneur
      Étant donné un second personnage au comptoir d'offre, son vaisseau amarré
      Quand le joueur accepte 5000 kg de l'offre
      Et le second personnage accepte 5000 kg de l'offre
      Alors 2 conteneurs sont au stockage, un par transporteur

    Scénario: Stock insuffisant
      Étant donné un stock de "sugar" de la station d'offre inférieur à 10000 kg
      Quand le joueur accepte 10000 kg de l'offre
      Alors l'acceptation est refusée avec le motif "cargo_stock_insufficient"
      Et aucun conteneur n'est ouvert

  Règle: La logistique dépose les conteneurs sur la zone de dépôt

    Scénario: Mise à disposition et notification
      Quand le joueur accepte 10000 kg de l'offre
      Et 30 ticks passent
      Alors le conteneur est sur la zone de dépôt de la station d'offre
      Et le joueur reçoit la notification de 1 conteneur disponible

    Scénario: Tous les conteneurs d'une acceptation arrivent ensemble
      Quand le joueur accepte 30000 kg de l'offre
      Et 30 ticks passent
      Alors 3 conteneurs du joueur sont ensemble sur la zone de dépôt
      Et le joueur reçoit la notification de 3 conteneurs disponibles

  Règle: Un départ sans les conteneurs les ramène au stockage

    Scénario: Départ du joueur avant le chargement
      Étant donné le joueur a accepté 10000 kg et son conteneur est sur la zone de dépôt
      Quand le joueur quitte la station à bord de son vaisseau
      Alors le conteneur est au stockage avec le même identifiant
      Et la part reste acceptée

    Scénario: Remise à disposition au terminal
      Étant donné le conteneur du joueur au stockage après son départ
      Et son vaisseau de nouveau amarré
      Quand le joueur demande au terminal la remise à disposition
      Et 30 ticks passent
      Alors le conteneur est sur la zone de dépôt avec le même identifiant

    Scénario: Rien à remettre à disposition
      Quand le joueur demande au terminal la remise à disposition
      Alors la demande est refusée avec le motif "cargo_nothing_stored"

  Règle: Un contrat défaillant ne vide pas son conteneur

    Scénario: Ligne inactive conservée
      Étant donné 2 conteneurs portant chacun une part de 5000 kg du joueur
      Quand la première part devient défaillante
      Alors chaque conteneur porte toujours sa ligne
      Et seule la seconde ligne est active
