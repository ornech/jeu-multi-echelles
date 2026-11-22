# language: fr
# Validation règle par règle : seules les règles marquées "Validée par JF" font foi.
# Conventions (étiquettes, nommage, formulation, découpage en fichiers) : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
# Sources : docs/decisions/2026-11-20-journal-de-bord.md (JB),
#           2026-11-21-journal-original-copie-acces.md (OC),
#           2026-11-21-succession-et-captivite.md (SC).
#
# Questions ouvertes, non spécifiées (à trancher par JF avant toute règle) :
#  Q-E. Dépendance à la juridiction : la légalité d'un contrôle, d'une saisie ou d'une interrogation
#       du robot par des autorités dépend de la juridiction (OC 6), dont le schéma n'est pas spécifié
#       (OC, points ouverts). Aucune règle sur les autorités tant qu'il ne l'est pas.
#  Q-H. Ordre du joueur au robot de consigner une entrée hors protocole : à traiter avec le module
#       d'ordres (décision de consignation réactive du robot, 2026-11-22).
#  Q-I. Capitaine hors du vaisseau dont le robot est relié à un terminal : le capitaine peut-il lire
#       l'original par ce terminal ? Source : OC 1 (« par son tableau de bord ou un terminal (chemin
#       d'interfaces) », 2026-11-21-journal-original-copie-acces.md) et
#       2026-11-21-acces-interfaces-topologie.md. Non couvert : la règle de lecture de l'original ne
#       teste que « dans le vaisseau » et « captif hors du vaisseau ».

Fonctionnalité: Journal de bord du joueur
  Le journal de bord est un document du monde où sont consignés les faits que le joueur veut conserver ;
  il est lié au vaisseau et au capitaine (OC 3). Il est rempli par le joueur et, à défaut, par le robot
  (JB : « Il est rempli : par le joueur : notes libres, hypothèses, ambitions ; à défaut, par le robot,
  pour les tâches quotidiennes de gestion d'un appareil, selon un protocole connu des robots »).
  Le joueur annote ; il n'en modifie aucune entrée (OC 8).

  Règle: Le robot consigne, par réaction, les faits que son protocole désigne, sous forme d'identifiant de message avec paramètres (JB, OC 5, consignation-reactive-du-robot ; exigence A12)
    # Validée par JF le 2026-11-22

    Exemple: Le robot consigne un décollage
      Étant donné le vaisseau "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Et le robot "R1", qui sert le journal de "Alma"
      Quand le fait "vessel.departure.occurred" est enregistré pour "Aube", depuis "B1", au tick 100
      Alors le fait "logbook.entry.recorded" est émis avec l'auteur "R1"
      Et la catégorie de l'entrée est "navigation"
      Et le message de l'entrée est "decollage"
      Et le paramètre "base" de l'entrée vaut "B1"
      Et le paramètre "tick" de l'entrée vaut 100
      Et l'entrée a pour cause le fait de décollage

    Exemple: Un fait du monde que le protocole ne désigne pas ne produit aucune entrée
      # Le protocole du robot ne désigne pas la création d'un lieu.
      Étant donné le vaisseau "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Et le robot "R1", qui sert le journal de "Alma"
      Quand le fait "place.creation.completed" est enregistré pour le lieu "Quai 7"
      Alors le fait "place.creation.completed" est bien enregistré
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

  Règle: Une entrée de personnage est une affirmation structurée : le moteur l'enregistre sans vérifier qu'elle est vraie (JB point 2, entrees-structurees-du-journal)
    # Validée par JF le 2026-11-22
    # Mensonge par ajout : décision de JF du 2026-11-22. Le type affirmé doit être affirmable dans la catégorie,
    # et l'affirmation, même fausse, doit être conforme au schéma du type affirmé (ses paramètres).

    Exemple: Alma affirme un décollage qui n'a pas eu lieu
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "Aube" et "base" valant "B1"
      Alors le fait "logbook.entry.recorded" est émis avec l'auteur "Alma"
      Et la catégorie de l'entrée est "navigation"
      Et l'entrée affirme le type "vessel.departure.occurred"
      Et aucun fait "vessel.departure.occurred" n'est enregistré

    Exemple: Un type non affirmable dans la catégorie est rejeté
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "character.death.occurred"
      Alors l'intention est rejetée avec le motif "logbook.claim_not_claimable"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

    Exemple: Une affirmation mal formée est rejetée
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec le paramètre "base" valant "B1"
      Alors l'intention est rejetée avec le motif "logbook.claim_malformed"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

    Exemple: Une valeur de mauvaise nature est rejetée
      # Le paramètre "vessel" attend l'identifiant d'un vaisseau ; "B1" est un lieu.
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "B1" et "base" valant "B1"
      Alors l'intention est rejetée avec le motif "logbook.claim_malformed"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

  Règle: Seul le détenteur des droits écrit dans son journal, depuis le lieu d'une interface reliée au journal ; c'est la condition de la lecture (acces-interfaces-topologie, auteurs-du-journal)
    # Validée par JF le 2026-11-22
    # Droits avant lieu : un personnage sans droits reçoit toujours le même motif, où qu'il soit ;
    # le refus ne révèle rien de l'emplacement du journal. Seul le détenteur peut recevoir le refus de lieu.

    Exemple: Le détenteur, dans le vaisseau, écrit dans son journal
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "Aube" et "base" valant "B1"
      Alors le fait "logbook.entry.recorded" est émis avec l'auteur "Alma"

    Exemple: Un autre personnage, dans le vaisseau, n'écrit pas dans le journal
      Étant donné le vaisseau "Aube"
      Et "Boris" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Boris" ajoute au journal de "Alma" une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "Aube" et "base" valant "B1"
      Alors l'intention est rejetée avec le motif "logbook.author_not_rights_holder"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

    Exemple: Un autre personnage, à la base, n'écrit pas dans le journal
      Étant donné le vaisseau "Aube"
      Et "Boris" se trouve à "B1"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Boris" ajoute au journal de "Alma" une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "Aube" et "base" valant "B1"
      Alors l'intention est rejetée avec le motif "logbook.author_not_rights_holder"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

    Exemple: Le détenteur, à la base, n'écrit pas dans son journal
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve à "B1"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" ajoute à son journal une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" avec les paramètres "vessel" valant "Aube" et "base" valant "B1"
      Alors l'intention est rejetée avec le motif "logbook.original_unreachable"
      Et le journal de "Alma" ne reçoit aucune nouvelle entrée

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
  Règle: L'original est dans le vaisseau, lisible en entier par le capitaine dans le vaisseau ; il ne l'est pas par le capitaine captif hors du vaisseau (OC 1, SC 9)

    Exemple: Le capitaine lit l'original depuis le vaisseau
      Étant donné le vaisseau "Aube" avec son capitaine "Alma" et son robot "R1"
      Et "Alma" se trouve dans "Aube"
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
