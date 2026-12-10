# Validée par JF le 2026-12-10 ; à déplacer dans crates/kernel/tests/features/ avec le code.
# Origine : specs/noyau/socle-monetaire-des-contrats.md
# language: fr

@validated
Fonctionnalité: Socle monétaire des contrats de livraison

  Règle: La station de destination paie le transporteur, sans créer de crédit

    @simplification
    Scénario: Livraison payée par une station solvable
      Étant donné le tarif de fret de "metal" fixé à 2 crédits par kg
      Et une station de destination dont la caisse contient 1000 crédits
      Et un personnage dont le compte contient 0 crédit
      Et un contrat de 100 kg de "metal" accepté par le personnage
      Quand le personnage livre le contrat
      Alors la caisse de la station contient 800 crédits
      Et le compte du personnage contient 200 crédits
      Et le total des crédits est inchangé

    @simplification
    Scénario: Station insuffisamment pourvue
      Étant donné le tarif de fret de "metal" fixé à 2 crédits par kg
      Et une station de destination dont la caisse contient 50 crédits
      Et un personnage dont le compte contient 0 crédit
      Et un contrat de 100 kg de "metal" accepté par le personnage
      Quand le personnage livre le contrat
      Alors la caisse de la station contient 0 crédit
      Et le compte du personnage contient 50 crédits
      Et la station doit 150 crédits au personnage
      Et le total des crédits est inchangé

    Scénario: Transporteur autonome payé sur le compte de son organisation
      Étant donné une station de destination dont la caisse contient 1000 crédits
      Et un vaisseau autonome appartenant à une organisation
      Et un contrat de 100 kg de "metal" accepté par ce vaisseau
      Quand le vaisseau livre le contrat
      Alors le compte de l'organisation est crédité du montant du contrat
      Et le total des crédits est inchangé

    Scénario: Le montant reste celui fixé à l'acceptation
      Étant donné un contrat de 100 kg de "metal" accepté au tarif de 2 crédits par kg
      Quand le tarif de fret de "metal" passe à 3 crédits par kg
      Et le personnage livre le contrat
      Alors le compte du personnage est crédité de 200 crédits

  Règle: Pas de paiement sans livraison

    Scénario: Contrat expiré
      Étant donné un contrat accepté par le personnage
      Quand le contrat expire sans livraison
      Alors aucun paiement n'est enregistré
      Et le total des crédits est inchangé

  Règle: Reproductibilité

    Scénario: Même racine, mêmes soldes
      Étant donné deux mondes de même racine de hasard
      Quand le même contrat est livré dans les deux
      Alors les faits et les soldes sont identiques
