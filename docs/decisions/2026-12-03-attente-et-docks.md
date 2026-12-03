# Décision : attente près d'un établissement, docks comptés, classes non amarrables

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03, réponses aux questions fermées sur les conflits A à D)
- **Modifie** : `2026-12-03-etat-zero-du-monde.md` (point 9 : plus de localisation approximative ; dernière conséquence : le fait v2 est retiré) ; `2026-11-28-arrivee-et-amarrage.md` (conséquence 3 : l'amarrage immédiat exige un dock libre et une classe amarrable) ; `2026-12-02-creation-de-vaisseaux-sans-amarrage.md` (points 1 et 3 retirés : plus de localisation approximative ; le point 2, immatriculation unique servant de nom initial, est conservé)
- **Remplace** : `2026-12-02-grands-vaisseaux-sans-amarrage.md` (proposée)
- **Concerne** : `2026-11-28-approche-et-controle-de-station.md` (proposée : la séquence d'approche et la file d'attente restent à décider) ; `2026-12-02-commandement-equipage-embarquement.md` ; `2026-12-03-etat-zero-du-monde.md` ; `specs/noyau/etats-marines-et-attitudes-de-depart.md` (268 docks, 117 occupés au départ) ; `specs/noyau/genese-du-monde-de-depart.md`

## 1. Raison du changement

Quatre règles se contredisaient (analyse du 2026-12-03) :

- A. Tout vaisseau s'amarre à l'arrivée (acceptée), mais les plus gros ne le peuvent pas (proposée), sans critère.
- B. L'amarrage était illimité, alors que les docks sont comptés (268, dont 117 occupés au départ, spécification validée).
- C. Un vaisseau au repère approximatif ne pouvait pas partir avant une « résolution » : au tick 0, plus rien n'aurait bougé, contre le principe d'un monde qui vit sans les joueurs.
- D. Les scénarios validés de la création sans amarrage et le fait `vessel.registration.completed` v2 décrivaient une genèse que l'état zéro a remplacée.

## 2. Décision

1. **Trois états de position d'un vaisseau** : à quai (sur un dock d'un établissement), **en attente près d'un établissement** (à la position de l'établissement, sans dock), en vol. Un vaisseau en attente peut partir comme un vaisseau à quai, ou s'amarrer quand un dock se libère.
2. **Docks comptés dès le tick 0.** Chaque établissement a un nombre de docks donné en données (268 au total, spécification des États). À l'arrivée, un vaisseau amarrable prend un dock libre ; s'il n'y en a pas, il se met en attente près de l'établissement. La file d'attente, les priorités et la séquence d'approche restent à la décision d'approche (proposée).
3. **Classes non amarrables.** Chaque fiche de classe porte une donnée `amarrable` (**CHOIX FICTIF**, sans source). Copernic et Terechkova ne sont pas amarrables ; un vaisseau non amarrable se met toujours en attente près de l'établissement visé.
4. **Au tick 0**, 117 vaisseaux sont à quai, près de leur propriétaire ; les autres sont en attente près de l'établissement de leur propriétaire. Aucun repère approximatif.
5. **Embarquement et débarquement** seulement à quai (simplification provisoire, à remplacer par les transferts entre un vaisseau en attente et l'établissement).
6. **Retraits** : la localisation approximative, le fait `vessel.registration.completed` v2, son schéma, son code et `creation_sans_amarrage.feature` (accord explicite de JF du 2026-12-03). La version 1 du fait reste en vigueur.

Statut des choix : **DÉCISION DE CONCEPTION** ; le nombre de docks et la liste des classes non amarrables sont des **CHOIX FICTIFS**.

## 3. Conséquences

- Une spécification « attente et docks » précise l'état d'attente, le compte des docks, l'arrivée et le départ depuis l'attente, avant tout code.
- `specs/noyau/genese-du-monde-de-depart.md` remplace le repère approximatif par l'état à quai ou en attente.
- `specs/noyau/creation-sans-amarrage.md` est abandonnée ; la colonne `localiser_approximativement` sort du MCD.
