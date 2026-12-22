# language: fr
# Origine : specs/noyau/repos-et-soins-locaux.md, section des soins payants.
# Règle choisie par JF (grille du commerce) : la clinique soigne toujours et prend ce que le
# personnage possède, jusqu'au prix. Les montants des fixtures sont des CHOIX FICTIFS.
Fonctionnalité: Paiement d'un soin à la clinique

  @simplification
  Plan du scénario: La clinique soigne toujours et prend au plus ce que le patient possède
    Étant donné un patient à la clinique avec <avoir> crédits disponibles pour un soin à 150 crédits
    Quand le patient demande un soin
    Alors le soin est donné et il reste <reste> crédits au patient
    Et le compte de la station reçoit <paye> crédits

    Exemples:
      | avoir | reste | paye |
      | 200   | 50    | 150  |
      | 40    | 0     | 40   |
      | 0     | 0     | 0    |
