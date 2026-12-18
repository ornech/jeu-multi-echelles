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
