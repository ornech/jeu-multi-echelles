# Décision : la fiction documentée s'étend à la technologie, sous condition

- **Date** : 2026-11-23
- **Statut** : acceptée, modifiée par `2026-11-25-valeurs-de-catalogue-sans-source.md` (T1, condition 3)
- **Modifie** : `2026-11-22-constitution-et-frontiere-des-regles.md` (R5) ; `CLAUDE.md` (« Portée du réalisme ») (modifiés à l'acceptation, 2026-11-25, selon la section 5)
- **Concerne** : `2026-11-20-materiaux-et-reparations.md` ; `2026-11-20-cadre-etendue-epoque.md` ; `docs/sources.bib`
- **Origine** : décision de JF du 2026-11-23 (mine de minerai brut sur un astéroïde de classe S)

## 1. Problème

R5 limite la fiction documentée aux règles juridiques et l'interdit pour la physique du cadre. Or une valeur technologique (fiabilité d'une foreuse, durée d'une réparation par robots) n'est ni juridique ni un comportement social : sans extension, elle serait une règle sans source, donc interdite. Les hypothèses technologiques déjà consignées (fusion, longévité, matériaux durables) sont des décisions du cadre, pas des valeurs de règle.

## 2. Décision

**T1. Extension.** Une valeur de règle de nature technologique peut être consignée comme **fiction documentée provisoire**, à trois conditions cumulatives :

1. **Base réelle sourcée.** Une valeur réelle (terrestre ou issue d'un projet publié) est citée par sa clé de `docs/sources.bib` et sa page. Sa propre incertitude est dite (statut RÉEL, PROJECTION ou SOURCE À VÉRIFIER).
2. **Facteur explicite.** L'écart entre la base et la valeur du jeu est un facteur écrit dans les données (jamais absorbé dans la valeur finale), avec son statut. La valeur du jeu est le produit de la base et du facteur.
3. **Statut sur chaque valeur.** Chaque valeur du catalogue porte un statut et une source (section 3).

**T2. Limites inchangées.** L'extension ne couvre ni les comportements sociaux, économiques, militaires ou politiques, ni la physique du cadre (R5, dernière phrase). Une valeur technologique fictive ne peut pas contredire une loi physique (conservation de la masse et de l'énergie comprises).

**T3. Provisoire.** Chaque fiction technologique liste ce qui manque pour la sourcer et est remplacée par `/changer-decision` dès qu'une source est trouvée.

## 3. Statuts d'une valeur de catalogue

| Statut | Sens |
| --- | --- |
| RÉEL | valeur mesurée ou catalogue publié, source citée |
| PROJECTION | valeur d'un projet ou d'une étude prospective publiés, source citée ; adaptation éventuelle dite |
| SOURCE À VÉRIFIER | valeur tirée d'une source dont le passage exact n'est pas contrôlé |
| FICTION DOCUMENTÉE PROVISOIRE | valeur fictive conforme à T1 |
| DÉCISION DE CONCEPTION | valeur choisie par JF, sans source, pour le fonctionnement du jeu |
| CHOIX FICTIF | motif de validation sans cas historique (aucun cas n'existe) : tolérance ou scénario choisi par JF |

Ces statuts qualifient les **valeurs**. Le statut `verifiee` des sources (R6) reste distinct, attribué par JF seul.

## 4. Premier cas d'application : forage de la mine d'astéroïde

| Valeur | Statut |
| --- | --- |
| Temps entre pannes terrestre : 56,47 h (borne basse de la fourchette 56,47 à 70,33 h, foreuses et chargeuses, mine souterraine, section 122 ; le résumé ne dit pas quelle valeur correspond aux foreuses) — [@sekgetho2025reliability], corps du mémoire à lire | SOURCE À VÉRIFIER |
| Facteur technologique : 40, multiplie le temps entre pannes (pas le rendement) | FICTION DOCUMENTÉE PROVISOIRE |
| Temps entre pannes dans le jeu : 56,47 × 40 = 2 258,8 h (environ 94 jours de forage) | FICTION DOCUMENTÉE PROVISOIRE |
| Durée de réparation : 2 h par robots ; base terrestre 10 à 45 h [@rahimdel2024drilling] | FICTION DOCUMENTÉE PROVISOIRE (base : SOURCE À VÉRIFIER) |
| Temps de réparation et disponibilité : référence [@ramdass2024drillrig] | SOURCE À VÉRIFIER |
| Rendement de forage : au moins 2,7 t de régolithe par jour, conçu pour la Lune et Mars [@mueller2016rassor]; adaptation à la microgravité provisoire | PROJECTION |
| Classe S de l'astéroïde [@demeo2009bus] | SOURCE À VÉRIFIER |

Manque pour sourcer : un cas réel d'exploitation d'astéroïde n'existe pas ; les valeurs de fiabilité en microgravité et de maintenance robotisée autonome ne sont pas publiées.

## 5. Conséquences

- À l'acceptation : R5 et « Portée du réalisme » de `CLAUDE.md` renvoient à la présente décision ; l'index passe la constitution à « acceptée, modifiée par … ».
- Une règle sans précédent historique suit l'amendement de la section 6 ; R4 reste inchangée pour toute règle qui a un précédent.
- Le travail sur la mine attend la porte G1 (décision de JF du 2026-11-23).

## 6. Amendement : règle sans précédent historique (arbitrage de JF du 2026-11-23)

R4 exige au moins deux motifs de validation issus d'au moins un cas historique. Elle reste **inchangée** pour toute règle qui a un précédent historique. Une règle peut y déroger si, et seulement si, les trois conditions suivantes sont réunies :

1. **Justification écrite** dans la spécification de la règle : aucun cas historique comparable n'existe, et pourquoi.
2. **Motifs de validation marqués CHOIX FICTIF** : chaque motif et chaque tolérance de validation sans cas historique porte ce statut (section 3).
3. **Étiquette Gherkin `@sans-precedent`** sur la `Règle`, pour dresser la liste de ces règles (`grep` sur les `.feature`). Elle se place à côté de `@wip` et, comme elle, sur la `Règle`, jamais sur la `Fonctionnalité`.

Première règle concernée : la production d'une mine d'astéroïde (scénario de concordance, CHOIX FICTIF). La porte G2 compte une règle `@sans-precedent` comme règle sourcée seulement si ses trois conditions sont remplies **et** si ses valeurs de base sont RÉEL ou PROJECTION (réponse de JF du 2026-11-23). Une règle dont une valeur de base est SOURCE À VÉRIFIER, FICTION DOCUMENTÉE PROVISOIRE ou DÉCISION DE CONCEPTION n'est pas comptée.
