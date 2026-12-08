# Composant : le plan et l'aménagement de chaque classe, édités dans Godot

- Statut : validée par JF (2026-12-05) ; choix de JF du même jour : aménagement par classe, édité dans l'éditeur Godot, affichage seulement ; meubles, sols et cloisons, lumières et images réglables ; plan (pièces, portes) modifiable dans le même éditeur et jugé par le chargeur ; rotation par quarts de tour ; dessins actuels du client d'abord, images de JF ensuite
- Date : 2026-12-05
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Décisions servies : `docs/decisions/2026-12-02-prototype-visuel-godot.md` (PG1, PG2) ; `docs/decisions/2026-11-29-vue-de-dessus.md` (VD2, 2D en couches)
- Suppose : `specs/noyau/bord-du-vaisseau.md` (3.4, vue du bord) ; `specs/noyau/outil-plans.md` (exécutable `plans`)
- Modifie : `specs/noyau/bord-du-vaisseau.md`, 3.4 : le mobilier et l'apparence d'une pièce viennent d'abord de l'aménagement de sa classe, puis de son genre dans `client/data/bord.json` ; `specs/noyau/outil-plans.md`, 3 : `essayer` accepte aussi un fichier `.json` au format du champ `plan` de la fiche (voir 3.5)
- Source des règles : aucune ; réglage d'affichage, non valeur du monde

## 1. Objet

Aujourd'hui, toutes les cabines de tous les vaisseaux ont le même mobilier : une seule règle par genre de pièce, dans `client/data/bord.json`. Ce composant permet à JF de dessiner l'intérieur de **chaque classe** dans l'éditeur Godot, à la souris, et de retrouver ce dessin tel quel en jeu. Dans le même éditeur, il déplace et redimensionne les pièces et les portes ; le plan modifié est jugé par le chargeur du moteur, puis écrit dans la fiche de la classe s'il est accepté.

Exemple : JF ouvre `client/interieurs/polo.tscn` dans Godot. Le pont du Polo y apparaît comme en jeu : coque, sols, cloisons, portes et lumières. Il glisse un meuble dans le nœud `cabin_1`, le règle en couchette, le tourne d'un quart de tour, ajoute une lampe orange au-dessus, passe le sol du carré en `bridge`, puis enregistre. À la prochaine connexion à bord d'un Polo, la cabine 1 est ainsi meublée ; les pièces qu'il n'a pas touchées gardent le mobilier de leur genre.

Second exemple : JF élargit la soute d'un mètre en tirant sa poignée droite, déplace la porte qui la relie au couloir, puis clique sur **Écrire le plan**. Le chargeur accepte : la fiche `data/catalogue/vaisseaux/polo.json` porte le nouveau plan, et les meubles de la soute ont suivi la pièce. S'il refuse (par exemple une porte qui ne touche pas deux pièces), le motif s'affiche et la fiche ne change pas.

Hors périmètre :
- les dimensions de la coque (`dimensions_m` de la fiche) et tout autre champ de la fiche que `plan` ;
- des meubles qui existent dans le monde (cassables, déplaçables, utilisables par une règle) ;
- un aménagement propre à un vaisseau ou modifié en jeu.

## 2. Exigences couvertes

1. Choix de JF du 2026-12-05 : aménagement par classe, en plus de la règle par genre.
2. Édition dans l'éditeur Godot, avec un rendu identique au jeu.
3. Réglables : meubles et objets, sols et cloisons, lumières, images dessinées.
4. Affichage seulement : le noyau et le serveur ignorent l'aménagement.
5. Plan modifiable à la souris dans le même éditeur : pièces et portes déplacées, redimensionnées, ajoutées ou supprimées ; la fiche n'est écrite qu'après acceptation par le chargeur.

## 3. Comportement

### 3.1 Fichier d'aménagement

Un fichier par classe : une scène Godot `client/interieurs/<classe>.tscn`, où `<classe>` est l'identifiant de la fiche (`polo`). Sa structure :

- **Racine `Amenagement`** (script `client/deck/interior.gd`) : `vessel_class` (identifiant de la fiche), `designation` (clé de libellé de la classe, celle que porte `aboard.vessel_class`, par exemple `vessel_class.polo`), `hull` (longueur et largeur de la coque, en mètres, recopiées de la fiche pour dessiner le pont).
- **Un nœud `Piece` par pièce** (script `client/deck/interior_piece.gd`), nommé d'après l'identifiant de la pièce (`cabin_1`). Il porte la part du plan qui la concerne : `genre`, `categorie` (vide si aucune) et son rectangle, que l'éditeur montre avec des poignées de déplacement et de redimensionnement. Il porte aussi ses réglages d'apparence facultatifs :
  - `floor`, `wall` : nom d'un matériau de `bord.json` (`materials`) ; vide = celui du genre ;
  - `light` : teinte de l'éclairage automatique ; vide = celle du genre ;
  - `furnished` : si vrai, le mobilier du genre n'est pas posé et seuls les meubles enfants comptent, même s'il n'y en a aucun (pièce vide voulue) ; si faux, le genre fournit le mobilier comme aujourd'hui.
- **Enfants d'une `Piece`** :
  - **`Meuble`** (script `client/deck/interior_prop.gd`) : `kind` (un dessin du client : `berth`, `table`, `console`…), `size` en mètres, `quarter_turns` (0 à 3), `solid`, `console`, `variant`, et `image` (facultative ; voir 3.4). Un meuble utilisable porte en outre, comme précisé le 2026-12-06 (affichage seul) par `bord-du-vaisseau.md` 3.4 et 3.5, un `interaction_id` (clé de libellé `client.interaction.<id>`) et le `screen` que E ouvre (`pilot`, `cargo`, `mfd`) ; un `mfd` nomme sa `page`, et `action: "sit"` fait du meuble une place plutôt qu'un écran. Sa position dans l'éditeur est celle de son centre dans la pièce ;
  - **`PointLight2D`** : une lumière, avec sa couleur, son énergie et sa portée, réglées dans l'inspecteur de Godot. Dès qu'une pièce a au moins une lumière enfant, l'éclairage automatique de cette pièce n'est pas posé.

- **Un nœud `Porte` par porte** (script `client/deck/interior_door.gd`), enfant de la racine : son rectangle, avec poignées, et soit `between` (les identifiants des deux pièces qu'elle relie), soit `exterior` (l'identifiant de la pièce qui donne sur l'extérieur).

Le mètre vaut 96 pixels dans la scène, comme dans la vue du bord. Les rectangles des pièces et des portes s'alignent au mètre, comme dans la fiche (entiers) : l'éditeur arrondit au mètre le plus proche à chaque déplacement.

### 3.2 Dans l'éditeur

- À l'ouverture de la scène, le pont est dessiné par le même code que la vue du bord, d'après le plan que forment les nœuds `Piece` et `Porte` ; les meubles, les images et les lumières s'y voient comme en jeu. Tout déplacement redessine le pont.
- **Créer l'aménagement d'une classe** : nouvelle scène avec une racine `Amenagement`, saisir `vessel_class`, puis le bouton **Recharger le plan**.
- **Recharger le plan** (bouton de l'inspecteur) lance `cargo run -q -p world --bin plans -- <racine du dépôt>` et prend le plan de la classe tel que le chargeur le construit. Il remplit `designation` et `hull` ; il donne à chaque `Piece` existante le genre, la catégorie et le rectangle de la fiche, et crée celles qui manquent ; il remplace tous les nœuds `Porte`. Une `Piece` absente de la fiche n'est pas supprimée (ses meubles sont gardés) et reçoit un avertissement. Les modifications du plan non écrites sont donc perdues : c'est le retour à la fiche. En cas de refus du chargeur, le motif s'affiche et rien ne change.
- **Modifier le plan** : déplacer ou redimensionner une pièce ou une porte à la souris ; ajouter une pièce en dupliquant un nœud `Piece`, puis en le renommant et en réglant son genre ; supprimer une pièce ou une porte en supprimant son nœud. Les meubles et les lumières d'une pièce sont ses enfants : ils suivent ses déplacements. Godot annule ces gestes comme les autres (Ctrl+Z).
- **Vérifier le plan** (bouton) : voir 3.5, sans `--ecrire`. Le plan construit ou le motif du refus s'affiche ; aucun fichier du dépôt ne change.
- **Écrire le plan** (bouton) : voir 3.5, avec `--ecrire`. Si le chargeur accepte, la fiche porte le nouveau plan, puis le plan est rechargé ; s'il refuse, le motif s'affiche, la fiche ne change pas et la scène garde les modifications pour être corrigée.
- **Avertissements** (triangle jaune de Godot sur le nœud) : pièce absente de la fiche ; meuble qui déborde de sa pièce ; meuble qui bloque une porte ; `kind` inconnu sans image ; matériau inconnu ; `designation` vide ; porte qui nomme une pièce absente de la scène. Ce sont des aides à l'édition : seul le chargeur juge le plan (AC-I5).
- La fiche de classe n'est écrite que par **Écrire le plan**, et seulement son champ `plan`.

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

### 3.5 Jugement du plan par le chargeur

1. L'éditeur écrit le plan de la scène dans un fichier JSON temporaire, au format du champ `plan` de la fiche : `pieces` (`id` = nom du nœud, `genre`, `categorie` si non vide, `rect` en mètres entiers), `portes` (`entre`, `rect`) et `portes_exterieures` (`piece`, `rect`), dans l'ordre des nœuds de la scène.
2. Il lance `python3 tools/plan.py essayer <vessel_class> <fichier.json>`, suivi de `--ecrire` pour **Écrire le plan**.
3. `tools/plan.py essayer` reconnaît un fichier `.json` et le prend tel quel comme plan, au lieu de lire une grille ASCII ; le reste de la commande est inchangé : copie du catalogue, jugement par l'exécutable `plans`, écriture du seul champ `plan` de la fiche si le chargeur accepte (OP-I1, OP-I3).
4. La sortie de la commande (plan construit, ou code et champ du refus) est affichée dans l'éditeur, en entier. Un échec du lancement (`python3` ou `cargo` absent) s'affiche de même, sans rien changer.

L'ordre des pièces dans la scène est donc celui de la fiche : un nœud remonté ou descendu dans l'arbre change l'ordre des pièces écrit.

## 4. Invariants

- **AC-I1.** Ni le noyau ni le serveur ne lisent `client/interieurs/` ; aucun fait n'en découle.
- **AC-I2.** Une classe sans scène, ou une pièce sans nœud, est dessinée exactement comme avant ce composant.
- **AC-I3.** L'éditeur et la vue du bord dessinent avec le même code : ce qui est vu dans l'éditeur est ce qui est vu en jeu, au personnage et à l'équipage près.
- **AC-I4.** Les scripts ne nomment aucune classe, aucune pièce ni aucun genre (BV-I3) ; ces noms ne figurent que dans les scènes d'aménagement.
- **AC-I5.** L'éditeur ne juge pas le plan : seul le chargeur l'accepte ou le refuse (OP-I1). La fiche n'est écrite que par `tools/plan.py essayer --ecrire`, donc jamais avec un plan refusé.
- **AC-I6.** Recharger le plan d'une scène, puis l'écrire sans rien modifier, laisse la fiche identique octet pour octet.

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
| AC-T13 | 3.5 | Une scène d'essai (pièce avec catégorie, porte intérieure, porte extérieure, rectangle déplacé d'une fraction de mètre) s'écrit dans le JSON attendu, en mètres entiers. | exemple |
| AC-T14 | 3.2 | Recharger le plan remet le rectangle de la fiche sur une pièce déplacée, remplace les portes et garde les meubles. | exemple |
| AC-T15 | 3.5 | `essayer` d'un fichier `.json` rend le même plan construit que la grille ASCII équivalente ; avec `--ecrire` sur un plan refusé, la fiche reste intacte. | négatif, avec moteur |
| AC-T16 | AC-I6 | Pour chaque classe, le JSON écrit depuis la scène rechargée, passé à `with_plan`, redonne la fiche à l'identique. | propriété, avec moteur |

## 6. Cas limites

- Une pièce renommée dans le plan : son ancien nœud reçoit l'avertissement « pièce absente du plan », et JF déplace ses meubles vers le nouveau nœud ; rien n'est déplacé automatiquement.
- Une pièce agrandie ou réduite : les meubles gardent leur position mesurée depuis le coin avant-bâbord de la pièce ; ceux qui débordent reçoivent l'avertissement.
- Deux scènes avec la même `designation` : la première dans l'ordre des noms de fichier est retenue, l'autre est signalée.
- `cargo` absent ou en échec au rechargement : le message d'erreur s'affiche, la scène reste celle d'avant.
- Une pièce renommée dans la scène, puis écrite : la fiche porte le nouveau nom ; les portes qui nommaient l'ancien doivent être corrigées à la main, sinon le chargeur refuse.
- Une scène rechargée alors que la fiche a changé ailleurs (par `tools/plan.py` en ASCII) : la fiche l'emporte, c'est le sens de **Recharger**.
- Plus de 26 pièces : sans effet ici ; la limite ne concerne que le format ASCII.

## 7. Choix techniques (tranchés par Claude, signalés)

- Préfixe AC (aménagement des classes).
- L'aménagement est une scène `.tscn`, au format texte : Godot l'édite sans greffon d'écriture, et git en montre les différences. C'est un réglage d'affichage comme `bord.json`, pas une donnée du monde ; le format des catalogues n'est donc pas engagé.
- Rotation par quarts de tour : la place au sol reste un rectangle aligné, ce que la grille de marche sait déjà traiter.
- Le plan de l'éditeur vient de l'exécutable `plans`, qui donne déjà le plan sous la forme du message `aboard` : le chargeur reste le seul juge et aucune conversion n'est réécrite. Les nœuds de la scène en gardent la copie : la scène s'ouvre sans compiler.
- Le plan modifié passe par `tools/plan.py essayer` plutôt que par un code propre à Godot : un seul chemin d'écriture de la fiche, déjà testé (OP-T05), et le même jugement que pour le format ASCII.
- Pièces et portes portées par des nœuds à poignées plutôt que par une liste dans l'inspecteur : la souris suffit, et les meubles enfants suivent leur pièce sans calcul.
- Arrondi au mètre : la fiche n'admet que des entiers ; arrondir dans l'éditeur évite qu'un plan vu ne soit pas celui écrit.
- `designation` est lue dans la fiche dont l'`id` vaut `vessel_class`, par parcours de `data/catalogue/vaisseaux/`, sans supposer de nom de fichier.
- Position des meubles relative au coin de leur pièce, pour qu'un déplacement de la pièce dans le plan les emporte avec elle.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant d'affichage, sans valeur du monde.
