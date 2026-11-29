# Organisation : la horde

- Statut : brouillon, à valider par JF
- Modèle historique de référence : articles de Bartholomew Roberts (1721), rapportés par Johnson (`johnson1724general`, a-verifier) et analysés par Leeson (`leeson2009invisible`, a-verifier). Statut des articles : SOURCE À VÉRIFIER (pages non vérifiées).
- Cadre : `docs/decisions/2026-11-25-statuts-propriete-consequences.md`. Les chiffres du prototype sont « inventé pour le prototype » (CHOIX FICTIF).

## Type d'organisation et de commandement
- Type d'organisation : association de capitaines égaux, réunis au port libre (CHOIX FICTIF).
- Commandement : aucun dirigeant (`2026-11-25-type-de-commandement.md`).
- À bord, le capitaine est propriétaire du vaisseau, non révocable, sans vote de l'équipage (CHOIX FICTIF).

## Biens possédés
- Chaque vaisseau appartient à son capitaine (personnage), jamais à la horde. La horde ne possède aucun lieu connu.
- Le port libre : propriétaire et statuts applicables renvoyés à la question ouverte Q1 (lieu sans propriétaire ou propriétaire non affilié). Non tranché ici.

## Appartenance
- Capitaines égaux ; à bord, l'équipage est lié par des parts.
- Admission, exclusion, départ : à définir par JF.

## Ressources vitales
| Ressource | Mesure | Valeur | Seuil | Statut |
| --- | --- | --- | --- | --- |
| Carburant et pièces | niveau | 4 | 3 | inventé pour le prototype |
| Butin | niveau | 5 | 3 | inventé pour le prototype |
| Membres | niveau | 6 | 3 | inventé pour le prototype |

## Barème de sanctions
À définir par JF. Source possible : sanctions des articles de Roberts (SOURCE À VÉRIFIER).

## Articles (inspirés de Roberts, SOURCE À VÉRIFIER)
| Sujet | Contenu | Statut |
| --- | --- | --- |
| Parts | Capitaine et quartier-maître : 2 parts ; autres officiers : 1,5 ou 1,25 ; autres : 1 | SOURCE À VÉRIFIER |
| Blessés | Indemnité versée sur le fonds commun | SOURCE À VÉRIFIER |
| Prise | « Pas de proie, pas de paie » | SOURCE À VÉRIFIER |
| Fraude, vol | Interdits ; sanctions à définir par JF | SOURCE À VÉRIFIER |
| Désertion | Interdite ; sanction à définir par JF | SOURCE À VÉRIFIER |
| Querelles | Interdites à bord ; règlement : à définir par JF | SOURCE À VÉRIFIER |

Les parts sont des entiers ou des fractions en virgule fixe ; la conservation du butin répartie est testée.

## Règles (statuts)
| Assujettis | Déclencheur | Obligation ou interdit | Lésé | Sanction statutaire | Graine | Source, statut |
| --- | --- | --- | --- | --- | --- | --- |
| Capitaine propriétaire | valeur entrée : butin entré | Répartir le butin selon les parts, dans un délai à définir par JF | L'équipage | à définir par JF | « obtenir sa part » (exécutants : l'équipage) | Articles ci-dessus, SOURCE À VÉRIFIER ; capitaine sans vote : CHOIX FICTIF |

La graine « obtenir sa part » suit un plan d'étapes (`2026-11-25-graines-plan-et-executants.md`) : réclamation, protestation, départ ou mutinerie. Chaque étape s'arrête ou bifurque selon ce que les exécutants perçoivent ; la part versée éteint la graine. L'escalade suit `docs/decisions/2026-11-20-moral-loyaute-remuneration.md`, sections 4 et 5. Sources : `hirschman1970exit` (a-verifier) pour la défection et la protestation ; pour la mutinerie, source à trouver.

## Attitudes envers les autres organisations
| Organisation visée | Attitude | Statut |
| --- | --- | --- |
| Compagnie minière | à définir par JF. Des paiements discrets à des capitaines sont possibles (modèle des lettres de marque ; source à trouver) | SOURCE À VÉRIFIER |
| Consortium Limtoc | à définir par JF | |
| Syndicat de dockers | à définir par JF | |

## Conditions de départ du joueur
À définir par JF : classe de vaisseau, mode de détention, nombre de PNJ à bord, type de revenu, statuts connus du robot.

## Configuration, reconnaissance des compétences, recrutement, attentes envers les membres (A13), carrière, rémunération
- À définir par JF. Les parts ci-dessus tiennent lieu de rémunération (SOURCE À VÉRIFIER).

## Décisions intéressantes pour le joueur
- Comme capitaine : répartir ou non le butin, et subir la graine de l'équipage.
- Comme équipier : réclamer, protester, partir ou se mutiner.

## Sources
- `johnson1724general`, `leeson2009invisible`, `hirschman1970exit` : toutes a-verifier.

## Questions ouvertes
- Q1 : statuts du port libre.
- Délai de répartition, sanctions, attitudes, conditions de départ : à définir par JF.
