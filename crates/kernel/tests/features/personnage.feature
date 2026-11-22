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

Fonctionnalité: Un seul personnage par joueur
  Un joueur contrôle un seul personnage, jamais plusieurs (PU 1). La transmission du journal de bord
  est le seul moyen d'en changer (PU 2).

  @wip
  Règle: Un joueur contrôle un seul personnage (PU 1, 2)

    Exemple: Le joueur contrôle le successeur après l'abandon
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Boris" est membre de l'équipage et désigné successeur par les statuts
      Quand le joueur d'"Alma" abandonne son personnage
      Alors le fait "player.control.reassigned" est émis du personnage "Alma" au personnage "Boris"
      Et le joueur contrôle "Boris" et non "Alma"

    Exemple: Un joueur ne prend pas un second personnage
      Étant donné le joueur "J" contrôle le personnage "Alma"
      Quand le joueur "J" demande à contrôler le personnage "Boris"
      Alors l'intention est rejetée avec le motif "player.second_character"
