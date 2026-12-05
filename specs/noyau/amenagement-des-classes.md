# Composant : l'aménagement de chaque classe, édité dans Godot

- Statut : proposée (2026-12-05) ; choix de JF du même jour : aménagement par classe, édité dans l'éditeur Godot, affichage seulement ; meubles, sols et cloisons, lumières et images réglables
- Date : 2026-12-05
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (PG1, PG2) ; `docs/decisions/2026-11-29-vue-de-dessus.md` (VD2, 2D en couches)
- Suppose : `specs/noyau/bord-du-vaisseau.md` (3.4, vue du bord) ; `specs/noyau/outil-plans.md` (exécutable `plans`)
- Modifie : `specs/noyau/bord-du-vaisseau.md`, 3.4 : le mobilier et l'apparence d'une pièce viennent d'abord de l'aménagement de sa classe, puis de son genre dans `client/data/bord.json`
- Source des règles : aucune ; réglage d'affichage, non valeur du monde

## 1. Objet

Aujourd'hui, toutes les cabines de tous les vaisseaux ont le même mobilier : une seule règle par genre de pièce, dans `client/data/bord.json`. Ce composant permet à JF de dessiner l'intérieur de **chaque classe** dans l'éditeur Godot, à la souris, et de retrouver ce dessin tel quel en jeu.

Exemple : JF ouvre `client/interieurs/polo.tscn` dans Godot. Le pont du Polo y apparaît comme en jeu : coque, sols, cloisons, portes et lumières. Il glisse un meuble dans le nœud `cabin_1`, le règle en couchette, le tourne d'un quart de tour, ajoute une lampe orange au-dessus, passe le sol du carré en `bridge`, puis enregistre. À la prochaine connexion à bord d'un Polo, la cabine 1 est ainsi meublée ; les pièces qu'il n'a pas touchées gardent le mobilier de leur genre.

Hors périmètre :
- modifier le plan (pièces, portes) : c'est le rôle de `tools/plan.py` (`specs/noyau/outil-plans.md`) ;
- des meubles qui existent dans le monde (cassables, déplaçables, utilisables par une règle) ;
- un aménagement propre à un vaisseau ou modifié en jeu.

## 2. Exigences couvertes

1. Choix de JF du 2026-12-05 : aménagement par classe, en plus de la règle par genre.
2. Édition dans l'éditeur Godot, avec un rendu identique au jeu.
3. Réglables : meubles et objets, sols et cloisons, lumières, images dessinées.
4. Affichage seulement : le noyau et le serveur ignorent l'aménagement.

## 3. Comportement

### 3.1 Fichier d'aménagement

Un fichier par classe : une scène Godot `client/interieurs/<classe>.tscn`, où `<classe>` est l'identifiant de la fiche (`polo`). Sa structure :

- **Racine `Amenagement`** (script `client/deck/interior.gd`) : `vessel_class` (identifiant de la fiche), `designation` (clé de libellé de la classe, celle que porte `aboard.vessel_class`, par exemple `vessel_class.polo`), `plan` (copie du plan, utilisée seulement dans l'éditeur pour dessiner le pont).
- **Un nœud `Piece` par pièce**, nommé d'après l'identifiant de la pièce (`cabin_1`), avec ses réglages facultatifs :
  - `floor`, `wall` : nom d'un matériau de `bord.json` (`materials`) ; vide = celui du genre ;
  - `light` : teinte de l'éclairage automatique ; vide = celle du genre ;
  - `furnished` : si vrai, le mobilier du genre n'est pas posé et seuls les meubles enfants comptent, même s'il n'y en a aucun (pièce vide voulue) ; si faux, le genre fournit le mobilier comme aujourd'hui.
- **Enfants d'une `Piece`** :
  - **`Meuble`** (script `client/deck/interior_prop.gd`) : `kind` (un dessin du client : `berth`, `table`, `console`…), `size` en mètres, `quarter_turns` (0 à 3), `solid`, `console`, `variant`, et `image` (facultative ; voir 3.4). Sa position dans l'éditeur est celle de son centre dans la pièce ;
  - **`PointLight2D`** : une lumière, avec sa couleur, son énergie et sa portée, réglées dans l'inspecteur de Godot. Dès qu'une pièce a au moins une lumière enfant, l'éclairage automatique de cette pièce n'est pas posé.

Le mètre vaut 96 pixels dans la scène, comme dans la vue du bord.

### 3.2 Dans l'éditeur

- À l'ouverture de la scène, le pont est dessiné par le même code que la vue du bord, d'après la copie du plan ; les meubles, les images et les lumières s'y voient comme en jeu.
- **Créer l'aménagement d'une classe** : nouvelle scène avec une racine `Amenagement`, saisir `vessel_class`, puis le bouton **Recharger le plan**.
- **Recharger le plan** (bouton de l'inspecteur) lance `cargo run -q -p world --bin plans -- <racine du dépôt>`, prend le plan de la classe, remplit `plan` et `designation`, et crée un nœud `Piece` pour chaque pièce qui n'en a pas. Il ne supprime ni ne déplace rien. En cas de refus du chargeur, le motif s'affiche et rien ne change.
- **Avertissements** (triangle jaune de Godot sur le nœud) : pièce absente du plan ; meuble qui déborde de sa pièce ; meuble qui bloque une porte ; `kind` inconnu sans image ; matériau inconnu ; `designation` vide.
- L'éditeur ne modifie jamais le plan ni la fiche de classe.

### 3.3 En jeu

- Au démarrage, le client recense les scènes de `client/interieurs/` d'après leur `designation`.
- À la réception d'un `aboard`, si une scène porte sa `vessel_class`, chaque pièce du plan reçu prend les réglages de son nœud `Piece`. Une pièce sans nœud, ou un réglage vide, garde ce que donne son genre. Une classe sans scène est dessinée comme aujourd'hui.
- Le plan dessiné est toujours celui du message `aboard`, jamais la copie de la scène.
- Un meuble solide bloque la marche du personnage et de l'équipage, comme le mobilier du genre ; sa place au sol est son rectangle après rotation.
- Un meuble qui déborde de sa pièce ou bloque une porte n'est pas posé. Un nœud `Piece` absent du plan reçu est ignoré. Le client signale chaque cas une fois dans sa sortie d'erreur.
- La console est le premier meuble marqué `console` d'une pièce dont le genre a une console ; s'il n'y en a aucun, c'est celle du genre.

### 3.4 Images

- Un meuble qui a une `image` (PNG de `client/interieurs/images/`) est dessiné par cette image, étirée à sa taille et tournée avec lui, à la place du dessin de son `kind`. `kind` reste utile pour sa console et pour les avertissements.
- Une image `nom_n.png` à côté de `nom.png` lui sert de carte des reliefs, pour que les lumières accrochent ses détails, comme pour les sols.
- Chaque image a une ligne dans `client/interieurs/images/LICENCES.md` : fichier, auteur, licence, adresse d'origine. Sont acceptées une image faite par JF ou une licence libre compatible (CC0 ou CC-BY), comme pour les sons.

## 4. Invariants

- **AC-I1.** Ni le noyau ni le serveur ne lisent `client/interieurs/` ; aucun fait n'en découle.
- **AC-I2.** Une classe sans scène, ou une pièce sans nœud, est dessinée exactement comme avant ce composant.
- **AC-I3.** L'éditeur et la vue du bord dessinent avec le même code : ce qui est vu dans l'éditeur est ce qui est vu en jeu, au personnage et à l'équipage près.
- **AC-I4.** Les scripts ne nomment aucune classe, aucune pièce ni aucun genre (BV-I3) ; ces noms ne figurent que dans les scènes d'aménagement.
- **AC-I5.** L'éditeur ne juge pas le plan : seul le chargeur l'accepte ou le refuse (OP-I1).

## 5. Critères d'acceptation

Tests du client (`client/tests/run_tests.gd`), sur des scènes d'essai écrites par les tests :

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| AC-T01 | 3.1, 3.3 | Un meuble de la scène est posé dans sa pièce à sa place, à sa taille et tourné d'un quart de tour ; solide, il bloque la marche. | exemple |
| AC-T02 | 3.1 | Une pièce `furnished` sans meuble reste vide ; une pièce non `furnished` garde le mobilier de son genre, plus ses meubles. | exemple |
| AC-T03 | AC-I2 | Pour une classe sans scène, et pour une pièce sans nœud, le mobilier, les sols et les lumières sont ceux d'avant ce composant. | propriété |
| AC-T04 | 3.1 | Une pièce avec une lumière enfant reçoit cette lumière et aucune lumière automatique. | exemple |
| AC-T05 | 3.1 | `floor` et `wall` d'une pièce remplacent les matériaux de son genre. | exemple |
| AC-T06 | 3.4 | Un meuble avec une image est dessiné par cette image, à sa taille, et sa carte des reliefs est chargée si elle existe. | exemple |
| AC-T07 | 3.3 | Un meuble qui déborde ou bloque une porte et une `Piece` absente du plan ne sont pas posés, et chacun est signalé une fois. | négatif |
| AC-T08 | 3.2 | Recharger le plan depuis une sortie de `plans` donnée crée les nœuds manquants, garde les nœuds existants et leurs meubles, et remplit `designation`. | exemple |
| AC-T09 | 3.3 | Le client choisit la scène d'après `aboard.vessel_class`, quel que soit le nom du fichier. | exemple |
| AC-T10 | 3.2 | Chaque avertissement de 3.2 apparaît sur une scène qui le provoque, et aucun sur une scène correcte. | exemple |
| AC-T11 | AC-I4 | BV-T09 couvre aussi les scripts de ce composant. | propriété |
| AC-T12 | 3.4 | Chaque PNG de `client/interieurs/images/` a sa ligne dans `LICENCES.md`. | propriété |

## 6. Cas limites

- Une pièce renommée dans le plan : son ancien nœud reçoit l'avertissement « pièce absente du plan », et JF déplace ses meubles vers le nouveau nœud ; rien n'est déplacé automatiquement.
- Une pièce agrandie ou réduite : les meubles gardent leur position mesurée depuis le coin avant-bâbord de la pièce ; ceux qui débordent reçoivent l'avertissement.
- Deux scènes avec la même `designation` : la première dans l'ordre des noms de fichier est retenue, l'autre est signalée.
- `cargo` absent ou en échec au rechargement : le message d'erreur s'affiche, la copie du plan reste celle d'avant.

## 7. Choix techniques (tranchés par Claude, signalés)

- Préfixe AC (aménagement des classes).
- L'aménagement est une scène `.tscn`, au format texte : Godot l'édite sans greffon d'écriture, et git en montre les différences. C'est un réglage d'affichage comme `bord.json`, pas une donnée du monde ; le format des catalogues n'est donc pas engagé.
- Rotation par quarts de tour : la place au sol reste un rectangle aligné, ce que la grille de marche sait déjà traiter.
- Le plan de l'éditeur vient de l'exécutable `plans`, qui donne déjà le plan sous la forme du message `aboard` : le chargeur reste le seul juge et aucune conversion n'est réécrite. Sa copie dans la scène permet d'ouvrir la scène sans compiler.
- `designation` est lue dans la fiche dont l'`id` vaut `vessel_class`, par parcours de `data/catalogue/vaisseaux/`, sans supposer de nom de fichier.
- Position des meubles relative au coin de leur pièce, pour qu'un déplacement de la pièce dans le plan les emporte avec elle.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant d'affichage, sans valeur du monde.
