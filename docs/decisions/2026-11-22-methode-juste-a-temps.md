# Décision : spécification juste à temps, un module à la fois

- **Date** : 2026-11-22
- **Statut** : acceptée
- **Modifie** : `2026-11-20-arbitrages-cas-usage.md` (section 5, feuille de route : ordre des étapes de la phase 1)
- **Concerne** : `docs/feuille-de-route.md` (étape en cours, tableau « De la décision au code », objectif de la phase 1) ; `docs/architecture.md` §3 (méthode) ; `CLAUDE.md` (plafond des spécifications, abandon de l'outil d'état) ; `specs/outils/etat-du-projet.md` (abandonnée)
- **Origine** : décisions de JF du 2026-11-22

## 1. Problème

La feuille de route ordonnait la phase 1 ainsi : spécifier tout le noyau minimal avant tout code. Les spécifications du noyau ont grandi (jusqu'à 11 000 mots pour l'outil d'état) sans qu'aucune ligne de code ne vérifie leurs hypothèses. Une spécification écrite sans le retour du code accumule des erreurs que seul le code révèle.

## 2. Décision

**D1. Spécification juste à temps, un module à la fois.** Pour chaque module : spécifier, planifier le code (plan validé par JF), coder, tester, puis corriger la spécification d'après ce que le code a révélé.

**D2. Plafond : environ 3 000 mots par spécification de module.** Au-delà, la spécification est découpée. Le plafond s'applique à la rédaction d'une spécification et à sa correction après le code, pas rétroactivement aux spécifications existantes tant que leur module n'est pas repris.

**D3. L'outil d'état est abandonné.** `tools/etat.py`, ses tests, son hook et `docs/etat.html` sont supprimés. `specs/outils/etat-du-projet.md` passe au statut abandonnée et reste comme document historique, sans autre modification.

**D4. Objectif de la phase 1 : un squelette qui marche** (hasard, temps, journal, monde jouet minimal, de bout en bout) [@cockburn2004crystalclear], puis la porte G1.

**D5. En parallèle : prototype papier** de la boucle de jeu et des objectifs du joueur, avant tout nouveau détail sur le robot (fichier prévu dans docs/, nommé prototype-papier, à écrire).

**D6. Tests reportés au monde jouet.** Un test qui exige un monde jouet complet n'est pas écrit au moment du module : HC-T09 (hasard), TL-T09 (temps), JI-T04 (journal), CO-T13 (conservation). Ils sont écrits avec le monde jouet. La conservation est codée avant le banc d'essai G1, car la porte G1 exige CO-T11.

**D7. Exigences pour le plan de code du hasard à compteur.**
- Le plan liste les champs de la clé de tirage qui dépendent de `specs/noyau/entites.md` (taille des identifiants, Q10 de `temps-logique-et-ticks.md`). Si une taille n'est pas décidée, l'agent s'arrête et pose la question à JF ; il ne suppose pas.
- Les vecteurs de test de Philox 4×64-10 viennent de la distribution de référence Random123 [@salmon2011parallel], avec le chemin exact du fichier cité dans le plan. Aucun vecteur n'est généré par l'agent.

## 3. Inchangé

Constitution (`CLAUDE.md`) ; aucune règle de jeu sans source ; décisions consignées ; tests comme contrat ; plan de code validé par JF avant tout code ; aucun code sans spécification validée du module concerné.

## 4. Conséquences

- La feuille de route est réordonnée : plan de code puis code, module par module, en commençant par le hasard à compteur.
- Les spécifications du noyau existantes restent valides ; elles sont corrigées après le code de leur module. `entites.md` et `structure-du-depot.md` dépassent le plafond et seront découpées quand leur module sera repris.
- Cette méthode s'inspire de pratiques décrites dans [@bockeler2025sdd] ; ce texte n'est pas vérifié et ne fonde aucune règle de jeu.

## 5. À vérifier

- Les deux sources (Böckeler 2025, Cockburn 2004) : statut a-verifier, intitulés et pages non consultés.
