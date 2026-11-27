# Composant du noyau : journal et instantanés

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation) ; mis en conformité avec le code construit le 2026-11-24 (colonne « État » du §5 et rapports ouverts du §9) : aucune exigence ni aucune valeur du monde modifiée ; JI-I1, JI-I2 et JI-T03 amendés le 2026-11-27 (`specs/noyau/suppression-des-faits.md`, validée par JF)
- Date : 2026-11-21
- Porte visée : G1

## 1. Objet

Conserver l'histoire du monde sous forme de faits immuables, horodatés, chaînés et versionnés, un journal par région ; permettre le rejeu complet et le rejeu depuis un instantané avec le même résultat ; consigner séparément les faits de sécurité, hors rejeu. L'état du monde est une conséquence du journal, jamais sa source.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| A6 journal, rejeu, instantané | architecture §5, §16 | `docs/decisions/2026-11-20-format-des-faits.md` |
| Faits `system` et `admin`, journal par région, journal de sécurité | architecture §5, §16 | `docs/decisions/2026-11-20-faits-systeme-et-securite.md` |
| Le canal transporte des faits, jamais des coefficients | CLAUDE.md, architecture §5 | `docs/decisions/2026-11-20-format-des-faits.md` |
| Régions et bulles (un journal par région) | architecture §7 | `docs/decisions/2026-11-20-regions-et-bulles.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fait proposé | enveloppe du format v1 : émetteur, genre, temps du monde, tick local, charge utile, version de schéma |
| entrée | en-tête de journal | racine de hasard, version de schéma, empreinte des données de règles, version de l'algorithme de tirage ; créé avec la région |
| entrée | demande d'instantané | région, tick ; aussi un instantané automatique par mois du monde |
| sortie | fait inscrit | identifiant `<région>-t<tick>-<ordre sur 8 chiffres>`, empreinte du précédent (`prev_hash`) ; pour le premier fait, l'empreinte de l'en-tête |
| sortie | lecture | faits d'une région dans un intervalle, après montée de version (upcasting) |
| sortie | instantané | état complet de la région à un tick : variables paresseuses sous la forme (valeur, instant), compteurs de ticks des bulles, aucun état de hasard ; avec l'empreinte d'état (SHA-256 de l'état seul, sans la tête de chaîne) ; le fait `region.checkpointed` qui le désigne porte cette empreinte |
| sortie | rejeu | état reconstruit, comparable par empreinte d'état (SHA-256 de la sérialisation canonique triée de l'état seul, sans tête de chaîne) |
| sortie | point de contrôle | fait `system` `region.checkpointed` inscrit à chaque instantané, en dernier du tick ; il porte l'empreinte d'état de l'instantané, le temps du monde et le tick de la région ; son `prev_hash` le lie à la chaîne |

Format fixé par décision : JSON canonique (UTF-8, clés triées, entiers seulement), SHA-256, faits immuables, une correction est un fait de compensation.

## 4. Invariants

- **JI-I1** Un fait inscrit n'est jamais modifié. Seule la suppression des faits ordinaires (`specs/noyau/suppression-des-faits.md`) en retire.
- **JI-I2** Chaque fait désigne l'empreinte du fait précédent de sa région (le premier, celle de l'en-tête) ; toute altération rompt la chaîne. Après une suppression, la chaîne se vérifie sur la partie continue, et la mémoire par son empreinte (`specs/noyau/suppression-des-faits.md`).
- **JI-I3** La sérialisation est canonique : un même fait donne les mêmes octets sur toute plate-forme.
- **JI-I4** Le rejeu n'utilise que le journal, la racine de hasard et les données de règles ; ni horloge, ni état externe.
- **JI-I5** Seul l'émetteur autorisé par le genre d'un fait peut l'inscrire (`system` : moteur du monde, passerelle de sessions ou validateur selon le fait ; `admin` : signé).
- **JI-I6** Les faits de sécurité ne sont pas dans le journal rejoué.
- **JI-I8** L'en-tête d'un journal contient la racine de hasard, la version de schéma, l'empreinte des données de règles et la version de l'algorithme de tirage ; il n'est pas un fait.
- **JI-I9** Tout instantané a un point de contrôle correspondant dans le journal, qui porte son empreinte d'état : l'instantané entre dans la chaîne par le `prev_hash` du point de contrôle. L'empreinte d'état porte sur l'état seul, jamais sur la tête de chaîne : pas de circularité (D4 de `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)).
- **JI-I10** Le fait `region.checkpointed` est le dernier fait inscrit de son tick ; aucun fait du même tick ne le suit, et il est exclu de l'ordre de traitement.
- **JI-I7** Un fait d'une version ancienne est lu sans réécriture du stockage.
- **JI-I11** L'état d'une région est sérialisé en JSON canonique : ni flottant, ni clé de table qui ne soit pas une chaîne ; un état qui y manque n'a pas d'instantané (refusé). Le rejeu applique chaque fait à l'état par le trait `RegionState` ; les points de contrôle sont ignorés au rejeu (`crates/kernel/src/snapshot.rs`).

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test | Nature | État (code tel que construit) |
| --- | --- | --- | --- | --- |
| JI-T01 | JI-I3 | Pour 1 000 faits tirés au hasard, deux sérialisations donnent les mêmes octets, y compris après permutation de l'ordre des clés d'entrée. | propriété | réalisé (`canonical.rs`) |
| JI-T02 | JI-I2 | Altérer un octet d'un fait quelconque d'un journal de N racines de hasard est détecté par la vérification de chaîne, en désignant ce fait. | propriété | réalisé (`fact_log.rs`) |
| JI-T03 | JI-I1 | Toute tentative de modifier un fait inscrit, ou d'en retirer un hors de la suppression des faits ordinaires, est refusée et le journal reste identique. | négatif | réalisé (`fact_log.rs`) |
| JI-T04 | G1 « même racine de hasard = même journal » | Deux exécutions de même racine de hasard d'un monde jouet sur N racines de hasard produisent des journaux identiques octet par octet. | porte | réalisé (`crates/toy-world/tests/toy_world.rs`), N racines de hasard ; reconduit sur 20 racines de hasard et 10 ans par GD-T04 et GD-T06 (`garanties-de-duree-g1.md`) |
| JI-T05 | G1 « rejeu complet » | Le rejeu complet d'un journal de N racines de hasard reproduit l'état final de la génération, à la même empreinte d'état. | porte | réalisé (`snapshot.rs`) |
| JI-T06 | G1 « rejeu depuis instantané » | Pour N racines de hasard et plusieurs ticks d'instantané tirés au hasard, rejeu depuis l'instantané puis suite du journal donne le même état final que le rejeu complet. | porte, métamorphique | réalisé (`snapshot.rs`) |
| JI-T07 | JI-I4 | Le rejeu avec horloge système falsifiée et ordre de lecture de fichiers perturbé donne le même état. | métamorphique | partiel (`crates/kernel/tests/no_clock.rs`) : le noyau n'a ni horloge à falsifier ni fichier à lire ; le test vérifie les dépendances et le garde, voir §9 |
| JI-T08 | JI-I7 | Un journal écrit en version v1 est lu après ajout d'une version v2 du schéma, et le rejeu donne le même état qu'avant. | propriété | **non réalisé** : aucune version 2 du schéma n'existe ; l'évolution de format est reportée à G2 (`feuille-de-route.md`) ; voir §9 |
| JI-T09 | JI-I5 | Un fait `system` de genre bulle proposé par un émetteur non autorisé est refusé et inscrit au journal de sécurité. | négatif | **non réalisé** : aucun journal de sécurité dans le code ; décision de JF attendue, voir §9 |
| JI-T10 | JI-I6 | Le rejeu d'un monde avec ou sans journal de sécurité donne le même état. | métamorphique | **non réalisé** : même raison que JI-T09, voir §9 |
| JI-T11 | format, D3 | L'identifiant d'un fait respecte `<région>-t<tick 15 chiffres>-<ordre 8 chiffres>`, le tick étant celui de la région pour tout fait, y compris un fait de bulle, et les identifiants d'une région sont strictement croissants. | propriété | réalisé (`crates/toy-world/tests/toy_world.rs`) |
| JI-T19 | D3 | Un fait de bulle porte le tick de la région dans son identifiant et le tick de la bulle dans l'enveloppe ; l'ordre strict de JI-T11 tient avec des faits de bulle intercalés. | propriété | **non réalisé** : aucune bulle n'existe dans le noyau ; voir §9 |
| JI-T14 | JI-I8 | Le premier fait d'un journal a pour `prev_hash` l'empreinte de l'en-tête ; altérer la racine de hasard de l'en-tête rompt la chaîne ; une région créée plus tard a son en-tête à sa création. | propriété | réalisé (`fact_log.rs`) |
| JI-T15 | Q2 | Un instantané contient les variables paresseuses en (valeur, instant), les compteurs de ticks des bulles et aucun état de hasard ; deux instantanés du même état donnent la même empreinte d'état. | propriété | réalisé (`snapshot.rs`) |
| JI-T16 | ordre | L'ordre d'inscription des faits d'un tick suit l'ordre de traitement « ordre-tick » (tri des entités actives par clé tirée) de `hasard-a-compteur.md`, `region.checkpointed` excepté, qui vient en dernier ; un ordre d'évaluation perturbé donne le même journal. | métamorphique | réalisé (`crates/toy-world/tests/toy_world.rs`) |
| JI-T17 | JI-I9, JI-I10 | Un instantané sans fait `region.checkpointed` correspondant est refusé au chargement ; un `region.checkpointed` dont le `prev_hash` ne désigne pas le fait précédent de la chaîne est refusé. | négatif | réalisé (`snapshot.rs`) |
| JI-T18 | JI-I9, D4 | Altérer un octet de l'état d'un instantané est détecté par comparaison avec l'empreinte d'état du point de contrôle ; l'empreinte d'état d'un même état est identique quelle que soit la tête de chaîne au moment de l'instantané. | propriété | réalisé (`snapshot.rs`) |
| JI-T20 | JI-I10 | Pour N racines de hasard, dans chaque tick qui contient un fait `region.checkpointed`, celui-ci a le numéro d'ordre le plus élevé du tick ; tenter d'inscrire un autre fait après lui dans le même tick est refusé. | propriété, négatif | réalisé (`snapshot.rs`) |
| JI-T12 | rejeu et bulles | Le rejeu d'un journal contenant ouverture, vie et fermeture d'une bulle reproduit l'état, sans émettre de nouveau fait `system`. | propriété | **non réalisé** : aucune bulle n'existe dans le noyau ; voir §9 |
| JI-T13 | banc G1 | Le rejeu complet de 100 000 entités sur 10 ans du monde ne dépasse pas la durée de génération, et le rejeu depuis un instantané d'un mois ne dépasse pas 1 minute, sur la machine de référence (Q5). | porte, performance | **non réalisé comme test** : porté par les mesures M3 et M4 du banc (`banc-g1.md`), qui rapportent sans conclure ; seuils à décider par JF, voir §9 |

## 6. Cas limites

- Journal vide ; instantané au tick 0 ; instantané au dernier tick ; deux faits au même tick (ordre) ; plus de 99 999 999 faits dans un tick (dépassement des 8 chiffres d'ordre : refus).
- Fait dont la charge utile contient un flottant ou une chaîne non normalisée : refusé.
- Instantané pris au milieu d'une bulle ouverte.
- Fait de compensation visant un fait déjà archivé.
- Archivage de faits anciens : la chaîne doit rester vérifiable après archivage.

## 7. Questions ouvertes

- **Q1** Ordre à l'intérieur d'un tick : fermée par décision de JF du 2026-11-21. L'ordre d'inscription des faits suit l'ordre de traitement des entités, tri des entités actives par clé tirée par tick (`hasard-a-compteur.md`, Q2 ; D2 de `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)).
- **Q2** Contenu d'un instantané et empreinte : fermée par décision de JF du 2026-11-21. État complet de la région, variables paresseuses en (valeur, instant), compteurs de ticks des bulles, aucun état de hasard ; empreinte d'état = SHA-256 de la sérialisation canonique triée de l'état seul, sans tête de chaîne (D4, `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)). Entrée de l'instantané dans la chaîne : fermée par décision de JF du 2026-11-21 ; le point de contrôle `region.checkpointed` porte l'empreinte d'état (voir `temps-logique-et-ticks.md`, TL-I7). Voir `docs/precedents-noyau.md` (e).
- **Q3** Consignation de la racine de hasard : fermée par décision de JF du 2026-11-21. La racine de hasard est dans l'en-tête de chaque journal de région (racine de hasard, version de schéma, empreinte des données de règles, version de l'algorithme de tirage) ; l'empreinte de l'en-tête est le `prev_hash` du premier fait ; une région créée plus tard reçoit son en-tête à sa création ; aucun nouveau type de fait. Amendement : `docs/decisions/2026-11-21-journal-en-tete-et-numero-d-ordre.md` (acceptée).
- **Q4** Fréquence des instantanés : fermée par décision de JF du 2026-11-21. Un par mois du monde et à la demande.
- **Q5** Machine de référence du banc (G1) : fermée par décision de JF du 2026-11-21 : le portable de JF. Processeur : Intel Core i5-11400H (2,7 GHz, boost 4,5 GHz, 2 threads par cœur) ; nombre de cœurs : à vérifier (non relevé). Mémoire : 31 Gio. Système : Ubuntu 22.04.5 LTS, noyau 6.8.0 x86_64. Protocole de mesure : sur secteur, gouverneur de fréquence en mode performance, 5 répétitions de chaque mesure, valeur médiane retenue, aucune autre charge. Les seuils de 1 h, de 1 minute et du rapport rejeu/génération restent des hypothèses de travail.
- **Q6** Faits d'une bulle : fermée par décision de JF du 2026-11-21. Ils sont dans le journal de la région qui contient la bulle ; en phase 1, seulement ouverture, fermeture et changement de propriété.
- **Q7** Dépassement de l'ordre : fermée par décision de JF du 2026-11-21 (numéro d'ordre sur 8 chiffres) ; le dépassement de 8 chiffres est refusé (cas limite).
- **Q8** Archivage : fermée par décision de JF du 2026-11-21 : hors phase 1.
- **Q9** Resynchronisation d'un compte local hors couverture (cas C1, question 4) : fermée par décision de JF du 2026-11-21 : hors phase 1.
- **Q11** Tick dans l'identifiant d'un fait de bulle : fermée par décision de JF du 2026-11-21 (D3, `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)). L'identifiant porte le tick de la région ; le tick de la bulle reste dans l'enveloppe. Débloque JI-T11, JI-T19.
- **Q12** Circularité du point de contrôle : fermée par décision de JF du 2026-11-21 (D4, `docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md` (acceptée)). L'empreinte d'état = SHA-256 de l'état seul, sans la tête de chaîne ; `region.checkpointed` est inscrit en dernier du tick, porte l'empreinte d'état, et son `prev_hash` le lie à la chaîne. Débloque JI-I9, JI-I10, JI-T17, JI-T18, JI-T20.
- **Q10** Journal par région avec chaînage simple : fermée par décision de JF du 2026-11-21 ; pas d'arbre d'empreintes en phase 1 ([@rfc6962] en évoque un).

## 8. Sources

- Versionnage d'événements et upcasting : [@young2017versioning] (statut `a-verifier` ; pages à préciser).
- Enveloppe d'événement : [@cloudevents2019spec] (page à préciser).
- Journal vérifiable par empreintes : [@rfc6962] (section à préciser).
- Simulation répartie et rejeu : [@jefferson1985virtual] (pages à préciser).
- Nul besoin de source de jeu : composant technique.

## 9. Réserves à la validation

- **Nombre de cœurs du portable** : à vérifier (non relevé). Bloque seulement le banc G1 (JI-T13).
- **Seuils de 1 h, de 1 minute et du rapport rejeu/génération** : hypothèses de travail (Q5). Bloquent la valeur d'acceptation de JI-T13 tant que le premier banc n'a rien mesuré.
- **Rapports ouverts** (exigences sans test réalisé ou réalisées en partie ; aucune n'est une règle du jeu) :
  - **JI-T08, non réalisé.** Le test exige une version 2 du schéma des faits ; elle n'existe pas. JF a reporté à G2 l'évolution de format (convertisseur de la version 1 vers la version 2, `docs/decisions/2026-11-20-format-des-faits.md` §4 ; `feuille-de-route.md`) : aucun test de ce type n'est exigé pour G1. JI-I7 reste une exigence, sans test jusqu'à G2.
  - **JI-T09 et JI-T10, non réalisés.** Le noyau n'a pas de journal de sécurité (JI-I5 et JI-I6 portent sur des faits `system` de genre bulle et sur des faits de sécurité hors du FactLog rejoué). **Question pour JF : le journal de sécurité est-il requis pour G1 ?** (audit du 2026-11-23, §5, point 6). Tant que la réponse n'est pas donnée, JI-I5 et JI-I6 ne sont pas couverts ; l'écriture des faits est néanmoins déjà contrôlée par émetteur (`x-emitters`, `x-kinds`).
  - **JI-T12 et JI-T19, non réalisés.** Le noyau n'a pas de bulle (TL-I2 et Q10 de `identifiant-de-bulle.md` attendent la validation de JF) : ni ouverture, ni fermeture, ni fait de bulle à rejouer. Ces tests sont débloqués avec les bulles.
  - **JI-T13, mesuré par le banc.** Le rejeu complet et le rejeu depuis un instantané sont mesurés par M3 et M4 du banc (`banc-g1.md`) ; le banc rapporte, JF décide (BG-I5). Les seuils de 1 h et de 1 minute restent des hypothèses de travail (Q5) ; aucun test du noyau ne les porte.
  - **JI-T07, partiel.** Le noyau ne lit ni horloge ni fichier : il n'y a rien à falsifier. Les tests vérifient qu'aucune dépendance directe n'offre d'horloge ni de générateur, et que le garde détecte une horloge si on en introduit une.
