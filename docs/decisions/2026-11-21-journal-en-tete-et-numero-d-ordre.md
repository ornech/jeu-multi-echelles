# Décision : en-tête de journal et numéro d'ordre sur 8 chiffres

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Modifie** : `2026-11-20-format-des-faits.md` (identifiant des faits, chaînage)
- **Concerne** : exigence A6 ; architecture §5 et §16 ; `specs/noyau/journal-et-instantanes.md`
- **Origine** : décisions de JF du 2026-11-21 lors de la revue des spécifications du noyau

## 1. Problème

Le format v1 fixe un numéro d'ordre sur 4 chiffres dans l'identifiant d'un fait, soit 9 999 faits par tick et par région, borne insuffisante pour le banc de 100 000 entités. Par ailleurs, la graine et la version des données de règles ne sont consignées nulle part, ce qui interdit un rejeu autonome du journal sans introduire un nouveau type de fait.

## 2. Décision proposée

- **Numéro d'ordre** : 8 chiffres. Identifiant : `<région>-t<tick sur 15 chiffres>-<numéro d'ordre sur 8 chiffres>`.
- **En-tête de journal** : chaque journal de région commence par un en-tête qui contient la graine, la version de schéma, l'empreinte des données de règles et la version de l'algorithme de tirage. L'empreinte de l'en-tête (SHA-256 de sa sérialisation canonique) est le `prev_hash` du premier fait du journal.
- Une région créée plus tard reçoit son en-tête à sa création.
- L'en-tête n'est pas un fait : il n'introduit aucun type de fait.
- **Point de contrôle** : un type unique de fait `system`, `region.checkpointed` (nom provisoire, dans le style de `bubble.opened`), émis par le moteur du monde à chaque instantané et à l'arrêt. Il porte le temps du monde, le tick de la région et, pour un instantané, l'empreinte d'état. Il précise le « `system` (horloges, instantanés) » de `2026-11-20-format-des-faits.md` §3 : les horloges et les instantanés sont réunis dans ce type, et l'instantané entre dans la chaîne du journal. Une région silencieuse retrouve son instant final au rejeu par son dernier point de contrôle.

## 3. Conséquences

- Le rejeu lit la graine et les données de règles depuis l'en-tête ; toute altération de l'en-tête rompt la chaîne dès le premier fait.
- Aucun fait enregistré à ce jour : pas de migration.

## 4. À reporter après acceptation

- La table de `docs/decisions/2026-11-20-format-des-faits.md` §1 (ligne `id`, 4 chiffres devient 8 chiffres ; mention de l'en-tête pour `prev_hash`).
- La liste des faits `system` de `2026-11-20-faits-systeme-et-securite.md` : `bubble.opened`, `bubble.closed`, `bubble.ownership_changed`, `character.connection_changed`, `control.reassigned`, à laquelle s'ajoute `region.checkpointed`.
- Le schéma et les émetteurs autorisés de `region.checkpointed` : à définir en phase 3 (catalogue des types « à définir »).
- Le motif de l'identifiant dans `schemas/facts/envelope.schema.json` (`[0-9]{4}` devient `[0-9]{8}`).
