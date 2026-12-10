# language: fr
# Validée par JF le 2026-12-10 ; à déplacer dans crates/kernel/tests/features/ après validation.
# Origine : specs/noyau/contractualisation.md

@validated @simplification
Fonctionnalité: Contractualisation des livraisons

  Contexte:
    Étant donné le tarif de fret de "metal" fixé à 1 crédit par kg
    Et une quantité minimale d'acceptation de 500 kg
    Et un taux de pénalité de 100 millièmes du paiement par période de retard
    Et un délai de retard maximal de 3 périodes

  Règle: Une offre se fractionne en contrats fils indépendants

    Scénario: Acceptation d'une partie de l'offre
      Étant donné une offre de 10000 kg de "metal"
      Quand un transporteur accepte 3000 kg de l'offre
      Alors un contrat fils de 3000 kg payé 3000 crédits existe
      Et la quantité restante de l'offre est de 7000 kg

    Scénario: Quantité sous le minimum refusée
      Étant donné une offre de 10000 kg de "metal"
      Quand un transporteur accepte 200 kg de l'offre
      Alors l'acceptation est refusée pour quantité insuffisante

    Scénario: Le reste de l'offre s'accepte même sous le minimum
      Étant donné une offre de 10000 kg de "metal" dont 9800 kg sont déjà acceptés
      Quand un transporteur accepte 200 kg de l'offre
      Alors un contrat fils de 200 kg payé 200 crédits existe
      Et la quantité restante de l'offre est de 0 kg

    Scénario: L'expiration de l'offre n'annule pas les fils acceptés
      Étant donné une offre de 10000 kg de "metal" dont 3000 kg sont déjà acceptés
      Quand l'offre expire
      Alors la quantité restante de l'offre est de 0 kg
      Et le contrat fils de 3000 kg est toujours accepté

  Règle: L'organisation qui contrôle le lieu d'offre fixe la caution

    Scénario: Caution prélevée et bloquée
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 100 millièmes
      Et un transporteur dont le compte contient 1000 crédits
      Et une offre de 10000 kg de "metal"
      Quand le transporteur accepte 3000 kg de l'offre
      Alors la caution du contrat fils est de 300 crédits
      Et le solde disponible du transporteur est de 700 crédits
      Et le total des crédits est inchangé

    Scénario: Zone sans caution
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 0 millième
      Et un transporteur dont le compte contient 0 crédit
      Et une offre de 10000 kg de "metal"
      Quand le transporteur accepte 3000 kg de l'offre
      Alors un contrat fils de 3000 kg payé 3000 crédits existe

    Scénario: Fonds insuffisants pour la caution
      Étant donné un lieu d'offre contrôlé par une organisation au taux de caution de 100 millièmes
      Et un transporteur dont le compte contient 100 crédits
      Et une offre de 10000 kg de "metal"
      Quand le transporteur accepte 3000 kg de l'offre
      Alors l'acceptation est refusée pour caution non couverte

  Règle: Le retard est pénalisé sur la caution, le défaut la fait perdre

    Scénario: Livraison à l'heure
      Étant donné un contrat fils de 3000 kg avec une caution de 300 crédits
      Quand le transporteur livre avant l'échéance
      Alors la caution de 300 crédits lui est rendue
      Et la station destinataire ne reçoit aucune pénalité

    Scénario: Livraison en retard
      Étant donné un contrat fils de 3000 kg avec une caution de 500 crédits
      Quand le transporteur livre au cours de la 1re période de retard
      Alors la station destinataire reçoit une pénalité de 300 crédits
      Et le transporteur récupère 200 crédits de caution
      Et le transporteur reçoit le paiement de 3000 crédits
      Et le total des crédits est inchangé

    Scénario: Pénalité plafonnée à la caution
      Étant donné un contrat fils de 3000 kg avec une caution de 300 crédits
      Quand le transporteur livre au cours de la 2e période de retard
      Alors la station destinataire reçoit une pénalité de 300 crédits
      Et le transporteur ne récupère rien de sa caution

    Scénario: Défaut après le délai de retard maximal
      Étant donné un contrat fils de 3000 kg avec une caution de 300 crédits
      Quand le délai de retard maximal est dépassé sans livraison
      Alors le contrat fils est en défaut
      Et la station destinataire reçoit les 300 crédits de caution
      Et une livraison du contrat fils est refusée
      Et aucun paiement n'est émis pour ce contrat fils

    Scénario: Le défaut d'un fils n'affecte pas les autres
      Étant donné deux contrats fils de la même offre
      Quand le premier passe en défaut
      Alors le second est toujours accepté
      Et sa caution est inchangée

  Règle: Le monde attribue les offres par fractions

    Scénario: Deux transporteurs autonomes se partagent une offre
      Étant donné une offre de 10000 kg de "metal" publiée pour le cycle autonome
      Et deux transporteurs autonomes de 6000 kg de capacité chacun, amarrés à la station d'offre
      Quand le monde attribue l'offre
      Alors un contrat fils de 6000 kg et un contrat fils de 4000 kg existent
      Et la quantité restante de l'offre est de 0 kg

    Scénario: Reproductibilité
      Étant donné une offre attribuée par fractions puis livrée avec retard
      Quand le monde est rejoué avec la même racine de hasard
      Alors les faits et les soldes sont identiques
