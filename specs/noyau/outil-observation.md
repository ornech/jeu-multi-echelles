# Composant : outil d'observation (version 1)

- Statut : validée par JF le 2026-11-26 (aucune courbe en version 1 ; liste d'intentions dans la forme du protocole)
- Date : 2026-11-26
- Porte visée : phase 2 (livrable « outil d'observation », porte G2)
- Complétée par : `specs/noyau/outil-observation-courbes.md` (version 2 : durée, courbes, faits du temps)
- Origine : `docs/feuille-de-route.md`, phase 2 ; choix de JF du 2026-11-26 (page HTML ; spécification courte par incrément)

## 1. Objet

Une commande charge le monde de référence, joue une liste d'intentions sur le noyau et écrit une page HTML lisible : l'état initial, la chronologie des faits et les intentions refusées. C'est un outil de développement qui montre la vérité du monde. Ce n'est pas un client : il n'est jamais une surface de jeu, et A15 ne lui accorde ni ne lui interdit rien.

L'outil ne modifie ni le noyau, ni le protocole, ni les données du monde.

**Contenu réel de la version 1.** Après la genèse (tick 0), le seul fait qu'un noyau en construction normale sait aujourd'hui produire est une entrée de personnage au journal de bord. La chronologie contient donc : la création du monde, les entrées acceptées et les refus. Les faits des modules suivants (marché d'abord) y apparaîtront sans changement de l'outil, sous leur identifiant tant qu'aucune phrase ne leur est écrite.

Hors périmètre : courbes (version 2, section 8), injection de faits du monde (départ, arrivée), lots Monte-Carlo, avance du temps sans intention, affichage de l'heure du monde (la page montre les ticks), vues des personnages, rejeu d'un journal de faits enregistré.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) qui la précisent |
| --- | --- | --- |
| A7 (en partie : simulation sans interface ; ni accélération ni lot) | `docs/architecture.md` §12 | — |
| A12 | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | dossier de données | la racine qui contient les schémas, le catalogue et le monde de référence, comme pour le serveur |
| entrée | liste d'intentions | fichier JSON, section 3.1 |
| entrée | textes | `locale/fr.po` |
| sortie | page | un seul fichier HTML, au chemin demandé (remplacé s'il existe) |
| sortie | diagnostics | sur la sortie d'erreur : erreur d'entrée, identifiants sans traduction |

Commande : `cargo run -p observer -- --data <racine> --intents <liste> --out <page>`.

Depuis le 2026-11-27, les données du monde sont lues dans la base, ou dans les fichiers avec `--from-files` (`specs/noyau/stockage-du-monde-postgresql.md`, section 3.3).

### 3.1 Liste d'intentions

Un tableau JSON. Chaque élément reprend la forme `intent` du message `intent.submit` (`specs/noyau/squelette-protocole.md`, section 3), avec le tick et le personnage que le serveur fournirait. C'est une entrée d'outil : elle ne sert pas de format de données du monde sans une décision.

```json
[
  {
    "tick": 1,
    "character": 3,
    "intent_id": "a1",
    "intent": {
      "type": "logbook.entry.add",
      "type_version": 1,
      "payload": {
        "logbook": 6,
        "category": "navigation",
        "claim": {
          "type": "vessel.departure.occurred",
          "params": { "vessel": 5, "base": "B1" }
        }
      }
    }
  }
]
```

- Tous les champs de l'exemple sont obligatoires ; tout autre champ est refusé. Le contenu de `claim.params` dépend du type affirmé ; c'est le noyau qui le contrôle.
- `logbook` est obligatoire ici : la déduction du journal détenu reste au serveur seul.
- Les ticks ne décroissent jamais. Le couple (`character`, `intent_id`) ne se répète pas.
- Seul type admis : `logbook.entry.add` version 1.
- Une liste qui enfreint un de ces points est refusée en entier : message traduit, code de sortie non nul, aucune page écrite.

L'outil transmet au noyau le personnage comme personnage de session (il n'y a pas de session : le motif `intent.character_session_mismatch` ne peut pas se produire) et préfixe l'identifiant par le personnage, comme le serveur.

### 3.2 Page

1. **Résumé** : région, nombre de faits, premier et dernier tick, nombre d'intentions acceptées et refusées.
2. **Monde initial** : les faits de la genèse, regroupés par type, repliés par défaut.
3. **Chronologie** : dans l'ordre de traitement, un élément par intention. Acceptée : tick, rang, auteur, phrase du fait produit. Refusée : tick, personnage, type d'intention, motif traduit.

Une entité est montrée par son nom propre suivi de son numéro ; sans nom, par son numéro. Un type de fait sans phrase est montré par son identifiant et ses paramètres. Les phrases des types affirmables existants sont réutilisées pour les affirmations. La page indique qu'une entrée de personnage est une affirmation, jamais vérifiée par le moteur.

## 4. Invariants

- `OBS-I1` L'outil n'écrit que la page demandée.
- `OBS-I2` Chaque fait du journal de faits figure une fois dans la page ; dans un même groupe du monde initial comme dans la chronologie, l'ordre est celui du journal. Chaque intention de la liste figure une fois dans la chronologie, acceptée ou refusée.
- `OBS-I3` Mêmes entrées, même page, octet pour octet : ni date, ni chemin de fichier, ni ordre aléatoire.
- `OBS-I4` Tout texte affiché vient de `locale/fr.po`, d'une donnée du monde, de la liste d'intentions ou est un identifiant.
- `OBS-I5` La page est autonome et inerte : aucun script, aucune ressource externe ; toute donnée insérée est échappée.
- `OBS-I6` Aucun fait n'est omis faute de traduction.

## 5. Critères d'acceptation

| Id | Exigence ou porte | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `OBS-T01` | OBS-I2 | Sur le monde de référence, une liste mêlant acceptations et refus produit une page où chaque fait et chaque intention figurent une fois, dans l'ordre. | propriété |
| `OBS-T02` | OBS-I2 | Une intention refusée n'ajoute aucun fait et apparaît avec la phrase de son motif. | négatif |
| `OBS-T03` | OBS-I3 | Deux exécutions sur les mêmes entrées donnent des pages identiques. | propriété |
| `OBS-T04` | OBS-I1 | Après exécution, les fichiers du dossier de données sont inchangés. | propriété |
| `OBS-T05` | A12, OBS-I4 | Avec un catalogue où chaque phrase est balisée, tout texte de la page est balisé, ou est une donnée ou un identifiant. | propriété |
| `OBS-T06` | OBS-I5 | Une base nommée `<script>alert(1)</script>` dans une affirmation apparaît échappée, et la page ne contient ni élément `script` ni adresse externe. | négatif |
| `OBS-T07` | OBS-I6 | Avec un catalogue vide, chaque fait figure sous son identifiant avec ses paramètres, et les identifiants manquants sont signalés. | négatif |
| `OBS-T08` | §3.1 | Champ en trop, champ absent, tick décroissant, identifiant répété ou type inconnu : refus, aucune page. | négatif |
| `OBS-T09` | §3.2 | Une liste vide produit une page avec le monde initial et une chronologie annoncée vide. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| liste vide | OBS-T09 |
| personnage ou journal inexistant | refus du noyau, montré comme tel (OBS-T02) |
| entité sans nom | numéro seul (OBS-T01 : le monde de référence en contient) |
| monde illisible ou invalide | erreur du chargeur sur la sortie d'erreur, aucune page |
| page impossible à écrire | message traduit, code de sortie non nul |

## 7. Choix techniques (tranchés par Claude, signalés)

- Nouveau crate `observer`, qui dépend de `kernel` et `world`, jamais de `server`, `client`, `protocol` ni du monde jouet.
- Le lecteur de `.po` quitte le crate `client` pour un crate commun `po_catalog`, avec ses tests : le client du squelette est jetable, l'outil ne doit pas en dépendre.
- Textes ajoutés à `locale/fr.po` : identifiants préfixés `observer.`, et traductions des clés de désignation que le catalogue des catégories du journal de bord déclare déjà (`category.navigation` et les trois autres), absentes du fichier aujourd'hui.
- Aucun changement du noyau.
- Termes à ajouter au glossaire avant le code : outil d'observation (`observer`), liste d'intentions (`intent_list`), chronologie (`timeline`).

## 8. Questions ouvertes

Aucune question ouverte.

- `Q1` **Courbes** (résolue par JF le 2026-11-26). Le monde de référence ne contient aucune monnaie ni aucun stock qui évolue : aucune courbe en version 1. Elles arrivent avec le marché, par une version 2 spécifiée. **Le livrable « outil d'observation » de la phase 2 (« journaux lisibles, courbes ») reste incomplet jusque-là : la version 2 est à faire avant la porte G2.**

## 9. Sources

Aucune : l'outil ne porte ni règle de jeu ni technique à justifier.
