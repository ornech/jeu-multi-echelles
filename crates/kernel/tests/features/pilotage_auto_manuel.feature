# language: fr
# Source : specs/noyau/pilotage-auto-manuel.md, validée par JF le 2026-12-17. Conventions : docs/decisions/2026-11-22-workflow-gherkin.md.
# Valeurs de consigne, préavis (30 s) et positions : DÉCISION DE CONCEPTION ou données de test. Les résultats chiffrés
# sont calculés hors du noyau à l'étape rouge, avant tout code. Les règles restent @wip jusqu'à l'implémentation.
# Rapport avec commande_de_propulsion.feature (validé le 2026-12-07, par moteur ou groupe, montée progressive) : ici la
# poussée du vaisseau change sans montée en régime (simplification instant_thrust_change) ; la forme définitive reste celle
# du fichier existant, qui n'est pas modifié.

Fonctionnalité: Pilotage AUTO et MANUEL
  La poussée est modifiable à tout instant du vol. En AUTO le noyau suit un plan ; en MANUEL le pilote fixe la poussée
  et le noyau l'alerte avant le dernier instant où le freinage est encore possible.

  Contexte:
    Étant donné le vaisseau "Aube" en vol de "B1" vers "P1", en AUTO, avec le personnage "Léa" aux commandes
    Et la limite de vol de 9810 mm/s²
    Et le préavis d'alarme de freinage de 30 secondes

  @wip
  Règle: Une commande de poussée en AUTO fait passer en MANUEL sans discontinuité (PM-T1, PM-I2)

    @simplification
    Exemple: Le pilote réduit la poussée en vol
      Quand le personnage "Léa" demande une consigne de 3000 vers l'avant pour "Aube" au tick 20
      Alors "Aube" est en MANUEL à partir du tick 20
      Et le fait "thrust_changed" de "Aube" porte le mode "manual", la cause "pilot" et la consigne 3000
      Et la position et la vitesse de "Aube" juste après le tick 20 sont celles de juste avant

    Exemple: Une consigne hors de 0 à 10000 est refusée
      Quand le personnage "Léa" demande une consigne de 10001 vers l'avant pour "Aube" au tick 20
      Alors l'intention est rejetée avec le motif "thrust.value_out_of_range"
      Et "Aube" est en AUTO

    Exemple: Un personnage qui n'est pas aux commandes est refusé
      Quand le personnage "Max" demande une consigne de 3000 vers l'avant pour "Aube" au tick 20
      Alors l'intention est rejetée avec le motif "thrust.not_pilot"

    Exemple: Un vaisseau à quai est refusé
      Étant donné le vaisseau "Brume" amarré à "B1", avec le personnage "Léa" aux commandes
      Quand le personnage "Léa" demande une consigne de 3000 vers l'avant pour "Brume" au tick 20
      Alors l'intention est rejetée avec le motif "thrust.not_flying"

  @wip
  Règle: En MANUEL, l'accélération suit la consigne et le sens, et le carburant le Δv (PM-T3, PM-T5, PM-I3, PM-I6)

    @simplification
    Exemple: Consigne nulle, le vaisseau dérive sans panne
      Étant donné "Aube" en MANUEL avec une consigne de 0
      Quand le monde avance jusqu'au tick 30
      Alors la vitesse de "Aube" est égale à celle du tick du passage en MANUEL
      Et le carburant à bord de "Aube" est inchangé

    @simplification
    Exemple: Consigne maximale vers l'arrière, le vaisseau décélère
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'arrière
      Quand le monde avance jusqu'au tick 30
      Alors la vitesse de "Aube" vers "P1" est inférieure à celle du tick du passage en MANUEL
      Et le carburant à bord et le carburant brûlé de "Aube" totalisent 24000 kg

    Exemple: Des consignes rapprochées sont toutes appliquées dans l'ordre
      Quand le personnage "Léa" demande successivement les consignes 2000, 5000 et 8000 vers l'avant pour "Aube" aux ticks 20, 21 et 22
      Alors les faits "thrust_changed" de "Aube" portent les consignes 2000, 5000 et 8000 dans cet ordre
      Et le rejeu complet des faits donne le même état que l'état courant

  @wip
  Règle: En MANUEL, le noyau ne freine pas et l'amarrage à vitesse excessive est refusé (PM-T4)

    @simplification
    Exemple: Passer au point du lieu trop vite
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, en approche de "P1"
      Quand le monde avance jusqu'au tick où "Aube" passe au point de "P1"
      Alors "Aube" n'est pas amarrée à "P1"
      Et "Aube" est toujours en MANUEL

  @wip
  Règle: Une alarme précède le top de freinage, puis le noyau reprend la main en AUTO (PM-T2, PM-T6 à PM-T8)

    @simplification
    Exemple: Sans action, alarme puis reprise en AUTO au top
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, en approche de "P1"
      Quand le monde avance jusqu'au top de freinage de "Aube"
      Alors le fait "braking_alarm" de "Aube" est enregistré 30 secondes avant le top
      Et le fait "thrust_changed" de "Aube" porte le mode "auto" et la cause "braking_point" au top
      Et le monde avance jusqu'à l'arrivée de "Aube" et "Aube" est amarrée à "P1"

    @simplification
    Exemple: Une action après l'alarme empêche la reprise au top
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, en approche de "P1"
      Et l'alarme de freinage de "Aube" est enregistrée
      Quand le personnage "Léa" demande une consigne de 10000 vers l'arrière pour "Aube" avant le top
      Alors aucun fait "thrust_changed" de cause "braking_point" n'est enregistré pour "Aube"
      Et "Aube" est toujours en MANUEL

    @simplification
    Exemple: Une commande identique à l'état en cours ne compte pas comme une action
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, en approche de "P1"
      Et l'alarme de freinage de "Aube" est enregistrée
      Quand le personnage "Léa" demande une consigne de 10000 vers l'avant pour "Aube" avant le top
      Alors le fait "thrust_changed" de "Aube" porte le mode "auto" et la cause "braking_point" au top

    @simplification
    Exemple: Une action trop tardive laisse le freinage manqué
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, en approche de "P1"
      Et le top de freinage de "Aube" est dépassé sans plan de freinage réalisable
      Alors le fait "braking_missed" de "Aube" est enregistré
      Et "Aube" est toujours en MANUEL

    Exemple: Retour en AUTO sans plan réalisable est refusé
      Étant donné "Aube" en MANUEL avec une consigne de 10000 vers l'avant, trop près de "P1" pour s'y arrêter
      Quand le personnage "Léa" demande le retour en AUTO pour "Aube"
      Alors l'intention est rejetée avec le motif "autopilot.no_feasible_plan"
      Et "Aube" est toujours en MANUEL

  @wip
  Règle: AUTO sans commande de poussée reste identique à l'existant (PM-I4)

    Exemple: Le vol programmé de vol_et_carburant.feature est inchangé
      Quand le monde avance jusqu'au tick 61
      Alors l'arrivée de "Aube" à "P1" est enregistrée au tick 61
      Et le réservoir de "Aube" contient 19621 kg, à 1 kg près
