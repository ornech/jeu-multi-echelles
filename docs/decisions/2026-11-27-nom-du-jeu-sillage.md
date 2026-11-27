# Décision : le jeu s'appelle Sillage, les noms techniques le suivent

- **Date** : 2026-11-27
- **Statut** : proposée
- **Origine** : JF, 2026-11-27 (« le jeu pour l'instant s'appelle sillage ») ; choix « Tout » à une question fermée ; rédaction de Claude

## 1. Décision

- Le jeu s'appelle **Sillage**. Le nom est actuel, non définitif.
- Le préfixe technique `jdme` devient `sillage` :
  - dossier des fichiers de connexion : `$XDG_CONFIG_HOME/sillage/`, sinon `~/.config/sillage/` ;
  - compte PostgreSQL `sillage_world`, bases `sillage_world` et `sillage_world_test` ;
  - préfixe de signature du protocole : `sillage/1/frame`.
- Le dépôt `jeu-multi-echelles` garde son nom. Le compte et la base `g1_bench` ne changent pas.

## 2. Conséquences

- Un poste déjà configuré déplace son dossier : `mv ~/.config/jdme ~/.config/sillage`.
- Une signature faite avec l'ancien préfixe n'est plus acceptée. Aucun client n'est déployé.
- Un nouveau changement de nom après l'ouverture à des clients demanderait une nouvelle version du préfixe : le préfixe ne suit plus le nom du jeu sans une décision dédiée.
