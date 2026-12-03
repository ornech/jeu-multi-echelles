# language: fr
Fonctionnalité: Affectation initiale des lieux des personnages
  Source : specs/noyau/pnj-du-monde-de-depart.md.
  Proposé à JF ; aucune définition d'étape avant validation.

  @wip @simplification
  Règle: Les lieux initiaux proviennent des affectations de départ

    Exemple: équipage indépendant à bord
      Étant donné un équipage indépendant de six membres et son vaisseau
      Quand le monde de départ est chargé
      Alors les six personnages se trouvent dans le lieu du vaisseau
      Et le total de population reste inchangé

    Exemple: membres d'une organisation au lieu agrégé de son siège
      Étant donné une organisation autre qu'un équipage indépendant et son lieu de siège agrégé
      Quand le monde de départ est chargé
      Alors ses personnages sont rattachés au lieu agrégé de son siège
      Et le total de population reste inchangé

    Exemple: vaisseau indépendant absent
      Étant donné un équipage indépendant sans vaisseau
      Quand le monde de départ est chargé
      Alors le chargement du monde est refusé
