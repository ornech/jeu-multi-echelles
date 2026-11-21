# Décision : Philox 4×64, ordre de traitement, tick de l'identifiant, empreinte d'état

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Modifie** : `2026-11-20-format-des-faits.md` (identifiant des faits de bulle, D3) ; `2026-11-21-journal-en-tete-et-numero-d-ordre.md` (point de contrôle et empreinte d'état, D4)
- **Concerne** : exigences A1, A6 ; `specs/noyau/hasard-a-compteur.md`, `specs/noyau/journal-et-instantanes.md`, `specs/noyau/temps-logique-et-ticks.md` ; `docs/precedents-noyau.md` (a, b, e)
- **Origine** : décisions de JF du 2026-11-21 lors de la revue des spécifications du noyau

## 1. Problème

La spécification du hasard retenait Philox 4×32-10 (clé 64 bits, compteur 128 bits), trop étroit pour une clé à cinq champs plus un indice de tirage. L'ordre de traitement par permutation de toutes les entités coûte O(n) par tick même quand peu d'entités agissent. L'identifiant d'un fait de bulle ne disait pas quel tick il porte. L'empreinte d'état d'un instantané était circulaire avec le fait `region.checkpointed`.

## 2. Décision proposée

**D1. Philox 4×64-10** (clé 128 bits, compteur 256 bits) remplace Philox 4×32-10.
- Les largeurs de champ du tableau « 4×64 » de `docs/precedents-noyau.md` (a) sont conservées comme **proposition à valider par JF** (graine 64, entité 64, contexte 8 + 56, tick local 64, type de tirage 32, indice 32).
- Toute valeur hors de la largeur de son champ est refusée, jamais tronquée.
- L'indice du tirage est un argument explicite de la fonction (valeur = f(clé, indice)), non un sixième champ de clé (HC-I1).
- Garanties statistiques de Philox 4×64 : à vérifier dans l'article [@salmon2011parallel].

**D2. Ordre de traitement dans un tick.** On trie les seules entités actives du tick par une clé tirée (type de tirage « ordre-tick », valeur sur 64 bits), contexte = région ; l'égalité est départagée par identifiant d'entité croissant. Coût O(k log k) pour k entités actives. Plus de permutation de toutes les entités. L'ajout d'une entité ne change pas l'ordre relatif des autres.

**D3. Identifiant de fait.** L'identifiant porte le tick de la **région**, y compris pour un fait de bulle ; le tick de la bulle reste dans l'enveloppe.

**D4. Empreinte d'état.** L'empreinte d'état est le SHA-256 de l'état seul, sans la tête de chaîne. Le fait `region.checkpointed` est inscrit en dernier du tick ; il porte l'empreinte d'état et son `prev_hash` le lie à la chaîne.

## 3. Conséquences

- Les vecteurs de référence (HC-T11) sont produits pour Philox 4×64-10 ; la version de l'algorithme de tirage de l'en-tête de journal le désigne.
- L'ordre d'inscription des faits d'un tick suit l'ordre D2 ; `region.checkpointed` en est exclu et vient toujours après.
- Aucun fait enregistré à ce jour : pas de migration.

## 4. À reporter après acceptation

- Dans `2026-11-20-format-des-faits.md` §1 : précision de la ligne `id` (tick de la région, y compris pour les faits de bulle).
- Dans `2026-11-21-journal-en-tete-et-numero-d-ordre.md` §2 : empreinte d'état sans tête de chaîne, rang de `region.checkpointed`.
- Garanties statistiques de Philox 4×64 et vecteurs de test publiés : à vérifier dans l'article.

## Références

salmon2011parallel ; mcglohon2021simultaneous.
