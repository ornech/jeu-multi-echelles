# Composant du noyau : banc d'essai G1
<!-- PROVISIONAL(toy-world): le banc mesure le monde jouet ; sortie : porte G1 franchie, banc réécrit sur le premier monde de référence -->

- Statut : validée par JF le 2026-11-23. Modification du 2026-11-23 : BG-I1, D6 et BG-T01a à BG-T01d validés par JF (réponse en séance du 2026-11-23) ; **BG-I6 et BG-T13a à BG-T13d à valider**. Ajout du 2026-11-23, acceptée par JF en séance (marque « validée » à poser par JF) : M11 (vérification du préfixe, parallélisme par région côté appelant) et BG-T14a, BG-T14b. Le reste est inchangé.
- Date : 2026-11-23
- Porte visée : G1

## 1. Objet

Mesurer, sur la machine de référence, ce que le noyau et le monde jouet actuels peuvent porter : nombre d'entités, débit de génération, vitesse de rejeu, coût en mémoire et en stockage. Le banc **ne modifie ni le noyau ni le monde jouet** (décision de JF, 2026-11-23) : il les appelle tels quels et consigne leurs limites. Le noyau peut évoluer par ailleurs, sur spécification validée par JF, dans ses propres commits (D6). Son premier rapport sert à réviser, une seule fois, les cibles de la porte G1 (`docs/feuille-de-route.md`, section Phase 1), sur décision de JF.

Le banc répond à une question : **le noyau, tel qu'il est conçu, peut-il faire vivre le monde que le jeu exige, ou faut-il changer l'architecture avant d'aller plus loin ?** Il ne teste ni la qualité du jeu ni la préhistoire du monde (voir section 7, D3).

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| Porte G1 : 100 000 entités ; rejeu complet au moins aussi rapide que la génération ; rejeu depuis un instantané d'un mois en une minute au plus | `docs/feuille-de-route.md` | `docs/decisions/2026-11-22-methode-juste-a-temps.md` |
| Modèle de charge (100 000 entités, 1 fait par entité et par heure du monde, 3 faits de perception par fait du monde, 500 octets par fait, k = 24) | architecture §12 | `docs/decisions/2026-11-20-format-des-faits.md` §4, `2026-11-20-valeur-de-k.md` |
| Conservation sur 10 ans × 20 racines de hasard (version d'un an en intégration continue) | `specs/noyau/conservation.md` | `docs/decisions/2026-11-22-methode-juste-a-temps.md` |
| Indicateur de coût mémoire des pierres tombales (EN-T28) | `specs/noyau/entites.md` | feuille de route, étape 13 |
| Le noyau ne dépend pas du banc ; le banc peut lire l'horloge | `specs/noyau/structure-du-depot.md` SD-I10, SD-T09 | `docs/decisions/2026-11-21-noyau-no-std.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | profil de charge | racine de hasard ; nombre de régions R ; détenteurs par région H ; probabilités d'action (ppm) ; durée du tick de région ; nombre de ticks ; intervalle d'instantané. Fichier de données sous `tests/g1-bench/`, jamais codé en dur |
| entrée | machine de référence | description consignée par le rapport : modèle du processeur, cœurs physiques, threads, mémoire, disque, système (voir D1) |
| sortie | rapport | un fichier JSON canonique par exécution (mesures de la section 4, profil, machine, version du dépôt) et un résumé en Markdown dans `docs/` |
| sortie | échelle | pour chaque taille du plan de la section 5 : la mesure et le facteur limitant (calcul, mémoire, stockage ou coût du monde jouet) |

## 4. Mesures

Chaque mesure est répétée au moins 5 fois ; le rapport donne la médiane, le minimum et le maximum, jamais une valeur isolée. Les durées sont lues sur l'horloge système, dans le banc seulement.

| Id | Mesure | Unité |
| --- | --- | --- |
| M1 | génération : faits produits par seconde, sur un cœur, en fonction de H (taille de région) | faits/s |
| M2 | génération en parallèle : une région par cœur, 1 à 12 threads | faits/s, facteur d'accélération |
| M3 | rejeu complet : vérification de la chaîne et application, mesurés séparément | faits/s |
| M4 | rejeu depuis un instantané : charge de l'instantané, puis application de la suite | s, faits/s |
| M5 | rejeu avec lecture : faits relus depuis un fichier, si l'interface du noyau le permet sans le modifier (voir Q2) | faits/s |
| M6 | mémoire : octets par fait conservé, octets par détenteur de l'état, pic de la résidence | octets |
| M7 | stockage : octets par fait sérialisé, taille d'un instantané par détenteur | octets |
| M8 | conservation : bilan nul à chaque tick, sur N racines de hasard et la durée du banc | réussite / échec |
| M9 | déterminisme : mêmes paramètres, mêmes journaux octet par octet, en séquentiel et en parallèle | réussite / échec |
| M10 | rapport de charge : débit nécessaire pour tenir le modèle de charge en temps réel (k = 24) à E entités, comparé au débit mesuré | rapport sans unité |
| M11 | vérification du préfixe : `verify_prefix` sur la région de chaque instantané, séquentiellement puis en parallèle (une région par thread, côté appelant), pour chaque nombre de threads du profil ; faits du préfixe par seconde et facteur d'accélération | faits/s, facteur d'accélération |

## 5. Plan d'échelle

Le banc exécute le profil à plusieurs tailles pour établir ce qui limite, sans présupposer le résultat.

| Palier | Entités (R × H) | Rôle |
| --- | --- | --- |
| P1 | 10 000 | point bas, vérification du banc |
| P2 | 100 000 | cible de la porte G1 |
| P3 | 1 000 000 | mesure d'échelle voulue par JF (« je ne sais pas encore si le moteur tient »), non bloquante |

**Taille de région.** Le monde jouet coûte un temps proportionnel à H par fait (copie de l'état et construction de la liste de destinations à chaque fait) : mesuré à environ 180 000 faits/s sur un cœur pour 250 détenteurs, et 17 000 faits/s pour 4 000. Ne pouvant pas corriger ce coût (le banc ne modifie pas le monde jouet), le banc répartit les entités en R régions de H au plus égal à une valeur fixée par M1, et **consigne cette limite comme artefact du monde jouet**, pas comme limite du noyau. La valeur de H retenue est un résultat de M1, pas une hypothèse.

## 6. Invariants

- **BG-I1** Le banc ne modifie aucun fichier de `crates/kernel` ni de `crates/toy-world` ; il n'en lit que l'interface publique. Mécaniquement : **aucun commit ne modifie à la fois le banc (`crates/g1_bench`, `tests/g1-bench/`) et le noyau ou le monde jouet (`crates/kernel`, `crates/toy-world`)**. Ce que le banc mesure est donc toujours un état du noyau décidé et commité à part, jamais ajusté dans le commit du banc.
- **BG-I2** Le noyau ne dépend pas du banc (SD-I10).
- **BG-I3** Aucune valeur du profil ni de la machine n'est codée en dur ; le rapport consigne tout ce qui est nécessaire pour rejouer la mesure (profil, racine de hasard, version du dépôt).
- **BG-I4** Une mesure de durée n'est jamais calculée à partir d'une exécution dont le résultat a échoué à M8 ou M9.
- **BG-I5** Le banc ne produit aucune conclusion de franchissement : il rapporte, JF décide.
- **BG-I6** Le rapport consigne l'état du dépôt (`version.modified`), lu **une seule fois, avant la première mesure** du lot : les fichiers que le banc écrit ensuite ne comptent pas. `version.reproducible` vaut vrai seulement si le commit est connu et l'arbre propre ; sinon faux, et le résumé Markdown porte la mention « NON REPRODUCTIBLE ». Le banc mesure quand même : il signale, il ne refuse pas.

## 7. Décisions déjà prises (JF, 2026-11-23)

- **D1** Machine de référence : à nommer dans le premier rapport, d'après la machine de développement (Intel Core i5-11400H, 6 cœurs physiques, 12 threads, 31 Go de mémoire vive). Elle est consignée telle quelle ; un changement de machine réinitialise les mesures.
- **D2** Aucune modification du noyau ni du monde jouet à ce stade.
- **D3** Pas de préhistoire à G1. La cible « 10 ans du monde en une heure » (87 660 fois le temps réel, 2,4 M faits/s à 100 000 entités sans perception, mesure maximale actuelle d'environ 0,8 M faits/s) n'est pas un critère du banc ; M10 donne le rapport entre débit mesuré et débit nécessaire pour toute durée de préhistoire future. Attente acceptée pour la génération d'une préhistoire : un à deux jours.
- **D4** Les cibles de la feuille de route ne sont pas modifiées ; le rapport les compare aux mesures, et la révision unique prévue se décide sur ce rapport.
- **D5** Mille milliers d'entités (P3) sont mesurés sans bloquer ; le facteur limitant est consigné.
- **D6** (2026-11-23, à valider) D2 vise le banc, pas le noyau : le noyau peut être modifié sur spécification validée par JF (chargement ancré, canonicalisation directe), dans des commits qui ne touchent pas le banc (BG-I1). Une mesure garde son sens parce que le rapport consigne la version du dépôt (BG-I3), non parce que le noyau est figé. Le contrôle antérieur, qui échouait dès que le noyau différait de `HEAD`, exigeait une dérogation à chaque commit du noyau et ne retenait rien d'un commit déjà fait ; il est remplacé par BG-T01a à BG-T01d.

## 8. Critères d'acceptation

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| BG-T01a | BG-I1 | Sur un dépôt temporaire, un ensemble de modifications qui touche à la fois un fichier du banc et un fichier de `kernel` ou de `toy-world` fait échouer le contrôle (`tools/garde_banc.sh`), qui nomme les deux fichiers. | négatif |
| BG-T01b | BG-I1, D6 | Un ensemble de modifications qui ne touche que `kernel` ou `toy-world` est accepté. | propriété |
| BG-T01c | BG-I1 | Un ensemble de modifications qui ne touche que le banc est accepté. | propriété |
| BG-T01d | BG-I1 | Les modifications indexées, non indexées et les fichiers non suivis comptent tous ; un ensemble vide est accepté. | propriété |
| BG-T13a | BG-I6 | Sur un dépôt temporaire propre, avec la sortie hors du dépôt, le rapport donne le commit du dépôt, `modified` faux et `reproducible` vrai. | propriété |
| BG-T13b | BG-I6 | Avec un fichier non suivi dans le dépôt, le rapport donne `modified` vrai et `reproducible` faux ; le résumé porte « NON REPRODUCTIBLE ». | négatif |
| BG-T13c | BG-I6 | Hors de tout dépôt Git, le rapport donne un commit et un état inconnus et `reproducible` faux ; la mesure a lieu. | négatif |
| BG-T13d | BG-I6 | Dépôt propre, sortie dans le dépôt, deux profils : les deux rapports donnent `modified` faux. | propriété |
| BG-T14a | M11 | Au palier P1, le rapport donne, pour la vérification du préfixe, le nombre de faits du préfixe, la durée séquentielle et la durée par nombre de threads, chacune avec médiane, minimum et maximum, et le facteur d'accélération au meilleur nombre de threads. | propriété |
| BG-T14b | M11, BG-I4 | Quand l'instantané est confronté au FactLog d'une autre région, la vérification du préfixe est refusée et les durées de M11 sont exclues des mesures. | négatif |
| BG-T02 | BG-I2, SD-I10 | `cargo tree -p kernel` ne contient pas `g1_bench`. | propriété |
| BG-T03 | M8 | Sur N racines de hasard et la durée du profil, le bilan de chaque unité est nul à chaque tick, au palier P1. | porte |
| BG-T04 | M9 | Deux exécutions de même racine de hasard, en séquentiel puis en parallèle, donnent des journaux identiques octet par octet, au palier P1. | porte |
| BG-T05 | M3 | Le rejeu complet reproduit l'état de génération (empreinte d'état) et son débit est consigné. | porte |
| BG-T06 | M4 | Le rejeu depuis un instantané donne le même état que le rejeu complet, et son débit est consigné. | porte |
| BG-T07 | BG-I3 | Le rapport JSON contient profil, machine, version du dépôt et mesures avec médiane, minimum et maximum ; un profil modifié change le rapport. | propriété |
| BG-T08 | BG-I4 | Une exécution dont la conservation est volontairement faussée est exclue des mesures de durée et signalée. | négatif |
| BG-T09 | M10 | Au palier P2, le rapport donne le débit nécessaire en temps réel (modèle de charge, k = 24) et sa comparaison à M2. | propriété |
| BG-T10 | EN-T28 | Le rapport donne le coût mémoire mesuré des pierres tombales par entité détruite. | propriété |
| BG-T11 | M10 | Le rapport des paliers P1 à P3 nomme, pour chacun, le facteur limitant (calcul, mémoire, stockage ou monde jouet). | propriété |
| BG-T12 | BG-I5 | Le rapport ne contient aucun verdict « porte franchie » ; il compare les mesures aux cibles et laisse la décision à JF. | négatif |

## 9. Cas limites

- Palier P3 : la mémoire de la machine est dépassée avant la fin ; le banc arrête proprement, consigne le pic et le palier atteint, et ne retient pas la mesure comme échec du noyau.
- Une région à H faible mesure mal le parallélisme (peu de travail par cœur) : le rapport signale la plage de H valable pour M2.
- Charge de la machine par d'autres processus pendant une mesure : les répétitions encadrent la médiane ; une dispersion supérieure à 20 % entre minimum et maximum est signalée.
- Cœurs logiques en excès (hyper-threading) : le facteur d'accélération de M2 est rapporté aux cœurs physiques et aux threads.
- Données de test absentes ou profil invalide : refus avec motif, aucune mesure.

## 10. Questions ouvertes

- **Q1** Le noyau et le monde jouet n'étant pas modifiables, la mesure M1 est biaisée par le coût proportionnel à H. Le rapport consigne cet artefact (section 5). La correction du monde jouet, qui améliorerait M1 et M2, exige une décision de JF ; elle n'est pas incluse ici.
- **Q2** M5 (rejeu avec lecture depuis un fichier) suppose une interface de lecture du FactLog que je n'ai pas vérifiée. Si elle n'existe pas dans l'interface publique, M5 est consignée « non mesurable à ce stade » et le coût d'analyse du JSON reste inconnu.
- **Q3** Le profil de perception du modèle de charge (3 faits de perception par fait du monde) n'existe pas dans le monde jouet. Le banc le simule seulement par un facteur multiplicatif dans M10, sans produire de faits de perception.
- **Q4** Durée en ticks du profil du palier P2 : à fixer d'après M1 (une durée d'un an du monde est l'ordre de grandeur de l'intégration continue).
- **Q5** Ajout de la source littéraire à `docs/sources.bib` (statut `a-verifier`) pour les principes de mesure (répétitions, médiane) : à décider avec JF, aucune référence n'est inventée.
- **Q6** M11 mesure la vérification du préfixe (`verify_prefix`, CA-I5 : seule voie qui lit le préfixe) que M4 ne couvre plus depuis le chargement ancré. Le parallélisme est celui de l'appelant (une région par thread, option B1 retenue par JF) ; un parallélisme interne à la chaîne d'une région (B2, arbre de hachage) n'est mesuré que si M11 montre qu'il est nécessaire.

## 11. Enchaînement

1. Validation de cette spécification par JF.
2. Fichier `.feature` (ce qui est attendu) et plan de code, validés par JF.
3. Crate `g1_bench`, tests BG-T01 à BG-T12, premier rapport.
4. Décision de révision des cibles (une seule), puis franchissement ou non de G1.
