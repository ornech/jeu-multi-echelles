# language: fr
# Validée par JF le 2026-12-18 ; à déplacer dans crates/kernel/tests/features/ après validation.
# Origine : specs/noyau/quete-du-colis-personnel.md

@validated
Fonctionnalité: Quête du colis personnel

  Contexte:
    Étant donné un gabarit de quête "colis_personnel" avec un délai de livraison de 20 jours
    Et une validité de demande de 5 jours
    Et une récompense possible "montre_ancienne"
    Et deux stations "ceres_habitat" et "vesta_station" avec chacune une cohorte de 1000 habitants

  Règle: Une demande matérialise deux habitants sans changer l'effectif total

    Scénario: Publication d'une demande
      Quand le monde publie une demande "colis_personnel" à "ceres_habitat"
      Alors un demandeur nommé est matérialisé à "ceres_habitat"
      Et un destinataire nommé est matérialisé à "vesta_station"
      # Vesta publie aussi sa demande, dont le destinataire est tiré à Cérès.
      Et la cohorte de "ceres_habitat" compte 998 habitants
      Et l'effectif total des habitants est inchangé

    Scénario: Une station ne dépasse pas son nombre de demandes ouvertes
      Étant donné une demande "colis_personnel" ouverte à "ceres_habitat"
      Quand le tirage de la période suivante a lieu à "ceres_habitat"
      Alors aucune nouvelle demande n'est publiée à "ceres_habitat"

    Scénario: Chaque station habitée a une demande dès le départ
      Quand le monde démarre
      Alors chaque station a une demande ouverte

    Scénario: Reproductibilité des demandes
      Étant donné deux mondes de même racine de hasard
      Quand les deux avancent de 30 jours
      Alors ils publient les mêmes demandes avec les mêmes habitants

  Règle: Accepter crée le colis, propriété du demandeur, porté par le personnage

    Scénario: Acceptation au hall
      Étant donné une demande "colis_personnel" ouverte à "ceres_habitat"
      Et le personnage dans le hall de "ceres_habitat"
      Quand le personnage accepte la demande
      Alors le personnage porte un colis dont le propriétaire est le demandeur
      Et l'échéance de la quête est dans 20 jours

    Scénario: Une demande prise est aussitôt remplacée
      Étant donné une demande "colis_personnel" ouverte à "ceres_habitat"
      Et le personnage dans le hall de "ceres_habitat"
      Quand le personnage accepte la demande
      Et le monde avance d'un tick
      Alors "ceres_habitat" a de nouveau une demande ouverte

    Scénario: Acceptation refusée hors du hall
      Étant donné une demande "colis_personnel" ouverte à "ceres_habitat"
      Et le personnage dans le hall de "vesta_station"
      Quand le personnage accepte la demande
      Alors l'acceptation est refusée

    Scénario: Une demande déjà prise ne s'accepte plus
      Étant donné une demande "colis_personnel" déjà acceptée par un autre personnage
      Quand le personnage accepte la demande
      Alors l'acceptation est refusée

  Règle: La remise transfère le colis et donne la récompense

    Scénario: Remise au destinataire
      Étant donné une quête acceptée par le personnage
      Et le personnage dans le hall de "vesta_station" avec le destinataire présent
      Quand le personnage remet le colis
      Alors le destinataire possède et porte le colis
      Et le personnage possède une "montre_ancienne"
      Et la quête est terminée par la remise

    Scénario: Pas de récompense si le destinataire est absent
      Étant donné une quête acceptée par le personnage
      Et le destinataire mort
      Quand le personnage remet le colis
      Alors la remise est refusée
      Et le personnage ne reçoit aucune récompense

  Règle: Le temps clôt les demandes et les quêtes

    @simplification
    Scénario: Une demande non prise expire
      Étant donné une demande "colis_personnel" ouverte à "ceres_habitat"
      Quand 5 jours passent sans acceptation
      Alors la demande est expirée

    @simplification
    Scénario: L'échec ne change que l'étape
      Étant donné une quête acceptée par le personnage
      Quand 20 jours passent sans remise
      Alors la quête est échouée
      Et le personnage porte toujours le colis
      Et le propriétaire du colis est toujours le demandeur
