# Décision : support durable du FactLog dans PostgreSQL (principe seulement ; schéma non décidé)

- **Date** : 2026-11-24
- **Statut** : proposée
- **Concerne** : `docs/feuille-de-route.md` (porte G1, mesure M12) ; `specs/noyau/banc-g1-stockage.md` ; `docs/decisions/2026-11-20-format-des-faits.md` (§4, montée en charge) ; `CLAUDE.md` (format et stockage des données non décidés)
- **Origine** : demande de JF du 2026-11-24. Le choix de PostgreSQL est celui de JF ; le 2026-11-24, JF a remplacé Docker par une installation native ; la rédaction est de Claude, à passer « acceptée » par JF seul.

## 1. Contexte

Le coût du stockage durable du FactLog (écrire chaque fait dans une base) est un goulot d'étranglement possible. Il avait été renvoyé à la phase 2 le 2026-11-24 ; JF l'a remis dans la porte G1 le même jour, pour le connaître **avant** d'adopter un schéma définitif. Le banc G1 travaille en mémoire et ne le mesure pas (`specs/noyau/banc-g1.md`).

## 2. Décision

1. **Support durable du FactLog** : PostgreSQL, installé nativement (paquet PGDG) pour le banc ; l'installation de production n'est pas décidée. Choix de JF.
2. **Principe**, conséquence de décisions acceptées (`2026-11-20-format-des-faits.md` §4 : un FactLog par région, le FactLog n'est lu que pour reconstruire ou rejouer ; l'état vit dans le noyau) :
   - l'état du monde vit **en mémoire** dans le noyau ; la base ne reçoit que des **ajouts de faits** et n'est **pas lue pendant le jeu** (la lecture sert à reconstruire ou rejouer, à l'audit et à la chronique) ;
   - le noyau n'a **aucun accès au stockage** : il produit des faits et ne sait pas où ils vont ;
   - seul le **serveur** parle à PostgreSQL.
3. **Mesure avant schéma** : le coût est mesuré par la mesure M12 du banc G1 sur un schéma provisoire réservé au banc (`specs/noyau/banc-g1-stockage.md`). Le banc rapporte, il ne conclut pas (BG-I5).

## 3. Hors de cette décision : le schéma définitif

Le schéma définitif n'est **pas décidé**. Trois questions restent ouvertes et seront tranchées par JF après les mesures de M12 :

- **Q-A, organisation des faits** : une table unique avec une colonne de région, ou une table partitionnée par région [@postgresqlpartitioning] ;
- **Q-B, interdiction de modifier un fait** : par quel moyen la base refuse la modification d'un fait enregistré (droits, déclencheur, chaîne d'empreintes seule ; voir `.claude/rules/noyau.md` : un fait enregistré n'est jamais modifié) ; l'intérêt d'un journal infalsifiable est discuté dans [@crosby2009tamper] ;
- **Q-C, forme stockée** : octets bruts (`bytea`) ou JSON.

## 4. Fait établi

Le type `jsonb` de PostgreSQL décompose le JSON : il ne conserve ni l'ordre des clés ni le texte reçu, tandis que `json` conserve le texte tel quel [@postgresqljson]. Un fait stocké en `jsonb` ne peut donc pas restituer les octets canoniques sur lesquels l'empreinte de la chaîne est calculée. Conséquence : `jsonb` est **exclu** comme forme stockée des faits ; M12 ne mesure que `bytea` et `json`, et vérifie l'aller-retour (mêmes octets, même empreinte).

## 5. Sources

PostgreSQL : journal de transactions [@postgresqlwal], validation asynchrone [@postgresqlasynccommit], partitionnement [@postgresqlpartitioning], index BRIN [@postgresqlbrin], types JSON [@postgresqljson]. Pratiques comparables, consultées pour la conception, non pour une règle : Marten [@martendocs], SpacetimeDB [@spacetimedbdocs], matériel de base de données d'EVE Online [@ccpeveserverhardware]. Toutes sont au statut `a-verifier` dans `docs/sources.bib` ; seul JF les passe « vérifiée ».

## 5 bis. Note datée

2026-11-24 : Docker remplacé par une installation native, décision de JF. Le banc M12 utilise PostgreSQL 19 installé par le paquet PGDG, un compte non superutilisateur `g1_bench` et la base `g1_bench` ; la connexion passe par un fichier de configuration hors dépôt. Les décisions acceptées ne sont pas modifiées.

## 6. Conséquences

- Aucun code de serveur ni de noyau n'est écrit par cette décision.
- Le format et le stockage des données du monde (catalogues, état initial) restent non décidés (`CLAUDE.md`) : cette décision ne concerne que le FactLog.
- Si la décision est acceptée, la feuille de route (phase 1) mentionne M12 ; la phase 2 n'a plus la mesure de stockage pour livrable.

## 7. Ajouts du 2026-11-25 (après la mesure M12 réelle)

Rien n'est effacé ci-dessus. Cette section ajoute trois exigences proposées, la place des mécanismes de PostgreSQL, des hypothèses de travail non décidées et les résultats de M12 utiles au choix. Statut : proposée.

### 7.1 Ce que PostgreSQL protège, et ce qu'il ne protège pas

PostgreSQL écrit d'abord chaque changement dans le journal de transactions (WAL), de type REDO : après une panne, il rejoue ce journal depuis le dernier point de contrôle [@postgresqlwal; @postgresqlwalconfig]. Le processus d'écriture en arrière-plan (background writer) et le processus de points de contrôle (checkpointer) vident peu à peu les pages modifiées vers les fichiers de données [@postgresqlbgwriter]. Il n'y a pas de journal d'annulation (undo) : les anciennes versions des lignes restent dans la table (MVCC) et VACUUM les nettoie [@postgresqlvacuum]. Plusieurs validations peuvent partager une écriture forcée du WAL (regroupement ou group commit, réglé par `commit_delay` et `commit_siblings`) [@postgresqlwalconfig].

Ces mécanismes protègent les données **à partir de la validation** (`COMMIT` rendu au serveur de jeu, avec `synchronous_commit = on`). Ils ne protègent pas ce qui est encore dans la mémoire du serveur de jeu : faits non encore écrits, confirmations déjà envoyées. Ce rôle revient aux trois exigences suivantes.

### 7.2 Exigences proposées

- **E1, rien ne sort avant l'écriture.** Aucune confirmation, vue ni message ne quitte le serveur avant la validation durable des faits dont il dépend. Deux moyens : la validation des sorties (output commit, [@elnozahy2002rollback]) et la boîte d'envoi transactionnelle, où le message sortant est écrit dans la même transaction que le fait [@richardsonoutbox].
- **E2, préfixe.** Les lots sont écrits dans l'ordre ; le journal durable est à tout instant le début exact du journal en mémoire (un préfixe, sans trou ni inversion).
- **E3, reprise idempotente.** Après une panne, le client renvoie l'intention non confirmée avec le même identifiant ; l'idempotence déjà en place garantit l'absence de doublon. Une action rejouée peut tomber à un autre tick : admis, puisque personne n'avait vu le premier résultat (E1). Ce point relève du client et du serveur ; la prédiction côté client et sa réconciliation sont décrites dans [@valvepredictionvdc].

### 7.3 Hypothèses de travail (non décidées par JF)

Ces hypothèses servent à écrire la mesure M13 (`specs/noyau/banc-g1-stockage-m13.md`) ; elles ne décident rien. Le choix attend M13 et reste à JF.

- validation synchrone (`synchronous_commit = on`) ;
- table partitionnée par région ;
- forme `bytea` ;
- regroupement « un fait = une validation, avec group commit » ou « petits lots de temps » (lots de 10, 25 ou 50 ms).

### 7.4 Résultats de M12 utiles, sans conclure

Source : le rapport M12 du 2026-11-24 (dossier `docs/`, fichier « rapport banc g1 stockage » du 2026-11-24) (monde jouet, 41 250 faits écrits par combinaison, tick du banc d'une heure du monde ; 12 combinaisons sur 72 ont une dispersion supérieure à 20 %, surtout en validation asynchrone).

- une transaction par fait, en synchrone : 364 faits/s avec 1 fil, environ 3 000 avec 16 ;
- par tick, en synchrone : de 17 000 à 146 000 faits/s selon l'écriture, l'organisation et le nombre de régions ;
- un lot s'écrit en 3 à 5 ms en synchrone ;
- `bytea` et `json` ont la même taille et le même débit ;
- `jsonb` modifie les octets dès le premier fait (confirme le §4) ;
- l'autovacuum actif coûte environ 1 % (témoin à 144 667 faits/s contre environ 146 000 ; attention : le témoin porte sur `single_table`, `copy_per_tick`, 16 régions, synchrone, dont la médiane sans témoin est de 114 818 faits/s avec une forte dispersion ; la comparaison à 146 000 est donc fragile).

Le banc ne conclut pas (BS-I5).

### 7.5 Sources ajoutées

[@elnozahy2002rollback], [@richardsonoutbox], [@postgresqlwalconfig], [@postgresqlvacuum], [@postgresqlbgwriter], [@valvepredictionvdc]. Toutes au statut `a-verifier`.
