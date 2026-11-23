# Banc d'essai G1 : rapport (2026-11-23, deuxième exécution)

<!-- PROVISIONAL(toy-world): les mesures portent sur le monde jouet ; sortie : porte G1 franchie, banc réécrit sur le premier monde de référence -->

- Spécification : `specs/noyau/banc-g1.md` (BG-I5 : le banc rapporte, JF décide ; **ce document ne conclut pas sur la porte G1**).
- Données brutes (JSON canoniques, un par palier) : `docs/rapports/g1-2026-11-23/`. Elles remplacent celles de la première exécution (commit 87e347b avec modifications non commitées), dont les mesures d'application étaient inutilisables.
- Commande : `cargo run --release -p g1_bench -- <dossier> tests/g1-bench/p1-petit.json tests/g1-bench/p2-cible.json tests/g1-bench/p3-million.json`.
- Machine (D1) : Intel Core i5-11400H, 6 cœurs physiques, 12 threads, 31 Go, Linux 6.8.
- Version : commit `ba1b47e`, **arbre propre** (`modified: false`), `reproducible: true` aux trois paliers (BG-I6, BG-T13).
- Profils : graine 1, 250 détenteurs par région, 24 ticks d'une heure, 3 graines de conservation, 5 répétitions. P1 = 40 régions, P2 = 400, P3 = 4 000.
- Conditions : machine au repos, environ 17 minutes de calcul au total (la première exécution en avait pris environ 79).
- Ce qui a changé dans le noyau et le banc depuis la première exécution : écriture directe des octets canoniques (C2), chargement ancré `load_anchored` à la place du rejeu complet depuis instantané (M4), vérification du préfixe par région, séquentielle et parallèle (M11), chronométrage direct de l'application. Les écarts de durée entre les deux exécutions ne se lisent donc pas comme du bruit : ils viennent surtout de ces changements, principalement de C2 (génération et vérification environ 1,4 à 2,7 fois plus rapides).

## 1. Santé des exécutions (M8, M9)

Aucune exclusion aux trois paliers : bilan de chaque unité nul à chaque tick, journaux identiques en séquentiel et en parallèle, empreinte d'état du rejeu complet et du chargement ancré égales à celle de la génération.

## 2. Mesures par palier (médianes)

| | P1 (10 000) | P2 (100 000) | P3 (1 000 000) |
| --- | --- | --- | --- |
| faits générés | 138 985 | 1 389 138 | 13 909 121 |
| génération séquentielle | 0,74 s (187 k faits/s) | 7,46 s (186 k faits/s) | 73,96 s (188 k faits/s) |
| meilleure génération parallèle | 6 threads, 0,15 s (949 k faits/s) | 12 threads, 1,22 s (1 137 k faits/s) | 12 threads, 12,93 s (1 076 k faits/s) |
| vérification de la chaîne (rejeu) | 0,111 s (1,25 M faits/s) | 1,116 s (1,25 M faits/s) | 11,23 s (1,24 M faits/s) |
| application au rejeu (mesure directe) | 0,016 s (8,9 M faits/s) | 0,155 s (9,0 M faits/s) | 1,558 s (8,9 M faits/s) |
| chargement ancré (authentification de l'état, chaîne de la suite, application de la suite) | 0,108 s | 1,084 s | 10,94 s |
| dont application de la suite seule | 0,014 s ; 118 945 faits | 0,139 s ; 1 188 738 faits | 1,398 s ; 11 905 121 faits |
| vérification du préfixe, séquentielle (M11) | 0,016 s ; 20 000 faits | 0,165 s ; 200 000 faits | 1,633 s ; 2 000 000 faits |
| vérification du préfixe, parallèle par région (meilleur nombre de threads) | 0,009 s (6 threads, ×1,9) | 0,027 s (12 threads, ×6,1) | 0,269 s (12 threads, ×6,1) |
| pic de résidence | 0,24 Go | 2,23 Go | 16,90 Go |
| facteur limitant (règle : plus petite marge) | mémoire | mémoire | mémoire |

## 3. Comparaison aux cibles et rapport de charge (M10)

- Entités : 10 000, 100 000 et 1 000 000 mesurés ; la cible est 100 000.
- Rejeu face à génération (cible : rejeu au moins aussi rapide) : rapport mesuré 5,87 (P1), 5,87 (P2), 5,78 (P3), soit durée de génération séquentielle divisée par la durée du rejeu complet (vérification de la chaîne + application directe). La cible (rapport ≥ 1) est atteinte aux trois paliers dans la mesure ; la décision sur la cible reste à JF.
- Rejeu depuis instantané « d'un mois » : non mesurable ici (la durée d'un mois du monde n'est pas définie dans les profils). Le premier instantané de chaque région est pris tôt : la suite chargée représente 86 % du journal à tous les paliers, donc le chargement ancré mesuré (10,9 s à P3) est dominé par la vérification de la chaîne de la suite, pas par l'instantané.
- Débit nécessaire en temps réel (1 fait par entité et par heure, facteur de perception 4) : 11 faits/s à P1, 111 faits/s à P2, 1 111 faits/s à P3. Rapport débit parallèle mesuré / nécessaire : environ 85 000 à P1, 10 200 à P2 et 970 à P3.

## 4. Points à examiner avant d'interpréter

1. **Les deux mesures qui étaient inutilisables sont refaites** : l'application au rejeu et l'application de la suite sont chronométrées directement (pas de soustraction). Elles sont stables d'un palier à l'autre : environ 8,9 à 9,0 M faits/s pour l'application, tous paliers confondus.
2. **Vérification de la chaîne, ordre de grandeur révisé** (ancienne question de la vérification complète par l'instantané, §4.2 de la première version). Le débit de vérification est d'environ 1,24 M faits/s sur un cœur (11,23 s pour 13,9 M faits à P3), contre 450 000 mesurés à la première exécution, avant C2. Le chargement ancré ne lit plus le préfixe : il authentifie l'état, vérifie la chaîne de la suite et l'applique. Pour le préfixe, la vérification est un acte distinct (M11), parallélisable par région : accélération de 6,1 à 12 threads aux paliers P2 et P3, 1,9 à P1 (palier trop petit, dispersion supérieure à 20 % à 2 et 6 threads). Ordre de grandeur, non mesuré : un mois à 1 M d'entités à 1 fait par entité et par heure représente 400 à 700 M faits, soit environ 5 à 9 minutes de vérification sur un cœur et environ 1 minute en parallèle par région à 12 threads. La cible « une minute au plus » du rejeu depuis instantané d'un mois est donc au bord de la portée selon ce que la cible compte (chargement ancré avec suite courte, ou vérification de tout le préfixe) : à préciser par JF.
3. **Facteur limitant « mémoire » partout** : la règle compare des marges en ppm ; la mémoire disponible est le seul facteur fini. Il indique que P3 (16,9 Go de résidence sur 31) est proche de la limite de la machine, pas que le calcul est suffisant dans l'absolu.
4. **Pierres tombales (EN-T28)**, mesurées à P1 seulement : 49 octets par pierre tombale ; 19 octets par entité vivante ; 29 octets nets par entité détruite.
5. **M5** (rejeu avec lecture depuis fichier) : non traité ; le coût d'analyse du JSON reste inconnu.
6. **Parallélisme** : la génération parallèle n'a pas de dispersion supérieure à 20 % cette fois ; la vérification parallèle du préfixe en a à 2 threads (P1, P2), à 6 threads (P1) et à 4 threads (P2). Accélération de la génération limitée par le monde jouet (coût proportionnel à H) : ×5,7 à 12 threads à P3.
7. Les chiffres de génération reflètent le monde jouet (provisoire), pas le futur monde de référence.

## 5. Décision attendue de JF

Une seule : réviser ou non les cibles de la porte G1 d'après ce rapport (spécification, section 11, étape 4). Le banc n'en préjuge pas.
