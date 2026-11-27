# Décision : dépendances externes du crate de stockage du monde

- **Date** : 2026-11-27
- **Statut** : proposée
- **Concerne** : `specs/noyau/outillage-du-depot.md` (§2.2) ; `specs/noyau/stockage-du-monde-postgresql.md`
- **Origine** : codage du stockage du monde ; rédaction de Claude

## Décision

Le crate `world_db` dépend de :

| Dépendance | Version fixée | Besoin | Alternative écartée |
| --- | --- | --- | --- |
| `postgres` | 0.19.14, déjà au verrou | parler à PostgreSQL | lancer `psql` : analyse de texte et mot de passe à transmettre à un autre programme |
| `sha2` | 0.11.1, déjà au verrou | empreintes des fichiers importés | comparer les contenus : le serveur devrait conserver une copie de chaque fichier |

`clap` et `serde_json` sont repris aux versions déjà utilisées.

## Conséquences

- Le serveur de jeu et l'outil d'observation dépendent, par `world_db`, du client PostgreSQL. Le noyau et le chargeur n'en dépendent pas (test WD-T09).
- La connexion est sans chiffrement et limitée à la boucle locale ; un hôte distant demandera une nouvelle décision.
