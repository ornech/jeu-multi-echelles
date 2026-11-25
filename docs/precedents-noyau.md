# Précédents publiés pour le noyau

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Rôle : recensement de méthodes publiées pour des questions ouvertes des spécifications du noyau. Aucune décision n'est prise ici ; aucune méthode n'est adoptée. Toutes les sources citées ont le statut `a-verifier` dans `docs/sources.bib` (seul JF attribue `verifiee`).

Légende des cases : COMPATIBLE / COMPATIBLE SOUS CONDITION (condition) / INCOMPATIBLE (raison) / NON VÉRIFIÉ.
« Consulté » signifie lu par moi dans cette session (texte extrait ou page), sauf mention contraire.

## Synthèse

| Question | Méthode publiée trouvée | Verdict global |
| --- | --- | --- |
| (a) clé de tirage → (clé, compteur) de Philox | Philox 4×32-10 [@salmon2011parallel], doc [@salmon2011random123doc] | COMPATIBLE SOUS CONDITION |
| (b) ordre total déterministe dans un tick | départage par valeurs tirées [@mcglohon2021simultaneous] | INCOMPATIBLE tel que publié (flux à état, valeurs réelles) |
| (c) demi-vie exacte en entiers | aucune méthode trouvée | — |
| (d) prélèvement proportionnel en entier | plus fort reste (Hamilton) [@wikipedia2026largestremainder], [@census1992rr92-6] | COMPATIBLE SOUS CONDITION |
| (d) regroupement au-delà de N_max | aucune méthode trouvée | — |
| (e) rejeu avec empreinte d'état | somme de contrôle d'état [@boxerman2017osmos], [@breitner2017lockstep] | COMPATIBLE SOUS CONDITION |

[@kempe2003maximizing] et [@lysenko2008megascale] : références issues de la recherche web de l'assistant (Claude), 2026-11-21. Textes consultés le 2026-11-21 en partie seulement (en-tête et résumé) ; leur pertinence et leur conformité restent NON VÉRIFIÉ. Aucune grille n'est établie pour eux.

## (a) Philox : correspondance clé de tirage → (clé, compteur)

Consulté : texte de [@salmon2011parallel] (tableau des méthodes, §4.3) ; documentation Random123 [@salmon2011random123doc] (lue par sous-agent).

Faits relevés dans l'article : Philox 4×32 a un compteur de 4×4 octets (128 bits) et une clé de 2×4 octets (64 bits) ; Philox 4×64 : compteur 256 bits, clé 128 bits. Philox-4×32-7 est annoncé résistant à Crush (SmallCrush, Crush, BigCrush selon le résumé) ; Philox-4×32-10 ajoute trois tours de marge. Aucun état n'est conservé. L'article envisage l'usage de variables d'application comme clé et compteur. Il ne fixe aucune correspondance pour une clé à cinq champs.

| Règle de CLAUDE.md | Case |
| --- | --- |
| Aucune règle de jeu sans source | COMPATIBLE (composant technique, aucune règle de jeu) |
| Ne jamais inventer une référence | COMPATIBLE SOUS CONDITION (entrées `a-verifier` ; pages à préciser) |
| Canal = faits, jamais coefficients | COMPATIBLE (le tirage n'est pas transporté ; seuls ses effets le sont, en faits) |
| Noyau déterministe, hasard à compteur sans état global | COMPATIBLE SOUS CONDITION (fonction pure de (clé, compteur) ; condition : la correspondance de la clé à cinq champs plus l'indice vers (clé, compteur) est injective, c'est-à-dire que la somme des largeurs de champ, indice compris, ne dépasse pas 192 bits pour 4×32 (compteur 128 + clé 64) ni 384 bits pour 4×64 (compteur 256 + clé 128) ; les largeurs de champ ne sont fixées par aucune spécification ; voir la proposition ci-dessous) |
| Entiers pour ce qui se compte | COMPATIBLE (multiplications entières haute et basse ; la conversion en flottant est facultative et doit être exclue, HC-I4) |
| Logique séparée de l'affichage | COMPATIBLE |
| Actions = combinaisons de primitives | NON VÉRIFIÉ (sans objet apparent) |
| Une exigence = un test | COMPATIBLE SOUS CONDITION (vecteurs de référence versionnés à produire ; l'existence de vecteurs de test publiés par Random123 n'est pas vérifiée) |

Proposition de largeurs de champ, **proposition, à valider par JF** (aucune spécification modifiée). Les champs sont de largeur fixe, concaténés ; toute valeur hors borne est refusée, jamais tronquée. Contraintes tirées des spécifications : tick de fait sur 15 chiffres décimaux (environ 50 bits) ; genre du contexte à deux valeurs.

| Champ | 4×32 (compteur 128 bits, clé 64 bits) | 4×64 (compteur 256 bits, clé 128 bits) |
| --- | --- | --- |
| racine de hasard | 64 (clé entière) | 64 (clé, 64 bits restants à zéro ou réservés) |
| entité | 32 | 64 |
| contexte : genre + identifiant | 1 + 15 = 16 | 8 + 56 = 64 |
| tick local | 50 | 64 |
| type de tirage | 12 | 32 |
| indice du tirage | 18 | 32 |
| total du compteur | 128 | 256 |

Injectivité : garantie par construction, les largeurs étant fixes et leur somme égale à la taille du compteur. Limites de 4×32 : au plus 2^15 identifiants de région ou de bulle par genre, 2^32 entités, 2^12 types de tirage, 2^18 tirages par clé ; ces plafonds sont à confronter à la porte G1 et à la réutilisation des identifiants de bulle (TL-I2). 4×64 supprime ces plafonds au prix de blocs deux fois plus larges ; aucun surcoût mesuré n'est établi ici. Le choix entre 4×32 et 4×64 relève de JF (`hasard-a-compteur.md`, Q1 et Q7).

Décision de JF du 2026-11-21 : 4×64 / tri par clé tirée (`docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md`, proposée). Les grilles ci-dessus ne sont pas modifiées.

Point non établi : l'article parle de bijection à clé fixée ; la documentation dit seulement que le couple (compteur, clé) doit être unique. L'injectivité de la correspondance reste donc à la charge du projet (largeurs de champ).

## (b) Départage des événements simultanés par valeurs tirées

Consulté : [@mcglohon2021simultaneous], arXiv 2105.00069v1 (texte), et [@mcglohon2021toward], texte de la Winter Simulation Conference 2021 (https://www.informs-sim.org/wsc21papers/005.pdf), consulté le 2026-11-21 par balayage ciblé, non par lecture intégrale ; références issues de la recherche web de l'assistant (Claude), 2026-11-21. Comparaison avec la préimpression : aucune différence relevée sur les deux questions posées. (1) Les valeurs de départage sont des valeurs uniformes sur (0,1) tirées de flux PRNG à état, un par processus logique, supposés sûrs au retour arrière (hypothèse 5). (2) ROSS alloue un flux indépendant par processus logique et garantit cette hypothèse ; le texte exige que l'état du flux soit restauré au retour arrière ; le mot « réversible » n'est pas établi par le texte lu. Les constats ci-dessous portent sur les deux textes.

Faits relevés : les règles de départage classiques (identifiant de l'émetteur puis de l'événement) sont biaisées ; l'article ajoute au temps virtuel des valeurs de départage tirées de flux de PRNG par processus logique, sûrs au retour arrière (hypothèse 5) ; les valeurs sont des réels uniformes dans (0,1) ; les événements à décalage nul se départagent par suites de valeurs comparées lexicographiquement ; les collisions sont jugées négligeables. Le coût mesuré (PHOLD) n'est pas vérifié.

| Règle de CLAUDE.md | Case |
| --- | --- |
| Aucune règle de jeu sans source | COMPATIBLE (technique) |
| Ne jamais inventer une référence | COMPATIBLE SOUS CONDITION (entrées `a-verifier` ; titre confirmé par le texte WSC lu le 2026-11-21 ; pages, DOI et éditeur non lus) |
| Canal = faits, jamais coefficients | NON VÉRIFIÉ |
| Noyau déterministe, hasard à compteur sans état global | INCOMPATIBLE (tel que publié : flux de PRNG à état par processus logique, avec retour arrière ; ce n'est pas un hasard à compteur indexé par (racine de hasard, entité, contexte, tick, type)) |
| Entiers pour ce qui se compte | COMPATIBLE (les valeurs de départage ne se comptent pas) ; mais contraire à HC-I4 et HC-I6 de `hasard-a-compteur.md` (réels, pas entiers) |
| Logique séparée de l'affichage | COMPATIBLE |
| Actions = combinaisons de primitives | NON VÉRIFIÉ (sans objet apparent) |
| Une exigence = un test | NON VÉRIFIÉ (l'article ne fournit pas de critères transposables) |

Décision de JF du 2026-11-21 : 4×64 / tri par clé tirée (`docs/decisions/2026-11-21-hasard-ordre-et-identifiants.md`, proposée). Les grilles ci-dessus ne sont pas modifiées.

Remarque factuelle : la proposition de Q7(b) départage les égalités de clé tirée par identifiant d'entité ; l'article critique ce départage comme biaisé, mais pour des égalités de temps, non pour des égalités de valeurs tirées, dont il juge la probabilité négligeable.

## (c) Demi-vie exacte en arithmétique entière

Aucune méthode publiée trouvée. Recherche refaite le 2026-11-21 : 5 requêtes distinctes (WebSearch, mode standard), dont une antérieure. Termes : (1) « half-life integer arithmetic table » (requête antérieure, libellé approximatif) ; (2) « fixed-point exponential function lookup table linear interpolation bounded error integer » ; (3) « deterministic integer exponential decay half-life fixed-point lockstep simulation » ; (4) « computing 2^-x integer arithmetic table lookup error bound fixed-point » ; (5) « table-driven exp2 fixed-point algorithm maximum error ulp paper ». Résultat : seuls des extraits de résultats ont été vus ; aucune source n'a été consultée en texte intégral, aucune méthode d'exponentielle ou de demi-vie entière à erreur bornée n'est présentée comme publiée, aucune entrée n'est ajoutée à `docs/sources.bib`. Pistes à consulter si JF le demande, NON VÉRIFIÉ : documentation MathWorks sur l'erreur maximale d'une table d'interpolation ; Tang, table-driven exp (TOMS 1989) ; Muller et al., méthode quadratique à tables (IEEE TC) ; article sur les tables multipartites (IEEE TC 2005). Aucune grille.

## (d) Prélèvement proportionnel : plus fort reste

Consulté : [@wikipedia2026largestremainder] (en partie, **source faible**) ; [@census1992rr92-6] (**source faible**, texte extrait, lu en partie : méthodes de répartition, paradoxe d'Alabama, mention du cas de non-unicité pour les méthodes à diviseur). Source secondaire et document dont titre et auteurs ne sont pas confirmés.

Faits relevés : quota = total / nombre de parts ; part entière, puis parts restantes données par reste décroissant ; satisfait la règle de quota ; paradoxes (Alabama, non-présentation, population). Ni l'une ni l'autre des lectures ne traite la règle des égalités de restes pour cette méthode, ni l'arithmétique entière exacte.

| Règle de CLAUDE.md | Case |
| --- | --- |
| Aucune règle de jeu sans source | COMPATIBLE (technique) |
| Ne jamais inventer une référence | COMPATIBLE SOUS CONDITION (sources `a-verifier`, deux sources faibles ; source primaire candidate : [@balinski1982fair], non consultée) |
| Canal = faits, jamais coefficients | COMPATIBLE (les parts sont des montants entiers inscrits en faits) |
| Noyau déterministe | COMPATIBLE SOUS CONDITION (méthode déterministe ; la règle d'égalité « identifiant d'affaire croissant » de CO-I4 est celle du projet, non publiée dans ce qui a été lu) |
| Entiers pour ce qui se compte | COMPATIBLE SOUS CONDITION (restes comparés en entiers, sans division flottante ; non traité par les sources lues) |
| Logique séparée de l'affichage | COMPATIBLE |
| Actions = combinaisons de primitives | NON VÉRIFIÉ (sans objet apparent) |
| Une exigence = un test | COMPATIBLE (CO-T03, CO-T04 : somme exacte et égalités ; la règle de quota se teste en propriété) |

Les paradoxes cités concernent la monotonie lorsque le total ou les populations changent ; ils ne portent pas sur la somme des parts (CO-I4).

## (d bis) Regroupement au-delà de N_max affaires

Aucune méthode trouvée. Aucune grille. (Q5 de `conservation.md` reste sans précédent publié.)

## (e) Rejeu avec empreinte d'état

Consulté : [@boxerman2017osmos] (blog, lu) : somme de contrôle de l'état à chaque pas pour détecter la désynchronisation ; divergences de flottants entre appareils ; pas d'instantané, pas de RNG, pas d'entiers proposés. [@breitner2017lockstep] (J. Breitner et C. Smith, « Lock-step simulation is child's play (Experience Report, Extended Version) », 2017, préimpression arXiv 1705.09704v1 [cs.PL], 26 mai 2017, https://arxiv.org/abs/1705.09704, texte extrait et lu par balayage ciblé seulement ; le texte porte « Proc. ACM Program. Lang. 1, 1, Article 1 (January 2017) » avec DOI provisoire ; la parution à ICFP 2017 n'est pas confirmée) : simulation en pas synchronisés, bogue de désynchronisation, hachage éventuel de l'état ou de l'image, aléa fourni comme liste prédéfinie, flottants jugés fiables en pratique sans garantie.

| Règle de CLAUDE.md | Case |
| --- | --- |
| Aucune règle de jeu sans source | COMPATIBLE (technique) |
| Ne jamais inventer une référence | COMPATIBLE SOUS CONDITION (entrées `a-verifier` ; Boxerman : auteur et date à confirmer ; Breitner et Smith : parution ICFP non confirmée, voir ci-dessous) |
| Canal = faits, jamais coefficients | COMPATIBLE SOUS CONDITION (l'empreinte est une valeur inscrite dans un fait `region.checkpointed`, non un coefficient) |
| Noyau déterministe, hasard à compteur sans état global | INCOMPATIBLE pour l'aléa de Breitner (liste préalable de nombres) ; COMPATIBLE pour la seule empreinte d'état (aucun aléa) |
| Entiers pour ce qui se compte | INCOMPATIBLE pour la position des sources (elles tolèrent ou constatent des flottants) ; COMPATIBLE SOUS CONDITION pour le principe (état entièrement entier, donc empreinte stable) |
| Logique séparée de l'affichage | COMPATIBLE SOUS CONDITION (Breitner évoque le hachage de l'image affichée ; l'empreinte doit porter sur l'état de la logique) |
| Actions = combinaisons de primitives | NON VÉRIFIÉ (sans objet apparent) |
| Une exigence = un test | NON VÉRIFIÉ (ni instantané ni point de contrôle dans les sources ; JI-T15, JI-T17, JI-T18 n'ont pas de précédent) |

Non trouvé : méthode publiée pour le chaînage de l'empreinte d'état dans le journal (Q12) ni pour l'identifiant de fait (Q11).
