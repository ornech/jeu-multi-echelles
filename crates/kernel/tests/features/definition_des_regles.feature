# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md. Origine : specs/noyau/definition-des-regles.md
# (validée par JF le 2026-11-25), section 4 (contrôles au chargement) et section 6 (version datée).
# Décisions : typologie-des-regles, admission-des-regles (A1 à A4), source-et-citation-des-regles (C1 à C4),
# decisions-pnj-par-regle (D2 à D4), catalogue-des-types-de-faits (F2, F4), toutes du 2026-11-25.
# Modifiées le 2026-11-26 : proprietaire-de-variable-regle-ou-fait (A2), fait-sans-lecteur-avertissement (C4).
#
# Vocabulaire : « règle » = règle déclarée chargée comme fait `rule.defined` ; « refus » = le moteur refuse de démarrer
# et nomme la cause (aucune valeur de repli).
# Restent @wip : les règles A1 et D3, sans code. JF ajoute la marque de validation après relecture.
# Les règles de jeu citées ici sont des règles d'essai : aucune valeur du monde n'est posée par ce fichier.
#
# Hors périmètre : expression du calcul d'une règle (question ouverte), schéma définitif de `rule.defined`,
# validateur d'intentions, chargeur de fichiers.

Fonctionnalité: Définition et admission des règles
  Le moteur n'accepte une règle que si ses propriétés, ses paramètres, ses faits et ses versions sont déclarés
  et cohérents. Sinon il refuse de démarrer et nomme la cause.

  @wip
  Règle: Une règle ne lit que des propriétés présentes dans les catalogues (A1)

    Exemple: Propriété lue absente du catalogue
      Étant donné une règle qui lit la propriété « usure » d'un modèle d'équipement
      Et une feuille de catalogue de modèles d'équipement sans propriété « usure »
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la feuille de catalogue de modèles d'équipement

    Exemple: Propriété lue présente
      Étant donné une règle qui lit la propriété « usure » d'un modèle d'équipement
      Et une feuille de catalogue de modèles d'équipement avec la propriété « usure »
      Quand le moteur charge les règles
      Alors le chargement est accepté

  Règle: Chaque variable du monde a exactement un propriétaire, règle ou type de fait (A2)

    Exemple: Deux règles écrivent la même variable
      Étant donné deux règles qui écrivent la variable « usure »
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la variable « usure » et les deux règles

    Exemple: Une variable lue n'a aucun propriétaire
      Étant donné une variable « usure » lue par une règle
      Et aucune règle qui écrit la variable « usure »
      Et aucun type de fait qui apporte la variable « usure »
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la variable « usure »

    Exemple: Un type de fait apporte la variable lue
      Étant donné une variable « usure » lue par une règle
      Et un seul type de fait qui apporte la variable « usure »
      Quand le moteur charge les règles
      Alors le chargement est accepté

    Exemple: Une règle écrit une variable qu'un type de fait apporte déjà
      Étant donné un type de fait qui apporte la variable « usure »
      Et une règle qui écrit la variable « usure »
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la variable « usure », le type de fait et la règle

    Exemple: Une règle écrit, une autre lit
      Étant donné une règle qui écrit la variable « usure »
      Et une autre règle qui lit la variable « usure »
      Quand le moteur charge les règles
      Alors le chargement est accepté

  Règle: Un nombre est un paramètre de donnée avec son statut (A3, C1)

    Exemple: Nombre écrit dans la forme
      Étant donné une règle dont la forme contient le nombre 3 au lieu d'un paramètre
      Quand le moteur charge les règles
      Alors le chargement est refusé

    Exemple: Paramètre sans statut
      Étant donné une règle dont un paramètre n'a pas de statut
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme le paramètre

    Exemple: Paramètre provisoire sans phénomène de remplacement
      Étant donné une règle dont un paramètre est provisoire sans phénomène de remplacement
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme le paramètre

    Exemple: Paramètre provisoire avec phénomène de remplacement
      Étant donné une règle dont un paramètre est provisoire avec son phénomène de remplacement
      Quand le moteur charge les règles
      Alors le chargement est accepté

  Règle: Une forme fictive n'est admise que sous une exception consignée (C2)

    Exemple: Forme fictive hors exception
      Étant donné une règle dont la forme est fictive sans exception consignée
      Quand le moteur charge les règles
      Alors le chargement est refusé

    Exemple: Forme fictive sous l'exception de la fiction documentée
      Étant donné une règle dont la forme est fictive et relève de la fiction documentée
      Quand le moteur charge les règles
      Alors le chargement est accepté

  Règle: Tout type de fait a un émetteur ; un type sans lecteur est signalé (C4, D4)

    Exemple: Type de fait que personne n'émet
      Étant donné un type de fait lu par une règle et émis par personne
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme le type de fait

    Exemple: Type de fait émis par le validateur d'intentions
      Étant donné un type de fait qui déclare l'émetteur « validateur d'intentions »
      Et une règle qui lit ce type de fait
      Quand le moteur charge les règles
      Alors le chargement est accepté

    Exemple: Type de fait que personne ne lit
      Étant donné un type de fait émis par une règle et lu par personne
      Quand le moteur charge les règles
      Alors le chargement est accepté
      Et un avertissement nomme le type de fait

  @wip
  Règle: Une règle n'émet que les types de faits qu'elle déclare (D3)

    Exemple: Fait émis hors des types déclarés
      Étant donné une règle qui déclare émettre le type « a » et qui émet un fait du type « b »
      Quand la règle émet ce fait
      Alors le fait est rejeté
      Et le rejet nomme le type « b »

  Règle: Les versions de types de faits sont déclarées et signalées (F2)

    Exemple: Version de type inexistante
      Étant donné une règle qui déclare lire la version 3 d'un type de fait qui n'a que deux versions
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la règle et le type de fait

    Exemple: Règle qui lit une version ancienne
      Étant donné un type de fait avec deux versions
      Et une règle qui déclare lire la version 1 de ce type
      Quand le moteur charge les règles
      Alors le chargement est accepté
      Et un avertissement nomme la règle, le type de fait et les versions 1 et 2

  Règle: Les versions d'une règle sont datées et rejouées à l'identique (A4)

    Exemple: Deux versions de règle au même tick d'entrée
      Étant donné deux versions d'une même règle avec le même tick d'entrée
      Quand le moteur charge les règles
      Alors le chargement est refusé
      Et le refus nomme la règle

    Exemple: Rejeu complet et rejeu depuis un instantané
      Étant donné une règle avec une version en vigueur au tick 0 et une autre au tick 100
      Et un monde avancé jusqu'au tick 200
      Quand le monde est rejoué en entier, puis depuis un instantané au tick 150
      Alors l'état au tick 200 est le même dans les deux cas
      Et les faits avant le tick 100 portent la première version
      Et les faits à partir du tick 100 portent la seconde version

  Règle: Un fait émis par une règle porte sa clé et sa version (D2)

    Exemple: Fait d'une règle de décision d'acteur
      Étant donné une règle de décision d'acteur de clé « k » en version 2
      Quand la règle émet un fait du monde
      Alors le fait a pour producteur la règle « k » en version 2
