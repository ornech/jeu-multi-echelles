# Décision : une vue du vaisseau, servie au client Godot par le serveur

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29, question fermée), modifiée par `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md` (VV1 et VV2 : le plan de dessus remplace la fiche à l'écran ; le texte daté n'est pas réécrit)
- **Modifie** : `2026-11-29-mfd-de-base.md` (question ouverte « DATA : liste des données affichées »)
- **Concerne** : `2026-11-26-client-godot.md` (C3 : une nouvelle vue exige une décision de JF), `2026-11-29-connexion-du-client-godot.md` (CG1 à CG6), `specs/noyau/vue-du-vaisseau.md` (nouvelle), `specs/noyau/client-connexion.md`, `docs/glossaire.md`, `crates/kernel`, `crates/protocol`, `crates/server`, `crates/client`, `client/`, `schemas/views/`, `locale/fr.po`, `client/locale/fr.po`
- **Origine** : réponse de JF du 2026-11-29 à une question fermée (« Quel écran construire ? » : fiche du vaisseau, écran DATA) ; mission de JF de rendre vérifiable de bout en bout la chaîne « fiche JSON → noyau → serveur → écran Godot »

## 1. Problème

Le client Godot montre deux vues, `position` et `logbook`, alimentées par l'agent de vues. La dérogation de `2026-11-26-client-godot.md` (C3) interdit toute nouvelle vue sans une décision de JF. La décision `2026-11-29-mfd-de-base.md` (proposée) donne à tout vaisseau un écran commun DATA, la fiche du vaisseau, mais laisse ouverte la liste des données qu'il affiche.

Pour vérifier la chaîne de bout en bout, il faut une vue qui traverse toutes les couches : une fiche du catalogue, transmise comme faits, calculée par le noyau, servie par le serveur, affichée par Godot.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| VV1 | La troisième vue du client est la **fiche du vaisseau** : l'écran DATA de `2026-11-29-mfd-de-base.md` (MB4). |
| VV2 | Elle montre le vaisseau du personnage : sa **classe**, sa **masse à vide**, sa **masse totale** et sa **poussée**, calculées, ses **places de module**, ses **systèmes embarqués** groupés par catégorie avec leurs quantités, et ses **modules** avec leurs quantités. |
| VV3 | Elle ne montre aucune donnée de la soute (MB1 inchangé) : ni contenu, ni caisson. |
| VV4 | Le personnage n'est pas à bord d'un vaisseau : le serveur refuse la vue au lieu d'en afficher une partielle. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| nom | vue `vessel` ; type de vue `VesselView` dans le noyau, variante `Vessel` du protocole |
| propriétés | **toutes** les propriétés définies par le catalogue, pas seulement masse et poussée : la liste vient des données, pas du code. Chacune porte sa désignation, son unité, la valeur déclarée par la classe quand elle existe et la valeur calculée du vaisseau |
| sources | tout vient des faits : classe, systèmes embarqués et modules du fait d'immatriculation, propriétés des faits de définition ; aucun fichier de données n'est relu par le serveur |
| libellés des catégories | aucune clé de libellé de catégorie n'entre dans le journal ; le client la compose (`system_category.<code>`), comme `category.<code>` au journal de bord. Convention du catalogue, à remplacer quand un fait portera ces clés (question ouverte) |
| refus | deux motifs nouveaux : `vessel.not_aboard` (le personnage n'est pas à bord) et `vessel.incomplete` (donnée du vaisseau illisible, impossible par le chargeur) |
| protocole | version 1 inchangée : une variante de requête et de vue s'ajoutent, aucune version ne change |
| état des composants | non montré : l'état d'une partie est ignoré par la cargaison (provisoire), et l'écran DATA ne le montre pas encore |

## 4. Ce que cette décision ne dit pas

Le contenu exact de la vue, la forme du message, les tests : `specs/noyau/vue-du-vaisseau.md`. Les autres MFD (NAV, PROP, COMM) et l'accès à la passerelle restent hors périmètre : leur état perçu n'est pas calculé.

## 5. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `docs/decisions/README.md` | index | ligne ajoutée |
| `docs/decisions/2026-11-29-mfd-de-base.md` | question ouverte « DATA » | renvoi à cette décision |
| `docs/glossaire.md` | terme nouveau | vue du vaisseau (`VesselView`) |
| `specs/noyau/vue-du-vaisseau.md` | nouvelle | à écrire et à valider avant le code |
| `schemas/views/vessel.schema.json` | nouvelle vue | créer |
| `crates/kernel`, `crates/protocol`, `crates/server`, `crates/client` | nouvelle requête et vue | ajouter |
| `client/panels/vessel_panel.gd`, `client/scripts/panel_registry.gd`, `client/scripts/main.gd` | affichage | ajouter |
| `locale/fr.po`, `client/locale/fr.po` | désignations des propriétés et unités, motifs nouveaux | ajouter, traductions identiques (PN-I5) |
| `docs/feuille-de-route.md` | sujets écartés du client | la ligne « MFD d'un vaisseau » renvoie à cette décision |

## 6. Questions ouvertes

| Sujet | Question |
| --- | --- |
| catégories | quand un fait portera les clés de libellé des catégories de système, le client cessera de composer `system_category.<code>` |
| autres MFD | NAV, PROP et COMM demandent l'état perçu des composants, qui n'est pas calculé |
| actualisation | la vue est demandée une fois par processus (CG4, provisoire) |
| états | montrer l'état d'un système embarqué ou d'un module à l'écran DATA, une fois l'état perçu spécifié |
