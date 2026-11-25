# language: fr
Fonctionnalité: Cycle de vie d'une graine

  Scénario: Planter une graine
    Étant donné une organisation disposant des ressources nécessaires
    Quand l'organisation plante une graine « station orbitale »
    Alors la graine est active
    Et la première étape de son plan est engagée

  Scénario: Une graine atteint son objectif
    Étant donné une organisation disposant des ressources nécessaires
    Et une graine « station orbitale » plantée par cette organisation
    Quand toutes les étapes du plan sont réalisées
    Alors la station existe dans le monde
    Et la graine a disparu

  Scénario: Un échec déclenche une correction statutaire
    Étant donné une graine active
    Et une règle statutaire « si une étape est en retard, réaffecter du budget »
    Quand une étape échoue faute de matériaux
    Alors la graine passe en correction
    Et l'action prévue par la règle statutaire est appliquée

  Scénario: Abandon d'une graine
    Étant donné une graine en correction
    Quand l'organisation décide l'abandon
    Alors la graine est abandonnée
    Et les éléments construits restent dans le monde

  Scénario: Deux graines en concurrence pour une ressource disputée
    Étant donné deux graines dépendant du même stock de matériaux
    Et un stock insuffisant pour les deux
    Quand les deux graines demandent ces matériaux
    Alors c'est le premier arrivé, premier servi
    Et la graine arrivée la première prélève les matériaux
    Et la graine arrivée en second ne reçoit que le reste du stock
