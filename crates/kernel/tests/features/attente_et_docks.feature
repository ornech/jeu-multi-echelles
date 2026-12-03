# language: fr
Fonctionnalité: Attente près d'un établissement et docks comptés
  Un vaisseau est à quai sur un dock numéroté, en attente près d'un établissement, ou en vol.
  Source : specs/noyau/attente-et-docks.md (validée par JF le 2026-12-03), garanties AD-T01 à AD-T08 ;
  docs/decisions/2026-12-03-attente-et-docks.md.
  Valeurs : DÉCISION DE CONCEPTION ; nombres de docks et classes non amarrables : CHOIX FICTIF.
  Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
  Q-E1 : l'intention d'embarquer n'est pas encore spécifiée (2026-12-02-commandement-equipage-embarquement.md, section 2).
  Validé par JF le 2026-12-03 : ne se modifie plus sans son accord. Motif de AD-T08 corrigé en "chain_broken" avec son accord (2026-12-03).

  @simplification
  Règle: À l'arrivée, un vaisseau amarrable prend le plus petit dock libre (AD-T01, AD-T06)

    Exemple: un dock libre
      Étant donné "P1" a 2 docks
      Et "Cargo-2" est à quai à "P1" au dock 1
      Et le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'à l'arrivée de "Aube"
      Alors "Aube" est à quai à "P1" au dock 2

    Exemple: aucun dock n'est occupé deux fois
      Étant donné "P1" a 1 dock
      Et "Cargo-2" est à quai à "P1" au dock 1
      Quand l'amarrage de "Aube" à "P1" au dock 1 est soumis
      Alors l'amarrage est rejeté avec le motif "docking.dock_occupied"

  @simplification
  Règle: Sans dock libre, le vaisseau attend près de l'établissement (AD-T02)

    Exemple: tous les docks occupés
      Étant donné "P1" a 1 dock
      Et "Cargo-2" est à quai à "P1" au dock 1
      Et le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'à l'arrivée de "Aube"
      Alors "Aube" est en attente près de "P1", faute de dock libre
      Et "Aube" n'est ni à quai ni en vol

    Exemple: un numéro de dock au-delà du nombre de docks
      Étant donné "P1" a 2 docks
      Quand l'amarrage de "Aube" à "P1" au dock 3 est soumis
      Alors l'amarrage est rejeté avec le motif "docking.unknown_dock"

  @simplification
  Règle: Une classe non amarrable attend toujours (AD-T03)

    Exemple: un Copernic devant une station aux docks libres
      Étant donné "P1" a 2 docks
      Et "Aube" est de classe "copernic"
      Et le réservoir de "Aube" rempli de 24000 kg
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Quand le monde avance jusqu'à l'arrivée de "Aube"
      Alors "Aube" est en attente près de "P1", sa classe n'étant pas amarrable

    Exemple: un Copernic ne s'amarre pas
      Étant donné "P1" a 2 docks
      Et "Aube" est de classe "copernic"
      Quand l'amarrage de "Aube" à "P1" au dock 1 est soumis
      Alors l'amarrage est rejeté avec le motif "docking.class_not_dockable"

  @wip @simplification
  Règle: Un vaisseau en attente part comme un vaisseau à quai (AD-T04)

    Exemple: départ depuis l'attente
      Étant donné "Aube" est en attente près de "P1"
      Et le réservoir de "Aube" rempli de 24000 kg
      Quand la destination "B1" est programmée pour "Aube" à 9810 mm/s²
      Alors "Aube" est en vol de "P1" vers "B1"

    Exemple: départ hors des bornes depuis l'attente
      Étant donné "Aube" est en attente près de "P1"
      Et le réservoir de "Aube" rempli de 24000 kg
      Quand la destination "B1" est programmée pour "Aube" à 0 mm/s²
      Alors la programmation est refusée avec le motif "flight_bad_acceleration"
      Et "Aube" est en attente près de "P1"

  @simplification
  Règle: Un dock libéré revient au plus ancien vaisseau amarrable en attente (AD-T05)

    Exemple: le plus ancien s'amarre
      Étant donné "P1" a 1 dock
      Et "Cargo-2" est à quai à "P1" au dock 1
      Et "Aube" est en attente près de "P1" depuis le tick 10
      Et "Cargo-3" est en attente près de "P1" depuis le tick 20
      Et le réservoir de "Cargo-2" rempli de 24000 kg
      Quand la destination "B1" est programmée pour "Cargo-2" à 9810 mm/s²
      Alors "Aube" est à quai à "P1" au dock 1
      Et "Cargo-3" est en attente près de "P1"

    Exemple: un non amarrable plus ancien est passé
      Étant donné "P1" a 1 dock
      Et "Cargo-2" est à quai à "P1" au dock 1
      Et "Copernic-1" de classe "copernic" est en attente près de "P1" depuis le tick 10
      Et "Aube" est en attente près de "P1" depuis le tick 20
      Et le réservoir de "Cargo-2" rempli de 24000 kg
      Quand la destination "B1" est programmée pour "Cargo-2" à 9810 mm/s²
      Alors "Aube" est à quai à "P1" au dock 1
      Et "Copernic-1" est en attente près de "P1"

  @wip @simplification
  Règle: On n'embarque et on ne débarque qu'à quai (AD-T07)
    # Dépend de Q-E1 : les étapes d'embarquement suivront la spécification de l'embarquement.

    Exemple: embarquer à quai
      Étant donné "Aube" est à quai à "B1" au dock 1
      Et "Alma" se trouve à "B1"
      Quand "Alma" demande à embarquer dans "Aube"
      Alors "Alma" se trouve dans le lieu de "Aube"

    Exemple: embarquer sur un vaisseau en attente
      Étant donné "Aube" est en attente près de "B1"
      Et "Alma" se trouve à "B1"
      Quand "Alma" demande à embarquer dans "Aube"
      Alors l'intention est rejetée avec le motif "boarding.vessel_not_moored"

  Règle: Le rejeu reproduit docks et attentes (AD-T08)

    Exemple: rejeu et instantané
      Étant donné "P1" a 1 dock
      Et "Cargo-2" est à quai à "P1" au dock 1
      Et "Aube" est en attente près de "P1" depuis le tick 10
      Quand le FactLog est rejoué depuis l'instantané du tick 0
      Alors "Cargo-2" est à quai à "P1" au dock 1
      Et "Aube" est en attente près de "P1"

    Exemple: un FactLog altéré est refusé
      Étant donné "P1" a 1 dock
      Et "Aube" est en attente près de "P1" depuis le tick 10
      Et un fait du FactLog altéré après son enregistrement
      Quand le FactLog est rejoué depuis l'instantané du tick 0
      Alors le rejeu est refusé avec le motif "chain_broken"
