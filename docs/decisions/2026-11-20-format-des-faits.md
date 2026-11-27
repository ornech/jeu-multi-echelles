# Décision : format v1 des faits, modèle d'émission, montée en charge

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-arbitrages-cas-usage.md`, `2026-11-20-faits-systeme-et-securite.md`, `2026-11-20-regions-et-bulles.md`, `2026-11-21-journal-en-tete-et-numero-d-ordre.md`, `2026-11-25-decisions-pnj-par-regle.md` (section 2, principe d'émission), `2026-11-27-faits-conserves-et-acces-du-joueur.md` (§4.4, suppression des anciens faits)
- **Concerne** : `docs/architecture.md` (sections 4, 5, 12) ; `schemas/facts/`, `schemas/intents/` ; `docs/feuille-de-route.md` (porte G1)

## 1. Enveloppe commune

Inspirée de la spécification CloudEvents (cloudevents2019spec) et des pratiques d'event sourcing (young2017versioning).

| Champ | Rôle |
| --- | --- |
| `envelope_version` | version de l'enveloppe (1) |
| `id` | identifiant déterministe : `<région>-t<tick sur 15 chiffres>-<numéro d'ordre sur 4 chiffres>` ; jamais tiré au hasard |
| `type`, `type_version` | nature du fait (exemple : `value.transferred`) et version de son schéma |
| `kind` | `world`, `perception`, `system`, `admin` |
| `world_time` | temps logique du monde |
| `region`, `place` | lieu du fait |
| `executor`, `orderer` | qui a agi, sur l'ordre de qui (A11) ; nuls pour les faits `system` |
| `causation_id` | fait qui a provoqué celui-ci |
| `correlation_id` | affaire à laquelle il appartient (mission, raid) |
| `produced_by` | pourquoi : règle sourcée (clé, version), intention de joueur, intention de PNJ, système, administration |
| `emitter` | qui l'a écrit : composant serveur (identifiant, version) |
| `prev_hash` | empreinte SHA-256 du fait précédent de la même région (nul pour le premier) |
| `payload` | contenu propre au type ; quantités entières, identifiants d'entités, provenance |

Schéma : `schemas/facts/envelope.schema.json`.

## 2. Les quatre choix de format

1. **Temps** : entier sur 64 bits, en millisecondes du monde depuis une origine fixée.
2. **Faits du monde et faits de perception** : un fait du monde est la vérité, connue du seul moteur ; un fait de perception décrit ce qu'un acteur a appris (canal, confiance, contenu éventuellement faux). Les croyances, graphes d'enquête et journaux de bord ne sont construits qu'à partir des faits de perception.
3. **Schémas et sérialisation** : schémas en JSON Schema (`schemas/`), source de vérité. Faits sérialisés en JSON canonique pour la v1 : UTF-8, clés triées, sans espaces superflus, nombres entiers uniquement. Format binaire dérivé des mêmes schémas, introduit quand les mesures l'exigent.
4. **Évolution** : un fait enregistré n'est jamais modifié. Les anciennes versions sont converties à la lecture (upcasting) par des convertisseurs testés.

Valeurs fractionnaires (confiance, proportion) : entiers en parties par million (ppm).

## 3. Modèle d'émission

**Principe : aucun acteur du jeu n'émet de faits. Joueurs, PNJ et arbitre émettent des intentions ; seuls des composants serveur émettent des faits.**

| Émetteur | Émet | Ne peut pas |
| --- | --- | --- |
| Client du joueur | intentions | émettre un fait |
| Décision des PNJ | intentions, par le même validateur que les joueurs | contourner les règles |
| Arbitre | intentions structurées (traduction du texte libre) | émettre un fait ; décider |
| Validateur d'intentions | faits `world` (`produced_by` : intention) | accepter une intention non conforme aux règles et permissions |
| Moteur du monde | faits `world` et `perception` (`produced_by` : règle) | — |
| Bulle | faits pour les seules entités qu'elle possède, dans son lookahead | toucher une entité non possédée |
| Système | faits `system` (horloges, instantanés) | émettre des faits `world` |
| Administration | faits `admin`, signés et audités ; corrections par faits de compensation | modifier ou supprimer un fait existant |

- Chaque schéma de type de fait déclare ses émetteurs autorisés (mot-clé `x-emitters`) et ses `kind` autorisés (`x-kinds`). L'écriture dans le journal vérifie ces autorisations ; toute écriture non autorisée est refusée. Moindre privilège : chaque composant n'a de droits que sur ses types et ses régions.
- Le chaînage par empreintes (`prev_hash`) rend toute altération du journal détectable (principe des journaux d'audit infalsifiables, rfc6962).
- Les intentions ont leur propre schéma (`schemas/intents/envelope.schema.json`). Elles ne sont pas des faits. Le résultat de leur validation est un fait, y compris un refus significatif (une tentative de vol échouée).
- Chaque intention d'un joueur porte une identité de session vérifiable (`2026-11-20-authentification.md`).

## 4. Montée en charge

1. **Un journal par région ; régions calées sur les zones de réseau.** Les entités d'une même zone (communication instantanée) partagent un journal ; entre zones, le délai de la lumière fournit le lookahead.
2. **Granularité des perceptions** : perception individuelle seulement pour les personnages joués, les PNJ proches d'un joueur et les PNJ exécutant un ordre ; ailleurs, perception par organisation ou par cohorte ; seuls les faits notables (seuil défini en données) génèrent des perceptions.
3. **Lectures par projections** (séparation lecture / écriture) : croyances, graphes d'enquête, journal de bord affiché sont des vues construites à partir des faits. Le journal n'est lu que pour reconstruire ou rejouer.
4. **Archivage** : instantanés réguliers par région ; faits antérieurs au dernier instantané compressés et déplacés vers un stockage froid, conservés pour l'audit et la chronique.
5. **Format binaire** dérivé des mêmes schémas, introduit dès que les mesures l'exigent.

### Modèle de charge (hypothèses de travail, pas des mesures)

100 000 entités simulées individuellement, 1 fait par entité et par heure du monde, 3 faits de perception par fait du monde, 500 octets par fait :

(100 000 × 24 / 3 600) × (1 + 3) ≈ 2 700 faits/s ≈ 1,3 Mo/s ≈ 115 Go/jour avant compression.

### Banc d'essai (critère ajouté à la porte G1)

Un banc d'essai génère des faits selon ce modèle. Cibles à fixer par JF avant la phase 1 : nombre d'entités, débit soutenu, durée de rejeu acceptable depuis un instantané.

## Références

cloudevents2019spec ; young2017versioning ; rfc6962.
