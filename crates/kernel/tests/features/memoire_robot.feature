# language: fr
# Spécification NON VALIDÉE par JF (projet en relecture, 2026-11-22). Quand JF l'aura validée, elle ne se
# modifie plus sans son accord explicite.
# Sources : docs/decisions/2026-11-20-journal-de-bord.md (JB),
#           2026-11-21-journal-original-copie-acces.md (OC),
#           2026-11-21-succession-et-captivite.md (SC),
#           2026-11-22-personnage-unique-et-journal-transmis.md (PU).
# Le texte le plus récent prévaut (arbitrage de JF du 2026-11-22, cité dans OC et SC).
# Étiquette @wip : sur chaque Règle, jamais sur la Fonctionnalité (cucumber 0.23.0 fusionne les
# étiquettes Fonctionnalité, Règle et Exemple : une étiquette de Fonctionnalité s'applique à tous
# les exemples et ne peut plus être levée règle par règle).
# Porte sur le journal de bord du joueur (Logbook), pas sur le journal de faits (FactLog).
# Les noms de faits (domaine.objet.verbe_au_passé) et de motifs (domaine.cause) sont en anglais (glossaire,
# section « Faits et motifs du journal de bord » ; convention de nommage acceptée par JF le 2026-11-22).
# Les noms des faits d'une règle sont figés au moment où elle est codée.
# Étant donné : uniquement des faits du monde, jamais la conclusion de la règle. Une consultation
# refusée se dit « la requête est refusée avec le motif » ; une intention refusée, « l'intention est
# rejetée avec le motif ». L'auteur d'une entrée est une identité (« R1 », « Alma »).
# Fichiers : journal_de_bord, succession, personnage, memoire_robot (un fichier par fonctionnalité).
#
# Questions ouvertes, non spécifiées (à trancher par JF avant toute règle) :
#  Q-A. Reprise de l'ancien personnage (PU, points ouverts : l'ancienne exigence d'une nouvelle
#       transmission acceptée par l'ancien personnage n'est pas reprise).
#  Q-B. Transfert volontaire : désignation à l'avance (testament) et canal de transmission
#       s'appliquent-ils à l'abandon ? Aucune règle ni exemple tant que JF n'a pas tranché
#       (aucun exemple où le destinataire est choisi par le joueur).
#  Q-C. Mort ou abandon avec un équipage présent mais aucun successeur désigné par les statuts :
#       non couvert (SC 5 ne vise que l'équipage vide ; gouvernance-statuts ne fixe pas de défaut).
#       L'exemple « membre non désigné » suppose qu'un autre membre est désigné (déduction de SC 2).
#  Q-D. Sort des biens (crédits, vaisseau) à la mort : PU 5 ne vise que le changement de personnage
#       par transmission ; aucune règle, aucun exemple pour la mort.
#  Q-E. Dépendance à la juridiction : la légalité d'un contrôle, d'une saisie ou d'une interrogation
#       du robot par des autorités dépend de la juridiction (OC 6), dont le schéma n'est pas spécifié
#       (OC, points ouverts). Aucune règle sur les autorités tant qu'il ne l'est pas.
#  Q-F. Origine de la mémoire restaurée et acte de restauration : d'où vient le contenu que « R2 »
#       reçoit lorsque le module de mémoire est détruit (la copie synchronisée est-elle lue par le
#       moteur, ou restaurée par un acte du joueur ?), et quel fait enregistre cet acte ? Le second
#       exemple ci-dessous en dépend (aucun fait de restauration n'y figure) ; il n'est écrit que pour
#       montrer la conséquence attendue (SC 11) et reste à réécrire une fois Q-F tranchée.

Fonctionnalité: Mémoire du robot
  La mémoire du robot est liée au journal de bord (PU 7). À la destruction du robot, son sort suit l'état
  de son module de mémoire (SC 11). Le moteur réagit aux faits enregistrés.

  @wip
  Règle: La mémoire d'un robot détruit suit l'état de son module de mémoire (PU 7, SC 11)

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
