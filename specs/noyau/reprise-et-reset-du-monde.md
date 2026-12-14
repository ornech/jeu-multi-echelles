# Composant : reprise et reset explicite du monde

- Statut : validé par JF le 2026-12-14 (« reprends » après présentation de la spécification et du choix Q1)
- Date : 2026-12-14
- Porte visée : G3, persistance minimale de la tranche verticale
- Origine : échange avec JF du 2026-12-14 sur le retour à l'instant T0
- Suppose : `genese-du-monde-de-depart.md`, `avance-du-monde.md`, `journal-et-instantanes.md`

## 1. Objet

Un redémarrage ordinaire reprend la même partie et ses conséquences. Une commande d'administration, exécutée serveur arrêté, ouvre une nouvelle partie à T0 à partir des données de départ. La partie précédente reste archivée pour l'audit et ne peut pas être confondue avec la nouvelle.

Le reset est global au monde de la partie, pas limité au vendeur ou au personnage du joueur. Les données de départ et la racine de hasard restent les mêmes ; une modification de ces données relève d'une autre opération.

## 2. Fonctionnement proposé

1. Au premier lancement, le serveur importe l'état zéro, inscrit son point de contrôle et crée un identifiant de partie. Le FactLog et ses métadonnées sont conservés durablement.
2. À chaque changement du monde, le serveur conserve les nouveaux faits avant de confirmer l'action au client ou de continuer à servir le monde. Une erreur de conservation arrête le service avec un motif stable.
3. Au lancement suivant, le serveur réimporte l'état zéro et compare son empreinte avec le point de contrôle conservé. Il vérifie la chaîne du FactLog, puis rejoue les faits postérieurs au point de contrôle. Toute divergence refuse le lancement ; elle ne déclenche jamais un reset implicite.
4. Le temps du monde reste arrêté pendant l'absence du serveur. L'origine de l'horloge est recalculée au lancement, conformément à `avance-du-monde.md` §3.5 ; elle n'est pas persistée.
5. La commande de reset n'est disponible que lorsque le serveur ne sert aucune session. Elle archive durablement l'identifiant de partie, le FactLog et ses métadonnées, puis crée une nouvelle partie depuis l'état zéro au tick 0. Ce reset explicite reste possible lorsque les données de départ ont changé : l'ancienne partie est conservée telle quelle, et la nouvelle part des données actuelles. Une interruption pendant l'opération laisse soit l'ancienne partie récupérable, soit la nouvelle partie complète, jamais un état partiel présenté comme valide.
6. La nouvelle partie possède un nouvel identifiant. Une session, un cache ou une demande liés à l'ancienne partie sont rejetés ou invalidés lors de la reconnexion.

L'emplacement des fichiers, leur enveloppe versionnée et la commande exacte sont des choix techniques du serveur. Ils ne changent ni les données du monde ni les règles de jeu. Aucun instantané périodique ni migration de format n'est exigé pour ce premier incrément : l'état zéro est reconstruit, puis le FactLog conservé est rejoué.

## 3. Invariants

- **RM-I1.** Une reprise ordinaire conserve les conséquences des faits acceptés et l'identifiant de partie.
- **RM-I2.** Un reset explicite produit le même état zéro et la même empreinte que la genèse, au tick 0, avec un nouvel identifiant de partie.
- **RM-I3.** Aucune erreur de stockage, de chaîne ou d'empreinte ne provoque un reset silencieux.
- **RM-I4.** L'ancienne partie reste lisible dans l'archive après un reset réussi.
- **RM-I5.** Une confirmation d'action ne précède pas la conservation de ses faits.

## 4. Critères d'acceptation

| Id | Garanties | Test |
| --- | --- | --- |
| RM-T01 | RM-I1 | Blesser mortellement un vendeur, arrêter puis relancer le serveur : le vendeur reste mort, son dialogue reste indisponible et le terminal du comptoir reste utilisable. |
| RM-T02 | RM-I1 | Deux joueurs agissent dans la même partie ; après reconnexion et redémarrage, les conséquences acceptées restent visibles au troisième joueur. |
| RM-T03 | RM-I2, RM-I4 | Après des faits, le reset archive l'ancienne partie et ouvre le même état zéro au tick 0 avec un nouvel identifiant. |
| RM-T04 | RM-I3 | Altérer un fait ou modifier les données de départ fait refuser la reprise avec un motif stable, sans créer de nouvelle partie. |
| RM-T05 | RM-I3, RM-I4 | Interrompre un reset aux étapes d'archivage et de création permet un nouveau lancement cohérent, sans perte de l'archive. |
| RM-T06 | RM-I5 | Une panne d'écriture après calcul d'un fait empêche sa confirmation et arrête le service ; la reprise retrouve seulement le dernier état durable. |
| RM-T07 | RM-I2, RM-I4 | Avec des données de départ modifiées, la reprise refuse l'empreinte différente, mais un reset explicite archive l'ancienne partie et démarre à T0 avec la nouvelle empreinte. |

## 5. Tick de reprise

- **Q1 — tick sans fait.** Si le serveur a atteint le tick 100 mais que le dernier fait est au tick 90, il reprend au tick 100 après un arrêt propre et au tick 90 après une panne. C'est la proposition de `avance-du-monde.md` §7, retenue par JF pour cet incrément.

## 6. Sources

Composant technique : les comportements du monde viennent des spécifications citées ci-dessus.
