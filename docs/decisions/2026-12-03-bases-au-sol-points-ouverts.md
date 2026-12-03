# Décision : bases au sol, réponses aux points ouverts

- **Date** : 2026-12-03
- **Statut** : proposée
- **Modifie** : `2026-11-30-bases-au-sol-3d-et-textures.md` (section 3 : les quatre points ouverts sont tranchés)
- **Concerne** : `2026-12-03-positions-de-la-genese.md` (établissements au centre de leur astre jusqu'au module en 3D) ; `2026-11-28-approche-et-controle-de-station.md` (proposée : orbites d'attente et couloirs d'approche) ; `docs/feuille-de-route.md` (étape « Le monde vivant, vu par le joueur »)
- **Origine** : réponses de JF du 2026-12-03 à quatre questions fermées ; rédaction de Claude

## 1. Choix de JF

| Point ouvert | Choix |
| --- | --- |
| qui se pose | des navettes, depuis l'orbite ; les cargos restent en orbite |
| propulsion à fusion près d'une base | ignorée pour l'instant : simplification provisoire |
| scénarios validés dont les distances et les ticks changeront | valeurs recalculées ; chaque `.feature` modifié est soumis à JF |
| place des modules dans la feuille de route | après l'étape « Le monde vivant, vu par le joueur » |

## 2. Conséquences

1. Les modules de `2026-11-30-bases-au-sol-3d-et-textures.md`, section 2, point 2, viennent après l'étape « Le monde vivant, vu par le joueur », dans leur ordre : base en latitude et longitude et positions en 3D ; évitement des astres ; orbite, descente et montée ; affichage de ces phases.
2. Une base au sol n'est desservie que par des navettes. Le transbordement entre un cargo en orbite et une navette est spécifié avec le module « orbite, descente et montée ».
3. Le jet de la propulsion à fusion n'a aucun effet au sol. Simplification provisoire, déclarée dans les données et étiquetée `@simplification` dans les scénarios concernés ; phénomène qui la remplacera : effet du jet au sol, avec une zone d'exclusion autour des bases et une propulsion de descente distincte.
4. Les orbites d'attente et les couloirs d'approche restent du ressort de `2026-11-28-approche-et-controle-de-station.md` (proposée). L'évitement des astres ne les traite pas tant que cette décision n'est pas acceptée.
5. Un `.feature` validé n'est modifié qu'avec l'accord explicite de JF, scénario par scénario (`2026-11-22-workflow-gherkin.md`).

Aucun code n'est écrit par cette décision.
