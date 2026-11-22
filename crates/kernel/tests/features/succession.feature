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

Fonctionnalité: Succession et transmission du journal de bord
  À la mort du personnage ou à son abandon, les droits sur le journal de bord, et le robot qui va avec,
  passent à un membre de l'équipage désigné par les statuts (SC 1, 2, 6). Seul le journal est transmis (PU 5).
  Le moteur réagit aux faits enregistrés : la mort est un fait, non une intention.

  @wip
  Règle: À la mort, les droits sur le journal passent à un membre de l'équipage désigné par les statuts ; sans équipage, fin de lignée (SC 1, 2, 3, 5)

    Exemple: Le membre d'équipage désigné reçoit le journal à la mort du capitaine
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Quand le fait "character.death.occurred" est enregistré pour "Alma"
      Alors le fait "logbook.rights.transferred" est émis à destination de "Boris"
      Et "Boris" détient le robot "R1" avec les mêmes modules, le même module de mémoire et les mêmes entrées qu'avant

    Exemple: Un membre d'équipage non désigné par les statuts ne reçoit pas le journal
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Et "Dora" est membre de l'équipage et non désignée par les statuts
      Quand le fait "character.death.occurred" est enregistré pour "Alma"
      Alors le fait "logbook.rights.transferred" est émis à destination de "Boris"
      Et "Dora" ne détient pas le journal de "Aube"

    Exemple: Sans équipage disponible, c'est la fin de lignée
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et l'équipage de "Aube" est vide
      Quand le fait "character.death.occurred" est enregistré pour "Alma"
      Alors le fait "player.lineage.ended" est émis pour le joueur d'"Alma"

  @wip
  Règle: L'abandon transmet le journal à l'équipage désigné par les statuts, sans acceptation du destinataire (SC 2, 6)
    # Distinct de la succession à la mort : déclencheur différent, source différente.

    Exemple: Le joueur abandonne son personnage
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Quand le joueur d'"Alma" abandonne son personnage
      Alors le fait "logbook.rights.transferred" est émis à destination de "Boris"
      Et aucune acceptation de "Boris" n'est enregistrée

    Exemple: Un membre d'équipage non désigné par les statuts ne reçoit pas le journal à l'abandon
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Et "Dora" est membre de l'équipage et non désignée par les statuts
      Quand le joueur d'"Alma" abandonne son personnage
      Alors "Dora" ne détient pas le journal de "Aube"

  @wip
  Règle: Seul le journal est transmis ; la possession ne confère aucune autorité (PU 4, 5)

    Exemple: À l'abandon, crédits et vaisseau restent à l'ancien personnage
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" possède 500 crédits
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Quand le joueur d'"Alma" abandonne son personnage
      Alors "Alma" possède 500 crédits et le vaisseau "Aube"
      Et "Boris" détient le journal de "Aube"

    Exemple: Détenir le journal ne donne pas l'autorité sur l'organisation
      Étant donné "Boris" détient le journal de "Aube"
      Et les statuts de l'équipage ne lui confèrent aucune autorité
      Quand "Boris" exerce l'autorité du capitaine de "Aube"
      Alors l'intention est rejetée avec le motif "organization.authority_not_conferred"
