# Banc d'essai G1 : premier rapport (2026-11-23)

<!-- PROVISIONAL(toy-world): les mesures portent sur le monde jouet ; sortie : porte G1 franchie, banc réécrit sur le premier monde de référence -->

- Spécification : `specs/noyau/banc-g1.md` (BG-I5 : le banc rapporte, JF décide ; **ce document ne conclut pas sur la porte G1**).
- Données brutes (JSON canoniques, un par palier) : `docs/rapports/g1-2026-11-23/`.
- Commande : `cargo run --release -p g1_bench -- <dossier> tests/g1-bench/p1-petit.json tests/g1-bench/p2-cible.json tests/g1-bench/p3-million.json`.
- Machine (D1) : Intel Core i5-11400H, 6 cœurs physiques, 12 threads, 31 Go, Linux 6.8.
- Version : commit 87e347b **avec modifications non commitées** (le banc lui-même) ; à refaire sur le commit du banc si JF veut un rapport rattaché à une version propre.
- Profils : graine 1, 250 détenteurs par région, 24 ticks d'une heure, 3 graines de conservation, 5 répétitions. P1 = 40 régions, P2 = 400, P3 = 4 000.
- Conditions : environ 79 minutes de calcul, machine au repos. Un premier lancement, concurrent d'un test de développement, a été interrompu et ses mesures écartées.

## 1. Santé des exécutions (M8, M9)

Aucune exclusion aux trois paliers : bilan de chaque unité nul à chaque tick, journaux identiques en séquentiel et en parallèle, empreinte d'état du rejeu complet et du rejeu depuis instantané égales à celle de la génération.

## 2. Mesures par palier (médianes)

| | P1 (10 000) | P2 (100 000) | P3 (1 000 000) |
| --- | --- | --- | --- |
| faits générés | 138 985 | 1 389 138 | 13 909 121 |
| génération séquentielle | 1,03 s (135 k faits/s) | 12,7 s (110 k faits/s) | 105,6 s (132 k faits/s) |
| meilleure génération parallèle | 6 threads, 670 k faits/s | 6 threads, 518 k faits/s | 12 threads, 773 k faits/s |
| vérification de la chaîne (rejeu) | 0,32 s | 5,19 s | 30,7 s |
| application au rejeu | inutilisable (§4.1) | inutilisable (§4.1) | inutilisable (§4.1) |
| charge de l'instantané (vérification complète de la chaîne + empreinte + copie, §4.2) | 0,33 s | 5,30 s | 29,99 s |
| application de la suite de l'instantané | inutilisable (§4.1) ; 118 945 faits | inutilisable (§4.1) ; 1 188 738 faits | inutilisable (§4.1) ; 11 905 121 faits |
| pic de résidence | 0,21 Go | 2,34 Go | 17,07 Go |
| facteur limitant (règle : plus petite marge) | mémoire | mémoire | mémoire |

## 3. Comparaison aux cibles et rapport de charge (M10)

- Entités : 10 000, 100 000 et 1 000 000 mesurés ; la cible est 100 000.
- Rejeu face à génération (cible : rejeu au moins aussi rapide) : rapport mesuré 3,2 (P1), 2,0 (P2), 3,3 (P3), en vérification de chaîne seule ; l'application étant inutilisable (§4.1), la comparaison complète rejeu/génération n'est pas établie par ce rapport.
- Rejeu depuis instantané « d'un mois » : non mesurable ici (la durée d'un mois du monde n'est pas définie dans les profils) ; à P3, la charge de l'instantané seule dure 30 s (§4.2).
- Débit nécessaire en temps réel (1 fait par entité et par heure, facteur de perception 4) : 11 faits/s à P1, 111 faits/s à P2, 1 111 faits/s à P3. Rapport débit parallèle mesuré / nécessaire : environ 60 300 à P1, 4 660 à P2 (518 k contre 111 faits/s) et 696 à P3 (773 k contre 1 111 faits/s).

## 4. Points à examiner avant d'interpréter

1. **Application au rejeu et application de la suite : mesures inutilisables.** Le banc les obtenait par soustraction de deux chronométrages (`rejeu − vérification`, `rejeu depuis instantané − charge`), soit deux mesures bruitées dont la différence est instable (0,9 ms à P1 contre 1,0 s à P2 pour 10 fois moins de faits). De plus `replay()` revérifie la chaîne : la soustraction n'isole pas l'application. Défaut du banc, pas du noyau. Corrigé dans le code après ce rapport (chronométrage direct de l'application, test qui échoue si l'application est neutralisée) ; **non remesuré**, les valeurs ci-dessus restent à produire à la prochaine exécution.
2. **Question ouverte pour JF : le rejeu depuis instantané vérifie toute la chaîne.** `replay_from_snapshot` appelle `log.verify()` sur l'ensemble du FactLog avant d'appliquer la suite (`crates/kernel/src/snapshot.rs:108`). La « charge de l'instantané » mesurée est donc le coût de la vérification de tout l'historique, pas celui de l'instantané : 29,99 s contre 30,7 s de vérification complète à P3. Le débit de vérification est d'environ 450 000 faits/s sur un cœur (13,9 M faits en 30,7 s). Ordre de grandeur, non mesuré : un mois à 1 M d'entités à 1 fait par entité et par heure représente 400 à 700 M faits, soit 15 à 25 minutes sur un cœur, 1 à 2 minutes en parallèle par région sur 12 threads, pour un seul mois d'historique ; le coût croît avec l'historique total, pas avec la suite. La cible « une minute au plus » paraît hors de portée tant que l'instantané revérifie tout. Ce rapport ne conclut pas ; le sujet touche l'architecture du noyau et les décisions acceptées sur le FactLog et les instantanés, donc relève de JF.
3. **Facteur limitant « mémoire » partout** : la règle compare des marges en ppm ; la mémoire disponible est le seul facteur fini. Il indique que P3 (17 Go de résidence sur 31) est proche de la limite de la machine, pas que le calcul est suffisant dans l'absolu.
4. **Pierres tombales (EN-T28)**, mesurées à P1 seulement : 49 octets par pierre tombale ; 19 octets par entité vivante ; 29 octets nets par entité détruite.
5. **M5** (rejeu avec lecture depuis fichier) : non traité ; le coût d'analyse du JSON reste inconnu.
6. **Parallélisme** : dispersion supérieure à 20 % entre minimum et maximum à 12 threads (P1, P2) et à 6 threads (P1) ; accélération limitée par le monde jouet (coût proportionnel à H).
7. Les chiffres de génération reflètent le monde jouet (provisoire), pas le futur monde de référence.

## 5. Décision attendue de JF

Une seule : réviser ou non les cibles de la porte G1 d'après ce rapport (spécification, section 11, étape 4). Le banc n'en préjuge pas.
