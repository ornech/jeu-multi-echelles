# Composant : chargeur du monde de départ (TOML vers faits)

- Statut : remplacée le 2026-12-03 par `specs/noyau/genese-du-monde-de-depart.md` ; ne fait plus foi
- Date : 2026-12-02
- Porte visée : G3
- Origine : `docs/decisions/2026-12-02-population-etats-et-attitudes-de-depart.md` (P4) ; `specs/noyau/etats-marines-et-attitudes-de-depart.md` ; `specs/noyau/monde-de-reference.md` (§4, correspondance tables vers faits)

## 1. Objet

Traduire les fichiers TOML de départ (États, marines, organisations, attitudes, règles d'engagement, répartition) en faits que le noyau valide. Le noyau ne lit jamais de fichier ; le chargeur est le seul à les lire. Aucune valeur du monde n'est codée en dur.

## 2. Fichiers sources

Dossier `data/monde-depart/`, un fichier par sujet, chacun lisible d'un coup d'œil :

| Fichier | Contenu | Taille visée |
| --- | --- | --- |
| `lieux.toml` | Lune, Mars, orbite terrestre, ceinture, vaisseaux : population cible de chacun | 5 blocs |
| `etats.toml` | les 8 États : nom, lieu, habitants, marine éventuelle | 8 blocs |
| `familles.toml` | les 5 familles d'organisations : profil, règles d'engagement par défaut | 5 blocs |
| `peuplement.toml` | par type d'organisation : nombre, taille moyenne, vaisseaux, lieux de siège (14 lignes pour 2 351 organisations) | 14 blocs |
| `attitudes.toml` | attitudes de départ (§4 de la spécification des États) | ~15 lignes |
| `noms-pnj.toml` | listes modifiables de prénoms et de noms des personnages (`pnj-du-monde-de-depart.md`) | deux listes |

Les 2 351 organisations ne sont **pas listées** : elles sont engendrées par `peuplement.toml`, de façon déterministe (hasard à compteur : racine, type, rang), nom compris. Seuls les 8 États et leurs 8 marines sont nommés à la main.

Chaque bloc déclare le statut de ses valeurs (`CHOIX FICTIF`) et sa source (`aucune`), comme les tables actuelles.

## 3. Traduction en faits

Les faits de définition passent d'abord, puis les faits de création, dans l'ordre : lieux, États, organisations engendrées, marines et vaisseaux, cohortes de civils, attitudes, règles d'engagement. Chaque ligne produit un fait (genre `world`, émetteur `world-engine`) ; les noms exacts s'ajoutent au glossaire avant le code.

Contrôles du chargeur, refusés avec la raison :
- les populations par lieu ne tombent pas sur le total de 300 000 ;
- une organisation sans lieu de siège, ou rattachée à un État inexistant ;
- une attitude entre une organisation et elle-même ;
- une règle d'engagement dont la posture dépasse l'attitude (ouvrir le feu sous l'hostilité, hors riposte).
- des listes de noms absentes, vides, contenant une valeur non textuelle, vide ou avec un chiffre.

## 4. Rejeu et correction

Le chargeur ne tourne qu'au démarrage d'un monde vide. Les corrections ultérieures passent par les faits de modification de l'outil graphique (`specs/noyau/outil-edition-du-monde.md`), jamais en réécrivant les fichiers d'un monde en cours.

## 5. Questions ouvertes

1. **MCD** : ÉTAT n'est qu'une organisation d'un type donné (`organisation.json` a déjà un `type`) ; en revanche ATTITUDE (association orientée entre deux organisations, avec niveau et tick) et RÈGLE D'ENGAGEMENT sont de nouveaux éléments du MCD. À ajouter à `specs/noyau/mcd/`, puis régénération du MLD (recommandé : oui).
2. **Tables JSON actuelles** : `data/monde-reference/` garde le monde jouet (Aube, B1) ; le monde de départ est un second jeu de données, à côté (recommandé : oui).
3. Les faits de création de masse (2 351 organisations, cohortes) doivent respecter les plafonds de débit de `specs/noyau/journal-et-instantanes.md` : à vérifier avant le code.
