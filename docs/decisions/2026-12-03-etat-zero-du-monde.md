# Décision : état zéro du monde importé, faits ensuite

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03 : « Corrige la décision bloquante de CLAUDE.md. On va commencer par un état 0 du monde avec cette importation des objets ») ; points 7 et 8 confirmés par JF le 2026-12-03 ; point 9 et dernière conséquence modifiés par `2026-12-03-attente-et-docks.md` ; point 5 modifié par `2026-12-03-lieux-et-classes-du-depart.md`
- **Modifie** : `2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (points 2, 4 et 5, pour les objets du monde seulement) ; `2026-12-02-creation-de-vaisseaux-sans-amarrage.md` (point 1 : le vaisseau initial entre par l'état zéro, non par un fait de création)
- **Remplace** : `2026-12-03-etat-initial-et-equipages.md` (proposée), dont les points 2 à 4 sont repris ci-dessous
- **Concerne** : `CLAUDE.md` (règle « Aucune donnée du monde codée en dur ») ; `specs/noyau/journal-et-instantanes.md` ; `specs/noyau/monde-de-reference.md` ; `specs/noyau/chargeur-du-monde-de-depart.md` ; `specs/noyau/pnj-du-monde-de-depart.md` ; `2026-11-28-prehistoire-sans-graines.md`
- **Origine** : réponses de JF du 2026-12-03 au plan de remise en cohérence du monde de départ (`docs/feuille-de-route.md`, section « Écart à la méthode constaté le 2026-12-03 »)

## 1. Raison du changement

La règle « l'état initial est transmis au noyau sous forme de faits de définition » impose qu'un objet du monde de départ n'existe que si un fait de création est accepté, avec les contrôles d'une création en cours de partie (quai, équipage immatriculé…). Elle bloque l'import des 2 351 organisations et de leurs vaisseaux. JF veut d'abord un monde qui existe, puis des faits qui le font évoluer.

## 2. Décision

1. **État zéro.** Les objets du monde de départ (lieux, organisations, vaisseaux, effectifs agrégés, personnages individualisés, attitudes et règles d'engagement) sont importés directement dans l'état du monde au tick 0, sans fait de création. Le chargeur vérifie l'ensemble d'un coup : références croisées, totaux, capacité de chaque objet à participer ensuite aux échanges de faits.
2. **Faits ensuite.** Tout changement après le tick 0 passe par des faits, selon les règles existantes. Un objet peut provoquer un événement ; le moteur enregistre le fait correspondant. Les acteurs émettent des intentions, jamais des faits.
3. **Une seule chaîne d'import.** Le monde de départ entre par le chargeur `crates/world` et les tables de `schemas/tables/`. La crate `starting_world` développe les fichiers TOML de `data/monde-depart/` en lignes de ces tables ; son format de faits propre est abandonné.
4. **Le monde de départ remplace le monde de référence**, progressivement : le serveur démarre sur le monde de départ dès qu'il se charge ; le monde de référence reste le jeu d'essai des tests existants jusqu'à leur migration.
5. **Personnages, premier palier.** Seuls les équipages des vaisseaux sont des personnages individualisés ; l'effectif initial d'un vaisseau est le minimum de sa fiche de classe, sauf effectif déjà validé (les équipages indépendants gardent six membres). Les autres habitants restent en effectifs agrégés par lieu, sans double compte.
6. **Préhistoire après.** La génération de faits de préhistoire par des graines ne commence que lorsque la création du monde fonctionne.
7. **Le catalogue reste en faits de définition** (classes, modules, préréglages, motifs…), inscrits au tick 0 comme aujourd'hui : seuls les objets du monde passent par l'état zéro. *(Précision de Claude, confirmée par JF le 2026-12-03.)*
8. **Rejeu.** L'état zéro est conservé comme un instantané du tick 0, dont l'empreinte est portée par un fait `region.checkpointed` ; le rejeu part de cet instantané puis applique le FactLog. Le FactLog seul ne suffit plus à reconstruire le monde : l'état zéro est conservé avec lui. *(Précision de Claude, confirmée par JF le 2026-12-03 : elle réutilise le mécanisme d'instantanés existant.)*
9. Restent valables de `2026-12-02-creation-de-vaisseaux-sans-amarrage.md` : localisation approximative provisoire sans quai ni trajectoire, immatriculation unique servant de nom initial, lieu intérieur distinct du repère extérieur.

## 3. Conséquences

- La règle de `CLAUDE.md` est corrigée en ce sens.
- Une spécification courte, « genèse du monde de départ » (`specs/noyau/genese-du-monde-de-depart.md`), remplace `specs/noyau/chargeur-du-monde-de-depart.md` (proposée) : tables produites, contrôles, forme et conservation de l'état zéro, rejeu à l'identique. Elle est validée par JF avant le code.
- Le fait `vessel.registration.completed` v2 ne sert plus à la genèse ; il reste disponible pour un vaisseau créé sans quai en cours de partie, si une spécification le demande.
- `2026-11-28-prehistoire-sans-graines.md` reste valable ; son ordre est fixé par le point 6.
