# Décision : régions sans couverture et bulles

- **Date** : 2026-11-20
- **Statut** : proposée
- **Modifierait** : `2026-11-20-format-des-faits.md` (section sur les régions)
- **Concerne** : exigences A1, A4, A6 ; cas C1 (Q1, Q5), C5 (Q7), C9 (Q4)
- **Origine** : revue des cas C1 à C11

## 1. Problème

Le format fait coïncider régions et zones de réseau. Un lieu sans couverture (avant-poste isolé, site hors réseau) forme-t-il une région avec son journal ? Une bulle peut-elle s'étendre sur plusieurs régions, et quel journal reçoit alors ses faits ?

## 2. Proposition

- **Toute zone sans couverture est une région**, avec son propre journal. Elle est créée à la demande, à la première présence d'une entité ou d'un événement (évaluation paresseuse, A4), et son identifiant est déterministe, dérivé du lieu.
- **Resynchronisation** : les faits d'une région isolée rejoignent les autres régions par les seuls canaux physiques (liaison rétablie, messager), avec le délai correspondant. Les règles de resynchronisation d'un compte local restent à spécifier (C1, Q4).
- **Une bulle appartient à une seule région.** Une scène jouée en personne exige la co-présence, donc une même zone, donc une même région. Ses faits vont dans le journal de cette région. Le passage d'une entité d'une bulle à une autre dans la même région est un changement de propriété (C9, E8).
- **Clé de tirage** : tant qu'une entité est possédée par une bulle, la clé contient l'identifiant de la bulle et non celui de la région ; à la sortie, elle reprend sa région. La question de C1 (Q5) est donc tranchée par la règle déjà acceptée.

## 3. Conséquences

- Beaucoup de petites régions sont possibles : le coût à mesurer au banc d'essai (G1) ; la création paresseuse le limite.
- Si un cas exigeait une scène sur deux zones, il faudrait deux bulles synchronisées par le lookahead : aucun cas actuel ne le demande.
- C1-T22 et C9-T06 restent valables sans changement.
