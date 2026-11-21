# Décision : protocole commun aux robots

- **Date** : 2026-11-21
- **Statut** : acceptée
- **Concerne** : `docs/decisions/2026-11-21-complement-robot-assistant.md` ; `docs/decisions/2026-11-20-reseaux-portee-limitee.md` (acceptée, non modifiée) ; `docs/decisions/2026-11-20-delegation-ordres.md` (acceptée, non modifiée)
- **Origine** : décisions de JF du 2026-11-21 (section 5 du texte de la session)

## Contexte

Un robot n'est pas l'interface du joueur avec le monde, mais il sollicite des machines (portes, systèmes de station, autres robots). Il faut une règle commune qui dise quand une machine sollicitée accepte ou refuse, sans coefficient dans le canal : seul le moteur du monde calcule les conséquences (`CLAUDE.md`).

## Décision

1. Il existe un **protocole de communication commun** à tous les robots.
2. Une machine sollicitée (porte, système de station, autre robot) **accepte ou refuse** une requête selon :
   - les **accréditations** ;
   - le **mandat du propriétaire** ;
   - la **réputation**, issue d'un registre officiel et de l'historique local de la machine sollicitée ;
   - la **négociation** entre machines, failles d'ingénierie sociale comprises.
3. Obtenir un accès par ce protocole est **légal s'il n'y a pas de tromperie** ; une fausse déclaration est une **fraude**.
4. **Modules légaux** qui facilitent une requête délicate : accréditations métier (maintenance, douane, santé, sécurité, etc.), licences sectorielles, mandats signés, protocoles diplomatiques.
5. **Module d'intrusion** : possible, et **détectable** par le **système visé** (journalisation, détection d'anomalie) et par les **autorités** (contrôles, scans).
6. **Pas d'échange d'informations entre robots** : le protocole sert aux requêtes, pas à faire circuler des informations ou des rumeurs.
7. L'accès d'un robot à un réseau reste soumis au chemin d'interfaces (`2026-11-21-acces-interfaces-topologie.md`) : le protocole commun décide de l'acceptation d'une requête, non de l'existence d'un chemin.

## Conséquences

- Les accréditations, mandats et réputations sont des **faits horodatés** et des données ; le protocole ne transporte jamais de coefficient. Le moteur du monde calcule la décision de la machine sollicitée.
- La réputation d'une machine envers un demandeur combine un registre officiel et un historique local : le rapprochement avec l'entité `Reputation` du glossaire est à préciser dans `specs/noyau/`.
- Une négociation entre machines est une combinaison de primitives d'action, jamais une action scriptée.
- Le robot assistant n'a pas de négociation autonome (`2026-11-21-complement-robot-assistant.md`, point 5) : seule la négociation entre machines au sens du protocole est visée ici.
- Terme ajouté au glossaire : protocole commun aux robots.

## Points ouverts

- **Détection de l'intrusion** : probabilités et seuils à définir en données, avec source ; hasard à compteur.
- **Registre officiel de réputation** : qui le tient, selon quelle juridiction ? Dépend du schéma de la juridiction (point ouvert 7 de `2026-11-21-complement-robot-assistant.md`).
- **Fraude** : définition de la tromperie et peine, selon la juridiction (droit sans source : fiction documentée, provisoire, ou source à trouver).
- **Source du protocole** : aucune source citée ; à rechercher (protocoles d'authentification machine à machine, réputation distribuée). Ne rien inscrire comme source établie.
