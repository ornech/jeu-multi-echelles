# language: fr
# Spécification NON VALIDÉE par JF (projet en relecture, 2026-11-22). Quand JF l'aura validée, elle ne se
# modifie plus sans son accord explicite.
# Conventions (étiquettes, nommage, formulation, découpage en fichiers) : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
# Sources : docs/decisions/2026-11-21-succession-et-captivite.md (SC),
#           2026-11-22-personnage-unique-et-journal-transmis.md (PU).
#
# Questions ouvertes, non spécifiées (à trancher par JF avant toute règle) :
#  Q-F. Origine de la mémoire restaurée et acte de restauration : d'où vient le contenu que « R2 »
#       reçoit lorsque le module de mémoire est détruit (la copie synchronisée est-elle lue par le
#       moteur, ou restaurée par un acte du joueur ?), et quel fait enregistre cet acte ? Les deux
#       exemples ci-dessous en dépendent (le second n'est écrit que pour montrer la conséquence
#       attendue, SC 11 ; aucun fait de restauration n'y figure) ; ils sont à réécrire une fois Q-F
#       tranchée.

Fonctionnalité: Mémoire du robot
  La mémoire du robot est liée au journal de bord (PU 7). À la destruction du robot, son sort suit l'état
  de son module de mémoire (SC 11). Le moteur réagit aux faits enregistrés.

  @wip
  Règle: La mémoire d'un robot détruit suit l'état de son module de mémoire (PU 7, SC 11)

    # Dépend de Q-F : l'origine de la mémoire restaurée et l'acte de restauration ne sont pas tranchés.
    Exemple: Module de mémoire intact : la mémoire est transférée sans frais
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" possède 500 crédits
      Et "R1" détient les entrées "e1" et "e2"
      Et "R2" est un nouveau robot sans entrée, destiné à "Alma"
      Et le fait "robot.body.destroyed" est enregistré pour "R1", son module de mémoire intact
      Quand le fait "robot.memory_module.installed" est enregistré pour "R2" avec le module de "R1"
      Alors le fait "robot.memory.transferred" est émis de "R1" vers "R2"
      Et "R2" contient les entrées "e1" et "e2"
      Et "Alma" possède 500 crédits

    # Dépend de Q-F : l'origine de la mémoire restaurée et l'acte de restauration ne sont pas tranchés.
    Exemple: Module de mémoire détruit : seul le synchronisé subsiste
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "R1" s'est synchronisé au tick 100
      Et une entrée "e2" a été consignée au tick 150
      Et "R2" est un nouveau robot sans entrée, destiné à "Alma"
      Quand le fait "robot.body.destroyed" est enregistré pour "R1", son module de mémoire détruit
      Alors "R2" contient les entrées jusqu'au tick 100
      Et "R2" ne contient pas l'entrée "e2"
