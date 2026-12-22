# language: fr
# Non validée : proposée par Claude le 2026-12-12 (boucle acceptation, chargement, voyage, déchargement, paiement).
# Origine : specs/noyau/reception-et-paiement.md, specs/noyau/manutention-et-chargement.md

Fonctionnalité: Boucle du contrat de livraison

  Règle: Le geste de retrait du joueur à la destination livre et paie

    Scénario: Retrait par transfert chez le destinataire
      Étant donné un contrat accepté dont le conteneur est à bord, à la station destinataire
      Quand le conteneur est sorti de la soute par un transfert
      Alors le contrat est clôturé
      Et le paiement plein, frais de trajet et part d'équipage déduits, est versé une seule fois au compte personnel

    Scénario: Retrait par transfert hors de la destination
      Étant donné un contrat accepté dont le conteneur est à bord, à une autre station
      Quand le conteneur est sorti de la soute par un transfert
      Alors le contrat reste actif
      Et aucun paiement n'est versé
