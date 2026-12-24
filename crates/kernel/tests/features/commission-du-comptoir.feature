# language: fr
# Règle approuvée par JF le 2026-12-16, specs/noyau/accueil-commercial-police-et-ambiance.md
@commission_comptoir
Fonctionnalité: Commission du comptoir vendeur
  Scénario: Le vendeur reçoit sa commission au règlement du transport
    Étant donné un contrat personnel avec une commission de 9 pour cent pour le vendeur
    Quand le personnage livre le contrat
    Alors le compte du personnage contient 182 crédits
    Et le vendeur reçoit 18 crédits de commission
    Et le total des crédits est inchangé

  Scénario: Les comptes vides enregistrent les dettes sans créer de crédits
    Étant donné une commission due avec une station sans crédits et un transporteur sans crédits
    Quand le personnage livre le contrat
    Alors le compte du personnage contient 0 crédit
    Et la station doit 200 crédits au personnage
    Et le transporteur doit 18 crédits au vendeur sans création de monnaie

  # Grille validée par JF le 2026-12-22, specs/noyau/contractualisation.md, section 3.1
  Plan du scénario: Le transporteur paie à la station d'arrivée son trajet, puis son équipage
    Étant donné un contrat personnel avec une commission de 9 pour cent pour le vendeur
    Et des frais de trajet de <trajet> crédits et une part d'équipage de 500 pour mille entre les deux stations
    Quand le personnage livre le contrat
    Alors le compte du personnage contient <gain> crédits
    Et le vendeur reçoit 18 crédits de commission
    Et le total des crédits est inchangé

    Exemples:
      | trajet | gain |
      | 50     | 66   |
      | 500    | 0    |

  # Réponse de JF du 2026-12-24 : la part de l'équipage n'est due que s'il y a un équipage
  Scénario: Un transporteur seul à bord garde la part de l'équipage
    Étant donné un contrat personnel avec une commission de 9 pour cent pour le vendeur, sans équipage à bord
    Et des frais de trajet de 50 crédits et une part d'équipage de 500 pour mille entre les deux stations
    Quand le personnage livre le contrat
    Alors le compte du personnage contient 132 crédits
    Et le total des crédits est inchangé

  Scénario: Les joueurs de l'équipage se partagent sa part
    Étant donné un contrat personnel avec une commission de 9 pour cent pour le vendeur, sans équipage à bord
    Et des frais de trajet de 50 crédits et une part d'équipage de 500 pour mille entre les deux stations
    Et deux joueurs ont rejoint l'équipage
    Quand le personnage livre le contrat
    Alors le compte du personnage contient 66 crédits
    Et chaque joueur de l'équipage reçoit 33 crédits
    Et le total des crédits est inchangé
