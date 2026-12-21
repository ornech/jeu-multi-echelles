# language: fr
# Origine : specs/noyau/repas-payant-a-la-cantine.md.
# Règles choisies par JF dans la conversation : un crédit symbolique, faction au contrôle,
# consommation couverte par la cohorte. Les montants des fixtures sont des CHOIX FICTIFS.
Fonctionnalité: Paiement d'un plateau repas à la cantine

  @simplification
  Scénario: Le joueur paie un crédit à la faction sans consommer individuellement de denrées
    Étant donné un client de cantine avec 2 crédits disponibles
    Quand le client commande son plateau à la cantine
    Alors le solde cantine du joueur est 1 crédits
    Et la faction contrôlant la cantine reçoit 1 crédits
    Et ce repas ne produit aucun prélèvement individuel de denrées

  @simplification
  Scénario: Un joueur sans crédit ne reçoit pas de plateau à crédit
    Étant donné un client de cantine avec 0 crédits disponibles
    Quand le client commande son plateau à la cantine
    Alors la commande de repas est refusée sans créer de dette ni de plateau
    Et le solde cantine du joueur est 0 crédits
