# language: fr
# Les deux règles sont validées par JF le 2026-11-22 (vérifiées, dont une mutation de JF sur l'ordre « droits avant lieu »).
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : décisions de JF du 2026-11-22
# (squelette client–serveur–noyau, point 5) ; specs/noyau/squelette.md, squelette-protocole.md.
#
# Cette règle de lecture remplace la règle 4 de journal_de_bord.feature, retirée avec l'accord de JF (une seule règle par sujet).
#  - La condition de lecture est la même que celle de l'écriture (règle 3 de journal_de_bord : détenteur des droits,
#    dans le lieu de l'original) ; le cas « captif hors du vaisseau » se dit « détenteur hors du lieu de l'original ».
#  - Motif « logbook.reader_not_rights_holder » (symétrique de « logbook.author_not_rights_holder »). Pour un personnage
#    qui n'est pas détenteur, le refus est identique que le journal existe ou non (aucun oracle d'existence).
#  - Hors périmètre : la lecture d'une copie et celle par les ravisseurs (règles 5 et 6 de journal_de_bord.feature, @wip).
#
# Question ouverte, non spécifiée (à trancher par JF avant toute règle) :
#  Q-I. Capitaine hors du vaisseau dont le robot est relié à un terminal : le capitaine peut-il lire
#       l'original par ce terminal ? Source : OC 1 (« par son tableau de bord ou un terminal (chemin
#       d'interfaces) », 2026-11-21-journal-original-copie-acces.md) et
#       2026-11-21-acces-interfaces-topologie.md. Non couvert : les règles ci-dessous ne testent que
#       « dans le lieu de l'original » et « ailleurs ».

Fonctionnalité: Lecture du journal et position du personnage
  Deux requêtes du joueur, sans effet sur le monde : lire son journal et savoir où l'on est.
  Une requête n'émet aucun fait (workflow-gherkin, section 2).

  Règle: Seul le détenteur des droits lit son journal, depuis le lieu de l'original, aux mêmes conditions que pour y écrire (règle 3 de journal_de_bord ; OC 1, auteurs-du-journal)
    # Validée par JF le 2026-11-22
    # Droits avant lieu, comme pour l'écriture : un personnage sans droits reçoit toujours le même motif,
    # où qu'il soit ; seul le détenteur peut recevoir le refus de lieu.

    Exemple: Le détenteur, dans le vaisseau, lit son journal
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Et une entrée de catégorie "navigation" affirmant "vessel.departure.occurred" dans le journal de "Alma"
      Quand "Alma" lit son journal
      Alors la requête retourne l'intégralité des entrées du journal
      Et aucun fait n'est émis

    Exemple: Un autre personnage, dans le vaisseau, ne lit pas le journal
      Étant donné le vaisseau "Aube"
      Et "Gabriel" se trouve dans "Aube"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Gabriel" lit le journal de "Alma"
      Alors la requête est refusée avec le motif "logbook.reader_not_rights_holder"

    Exemple: Un autre personnage, à la base, ne lit pas le journal
      Étant donné le vaisseau "Aube"
      Et "Gabriel" se trouve à "B1"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Gabriel" lit le journal de "Alma"
      Alors la requête est refusée avec le motif "logbook.reader_not_rights_holder"

    Exemple: Le détenteur, à la base, ne lit pas son journal
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve à "B1"
      Et le journal de "Alma", dont l'original est dans "Aube"
      Quand "Alma" lit son journal
      Alors la requête est refusée avec le motif "logbook.original_unreachable"

    Exemple: Un journal inexistant se refuse comme un journal dont on n'a pas les droits
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Quand "Alma" lit le journal numéro 999
      Alors la requête est refusée avec le motif "logbook.reader_not_rights_holder"

  Règle: Un personnage connaît le lieu où il se trouve (OC 1, acces-interfaces-topologie)
    # Validée par JF le 2026-11-22
    # Source : le lieu du personnage est celui de son fait de création (aucun fait de déplacement
    # n'existe encore, etapes.md, section F). La requête retourne des identifiants de lieu, rien d'autre :
    # ni les autres occupants, ni les faits.

    Exemple: Le personnage dans le vaisseau connaît son lieu
      Étant donné le vaisseau "Aube"
      Et "Alma" se trouve dans "Aube"
      Quand "Alma" demande où elle se trouve
      Alors la requête retourne le lieu de "Aube"
      Et aucun fait n'est émis

    Exemple: Le personnage à la base connaît son lieu
      Étant donné le vaisseau "Aube"
      Et "Gabriel" se trouve à "B1"
      Quand "Gabriel" demande où il se trouve
      Alors la requête retourne le lieu "B1"
      Et aucun fait n'est émis

    Exemple: Un personnage inexistant n'a pas de position
      Étant donné le vaisseau "Aube"
      Quand le personnage numéro 999 demande où il se trouve
      Alors la requête est refusée avec le motif "character.unknown"
