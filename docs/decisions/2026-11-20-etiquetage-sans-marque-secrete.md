# Décision : étiquetage de la provenance sans marque de secret

- **Date** : 2026-11-20
- **Statut** : acceptée
- **Modifie** : `2026-11-20-provenance-etiquetage.md` (section 2 uniquement)
- **Concerne** : `2026-11-20-delegation-ordres.md` (non modifiée) ; architecture §8 (A9) ; exigences A8, A9 ; cas C3 (Q11, C3-T21 à C3-T23) ; cas C7 (Q5, non traitée ici)
- **Origine** : question ouverte C3 Q11, soulevée en appliquant `2026-11-20-provenance-etiquetage.md` aux cas d'usage ; arbitrage de JF

## 1. Problème

La section 2 de `2026-11-20-provenance-etiquetage.md` fait poser l'étiquette par le moteur du monde d'après une table de données qui désigne trois circonstances : un transfert sans consentement, une finalité déclarée illégale par la juridiction, une opération marquée secrète par l'ordre de mission. La troisième ne tient pas, pour trois motifs.

1. Aucune décision ne donne aux ordres une marque de secret. `2026-11-20-delegation-ordres.md` décrit un ordre comme un plan structuré : intention, étapes éventuellement conditionnelles, contraintes, moyens confiés, comptes rendus. Aucun de ces éléments n'est une marque que le moteur puisse lire, et `docs/experience-joueur.md` (section 2.3) ne cite comme contraintes que le budget, les interdits et l'échéance.
2. Un financement secret n'est pas illicite en soi. Le secret relève de la stratégie de l'acteur ; rien dans les décisions n'en fait une circonstance qui appelle une étiquette d'affaire.
3. L'origine politique d'un financement n'est pas une étiquette : la section 2 de `2026-11-20-provenance-etiquetage.md` le dit déjà, et elle se remonte par la chaîne des comptes.

## 2. Décision

- Dans la section 2 de `2026-11-20-provenance-etiquetage.md`, la table de données qui désigne les circonstances d'étiquetage ne retient que deux circonstances : **un transfert sans consentement** et **une finalité déclarée illégale par la juridiction**. La circonstance « opération marquée secrète par l'ordre de mission » est retirée.
- Le reste de la section 2 est inchangé : le moteur du monde appose l'étiquette au moment du fait de transfert ; l'étiquette porte sur la totalité de la valeur transférée dans ces circonstances et n'est partielle qu'après mélange ; l'option B (l'émetteur de l'intention choisit l'étiquette) reste écartée ; l'origine politique d'un financement n'est pas une étiquette.
- Un ordre peut toujours porter une contrainte de discrétion. Elle est sociale : elle engage l'exécutant et fonde des conséquences par les croyances des autres acteurs, mais elle n'a aucun effet sur l'étiquetage.
- Toute nouvelle circonstance d'étiquetage exige une décision qui la définisse comme une donnée que le moteur peut lire.

## 3. Conséquences

- **C3** : aucune étiquette n'est posée sur la chaîne de financement. Les transferts y sont consentis, et la fixture ne fait déclarer illégale par aucune juridiction la finalité de la chaîne. Toute la provenance de la chaîne et de la caisse reste d'affaire nulle.
- Le service de sécurité (SS) remonte la piste par les écritures comptables et par la méthode de traçage de sa juridiction.
- C3 n'éprouve donc plus la propagation des étiquettes de provenance. Il éprouve le traçage par juridiction et le cloisonnement de la chaîne d'intermédiaires.
- **C3-T21, C3-T22 et C3-T23 sont à réduire en conséquence** :
  - C3-T21 ne garde que la conservation exacte des montants le long de la chaîne (A2) et le fait que toute la provenance reste d'affaire nulle ;
  - C3-T22 ne garde que le test métamorphique de traçage par juridiction sur les écritures, sans lecture de la vérité de provenance ;
  - C3-T23 (pose de l'étiquette sous un ordre marqué secret) devient sans objet ; il est supprimé ou remplacé par un test négatif : aucune étiquette n'est posée sur la chaîne.
- **C3 Q11 est fermée** par la présente décision, dès qu'elle est acceptée.
- **C7 Q5 reste ouverte et n'est pas traitée ici.** La question « quelle juridiction décide quand deux juridictions divergent (J2, J3) sur l'illégalité de la finalité d'un transfert » garde tout son objet, puisque la circonstance « finalité déclarée illégale par la juridiction » reste dans la table.
- Les sections 1, 3, 4 et 5 de `2026-11-20-provenance-etiquetage.md` ne sont pas modifiées. La section 5 de cette décision cite C3-T21 parmi les tests à modifier ; la réduction décidée ici est compatible avec cette mention.
- `2026-11-20-delegation-ordres.md` n'est pas modifiée.

## 4. À reporter après acceptation (hors de la présente décision)

| Fichier | Mise à jour |
| --- | --- |
| `docs/decisions/README.md` | Ajouter la ligne de la présente décision ; passer le statut de `2026-11-20-provenance-etiquetage.md` à « acceptée, modifiée par 2026-11-20-etiquetage-sans-marque-secrete.md » |
| `specs/cas-usage/C3-greve-financee.md` | Fixture (§2) et ordre de H sans marque de secret ; E3 ; ligne E3 du §5 ; lignes de provenance et d'étiquetage du §9 ; ligne A9 du §10 ; C3-T21 à C3-T23 réduits ; Q2 et Q11 fermées |
| `docs/architecture.md` | Matrice du §13 : revoir la cellule « Provenance (A9) » de C3, qui n'éprouve plus la propagation des étiquettes |
