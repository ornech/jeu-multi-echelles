# Décision : admission d'une règle par le moteur

- **Date** : 2026-11-25
- **Statut** : acceptée, modifiée par `2026-11-26-proprietaire-de-variable-regle-ou-fait.md` (A2) et `2026-11-26-version-de-regle-avant-premier-monde.md` (A3)
- **Concerne** : `2026-11-25-typologie-des-regles.md` ; `2026-11-22-constitution-et-frontiere-des-regles.md` ; `2026-11-25-valeurs-de-catalogue-sans-source.md`
- **Origine** : réponses de JF du 2026-11-25 (situations de jeu concrètes)

## 1. Problème

Le moteur doit savoir à quelles conditions il admet une règle au chargement, avant tout format de fichier.

## 2. Décision

**A1.** Une règle déclare ses propriétés lues et ses propriétés écrites. Au chargement, le moteur vérifie que chaque fiche de catalogue concernée les possède. S'il manque une propriété sur une fiche, le moteur refuse de démarrer et nomme la fiche fautive. Aucune valeur de repli n'est admise.

**A2.** Chaque variable du monde a exactement une règle propriétaire, déclarée, qui seule l'écrit. Les autres règles émettent des faits que la règle propriétaire lit. Le moteur vérifie l'unicité du propriétaire. Il n'existe pas de priorité entre règles.

**A3.** Une règle est écrite une fois sous sa forme définitive ; ses nombres sont des paramètres de donnée sourcés, chacun avec son statut. Changer un paramètre ne touche ni la forme ni le code. Changer la forme d'une règle crée une nouvelle version.

**A4.** Chaque règle a une version datée. Le passé se rejoue avec la version en vigueur au tick concerné ; la nouvelle version s'applique à partir de sa date d'entrée. Les définitions de règles sont des faits de définition horodatés, rejouables dans le FactLog.

**A5.** Le joueur ne construit pas d'objet dans la version en cours : le catalogue est figé au chargement, les contrôles de A1 et A2 y suffisent.

## 3. Ce que cette décision ne dit pas

Le format de fichier, le stockage des règles, la citation entre règles liées, la manière dont une règle déclare sa source et son statut, et la construction d'objets par le joueur restent à spécifier.
