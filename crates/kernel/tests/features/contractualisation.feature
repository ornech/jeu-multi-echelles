# language: fr
# Validée par JF le 2026-12-10 ; scénarios joués sur le monde de départ unique (data/monde-depart),
# sans monde de test : l'offre est celle des données (30000 kg de sucre, de la station 1 à la station 2).
# Montants mis à jour le 2026-12-22 : fret de la grille validée par JF (0,1 crédit par kg dans une même région).
# Origine : specs/noyau/contractualisation.md

@validated @simplification
Fonctionnalité: Contractualisation des livraisons

  Contexte:
    Étant donné le monde de départ et son offre de 30000 kg de sucre

  Règle: Une offre se fractionne en contrats fils indépendants

    Scénario: Acceptation d'une partie de l'offre
      Quand le transporteur du monde accepte 3000 kg de l'offre
      Alors un contrat fils de 3000 kg payé 300 crédits existe
      Et la quantité restante de l'offre est de 27000 kg

    Scénario: Quantité sous le minimum refusée
      Quand le transporteur du monde accepte 200 kg de l'offre
      Alors l'acceptation est refusée pour quantité insuffisante

    Scénario: Le reste de l'offre s'accepte même sous le minimum
      Étant donné 29800 kg de l'offre déjà acceptés
      Quand le transporteur du monde accepte 200 kg de l'offre
      Alors un contrat fils de 200 kg payé 20 crédits existe
      Et la quantité restante de l'offre est de 0 kg

    Scénario: L'expiration de l'offre n'annule pas les fils acceptés
      Étant donné 3000 kg de l'offre acceptés tard dans sa validité
      Quand l'offre expire
      Alors la quantité restante de l'offre est de 0 kg
      Et le contrat fils de 3000 kg est toujours accepté

  Règle: L'organisation qui contrôle le lieu d'offre fixe la caution

    Scénario: Caution prélevée et bloquée
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 100 millièmes
      Et un transporteur dont le solde est de 1000 crédits
      Quand le transporteur du monde accepte 3000 kg de l'offre
      Alors la caution du contrat fils est de 30 crédits
      Et le solde disponible du transporteur est de 970 crédits
      Et le total des crédits est inchangé

    Scénario: Zone sans caution
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 0 millième
      Et un transporteur dont le solde est de 0 crédit
      Quand le transporteur du monde accepte 3000 kg de l'offre
      Alors un contrat fils de 3000 kg payé 300 crédits existe

    Scénario: Fonds insuffisants pour la caution
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 100 millièmes
      Et un transporteur dont le solde est de 10 crédits
      Quand le transporteur du monde accepte 3000 kg de l'offre
      Alors l'acceptation est refusée pour caution non couverte

  Règle: Le retard est pénalisé sur la caution, le défaut la fait perdre

    Scénario: Livraison à l'heure
      Étant donné 3000 kg de l'offre acceptés au taux de caution de 100 millièmes
      Quand le transporteur livre avant l'échéance
      Alors le transporteur a récupéré sa caution de 30 crédits
      Et la station destinataire n'a reçu aucune pénalité
      Et le transporteur a reçu le paiement de 300 crédits

    Scénario: Livraison en retard
      Étant donné 3000 kg de l'offre acceptés au taux de caution de 200 millièmes
      Quand le transporteur livre au cours de la 1re période de retard
      Alors la station destinataire a reçu une pénalité de 30 crédits
      Et le transporteur a récupéré 30 crédits de sa caution de 60 crédits
      Et le transporteur a reçu le paiement de 300 crédits
      Et le total des crédits est inchangé

    Scénario: Pénalité plafonnée à la caution
      Étant donné 3000 kg de l'offre acceptés au taux de caution de 100 millièmes
      Quand le transporteur livre au cours de la 2e période de retard
      Alors la station destinataire a reçu une pénalité de 30 crédits
      Et le transporteur a récupéré 0 crédit de sa caution de 30 crédits

    Scénario: Défaut après le délai de retard maximal
      Étant donné 3000 kg de l'offre acceptés au taux de caution de 100 millièmes
      Quand le délai de retard maximal est dépassé sans livraison
      Alors le contrat fils est en défaut
      Et la station destinataire a reçu les 30 crédits de caution
      Et une livraison du contrat fils est refusée
      Et aucun paiement n'a été émis pour ce contrat fils

    Scénario: Le défaut d'un fils n'affecte pas les autres
      Étant donné deux contrats fils de la même offre acceptés à des moments différents
      Quand le premier passe en défaut
      Alors le second est toujours accepté
      Et sa caution est inchangée

  Règle: Le monde attribue les offres par fractions

    Scénario: Le monde attribue l'offre aux transporteurs autonomes
      Étant donné aucune acceptation de l'offre par un personnage
      Et un transporteur autonome disposant d'un compte
      Quand le monde passe l'échéance d'attribution de l'offre
      Alors la quantité restante de l'offre est de 20000 kg
      Et chaque contrat fils attribué est de 500 kg au moins ou égal au reste

    Scénario: Reproductibilité
      Étant donné une offre acceptée par fractions puis livrée avec retard
      Quand le monde est rejoué avec la même racine de hasard
      Alors les soldes et les contrats sont identiques
