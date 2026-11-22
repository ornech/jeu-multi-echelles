# Décision : arbitrages issus de la rédaction des cas d'usage

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-provenance-etiquetage.md`, `2026-11-22-methode-juste-a-temps.md`
- **Modifie** : `2026-11-20-format-des-faits.md` (provenance, émetteurs de `assertion.learned`, clé de tirage) ; `2026-11-20-langue-et-conventions.md` (glossaire déplacé, voir `2026-11-20-glossaire.md`)
- **Origine** : points soulevés par l'agent lors de la rédaction de C1 à C5

## 1. Provenance des valeurs

- **Vérité (moteur)** : la provenance est une liste de fractions étiquetées par affaire (par exemple 30 % issus du raid, 10 % de la contrebande, le reste sans origine illicite enregistrée). Lors d'un mélange, elle se propage **au prorata**. Choix de simplicité, de déterminisme et de conservation des montants, pas règle juridique.
- **Croyances (enquêteurs)** : chaque juridiction reconstitue la piste selon sa propre méthode de traçage (premier entré-premier sorti, prorata, autre ; clayton1816, moser2014towards). Deux juridictions peuvent conclure différemment à partir du même argent.
- **Montée en charge** : nombre d'étiquettes limité ; au-delà, les plus faibles sont regroupées. Le nombre maximal est un paramètre de conception (8 proposé, à confirmer par le banc d'essai).
- Schéma `value.transferred` v1 corrigé en conséquence (aucun fait n'est encore enregistré : pas de migration).

## 2. Perceptions dans une bulle

Une bulle peut émettre `assertion.learned` pour les seuls observateurs qu'elle possède (règle de propriété).

## 3. Hasard dans une bulle

Chaque bulle a son propre compteur de ticks. Clé de tirage : (graine, entité, région ou bulle, tick local, type de tirage).

## 4. Arbitre

Aucun changement : C4 se joue sans arbitre ; les primitives suffisent. L'arbitre reste en phase 6. La liberté d'action est d'ici là limitée à ce que les primitives permettent de composer ; les actions non couvertes sont journalisées. À réévaluer à l'usage.

## 5. Feuille de route

- C5 rejoint la porte G3, avec C2 et C3.
- A11 (délégation), A13 (normes), A14 (langues) : phase 3.
- A12 (multilingue) : dès la phase 1 dans le noyau (aucune chaîne affichable), puis en phase 5 dans le client.

## 6. Glossaire

- `Intent` : requête d'un acteur (joueur, PNJ, arbitre), validée par le validateur d'intentions.
- `CommanderIntent` : intention du commandement dans un ordre (terme de doctrine).
- Termes manquants ajoutés.
- Le glossaire devient un document vivant, `docs/glossaire.md` (décision `2026-11-20-glossaire.md`).

## 7. Matrice de couverture

Mise à jour confiée à l'agent, avec autorisation de modifier uniquement la section 13 de `docs/architecture.md`.
