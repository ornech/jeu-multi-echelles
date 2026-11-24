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
