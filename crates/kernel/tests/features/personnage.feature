# language: fr
# Validation règle par règle : seules les règles marquées "Validée par JF" font foi.
# Conventions (étiquettes, nommage, formulation, découpage en fichiers) : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
# Sources : docs/decisions/2026-11-22-personnage-unique-et-journal-transmis.md (PU).
#
# Questions ouvertes, non spécifiées (à trancher par JF avant toute règle) :
#  Q-A. Reprise de l'ancien personnage (PU, points ouverts : l'ancienne exigence d'une nouvelle
#       transmission acceptée par l'ancien personnage n'est pas reprise).
#  Q-G. Le successeur désigné par les statuts est déjà le personnage d'un autre joueur (cf. C8) :
#       conflit avec un seul personnage par joueur. Aucune règle.

Fonctionnalité: Un seul personnage par joueur
  Un joueur contrôle un seul personnage, jamais plusieurs (PU 1). La transmission du journal de bord
  est le seul moyen d'en changer (PU 2).

  @wip
  Règle: Un joueur contrôle un seul personnage (PU 1, 2)

    Exemple: Le joueur contrôle le successeur après l'abandon
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Gabriel" est membre de l'équipage et désigné successeur par les statuts
      Quand le joueur d'"Alma" abandonne son personnage
      Alors le fait "player.control.reassigned" est émis du personnage "Alma" au personnage "Gabriel"
      Et le joueur contrôle "Gabriel" et non "Alma"

    Exemple: Un joueur ne prend pas un second personnage
      Étant donné le joueur "J" contrôle le personnage "Alma"
      Quand le joueur "J" demande à contrôler le personnage "Gabriel"
      Alors l'intention est rejetée avec le motif "player.second_character"
