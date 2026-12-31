# Composant : séquenceur de décisions de pilotage (J5.4 bis.3)

- Statut : validée par JF dans la demande J5.4 bis.3 et les arbitrages A, A, A.
- Portée : calibrateur autonome et diagnostic local facultatif des vols réels.
- Hors portée : édition des consignes, modification des trajectoires ou attitudes, MFD, monde persistant.

## Besoin vérifiable

Une capture ou un recalcul s'ouvre dans le calibrateur. L'utilisateur parcourt une chronologie multipiste, sélectionne un changement de consigne et voit au même instant le vol, les cadrans et les entrées ayant produit la décision. Les consignes continues restent des courbes ; les changements de branche ou de cible sont des événements ponctuels. Les données absentes sont visibles comme telles.

## Règles de présentation

1. La vue du vol domine. Les cadrans, l'inspecteur et le séquenceur se replient ; les séparateurs ajustent leur taille. Le curseur temporel est unique pour les vues, graphiques et séquenceur. Le temps réel est l'axe primaire ; le temps simulé reste affiché, au facteur ×24 inchangé. Le séquenceur permet zoom, déplacement, clic et navigation image par image ou entre décisions.
2. Chaque piste indique sa provenance : segment du noyau, capture visuelle Godot, estimation visuelle du recalcul, ou calcul dérivé de la capture. L'attitude physique 3D n'est pas disponible. L'orientation de la caméra n'est jamais présentée comme une attitude physique du vaisseau. Une rupture d'angle d'Euler seule n'est pas classée comme rotation.
3. Les segments physiques, phases analytiques, cibles et attitudes visuelles, taux et accélérations angulaires disponibles, décisions ponctuelles et anomalies sont synchronisés. Une piste « attitude attendue » et une piste « corrections futures » peuvent afficher « non définie » ; elles ne proposent aucun contrôle d'édition avant les sous-jalons autorisés.
4. L'inspecteur indique source, condition, entrées, pose avant et après, cible, axe, amplitude, limites, interpolation et contexte. Il indique « indisponible » lorsqu'une donnée manque. Les captures historiques restent immuables et lisibles.
5. Pour un vol réel local dont le diagnostic est explicitement activé, la projection peut porter `route_decisions`, instantané facultatif et immuable des branches effectivement prises lors de la construction de la route. Le diagnostic reste désactivé par défaut. Les clients anciens lisent les projections sans ce champ ; les captures anciennes ne sont pas modifiées. L'instantané n'agit ni sur les faits ni sur le calcul du vol.

## Scénarios de contrôle

- La capture Baïkonour → Kourou montre la transition enregistrée `body_on_left` / `body_on_right`, sans la confondre avec une rotation instantanée.
- Une capture ancienne sans décisions explicites affiche ses quaternions et segments, mais marque la cause historique absente ; un changement de cible peut être retrouvé par comparaison des échantillons, avec provenance « reconstruit ».
- Un clic sur un événement déplace un seul curseur et actualise vue extérieure, cockpit, cadrans et inspecteur.
- Le diagnostic du noyau, lorsqu'il est absent, ne reçoit aucune raison inventée depuis la forme de la trajectoire.
- Les captures Cérès → Ahuna et Ahuna → Occator sont rejouables. Les cas Baïkonour → Malindi et Hadriacus → Peneus attendent leurs captures réelles pour la validation graphique correspondante.

## Correction ergonomique J5.4 bis.3a

Demande de JF du 29 décembre 2026 ; validation graphique en attente. L'onglet principal
présente des blocs de phases analytiques et des manœuvres fondées sur un changement de
consigne enregistré. La borne initiale d'un bloc de retournement est celle de la décision ;
sa borne finale est le premier échantillon où le roulis visuel atteint la cible à 1° près,
ou la prochaine consigne si la cible n'est pas atteinte. Cette borne finale est une mesure
de présentation, pas un ordre ajouté au pilotage. Les courbes montrent leurs échelles.

Le concepteur peut répondre pour une consigne aux questions « quand, pourquoi, dans quel
sens, de combien, à quelle vitesse, vers quelle attitude ». L'inspecteur principal emploie
une explication lisible et un schéma de consigne. Les traces brutes restent dans un onglet
distinct. En mode agrandi, le vol et le séquenceur restent visibles ensemble. Si un recalcul
ne contient aucune consigne visuelle observée, l'interface l'annonce et ne crée aucune
manœuvre fictive. L'absence de rôle fonctionnel détaillé pour un segment physique ancien
reste signalée comme une limite de la trace.
