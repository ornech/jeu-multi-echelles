# Décision : le client Godot obtient les vues du serveur par un agent Rust local

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29, question fermée)
- **Modifie** : `2026-11-26-client-godot.md` (C3, C4)
- **Concerne** : `specs/noyau/client-connexion.md` (nouvelle), `specs/noyau/client-panneaux.md`, `specs/noyau/client-commandes.md`, `crates/client`, `client/`, `locale/fr.po`, `client/locale/fr.po`, `docs/glossaire.md`
- **Origine** : réponse de JF du 2026-11-29 à une question fermée (quatre voies, avec avantages et pièges) ; rédaction de Claude

## 1. Problème

`2026-11-26-client-godot.md`, C3, autorise le client Godot à montrer les vues existantes « d'abord à partir d'exemples, puis par une connexion au serveur ». Or la session exige une signature Ed25519 sur une forme canonique (JCS). Le constat consigné dans cette décision est que Godot 4.7.2 n'offre pas d'Ed25519. Réécrire la signature ou la forme canonique en GDScript créerait un second signataire et un second protocole, que rien de ce qui est testé côté Rust ne couvrirait.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| CG1 | Le client Godot ne détient pas la clé d'appareil, ne signe rien, ne produit aucune forme canonique et n'ouvre aucune session. |
| CG2 | Il lance un processus Rust local, l'**agent de vues**, binaire du crate `client` déjà testé. L'agent détient la clé, ouvre la session (TLS épinglé, `hello`, preuve signée), envoie la requête de la vue demandée et écrit la réponse du serveur sur sa sortie standard, une ligne JSON, puis se termine. |
| CG3 | Le client Godot ne lit que cette ligne : une vue, un refus ou une erreur locale. Il l'affiche par la zone d'écran et les panneaux existants, sans la modifier. |
| CG4 | Un processus par vue demandée. Solution **provisoire** : son remplacement est un agent durable, interrogé par lignes, quand des vues devront s'actualiser seules. |
| CG5 | Les motifs de refus et d'erreur sont des identifiants traduits par les catalogues existants (`locale/fr.po` pour le noyau, `client/locale/fr.po` pour le client Godot) ; aucune chaîne affichable dans le code. |
| CG6 | L'export navigateur reste hors d'atteinte de cette voie (C5 inchangé). |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Voies écartées (question fermée du 2026-11-29)

| Voie | Motif du rejet |
| --- | --- |
| Module natif GDExtension pour l'Ed25519 | Une extension à compiler et à distribuer par plateforme, hors de la chaîne Rust testée ; son interface devient un contrat de plus. |
| Signature en GDScript | Impossible sans bibliothèque, et second signataire non couvert par les tests du protocole. |
| Changer le transport ou l'authentification | Toucherait le squelette du protocole, accepté, pour le confort du client. |
| Vues poussées par le serveur sans authentification | Contraire à A15 et à l'authentification de la session. |

## 4. Ce que cette décision ne dit pas

Les arguments exacts de l'agent, le format de la ligne, les clés de traduction, les cas d'erreur, les tests : dans `specs/noyau/client-connexion.md`. La commande est ajoutée à `specs/noyau/client-commandes.md`, qui décrit la ligne de commande du client.

## 5. Ce que cette décision modifie

| Décision | Ce qui change |
| --- | --- |
| `2026-11-26-client-godot.md` | C3 : la connexion au serveur passe par l'agent, le client ne signe pas ; C4 : l'incrément de connexion a sa propre spécification courte |

## 6. Conséquences

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| `specs/noyau/client-connexion.md` | arguments, ligne, erreurs, tests | écrire (Claude), valider avant le code |
| `specs/noyau/client-commandes.md` | nouvelle commande `view` | ajouter une ligne au tableau |
| `crates/client` | commande `view`, tests avec serveur en mémoire | ajouter |
| `client/` | source vive des deux vues, agent factice dans les tests | ajouter |
| `locale/fr.po`, `client/locale/fr.po` | clés nouvelles, traductions identiques (PN-I5) | ajouter |
| `docs/glossaire.md` | agent de vues | ajouter avant le code |

## 7. Pièges

- Un processus par vue n'est pas un agent durable : les erreurs et les cas limites du provisoire (délai, orphelin) doivent rester simples et ne rien promettre de l'actualisation automatique.
- Le client Godot ne doit jamais ouvrir la clé : la clé reste un chemin passé à l'agent, jamais lu côté GDScript.
- La sortie standard de l'agent est réservée à la réponse ; le détail des erreurs va sur la sortie d'erreur, qui n'est jamais affichée.
- Toute évolution du protocole passe par `crates/client`, jamais par GDScript ; un GDScript qui connaîtrait un champ du protocole serait un second protocole.
- Un refus affiché ne laisse aucun reste de la vue précédente (`client-panneaux.md`, section 3.2).

## 8. Questions ouvertes

L'actualisation automatique et l'agent durable ; l'installation de l'agent avec le client ; les autres vues ; l'export navigateur.
