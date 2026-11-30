# Décision : revue des cas d'usage — conserver, réduire, supprimer

- **Date** : 2026-11-30
- **Statut** : acceptée (JF, 2026-11-30, questions fermées)
- **Concerne** : `specs/cas-usage/` ; `docs/feuille-de-route.md` (portes G3, G4 et G5 ; point de contrôle « Positions orbitales et navigation ») ; `docs/architecture.md` (§13) ; `specs/noyau/positions-orbitales.md` ; `specs/noyau/vol-et-carburant.md` ; `specs/noyau/entites-propriete.md` ; `specs/noyau/hasard-a-compteur.md` ; `specs/regles/depart-pour-privation.md`
- **Origine** : demande de JF du 2026-11-30 — « ces cas d'usage doivent permettre de valider ce que le moteur sait faire ou devra faire ; certains devront sans doute être supprimés ». Les douze cas ont été passés en revue un à un le même jour ; chaque verdict vient d'une question fermée.

## 1. Critère de la revue

Un cas d'usage ne se conserve que s'il **valide une capacité que le moteur sait faire aujourd'hui ou qu'un livrable de phase lui demandera de savoir faire**. Un cas dont les mécanismes ne figurent dans aucun livrable de phase est supprimé ou réduit ; un cas dont les critères sont déjà portés par une spécification de composant ne double pas cette spécification.

## 2. Verdicts

| Cas | Porte | Verdict | Suite |
| --- | --- | --- | --- |
| C1 raid sur l'avant-poste | G4 | conserver | inchangé |
| C2 argent du braquage | G3 | conserver | inchangé ; la banque, le registre et les juridictions restent des règles à sourcer, hors du cas |
| C3 grève financée | G3 | **supprimer** | la porte G3 ne cite plus C3 |
| C4 enquêter sur son propre raid | G5 | conserver | inchangé |
| C5 mission confiée à l'équipage | G3 | conserver, **réduire la fixture** | la fixture est ramenée à une station ; la planète et les deux zones réseau sortent du cas ; le reste fait foi |
| C6 départ sous menace | G3 | **réduire** | ne reste que la décision de partir ou de rester ; la liste minimale d'équipements, la fatigue, les quarts et le gradient d'autorité sortent du cas |
| C7 embargo | G3 | conserver | inchangé ; la production et la consommation d'une station restent à spécifier hors du cas |
| C8 deux joueurs, un équipage | G5 | conserver | inchangé |
| C9 engagement de flottes | G4 | **supprimer** | la porte G4 ne cite plus C9 |
| C10 crise sans joueur | G3 | **supprimer** | la porte G3 ne cite plus C10 |
| C11 capitaine en prison | G5 | **réduire** | ne reste que le transfert du journal de bord et le changement de personnage ; la justice (mandat, procès, peine, prison, évasion) sort du cas |
| C12 navigation et objets mobiles | aucune | **supprimer** | ses critères restants sont versés (§5) |

Les quatre cas supprimés (C3, C9, C10, C12) ne sont plus des spécifications. Leur fichier est remplacé par une **pierre tombale** de quelques lignes — statut, décision, pointeur vers l'historique Git — afin que les décisions antérieures qui les citent restent valides (`2026-11-20-etiquetage-sans-marque-secrete.md` cite C3 ; `2026-11-26-donnees-astronomiques-de-reference.md`, `2026-11-27-positions-au-temps-zero.md` et `2026-11-28-cadrage-du-transport.md` citent C12), et que `tools/check_docs.py` ne signale aucun chemin introuvable.

## 3. Effets sur les portes

| Porte | Avant | Après |
| --- | --- | --- |
| G3 | C2, C3 et C5 passent en lot ; C6, C7 et C10 aussi | C2, C5 (fixture ramenée à une station), C6 (réduit) et C7 passent en lot |
| G4 | C1 passe ; C9 passe ; une bulle ne modifie jamais une entité qu'elle ne possède pas ; le rejeu reste déterministe | C1 passe ; les deux invariants restent |
| G5 | C1 à C5 jouables de bout en bout ; C8 et C11 jouables | C1, C2, C4 et C5 jouables ; C8 et C11 (réduit au transfert du journal) jouables |

Le point de contrôle « Positions orbitales et navigation » de la feuille de route ne renvoie plus à C12 ni à ses questions.

## 4. Ce que la revue constate du moteur

| Capacité | Aujourd'hui | Livrable | Cas qui la valide après la revue |
| --- | --- | --- | --- |
| noyau déterministe, rejeu, instantanés | codé | — | critères communs de tous les cas |
| monde chargé par faits de définition, marché d'une station | codé | — | C7 |
| positions, vol, carburant, réparation, rendez-vous | codé | — | C6 réduit |
| provenance des valeurs | non spécifiée | phase 3 | C2 |
| graphes d'assertions et attribution | non spécifiés | phase 3 | C1 |
| propagation de l'information | non spécifiée | phase 3 | C1, C2 |
| dix primitives d'action | non spécifiées | phase 3 | C2, C4, C5 |
| délégation A11 | décision acceptée, non spécifiée | phase 3 | C5 |
| tirages de cohortes | `cohortes.md` (premier incrément), non codés | phase 3 | C7 |
| bulle tactique et lookahead | non spécifiés | phase 4 | C1 |
| jeu à plusieurs | non spécifié | phase 5 | C8 |

## 5. Critères de C12 versés

| Critère | Foyer |
| --- | --- |
| T01, T02, T04, T06 (position à la demande, pas de fait par tick, déterminisme, corps en mouvement) | déjà portés par `specs/noyau/positions-orbitales.md` et `specs/noyau/vol-et-carburant.md` ; leurs renvois « C12-T… » deviennent « ex-C12-T… (décision 2026-11-30) » |
| T03 (coût proportionnel aux demandes) | `specs/noyau/positions-orbitales.md`, prochaine révision |
| T05 (segment de trajectoire immuable et daté) | `specs/noyau/vol-et-carburant.md`, prochaine révision |
| T07 (connaissance séparée de la vérité), T08 (incertitude explicite) | spécification de la propagation de l'information (phase 3), à écrire |
| T09 (pas de gravitation générale dans la fixture) | `specs/noyau/positions-orbitales.md`, prochaine révision |

Aucune de ces capacités n'est perdue : chacune garde un foyer.

## 6. Ce qui ne change pas

- Aucun cas conservé ne perd de critère : C1, C2, C4, C7 et C8 font foi en l'état.
- Les décisions antérieures restent en vigueur ; seules leurs citations des cas supprimés renvoient désormais à une pierre tombale.
- Les règles de jeu sourcées déjà écrites restent valables, y compris celles qu'un cas supprimé devait employer (par exemple `specs/regles/depart-pour-privation.md`).

## 7. Conséquences

| Avantage | Coût ou piège |
| --- | --- |
| chaque cas restant valide une capacité existante ou prévue | plus aucun cas ne valide le monde qui vit sans joueur (C10) : il faudra en écrire un avant de compter cette capacité pour une porte |
| les portes G3, G4, G5 ne citent plus de cas infaisable | la synchronisation multi-bulles et le commandement militaire (C9) n'ont plus de cas de référence |
| la justice et la vie à bord sortent des cas tant qu'aucun livrable ne les porte | revenir sur ces sujets exigera une nouvelle décision et un nouveau cas |
| les critères de C12 gardent un foyer | trois spécifications de navigation seront révisées à leur prochaine occasion |

## 8. Questions ouvertes

- Q1 : quel cas validera le monde autonome (aucun joueur) après la suppression de C10 ?
- Q2 : quel cas validera les flottes et plusieurs bulles simultanées si la phase 6 les demande ?
- Q3 : la réduction de C6 laisse une décision de départ sans mécanismes de vie à bord ; ce cas suffit-il à la porte G3, ou faut-il le remplacer ?
- Q4 : les textes réduits de C5, C6 et C11 seront réécrits à l'approche de leur porte, selon la méthode juste à temps ; la réécriture demandera une validation de JF.
