# Composant : panneaux du client Godot

- Statut : validée par JF le 2026-11-27 (aucune connexion au serveur ; refus sans affichage partiel)
- Date : 2026-11-27
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3), hors porte G2
- Origine : demande de JF du 2026-11-27 ; réponses aux questions fermées (deux vues existantes, nom « panneau », une zone d'écran, dossier `client/`)
- Suppose : `specs/noyau/squelette-protocole.md`, sections 6 et 11 (vues)

## 1. Objet

Une zone d'écran reçoit une vue, charge le panneau qui correspond à son nom et lui fait afficher ses données. Ajouter un panneau ne demande qu'un schéma de vue, une scène et une ligne au registre. Le premier incrément fournit les panneaux des deux vues existantes, `position` et `logbook`, alimentés par des fichiers d'exemple.

Hors périmètre : connexion au serveur, intentions, nouvelle vue, filtres, objets du monde et décor, navigation entre panneaux, plusieurs zones à la fois, rendu définitif.

## 2. Exigences couvertes

| Exigence | Renvoi à l'architecture | Décision(s) |
| --- | --- | --- |
| A15 le client ne reçoit que des croyances | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-frontiere-client.md`, `docs/decisions/2026-11-20-interface-visualisation.md` |
| A12 internationalisation | `docs/architecture.md` §12 | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | vue | un message `view` du protocole, conforme à `schemas/views/<nom>.schema.json` |
| entrée | `client/locale/fr.po` | les textes |
| entrée | `client/examples/*.json` | des vues d'exemple, une par fichier, aux noms visiblement fictifs |
| sortie | écran | la liste des exemples et la zone d'écran |

### 3.1 Registre et zone d'écran

Le **registre** associe un nom de vue à une scène de panneau. C'est le seul endroit qui cite les panneaux.

La **zone d'écran** reçoit une vue, cherche son nom au registre, remplace le panneau précédent par une instance de la scène et lui transmet la vue. Elle ne connaît aucun champ propre à une vue.

Un **panneau** offre deux opérations : dire si une vue est conforme à son schéma (champs obligatoires, aucun champ en trop, types et bornes), puis l'afficher. Il occupe la zone qui le porte, quelle qu'en soit la taille ; le texte passe à la ligne et ce qui dépasse défile.

### 3.2 Refus

Un refus remplace le contenu de la zone par un message traduit : jamais d'affichage partiel, ni de reste de la vue précédente.

| Identifiant | Cas |
| --- | --- |
| `panel.error.unreadable` | fichier illisible, ou qui n'est pas un objet JSON |
| `panel.error.unknown_view` | `type` autre que `view`, ou nom de vue absent du registre |
| `panel.error.invalid_view` | vue non conforme à son schéma |

### 3.3 Les deux panneaux

| Vue | Affichage |
| --- | --- |
| `position` | la phrase `view.position` avec le nom du lieu |
| `logbook` | `view.logbook.empty`, ou une ligne `view.logbook.entry` par entrée, dans l'ordre reçu |

Dans une ligne du journal : la catégorie est traduite par `category.<code>` ; l'auteur est le nom du personnage ou `view.logbook.author.robot` ; une affirmation emploie la phrase `fact.<type>`, une entité y figurant par son nom ; un message emploie son `message_id`.

Un identifiant sans traduction s'affiche tel quel, suivi de ses paramètres, avec un avertissement sur la sortie d'erreur.

### 3.4 Lancement

`godot --path client -- --examples` ouvre la liste des fichiers d'exemple, par nom de fichier, et la zone d'écran. Choisir un exemple l'affiche dans la zone.

## 4. Invariants

- `PN-I1` Un panneau ne montre que des données de la vue reçue et des textes du catalogue : aucun calcul de jeu, aucune donnée du monde écrite dans le client.
- `PN-I2` Aucune chaîne affichable hors de `client/locale/` (les fichiers d'exemple sont des données).
- `PN-I3` Une donnée s'affiche à la lettre : ni balise ni emplacement `{…}` interprété.
- `PN-I4` Ajouter un panneau ne modifie ni la zone d'écran ni les autres panneaux.
- `PN-I5` Un identifiant présent dans `client/locale/fr.po` et dans `locale/fr.po` a la même traduction.

## 5. Critères d'acceptation

Tests dans `client/tests/`, lancés par `tools/verifier.sh` avec Godot 4.7.2, comme ceux de la carte ; `PN-T01` et `PN-T08` en Python.

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `PN-T01` | section 3 | Chaque fichier d'exemple est conforme au schéma de sa vue. | propriété |
| `PN-T02` | section 3.3 | La zone affiche pour chaque exemple le panneau attendu et les phrases attendues, dans l'ordre. | exemple |
| `PN-T03` | section 3.2 | Chaque cas de refus affiche son message et rien de la vue précédente ; une vue privée d'un champ, enrichie d'un champ ou d'un type faux est refusée à chaque niveau. | négatif |
| `PN-T04` | `PN-I4` | Un panneau ajouté au registre par le test s'affiche sans autre modification. | propriété |
| `PN-T05` | `PN-I2`, `PN-I3` | Avec un catalogue marqué, tout texte affiché vient du catalogue ou de la vue ; une donnée contenant balises et accolades s'affiche à la lettre. | propriété |
| `PN-T06` | section 3.3 | Un identifiant sans traduction s'affiche avec ses paramètres et il est signalé. | exemple |
| `PN-T07` | section 3.1 | Dans une zone petite puis grande, le panneau occupe la zone et un long journal défile. | exemple |
| `PN-T08` | `PN-I5` | Les identifiants communs aux deux catalogues ont la même traduction. | propriété |

## 6. Cas limites

| Cas | Traitement |
| --- | --- |
| journal vide | phrase `view.logbook.empty` |
| aucun fichier d'exemple | la liste est vide, la zone aussi |
| même vue affichée deux fois | un seul panneau dans la zone |

## 7. Choix techniques (tranchés par Claude, signalés)

- La vue reçue est le message du protocole tel quel : la connexion au serveur ne changera ni les panneaux ni la zone.
- La conformité est contrôlée par du code GDScript dans chaque panneau, faute de validateur de schéma dans le moteur ; `PN-T01` et `PN-T03` limitent l'écart avec le schéma.
- La classe de base d'un panneau s'appelle `ViewPanel` : `Panel` est une classe de Godot.
- Le moteur lit les nombres JSON en flottants : un entier au-delà de 2^53 s'afficherait arrondi. Aucune valeur des deux vues n'en approche.
- Termes à ajouter au glossaire avant le code : panneau (`ViewPanel`), zone d'écran (`PanelHost`), registre des panneaux (`PanelRegistry`).

## 8. Questions ouvertes

- Q1 : un message de vue ne porte pas de version. Le registre ne distingue donc pas deux versions d'une vue ; à régler à la première version 2 d'une vue, ne bloque aucun test.

## 9. Sources

Aucune : composant technique.
