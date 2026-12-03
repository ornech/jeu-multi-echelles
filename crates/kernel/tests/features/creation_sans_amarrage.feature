# language: fr
Fonctionnalité: Création de vaisseaux sans amarrage
  Source : specs/noyau/creation-sans-amarrage.md ; proposition à valider par JF.
  Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.

  @wip @simplification
  Règle: Un vaisseau peut être créé avec un repère extérieur approximatif

    Exemple: Création sans quai ni trajectoire
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un lieu extérieur existant
      Quand le vaisseau est créé sans amarrage avec ce lieu extérieur comme repère approximatif
      Alors son lieu intérieur est constitué par le vaisseau
      Et son repère approximatif est conservé
      Et l'équipage exploite le vaisseau dès sa création
      Et aucun amarrage ni aucune trajectoire ne sont enregistrés pour le vaisseau

    Exemple: Repère extérieur inconnu
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un lieu extérieur inexistant
      Quand le vaisseau est créé sans amarrage avec ce lieu extérieur comme repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

    Exemple: Repère extérieur absent
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés et un lieu intérieur libre
      Quand le vaisseau est créé sans amarrage ni repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

    Exemple: Le lieu intérieur ne peut pas être le repère extérieur
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés et un lieu intérieur libre
      Quand le vaisseau est créé sans amarrage avec son lieu intérieur comme repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

    Exemple: Équipage sans membre
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, aucun membre, un lieu intérieur libre et un lieu extérieur existant
      Quand le vaisseau est créé sans amarrage avec ce lieu extérieur comme repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

    Exemple: Membre déjà affecté à un autre équipage
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, un membre déjà affecté à un autre équipage, un lieu intérieur libre et un lieu extérieur existant
      Quand le vaisseau est créé sans amarrage avec ce lieu extérieur comme repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

  @wip
  Règle: Le fait de création indique soit un quai soit un repère approximatif

    Exemple: Création à quai avec son équipage
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre et un quai existant
      Quand le vaisseau est créé à ce quai
      Alors le vaisseau est amarré à ce quai
      Et l'équipage exploite le vaisseau dès sa création

    Exemple: Quai et repère approximatif à la création
      Étant donné un propriétaire, une classe, un identifiant d'équipage libre, des membres existants non affectés, un lieu intérieur libre, un quai et un lieu extérieur existants
      Quand le vaisseau est créé avec le quai et le repère approximatif
      Alors la création du vaisseau est refusée avec un motif explicite

  @wip
  Règle: Les immatriculations initiales du monde de départ sont uniques et servent de nom initial

    Exemple: Identités distinctes
      Étant donné deux vaisseaux initiaux d'immatriculations distinctes utilisées comme noms initiaux
      Quand le monde de départ est chargé
      Alors le contrôle des immatriculations est accepté

    Exemple: Immatriculation en double
      Étant donné deux vaisseaux initiaux avec la même immatriculation
      Quand le monde de départ est chargé
      Alors le chargement est refusé avec un motif explicite

    Exemple: Nom initial différent de l'immatriculation
      Étant donné un vaisseau initial dont le nom diffère de son immatriculation
      Quand le monde de départ est chargé
      Alors le chargement est refusé avec un motif explicite

  @wip @simplification
  Règle: Le repère ne permet pas de déduire une position ni un départ

    Exemple: Consultation du repère
      Étant donné un vaisseau avec un repère approximatif
      Quand son repère approximatif est demandé
      Alors le repère enregistré est retourné
      Et la demande n'enregistre aucun fait

    Exemple: Position précise inconnue
      Étant donné un vaisseau avec un repère approximatif
      Quand sa position précise est demandée
      Alors la demande est refusée avec un motif explicite
      Et la demande n'enregistre aucun fait

    Exemple: Départ sans position résolue
      Étant donné un vaisseau avec un repère approximatif et une destination existante
      Quand la destination est programmée pour ce vaisseau
      Alors la programmation est refusée avec un motif explicite
      Et le repère approximatif du vaisseau reste inchangé

    Exemple: Intention de départ sans position résolue
      Étant donné un vaisseau avec un repère approximatif et une destination existante
      Quand une intention de départ du vaisseau vers cette destination est soumise
      Alors l'intention est rejetée avec un motif explicite
      Et un fait « action.failed » est enregistré
      Et le repère approximatif du vaisseau reste inchangé

    Exemple: Amarrage sans position résolue
      Étant donné un vaisseau avec un repère approximatif et une station existante
      Quand un amarrage du vaisseau à cette station est enregistré
      Alors l'amarrage est refusé avec un motif explicite
      Et le repère approximatif du vaisseau reste inchangé

  @wip @simplification
  Règle: La localisation détaillée est établie par un fait explicite

    Exemple: Résolution sans quai
      Étant donné un vaisseau avec un repère approximatif et un corps central existant
      Quand le moteur enregistre sa localisation détaillée au temps du monde 120000
        | x (m) | y (m) | vitesse x (mm/s) | vitesse y (mm/s) |
        | 10    | 20    | 2                 | -3                |
      Alors sa localisation détaillée est connue au temps du monde 120000
        | x (m) | y (m) | vitesse x (mm/s) | vitesse y (mm/s) |
        | 10    | 20    | 2                 | -3                |
      Et aucun amarrage ni aucune trajectoire ne sont enregistrés pour le vaisseau

    Exemple: Corps central inconnu
      Étant donné un vaisseau avec un repère approximatif et un corps central inexistant
      Quand le moteur enregistre sa localisation détaillée au temps du monde 120000
        | x (m) | y (m) | vitesse x (mm/s) | vitesse y (mm/s) |
        | 10    | 20    | 2                 | -3                |
      Alors la résolution est refusée avec un motif explicite
      Et le repère approximatif du vaisseau reste inchangé

    Exemple: Pas de deuxième résolution du repère initial
      Étant donné un vaisseau dont la localisation approximative a été résolue
      Quand le moteur enregistre sa localisation détaillée au temps du monde 120000
        | x (m) | y (m) | vitesse x (mm/s) | vitesse y (mm/s) |
        | 10    | 20    | 2                 | -3                |
      Alors la résolution est refusée avec un motif explicite
