# language: fr
# Origine : specs/noyau/repas-payant-a-la-cantine.md.
# Règles choisies par JF dans la conversation : paiement au compte de la station (grille du 2026-12-21),
# consommation couverte par la cohorte. Les montants des fixtures sont des CHOIX FICTIFS.
Fonctionnalité: Paiement d'un plateau repas à la cantine

  @simplification
  Scénario: Le joueur paie son repas à la station sans consommer individuellement de denrées
    Étant donné un client de cantine avec 2 crédits disponibles
    Quand le client commande son plateau à la cantine
    Alors le solde cantine du joueur est 1 crédits
    Et le compte de la station reçoit 1 crédits
    Et ce repas ne produit aucun prélèvement individuel de denrées

  @simplification
  Scénario: Un joueur sans crédit ne reçoit pas de plateau à crédit
    Étant donné un client de cantine avec 0 crédits disponibles
    Quand le client commande son plateau à la cantine
    Alors la commande de repas est refusée sans créer de dette ni de plateau
    Et le solde cantine du joueur est 0 crédits
