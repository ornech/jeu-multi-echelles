# Compléments au banc de stockage G1 (M12) : témoin autovacuum et limite de détection Docker
<!-- PROVISIONAL(g1-storage): compléments du banc de stockage, supprimés avec le crate ; sortie : décision acceptée sur le schéma du FactLog durable -->

- Statut : **proposé**, ajout demandé par JF le 2026-11-24 dans un fichier séparé (la spécification et le plan sont à moins de 20 mots du plafond).
- Ce fichier ne modifie ni `banc-g1-stockage.md`, ni son plan, ni la règle `@wip` M12, ni une décision acceptée.

## 1. Autovacuum : mesure et témoin

- Pendant la mesure, l'autovacuum est désactivé sur les tables de mesure (`autovacuum_enabled = false`, choix P9 du plan) : la mesure ne doit pas dépendre d'un processus de fond dont le déclenchement n'est pas maîtrisé.
- Conséquence : le coût réel est sous-estimé. Le rapport l'écrit en toutes lettres : « coût réel sous-estimé : l'autovacuum est désactivé pendant la mesure ».
- Pour connaître l'écart, une combinaison témoin hors grille est mesurée avec l'autovacuum actif : forme `bytea`, table unique, `COPY` par tick, validation synchrone, 16 fils (ramenés au nombre de régions s'il est inférieur). Elle suit le même nombre de répétitions que la grille.
- Le témoin n'entre dans aucune médiane de la grille. Le rapport donne ses mesures sans conclure, comme pour le témoin `jsonb` (BG-I5).
- Statut : DÉCISION DE CONCEPTION, provisoire ; remplaçable sans toucher au reste.

## 2. Limite de la détection du mode Docker

- Le mode Docker est lu dans `docker info` (système d'exploitation et noyau) : « Docker Desktop » et un noyau « microsoft » ou « wsl » donnent le mode, sinon « native ».
- Limite connue : une machine virtuelle sans Docker Desktop (par exemple colima sur macOS) est lue comme « native », alors que les écritures traversent la machine virtuelle.
- Le rapport indique l'origine de la valeur (relevé, déclaré, non lisible). Pour une telle machine, la personne qui lance le banc déclare le mode dans le profil (`storage_declared.docker_mode`) ; la lecture automatique prime sur la déclaration, il faut donc lire le champ « relevé » avec cette réserve.
- Statut : limite documentée, aucune correction prévue avant l'essai court.
