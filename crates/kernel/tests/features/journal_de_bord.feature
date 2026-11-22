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

Fonctionnalité: Journal de bord du joueur
  Le journal de bord est un document du monde où sont consignés les faits que le joueur veut conserver ;
  il est lié au vaisseau et au capitaine (OC 3). Il est rempli par le joueur et, à défaut, par le robot
  (JB : « Il est rempli : par le joueur : notes libres, hypothèses, ambitions ; à défaut, par le robot,
  pour les tâches quotidiennes de gestion d'un appareil, selon un protocole connu des robots »).
  Le joueur annote ; il n'en modifie aucune entrée (OC 8).

  Règle: Les entrées du robot sont des identifiants de message avec paramètres (JB, OC 5 ; exigence A12)

    Exemple: Le robot consigne un décollage
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et le décollage de "Aube" depuis "B1" au tick 100 est enregistré
      Quand le robot "R1" consigne le message "decollage" avec les paramètres "base=B1;tick=100"
      Alors le fait "logbook.entry.recorded" est émis dans le journal de "Aube"
      Et l'entrée a pour auteur "R1"

    Exemple: Le robot ne consigne pas de texte libre
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Quand le robot "R1" consigne le texte libre "décollage réussi"
      Alors l'intention est rejetée avec le motif "logbook.free_text_entry"
      Et le journal de "Aube" ne contient aucune nouvelle entrée

  @wip
  Règle: Le joueur peut ajouter une entrée fausse ; le robot de base tient un journal fidèle (JB, point 2)
    # Mensonge par ajout : décision de JF du 2026-11-22 (retour sur la Phase 3, Q1).

    Exemple: Le joueur ajoute une entrée fausse
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et aucun décollage de "Aube" n'est enregistré
      Quand le capitaine "Alma" ajoute le message "decollage" avec les paramètres "base=B1;tick=100"
      Alors le fait "logbook.entry.recorded" est émis dans le journal de "Aube"
      Et l'entrée a pour auteur "Alma"

    Exemple: Le robot de base n'ajoute pas d'entrée fausse
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et aucun décollage de "Aube" n'est enregistré
      Quand le robot "R1" consigne le message "decollage" avec les paramètres "base=B1;tick=100"
      Alors l'intention est rejetée avec le motif "robot.false_entry"

  @wip
  Règle: Une entrée existante n'est ni modifiable ni supprimable, par le joueur comme par le robot ; elle est seulement annotable (OC 8)
    # OC 8 prévaut sur « falsifié par le joueur » pour la modification ; l'ajout reste permis (règle précédente).

    Exemple: Le joueur annote une entrée
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et une entrée "e1" du robot dans le journal de "Aube"
      Quand le capitaine "Alma" annote l'entrée "e1" avec la note "soupçon de dérive"
      Alors le fait "logbook.entry.annotated" est émis, séparé de l'entrée "e1"
      Et l'annotation a pour auteur "Alma"
      Et l'entrée "e1" est inchangée

    Exemple: Le joueur ne peut pas modifier une entrée
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et une entrée "e1" du robot dans le journal de "Aube"
      Quand le capitaine "Alma" modifie l'entrée "e1"
      Alors l'intention est rejetée avec le motif "logbook.entry_immutable"

    Exemple: Le joueur ne peut pas supprimer une entrée
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et une entrée "e1" du robot dans le journal de "Aube"
      Quand le capitaine "Alma" supprime l'entrée "e1"
      Alors l'intention est rejetée avec le motif "logbook.entry_immutable"

    Exemple: Le robot ne peut pas modifier une entrée
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et une entrée "e1" du robot dans le journal de "Aube"
      Quand le robot "R1" modifie l'entrée "e1"
      Alors l'intention est rejetée avec le motif "logbook.entry_immutable"

  @wip
  Règle: L'original est dans le vaisseau, lisible en entier par le capitaine via un chemin d'interfaces (OC 1, SC 9)

    Exemple: Le capitaine lit l'original depuis le vaisseau
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" est à bord de "Aube"
      Quand le capitaine "Alma" lit l'original du journal de "Aube"
      Alors la requête retourne l'intégralité des entrées de l'original
      Et aucun fait n'est émis

    Exemple: Le capitaine captif hors du vaisseau ne lit pas l'original
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" est captive hors de "Aube"
      Quand le capitaine "Alma" lit l'original du journal de "Aube"
      Alors la requête est refusée avec le motif "logbook.original_unreachable"

  @wip
  Règle: Le robot détient une copie datée de sa dernière synchronisation (OC 2, SC 9)

    Exemple: La copie ne contient que ce qui précède la dernière synchronisation
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et le robot "R1" s'est synchronisé au tick 100
      Et une entrée "e2" a été consignée au tick 150
      Quand le capitaine "Alma" lit la copie du robot "R1"
      Alors la requête retourne une copie datée de la synchronisation 100
      Et la copie ne contient pas l'entrée "e2"
      Et aucun fait n'est émis

    Exemple: Le capitaine captif sans son robot ne lit pas la copie
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" est captive en un lieu où "R1" n'est pas
      Quand le capitaine "Alma" lit la copie du robot "R1"
      Alors la requête est refusée avec le motif "robot.not_with_captain"

  @wip
  Règle: Les ravisseurs ne lisent pas la copie du robot capturé avec le capitaine ; le capitaine, lui, la lit (SC 7, 8, 9)

    Exemple: Le capitaine captif lit la copie du robot capturé avec lui
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" est captive des ravisseurs "K" avec le robot "R1"
      Quand le capitaine "Alma" lit la copie du robot "R1"
      Alors la requête retourne une copie datée de sa dernière synchronisation
      Et aucun fait n'est émis

    Exemple: Les ravisseurs ne lisent pas la copie
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" est captive des ravisseurs "K" avec le robot "R1"
      Quand les ravisseurs "K" lisent la copie du robot "R1"
      Alors la requête est refusée avec le motif "logbook.copy_tamper_proof"
