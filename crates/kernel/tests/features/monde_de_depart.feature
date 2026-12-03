# language: fr
@wip
Fonctionnalité: Monde de départ : États, attitudes et règles d'engagement
  Le chargeur traduit les fichiers de départ en faits de création.
  Source : specs/noyau/chargeur-du-monde-de-depart.md ; specs/noyau/etats-marines-et-attitudes-de-depart.md.
  Toutes les valeurs sont des choix fictifs (statut CHOIX FICTIF, source aucune).
  Proposé, à valider par JF avant toute définition d'étape.

  Règle: Les populations par lieu tombent sur le total de départ

    Exemple: populations cohérentes
      Étant donné des fichiers de départ où la Lune, Mars, l'orbite terrestre, la ceinture et les vaisseaux totalisent 300000 habitants
      Quand le chargeur traduit les fichiers en faits
      Alors les faits de création sont acceptés par le noyau

    Exemple: total incohérent
      Étant donné des fichiers de départ où les lieux totalisent 299999 habitants
      Quand le chargeur traduit les fichiers en faits
      Alors le chargement est refusé avec le motif "population-total-incoherent"

  Règle: Les organisations sont engendrées de façon déterministe

    Exemple: même racine, même monde
      Étant donné un fichier de peuplement annonçant 2351 organisations
      Quand le chargeur traduit les fichiers deux fois avec la même racine de hasard
      Alors les deux séries de faits sont identiques
      Et 2351 organisations sont créées

    Exemple: organisation sans lieu de siège
      Étant donné un type d'organisation sans lieu de siège
      Quand le chargeur traduit les fichiers en faits
      Alors le chargement est refusé avec le motif "siege-manquant"

  Règle: Les attitudes de départ sont des faits sans conflit ouvert

    Exemple: attitudes asymétriques
      Étant donné une rivalité de Tharsis envers Hellas et une méfiance de Hellas envers Tharsis
      Quand le chargeur traduit les fichiers en faits
      Alors l'attitude de Tharsis envers Hellas est "rivalité"
      Et l'attitude de Hellas envers Tharsis est "méfiance"
      Et aucune attitude n'est "conflit ouvert"

    Exemple: attitude d'une organisation envers elle-même
      Étant donné une attitude de Tycho envers Tycho
      Quand le chargeur traduit les fichiers en faits
      Alors le chargement est refusé avec le motif "attitude-envers-soi"

  Règle: La posture d'une règle d'engagement ne dépasse pas l'attitude

    Exemple: ouvrir le feu face à une hostilité
      Étant donné une règle de la Garde de Tycho : ouvrir le feu face à toute organisation en hostilité
      Quand le chargeur traduit les fichiers en faits
      Alors la règle d'engagement est enregistrée

    Exemple: ouvrir le feu face à la neutralité
      Étant donné une règle de la Garde de Tycho : ouvrir le feu face à toute organisation en neutralité
      Quand le chargeur traduit les fichiers en faits
      Alors le chargement est refusé avec le motif "posture-excessive"

    Exemple: riposter à un tir reçu
      Étant donné une règle de la Garde de Tycho : riposter à un tir reçu, quelle que soit l'attitude
      Quand le chargeur traduit les fichiers en faits
      Alors la règle d'engagement est enregistrée

  Règle: Une correction passe par un fait de modification

    Exemple: changer un droit de douane
      Étant donné un monde chargé où la République de Tycho fixe un droit de douane de 5 %
      Quand un fait de modification fixe ce droit à 8 % avec un auteur et un motif
      Alors le droit de douane lu est de 8 %
      Et le fait de modification est dans le journal

    Exemple: modification sans motif
      Étant donné un monde chargé
      Quand un fait de modification est soumis sans motif
      Alors il est rejeté avec le motif "motif-manquant"
