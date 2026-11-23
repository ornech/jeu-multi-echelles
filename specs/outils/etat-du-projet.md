# Composant d'outillage : état du projet (`docs/etat.html`)

- Statut : abandonnée par décision de JF le 2026-11-22 (`docs/decisions/2026-11-22-methode-juste-a-temps.md`), document historique conservé inchangé ; ancien statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation) ; Vue d'ensemble (ET-R14 à ET-R22), ET-T39 à ET-T70, Q14 à Q27 et plan de code (section 12) validés par JF le 2026-11-21
- Date : 2026-11-21
- Porte visée : aucune (outil de pilotage, hors noyau ; voir Q1)

## 1. Objet

Une page HTML autonome, `docs/etat.html`, générée par `python3 tools/etat.py`, montre à JF où en est le projet sans passer par un agent : phase en cours, portes franchies, étapes, compteurs, décisions, questions ouvertes. La page s'ouvre hors ligne (double-clic ou `xdg-open`) ; elle ne contient aucune ressource externe et un seul élément `<script>` intégré, sans attribut `src`, dont le texte est constant (identique quelles que soient les entrées) et qui ne contient aucune donnée lue dans un fichier : les données sont portées par le HTML (attributs échappés). Tout le contenu est présent dans le HTML ; le script ne fait que filtrer et déplier, et la page reste entièrement lisible avec JavaScript désactivé. Le script n'utilise que la bibliothèque standard de Python, comme `tools/check_docs.py`, et ne maintient aucune donnée propre, à l'exception de la section décrite en 3.3.

## 2. Exigences couvertes

Cet outil ne couvre aucune exigence A ou B de `docs/architecture.md`. Ses propres exigences sont numérotées `ET-R1` à `ET-R22` ; elles précisent le principe de `CLAUDE.md` « Vérification » et la feuille de route (`docs/feuille-de-route.md`).

| Exigence | Énoncé | Source de données |
| --- | --- | --- |
| ET-R1 | Bandeau des phases 0 à 6 : phase en cours, portes franchies ; un clic (ou Entrée/Espace) sur une phase affiche ses livrables et les critères de sa porte. | `docs/feuille-de-route.md`, en-tête et sections « Phase N » |
| ET-R2 | Étapes de la phase en cours, avec l'état de chacune : acceptée, validée avec réserves, proposée, brouillon, à écrire, à faire. | section courante de la feuille de route (3.3) ; statuts des fichiers cités |
| ET-R3 | Compteurs : décisions par statut ; spécifications par statut ; cas d'usage validés ou retenus ; sources par statut (a-verifier, consultee, verifiee). | `docs/decisions/README.md` ; lignes « Statut » de `specs/**/*.md` ; `docs/sources.bib` |
| ET-R4 | Tableau des décisions, filtrable par statut. | `docs/decisions/README.md` |
| ET-R5 | Questions ouvertes et réserves à la validation, avec ce qu'elles bloquent. Une question est reconnue et classée ouverte ou fermée selon les règles de 3.4. | sections « Questions ouvertes » et « Réserves à la validation » de `specs/**/*.md` |
| ET-R6 | Chaque état est dit en toutes lettres, jamais par la seule couleur. | — |
| ET-R7 | Navigation complète au clavier ; aucune action réservée à la souris ; commandes natives focalisables (`button`, `select`, `summary`, `a href`). | — |
| ET-R8 | Aucune donnée nouvelle à maintenir, sauf la section de 3.3. | — |
| ET-R9 | Même entrées, même sortie, octet pour octet ; aucune date de génération (la date affichée est « Mise à jour » de la feuille de route). | — |
| ET-R10 | Tout texte lu dans un fichier est échappé avant d'entrer dans le HTML. | — |
| ET-R11 | Statut inconnu, fichier absent ou format illisible : message d'erreur précis (fichier, ligne, cause), code de sortie non nul, aucune page écrite ni modifiée. | — |
| ET-R12 | Page autonome : un seul élément `<script>` intégré, sans attribut `src`, au texte constant, sans donnée lue ; aucun attribut `on…=` ; aucune URL ni ressource externe (pas de CDN, pas de police distante). Page entièrement lisible avec JavaScript désactivé : le script ne fait que filtrer et déplier. | — |
| ET-R13 | Hook Git local de régénération : `.githooks/post-commit`, versionné, activé par la commande explicite `git config core.hooksPath .githooks`, qui lance `python3 tools/etat.py` (Git n'offre pas de hook après un push). Le hook ne bloque jamais un commit : il sort toujours avec le code 0, même si l'outil échoue ; une erreur de l'outil va sur la sortie d'erreur ; le hook ne contient que l'appel, aucune logique. | — |
| ET-R14 | Structure de la page : en-tête (titre, date de mise à jour), puis une section « Vue d'ensemble » (`id="vue-ensemble"`), puis une section « Détail » (`id="detail"`) qui reprend sans aucun changement de contenu la page actuelle (encadré de la phase et de l'étape en cours, bandeau, tableau « De la décision au code », compteurs, détail des phases, décisions, questions et réserves, sources). | `docs/feuille-de-route.md` ; fichiers lus par ailleurs |
| ET-R15 | Bandeau des phases de la Vue d'ensemble : une case par phase, de 0 à 6 ; l'état de chaque case est écrit en toutes lettres (franchie, en cours, à venir, à définir, non franchie) ; la phase en cours est repérée par son libellé et par une forme (contour épais), non par la couleur seule ; chaque case est un lien vers le `<details id="phase-N">` du Détail. | `docs/feuille-de-route.md`, en-tête et sections « Phase N » |
| ET-R16 | Progression de la phase en cours : une barre segmentée, un segment par ligne du tableau « De la décision au code », dans l'ordre de la colonne « Ordre », colorée et dessinée selon l'état de l'étape (3.5) ; sous la barre, une phrase de synthèse chiffrée (étapes spécifiées, dont avec réserves ; en brouillon ; à venir). Aucun pourcentage n'est affiché, et la page le dit pour la porte de la phase en cours : ses critères ne se vérifient qu'après l'écriture du code. | section courante de la feuille de route (3.3) ; statuts des fichiers cités |
| ET-R17 | Graphe des dépendances : un nœud par étape du tableau ; un arc plein A → B quand le fichier de B cite le chemin du fichier de A ; un arc en pointillés pour l'ordre prévu d'une étape sans fichier ; colonnes calculées sur les arcs, de façon déterministe (3.5). Un couple de citations réciproques donne un seul arc (règle en 3.5, Q15). La page dit que les arcs sont des citations entre fichiers, non des dépendances prouvées. | section courante de la feuille de route (3.3) ; texte des fichiers cités |
| ET-R18 | Interaction du graphe : un clic, ou Entrée, sur un nœud met en évidence ses arcs et affiche son détail (état, fichier, réserves ouvertes) ; sans JavaScript, le détail de chaque nœud reste lisible dans une liste placée sous le graphe, et les nœuds restent des liens vers ces détails. | statuts et réserves des fichiers cités |
| ET-R19 | Rythme : nombre de commits par jour, lu dans l'historique Git du dépôt par un sous-processus en lecture seule. Git est optionnel : Git absent, racine qui n'est pas la racine d'un dépôt, dépôt sans historique ou commande en échec : la section est omise et remplacée par une phrase, sans erreur ni code de sortie non nul. La sortie ne dépend que de l'état du dépôt (fichiers et historique), ni de l'heure ni du fuseau de la machine. La page dit que la courbe n'a de sens qu'après plusieurs semaines, la feuille de route interdisant les dates tant que la vélocité n'est pas mesurée. | historique Git (3.1) |
| ET-R20 | Schémas de la Vue d'ensemble : SVG statique, produit par Python et inséré dans le HTML ; le seul `<script>` reste constant et sans donnée (la mise en évidence ne lit que des attributs) ; tout texte lu dans un fichier, noms de fichiers compris, est échappé ; les identifiants SVG sont uniques sur la page et construits sans texte lu (numéros seulement) ; chaque schéma porte un `<title>` et un `<desc>` ; un état n'est jamais porté par la couleur seule (tirets pour « brouillon » et « à écrire », libellé en toutes lettres) ; aucun rouge ; contraste lisible (Q23). | — |
| ET-R21 | Navigation de la Vue d'ensemble : une ancre vers chaque bloc (bandeau, progression, dépendances, rythme, Détail) dans le menu d'ancres ; toutes les commandes sont des éléments natifs focalisables (`a href`, `button`, `summary`) ; navigation complète au clavier. | — |
| ET-R22 | Date d'ajout du fichier de l'étape à son chemin actuel : le détail de chaque étape dont la colonne « Fichier » est renseignée (liste sous le graphe, ET-R18) affiche, avec le libellé « Ajouté à ce chemin le <date> », la date du commit où son chemin actuel est apparu (un fichier renommé ou déplacé affiche la date du renommage, sans suivre l'historique sous l'ancien nom), lue dans l'historique Git par un sous-processus en lecture seule (liste d'arguments, sans interpréteur de commandes), au plus un appel par étape ayant un fichier. Même règle que ET-R19 : Git absent, racine qui n'est pas la racine d'un dépôt, fichier sans historique (non suivi, non commité), commande en échec : la ligne est omise, sans erreur ni code de sortie non nul. Date de l'auteur ; la sortie ne dépend que de l'état du dépôt. Pas d'axe temps ni de second schéma. Fichier renommé : Q27 (fermée, `--no-renames`, sans `--follow`). | historique Git (3.1) |

ET-R14 à ET-R22, ET-I9, ET-I10, §3.5, ET-T39 à ET-T70, Q14 à Q27 et le plan de code (section 12) ont été **validés par JF le 2026-11-21** (Vue d'ensemble) ; ils ne sont pas encore codés.

Le filtre de ET-R4 et le dépliage de ET-R1 sont des améliorations par JavaScript : sans lui, toutes les décisions et tous les contenus de phase restent visibles. Le comportement du script n'est pas testé automatiquement (ET-T23, réserve en section 10).

## 3. Entrées et sorties

### 3.1 Tableau

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | index des décisions | tableau Fichier / Sujet / Statut de `docs/decisions/README.md` |
| entrée | spécifications | ligne `- Statut : …` (3e ligne) de chaque fichier `specs/**/*.md` existant, hors `_gabarit-*.md` ; sections « Questions ouvertes » et « Réserves à la validation » |
| entrée | bibliographie | champ `status` de chaque entrée de `docs/sources.bib` |
| entrée | feuille de route | date « Mise à jour », phase en cours, sections « Phase N » (objectif, livrables, porte), section courante (3.3) |
| entrée (optionnelle) | historique Git | date de l'auteur de chaque commit de `HEAD` (3.5, Q20) ; absent ou inutilisable : voir ET-R19 |
| entrée (optionnelle) | ajout d'un fichier | date de l'auteur du commit où le chemin actuel du fichier d'une étape est apparu (3.5, ET-R22, Q27) ; absente ou inutilisable : ligne omise |
| sortie | page | `docs/etat.html`, UTF-8, un seul fichier, ignoré par git (Q2) |
| sortie | diagnostic | messages sur l'erreur standard ; code de sortie 0 ou non nul |

### 3.2 Correspondance des statuts

Le script classe chaque statut brut dans une famille fermée. Tout statut hors table est une erreur (ET-R11).

| Objet | Texte brut (début de ligne) | Famille affichée |
| --- | --- | --- |
| décision | `acceptée`, `acceptée, provisoire`, `acceptée, modifiée par …`, `proposée`, `remplacée par …`, `abandonnée` | une famille par forme ; la cible de « modifiée par » et « remplacée par » doit être un fichier de l'index |
| spécification | `brouillon, à valider par JF` | brouillon |
| spécification | `validé par JF le AAAA-MM-JJ, avec réserves …` | validée avec réserves |
| spécification | `validé par JF …` (sans « avec réserves ») | validée |
| cas d'usage | `retenu comme cas de conception …` | retenu |
| source | `a-verifier`, `consultee`, `verifiee` | idem |

Les autres statuts de spécification (par exemple « proposée » ou « rejetée ») n'existent pas encore dans le dépôt : voir Q7.

### 3.3 Section courante de la feuille de route (seule donnée nouvelle)

L'étape en cours et la liste « de la décision au code » ne se déduisent pas des statuts. Proposition (à valider par JF, Q3) : une section de `docs/feuille-de-route.md`, mise à jour à la main à chaque jalon, au format suivant.

```markdown
## Étape en cours

- Phase : 1
- Étape : rédiger les spécifications du noyau (hasard, journal, ticks, conservation)

### De la décision au code

| Ordre | Étape | Fichier | État |
| --- | --- | --- | --- |
| 1 | Langage du noyau | docs/decisions/2026-11-21-langage-du-noyau.md | |
| 2 | Structure du dépôt | specs/noyau/structure-du-depot.md | |
| 3 | Banc d'essai de charge | - | à faire |
```

Règles de lecture :

- la colonne « État » est vide quand « Fichier » désigne un fichier existant : l'état est alors déduit de son statut (3.2) ; cela évite de saisir deux fois la même information ;
- quand « Fichier » vaut `-`, « État » vaut `à écrire` (spécification à écrire) ou `à faire` (travail sans fichier) ; une autre valeur est une erreur ;
- quand « Fichier » est renseigné, une valeur non vide en « État » est une erreur (double saisie) ;
- « Phase » doit être un entier de 0 à 6 et coïncider avec la phase de l'en-tête (« Phase en cours : **1. …** ») ; sinon erreur.

### 3.4 Reconnaissance des questions ouvertes et fermées

Règle unique, retenue par JF le 2026-11-21 (Q12, Q13), sans modification des fichiers existants :

- une question est une ligne de liste commençant par `- **Q<n>`, suivie d'un espace, de `**` ou de ` —` ;
- elle est fermée si ses 150 premiers caractères contiennent « fermée par » (majuscule initiale admise : comparaison insensible à la casse) ou « validée par JF » ; sinon elle est ouverte ; « (ouverte, réserve) » et l'absence de marqueur donnent donc le même classement : ouverte ;
- une ligne de liste de la section qui ne correspond à aucune des formes ci-dessous n'est pas une question ; une section qui contient des lignes de liste dont aucune ne correspond est une erreur de format (ET-R11).

Formes reconnues, vérifiées sur les fichiers lus au 2026-11-21 :

| Forme | Fichiers | Ligne de question | Marqueur de fermeture |
| --- | --- | --- | --- |
| A, noyau | `specs/noyau/*.md`, section « Questions ouvertes » | `- **Q6** (ouverte, réserve) …` ; `- **Q1** … : fermée par décision de JF …` ; `- **Q1** (validée par JF le 2026-11-21, en bloc) …` ; `- **Q12** Fermée par D1 …` | « fermée par décision », « validée par JF », « Fermée par D1 » |
| B, cas d'usage | `specs/cas-usage/C*.md`, section « Questions ouvertes » (numéro de section variable : 12 dans C1 et C6) | `- **Q1 — titre.** texte` ou `- **Q2 — fermée par \`fichier\`.** texte` | « fermée par `fichier` », dans le gras |

Limites connues de la règle (réserves, section 10) :

- une question fermée qui garde un reste ouvert (par exemple Q3 de `specs/noyau/hasard-a-compteur.md` : « Restent ouverts : … ») est classée fermée ; son reste n'est visible que dans les réserves à la validation de sa spécification (ET-R5) ;
- « fermée par » dans les 150 premiers caractères d'une question ouverte (par exemple « sera fermée par une décision ») la fait classer fermée à tort.

### 3.5 Vue d'ensemble

Section validée par JF le 2026-11-21 (Q14 à Q27 fermées).

**Blocs et ancres.** Dans l'ordre : `#vue-ensemble` (titre de niveau 2) contenant `#vue-phases` (bandeau), `#vue-progression` (barre), `#vue-dependances` (graphe et liste des détails), `#vue-rythme` (commits par jour) ; puis `#detail` (titre de niveau 2) contenant la page actuelle inchangée (Q14).

**Étapes.** Les étapes sont les lignes du tableau « De la décision au code » (3.3) ; leur numéro est la colonne « Ordre ». L'état d'une étape vient de la colonne « État » ou du statut du fichier (3.2, 3.3) ; il appartient à l'une des familles : acceptée, validée, retenue (regroupées sous « spécifiée »), validée avec réserves, proposée, brouillon, à écrire, à faire.

**Arcs pleins (citations).** Pour deux étapes A et B distinctes dont les colonnes « Fichier » sont renseignées, l'arc A → B existe quand le texte du fichier de B contient, comme sous-chaîne exacte et sensible à la casse, le chemin de A tel qu'il est écrit dans la colonne « Fichier ». Seuls les fichiers du tableau sont considérés. Le sens va du fichier cité vers le fichier qui cite. Cette détection est nouvelle : l'outil ne lit aujourd'hui que les cibles de « modifiée par » et « remplacée par » (3.2) ; voir Q18.

**Citations réciproques.** Quand A cite B et B cite A, un seul arc est tracé, de l'étape d'ordre le plus bas vers l'étape d'ordre le plus haut, marqué « citation réciproque » dans son `<title>` (proposition, Q15). Exemple du dépôt réel : étapes 7 et 8, un seul arc 7 → 8.

**Arcs en pointillés.** Une étape sans fichier est reliée par un arc en pointillés à l'étape qui la précède dans l'ordre du tableau (Q17). Un arc en pointillés exprime l'ordre prévu, pas une citation.

**Couches (colonnes).** Calcul déterministe, indépendant de l'ordre de lecture des fichiers (proposition, Q16) : on ne retient pour le calcul que les arcs allant d'un ordre plus bas vers un ordre plus haut (pleins après règle de la citation réciproque, et pointillés) ; ils ne peuvent former de cycle. Couche d'une étape = 0 sans arc entrant retenu, sinon 1 + la plus grande couche de ses prédécesseurs. Un arc plein vers l'arrière non réciproque (le fichier cité a un ordre plus haut que le fichier qui cite) est tracé mais ne compte pas pour les couches. À l'intérieur d'une couche, les nœuds sont placés de haut en bas par ordre croissant de la colonne « Ordre ».

**Mise en évidence.** Chaque nœud est un lien natif vers son détail ; un script constant, sans donnée, ajoute une classe aux arcs dont `data-de` ou `data-vers` désigne le nœud activé et affiche son détail (Q19).

**Rythme.** Commits par jour : `git rev-parse --show-toplevel` doit désigner la racine passée à l'outil, puis `git log --format=%ad --date=short HEAD` (date de l'auteur, dans le fuseau enregistré dans le commit, donc indépendante de la machine ; environnement `LC_ALL=C`). Le rythme se compte des jours à partir du dernier commit, sans jamais lire l'horloge. Plage, jours sans commit et présentation : Q21. Toute autre situation (Git absent, racine différente, aucun commit, code de sortie non nul, sortie illisible) omet la section (ET-R19).

**Date d'ajout du fichier de l'étape (ET-R22).** Pour chaque étape dont la colonne « Fichier » est renseignée, une seule commande, en lecture seule, liste d'arguments sans interpréteur, environnement `LC_ALL=C`, exécutée seulement si la vérification de la racine du rythme a réussi : `git -C <racine> --literal-pathspecs log --diff-filter=A --no-renames --format=%ad --date=short HEAD -- <chemin>` (`--no-renames`, sans `--follow` : Q27). La date retenue est celle du commit où le chemin actuel est apparu : un fichier renommé ou déplacé affiche la date du renommage. Si la commande renvoie plusieurs dates, la plus petite est retenue des dates renvoyées (format AAAA-MM-JJ, comparaison de chaînes), car un fichier supprimé puis rajouté en renvoie plusieurs. C'est la date de l'auteur, dans le fuseau enregistré dans le commit : la sortie ne dépend que de l'état du dépôt. Aucune commande pour une étape sans fichier. Sortie vide (fichier non suivi, ajouté mais non commité), code non nul, sortie illisible, Git absent ou racine différente : la ligne est omise, sans erreur. Affichage, dans le détail de l'étape : « Ajouté à ce chemin le AAAA-MM-JJ » ; aucun axe temps. Les sous-commandes autorisées restent `rev-parse` et `log` (ET-T57).

**Textes imposés sur la page** (comparés littéralement par les tests) :

- sous le graphe : « Les arcs sont des citations entre fichiers, pas des dépendances prouvées. » ;
- sous la barre : « La porte G1 n'a pas de pourcentage : ses critères ne se vérifient qu'après l'écriture du code. » (le nom de la porte est celui de la phase en cours ; « G1 » pour la phase 1) ;
- sous la courbe : « Cette courbe n'a de sens qu'après plusieurs semaines : la feuille de route interdit toute date tant que la vélocité n'est pas mesurée. » ;
- à la place de la section rythme : « Historique Git indisponible : le rythme n'est pas affiché. »

## 4. Invariants

- **ET-I1** : la page contient exactement un élément `<script>`, sans attribut `src`, aucun attribut `on…=`, aucune URL absolue, aucun `<link>`, `<img>`, `<iframe>` ou `<script>` à source externe.
- **ET-I2** : deux exécutions sur les mêmes fichiers produisent des octets identiques ; la sortie ne dépend ni de l'heure, ni de l'ordre de lecture du système de fichiers (tri explicite), ni de la machine.
- **ET-I3** : tout texte issu d'un fichier est échappé (`&`, `<`, `>`, `"`, `'`) avant insertion ; aucune insertion brute.
- **ET-I4** : tout état affiché porte son libellé en toutes lettres dans le texte de la page ; la couleur est redondante.
- **ET-I5** : en cas d'erreur, `docs/etat.html` n'est ni créé ni modifié (écriture seulement après construction complète en mémoire).
- **ET-I6** : la somme des compteurs par statut est égale au nombre d'objets lus (décisions, spécifications, sources) ; aucun objet n'est compté deux fois ni omis.
- **ET-I7** : l'outil ne modifie aucun fichier source (lecture seule hors `docs/etat.html`).
- **ET-I8** : le texte de l'élément `<script>` est constant : identique octet pour octet quelles que soient les entrées, et ne contient aucun texte lu dans un fichier. Les données (statut de chaque décision, état de chaque phase) sont portées par des attributs HTML échappés.
- **ET-I9** : la sortie ne dépend que de l'état du dépôt, c'est-à-dire de ses fichiers et de son historique Git ; ni de l'heure, ni du fuseau, ni de la machine, ni de l'ordre de lecture des fichiers. Une réécriture de l'historique change légitimement la section rythme.
- **ET-I10** : les schémas sont du SVG statique ; leurs identifiants sont uniques sur la page et construits sans texte lu ; chacun porte `<title>` et `<desc>` ; aucun ne contient de script ni de donnée lue autrement qu'échappée.

## 5. Critères d'acceptation

Les tests utilisent `unittest` (bibliothèque standard) et des dépôts d'exemple minimaux dans `tests/tools/exemples/<cas>/`, qui reproduisent l'arborescence `docs/`, `specs/` (voir Q8 pour le chemin de la racine, passé en paramètre). Le script expose une fonction `build(root) -> str` et un `main(argv)`.

| Id | Exigence ou invariant | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `ET-T01` | ET-R1 | Sur l'exemple nominal, la page contient sept éléments de phase (0 à 6), celui de la phase en cours est étiqueté « phase en cours » en toutes lettres, G0 « franchie le … ». | propriété |
| `ET-T02` | ET-R1 | Chaque élément de phase contient ses livrables et les critères de sa porte, lus dans la feuille de route d'exemple (la phase 6, « à définir après G5 », est affichée telle quelle). | propriété |
| `ET-T03` | ET-R2 | La section courante d'exemple produit les six états possibles, chacun écrit en toutes lettres, dans l'ordre de la colonne « Ordre ». | propriété |
| `ET-T04` | ET-R2, 3.3 | Un état déduit du statut du fichier cité est égal à celui de la famille attendue (spécification validée avec réserves ; décision acceptée ; brouillon). | propriété |
| `ET-T05` | ET-R3, ET-I6 | Les compteurs de l'exemple (décisions, spécifications, cas d'usage, sources) sont égaux aux valeurs attendues, et leur somme égale le nombre d'objets. | propriété |
| `ET-T06` | ET-R4 | Le tableau des décisions contient une ligne par décision de l'index, avec son statut en toutes lettres et dans un attribut `data-statut` ; le filtre est un `select` ou un ensemble de `button` natifs, dont les valeurs couvrent exactement les familles présentes ; sans JavaScript, toutes les lignes sont visibles. | propriété |
| `ET-T07` | ET-R5 | Les questions ouvertes et les réserves d'une spécification d'exemple apparaissent, rattachées à leur spécification, avec la mention de ce qu'elles bloquent quand le texte la donne ; une réserve sans mention de blocage est affichée « blocage non précisé » ; une question fermée n'est pas listée comme ouverte. | propriété |
| `ET-T08` | ET-R6, ET-I4 | Dans la page d'exemple, chaque élément portant une classe de couleur d'état contient aussi le libellé de cet état dans son texte. | propriété |
| `ET-T09` | ET-R7 | Tout élément interactif de la page est un `<a href>`, `<summary>`, `<select>` ou `<button>` natif ; aucun `tabindex` positif ; aucun `div` ou `span` porteur de rôle `button` ; aucun attribut `on…=`. | propriété |
| `ET-T10` | ET-R9, ET-I2 | Deux appels de `build` sur le même exemple sont identiques octet pour octet ; l'ordre des fichiers fourni par un système de fichiers simulé (inversé) ne change pas la sortie. | métamorphique |
| `ET-T11` | ET-R9 | La page ne contient aucune date autre que celles lues dans les fichiers ; changer la date de la machine ne change pas la sortie (horloge neutralisée dans le test). | négatif |
| `ET-T12` | ET-R10, ET-I3 | Un exemple dont une décision, un sujet, une question et un titre de source contiennent `<script>alert(1)</script>` et `"&'` produit une page où ces textes sont échappés et où la balise n'apparaît pas. | négatif |
| `ET-T13` | ET-R11 | Un exemple avec un statut de décision inconnu (« approuvée ») donne un code non nul et un message contenant le fichier, la ligne et le statut fautif. | négatif |
| `ET-T14` | ET-R11 | Même contrat pour un statut de spécification inconnu et pour un statut de source inconnu (`verified`). | négatif |
| `ET-T15` | ET-R11 | Même contrat pour un fichier absent (`docs/sources.bib`, `docs/decisions/README.md`, `docs/feuille-de-route.md`), pour chacun des trois. | négatif |
| `ET-T16` | ET-R11 | Même contrat pour un format illisible : tableau de décisions sans colonne Statut ; section courante absente ; « Phase » hors de 0 à 6 ou différente de l'en-tête ; fichier cité en 3.3 inexistant ; « État » renseigné avec un fichier ; fichier non UTF-8 ; première ligne de la feuille de route indentée (message : numéro de ligne 1 et mention de l'indentation) ; section de questions dont les lignes de liste ne correspondent à aucun format (3.4). | négatif |
| `ET-T17` | ET-I5 | Sur chaque cas de ET-T13 à ET-T16, `docs/etat.html` préexistant reste inchangé (octets et date de modification), et absent il n'est pas créé. | négatif |
| `ET-T18` | ET-R12, ET-I1 | La page d'exemple contient exactement un `<script>` sans `src`, aucun attribut `on[a-z]+=`, aucun `http://`, `https://` ni `//` en début d'URL, et aucun `src=`, `href=` ou `url(` vers l'extérieur du document (seules les ancres `#…` sont admises). | propriété |
| `ET-T19` | ET-R8, ET-I7 | Après exécution, l'arborescence d'exemple est identique à l'entrée, hors `docs/etat.html`. | propriété |
| `ET-T20` | ET-R8 | Le script n'importe que des modules de la bibliothèque standard (analyse de ses instructions `import`). | propriété |
| `ET-T21` | 3.2 | Chaque texte brut de la table 3.2 est classé dans la famille indiquée ; un texte voisin (casse, accent manquant) est rejeté. | propriété |
| `ET-T22` | ET-R1 à R5 | Sur le dépôt réel, `python3 tools/etat.py` se termine par le code 0 (test d'intégration, exécuté à part des exemples). | porte |
| `ET-T23` | ET-R1, ET-R4, ET-R7 | **Manuel, par JF** : ouvrir `docs/etat.html` par double-clic, filtrer les décisions, cliquer une phase, parcourir toute la page au clavier seul (Tab, Entrée, Espace, flèches du `select`), puis désactiver JavaScript et vérifier que tout le contenu reste lisible. Le comportement du JavaScript n'est pas testé automatiquement (bibliothèque standard seule) : c'est une réserve (section 10). | manuel |
| `ET-T24` | ET-I8 | Le texte de l'élément `<script>` est identique octet pour octet sur deux exemples différents et sur l'exemple contenant du HTML hostile, et égal à la constante du module. | métamorphique |
| `ET-T25` | ET-I8, ET-I3 | Aucun texte lu dans les fichiers d'exemple (identifiants de décision, sujets, titres, questions) n'apparaît dans le texte du `<script>` ; ces données sont dans des attributs échappés. | négatif |
| `ET-T26` | ET-R5, 3.4 | Une ligne `- **Q6** (ouverte, réserve) …` est classée ouverte. | propriété |
| `ET-T27` | ET-R5, 3.4 | Une ligne portant « fermée par décision de JF » est classée fermée ; de même pour « (fermée par décision de JF le … ) ». | propriété |
| `ET-T28` | ET-R5, 3.4 | Une ligne portant « (validée par JF le 2026-11-21, en bloc) » est classée fermée. | propriété |
| `ET-T29` | ET-R5, 3.4 | Une ligne sans aucun marqueur est classée ouverte ; « Fermée par D1 » (majuscule initiale) est classée fermée. | propriété |
| `ET-T30` | ET-R5, 3.4 | Une ligne de la forme B `- **Q1 — titre.** …` est ouverte ; `- **Q2 — fermée par \`fichier.md\`.** …` est fermée ; l'identifiant, le titre et la section sont retrouvés malgré le numéro de section différent. | propriété |
| `ET-T31` | ET-R5, 3.4 | « fermée par » commençant au-delà du 150e caractère de la ligne n'est pas un marqueur : la question est ouverte ; commençant dans les 150 premiers caractères, elle est fermée (cas des bornes 149, 150, 151). | négatif |
| `ET-T32` | ET-R5, 3.4 | Pour chacun des marqueurs « fermée par », « validée par JF », une ligne de forme A et une ligne de forme B donnent le même classement. | métamorphique |
| `ET-T33` | ET-R5, 3.4 | Une question fermée qui garde un reste ouvert (« Restent ouverts : … ») est classée fermée ; une question ouverte contenant « sera fermée par une décision » dans ses 150 premiers caractères est classée fermée : le test consigne ces deux limites. | négatif |
| `ET-T34` | ET-R13 | Le hook, exécuté dans un dépôt d'exemple où l'outil échoue (statut inconnu), sort avec le code 0 et le commit n'est pas bloqué. | négatif |
| `ET-T35` | ET-R13, ET-R11 | Dans le même cas, le message d'erreur de l'outil est écrit sur la sortie d'erreur et rien sur la sortie standard. | négatif |
| `ET-T36` | ET-R13 | Le hook, dans un dépôt d'exemple valide, sort avec le code 0 et `docs/etat.html` est régénéré. | propriété |
| `ET-T37` | ET-R13 | Le fichier `.githooks/post-commit` ne contient que l'appel à `python3 tools/etat.py`, éventuellement suivi de la construction `\|\| true` (qui rend la sortie 0 exigée par ET-T34 même si l'outil échoue) ; toute autre condition, toute boucle, toute lecture de fichier est interdite ; contrôle textuel : le fichier, hors ligne d'interpréteur et commentaires, est exactement l'appel avec ou sans `\|\| true`. | négatif |
| `ET-T38` | ET-R13 | Le hook est exécutable et, tant que `core.hooksPath` n'est pas configuré, aucun hook ne tourne : l'activation est la seule commande `git config core.hooksPath .githooks` (test manuel, par JF). | manuel |
| `ET-T39` | ET-R14 | La page contient, dans cet ordre, l'en-tête, le titre de niveau 2 « Vue d'ensemble » (`id="vue-ensemble"`), puis « Détail » (`id="detail"`) ; le fragment HTML de « Détail » est égal, octet pour octet, au corps de la page d'avant la modification, enregistré en fichier de référence dans `tests/tools/exemples/` (aucun contenu existant n'est changé). | propriété |
| `ET-T40` | ET-R15 | Sur l'exemple nominal, le bandeau de la Vue d'ensemble contient sept cases (0 à 6) ; chacune porte son état en toutes lettres ; celle de la phase en cours porte « en cours » et une classe de contour épais ; chaque case est un `<a href="#phase-N">` dont la cible existe dans le Détail. | propriété |
| `ET-T41` | ET-R16 | La barre contient autant de segments que de lignes du tableau d'exemple, dans l'ordre de « Ordre » ; chaque segment porte son numéro et, dans son `<title>`, son état en toutes lettres ; la phrase de synthèse donne les effectifs attendus de l'exemple (spécifiées, dont avec réserves ; brouillon ; à venir) et leur somme égale le nombre de segments. | propriété |
| `ET-T42` | ET-R16 | Aucun nombre suivi de `%` n'apparaît dans le texte visible de la Vue d'ensemble ; la phrase imposée sur la porte G1 (3.5) est présente. | négatif |
| `ET-T43` | ET-R17 | Dans un exemple où le fichier de l'étape 3 cite le chemin du fichier de l'étape 2, la page contient un arc plein 2 → 3 ; elle ne contient aucun arc plein sans citation correspondante ; la citation de son propre fichier et celle d'un fichier absent du tableau ne créent aucun arc. | propriété |
| `ET-T44` | ET-R17 | Les couches de l'exemple sont égales aux valeurs attendues, et la page est identique octet pour octet quand l'ordre de lecture des fichiers fourni par un système de fichiers simulé est inversé. | métamorphique |
| `ET-T45` | ET-R17, Q15 | Deux étapes qui se citent réciproquement (cas des étapes 7 et 8 du dépôt réel) donnent un seul arc, dans le sens fixé en 3.5 ; le sens inverse est absent ; l'arc porte la mention « citation réciproque » dans son `<title>`. | propriété |
| `ET-T46` | ET-R17, Q16 | Un arc vers l'arrière non réciproque est tracé mais exclu du calcul des couches ; un cycle de trois étapes (A cite B, B cite C, C cite A) se termine, sans erreur, avec des couches définies. | négatif |
| `ET-T47` | ET-R17, Q17 | Une étape sans fichier (« à écrire », « à faire ») est un nœud portant son état en toutes lettres, relié à l'étape précédente du tableau par un arc en pointillés ; aucun arc plein ne la touche ; deux étapes sans fichier consécutives forment une chaîne en pointillés. | propriété |
| `ET-T48` | ET-R20, ET-R10 | Un exemple dont un chemin de fichier du tableau contient `<`, `&`, `"`, `'`, une espace et un accent (le fichier existe et est cité par une autre étape) produit une page où ce texte est échappé, un arc correct, et des identifiants SVG limités aux caractères `a-z`, `0-9` et `-`. | négatif |
| `ET-T49` | ET-R20, ET-I10 | Les attributs `id` de toute la page (Vue d'ensemble et Détail) sont uniques ; chaque `<svg>` commence par un `<title>` puis un `<desc>` non vides, référencés par `aria-labelledby`. | propriété |
| `ET-T50` | ET-R20, ET-R6 | Chaque segment et chaque nœud d'état « brouillon » ou « à écrire » porte un attribut ou une classe de tirets ; chacun contient son état en toutes lettres ; les couleurs de la feuille de style et des SVG appartiennent à la liste fermée de Q23 (aucun rouge) ; le contraste calculé de chaque paire texte/fond de la liste atteint le seuil de Q23. | propriété |
| `ET-T51` | ET-R18 | La page, après suppression de l'élément `<script>`, contient encore pour chaque nœud un détail (état, fichier, réserves ouvertes, ou « aucune réserve ouverte ») dans la liste sous le graphe ; chaque nœud est un `<a href="#…">` dont la cible existe. | propriété |
| `ET-T52` | ET-R18, ET-I8 | Les arcs portent des attributs `data-de` et `data-vers` (numéros d'étapes) ; la page contient toujours exactement un `<script>`, constant, sans donnée lue ; ET-T24 et ET-T25 passent sur la page complète. | négatif |
| `ET-T53` | ET-R19, ET-I9 | Un dépôt Git d'exemple, créé dans un dossier temporaire, avec des commits aux dates fixées par `GIT_AUTHOR_DATE` et `GIT_COMMITTER_DATE` (dont deux le même jour et un jour sans commit), produit les comptes attendus par jour, jour sans commit à zéro. | propriété |
| `ET-T54` | ET-R19, ET-I9 | Le même dépôt, avec les variables d'environnement `TZ` et la date de la machine modifiées, produit la même page, octet pour octet. | métamorphique |
| `ET-T55` | ET-R19 | Racine sans Git (dossier sans `.git`), Git absent du `PATH`, dépôt initialisé sans commit : la section est omise, remplacée par la phrase imposée (3.5), le code de sortie est 0, le reste de la page est identique. | négatif |
| `ET-T56` | ET-R19, Q20 | Une racine d'exemple située dans un sous-dossier d'un autre dépôt Git (cas de `tests/tools/exemples/` dans le dépôt réel) n'utilise pas l'historique de ce dépôt : la section est omise. | négatif |
| `ET-T57` | ET-R19 | Un `git` factice dans le `PATH` qui sort avec un code non nul, ou écrit du texte inattendu, donne la section omise, le code 0, aucune erreur ; il n'est appelé qu'avec les sous-commandes `rev-parse` et `log`, y compris pour la date du premier commit (ET-R22) : son journal d'appels ne contient jamais `add`, `commit`, `config`, `gc`, `fetch`, `checkout` ni aucune autre commande qui écrit (ET-I7). | négatif |
| `ET-T58` | ET-R19 | Quand la section est affichée, la phrase imposée sur le sens de la courbe (3.5) est présente ; la page ne contient aucune date autre que celles lues dans les fichiers ou dans l'historique (ET-T11 étendu). | propriété |
| `ET-T59` | ET-R21, ET-R7 | Chaque bloc de la Vue d'ensemble a un `id` et un lien dans le menu d'ancres ; toute ancre `#…` de la page a une cible ; ET-T09 passe sur la page complète. | propriété |
| `ET-T60` | ET-R9, ET-I2 | Deux appels de `build` sur l'exemple nominal, et deux sur le dépôt Git d'exemple, sont identiques octet pour octet. | métamorphique |
| `ET-T61` | ET-R11, ET-I5 | Un fichier cité dans le tableau 3.3 qui n'est pas en UTF-8 donne une seule erreur (fichier, cause), un code non nul, et `docs/etat.html` préexistant est inchangé. | négatif |
| `ET-T62` | ET-R14 à ET-R22 | Dans `tests/tools/test_etat_depot_reel.py`, sur le dépôt réel : code 0 ; autant de segments et de nœuds que de lignes du tableau lu ; un seul arc entre les étapes 7 et 8 ; identifiants uniques ; l'arborescence n'est pas modifiée hors `docs/etat.html`. | porte |
| `ET-T63` | ET-R19, ET-T20 | Les importations restent dans la bibliothèque standard ; `subprocess` n'est utilisé que pour appeler `git` (liste d'arguments, sans interpréteur de commandes). | propriété |
| `ET-T64` | ET-R17, ET-R18, ET-R21 | **Manuel, par JF** : ouvrir la page, parcourir la Vue d'ensemble au clavier seul, activer un nœud par Entrée et vérifier la mise en évidence et le détail, désactiver JavaScript et vérifier que tout reste lisible, lire les schémas en niveaux de gris. Le script de mise en évidence n'est pas testé automatiquement (réserve en section 10). | manuel |
| `ET-T65` | ET-R22, ET-I9 | Dépôt Git d'exemple à dates fixées (`GIT_AUTHOR_DATE`, `GIT_COMMITTER_DATE`), fichier d'une étape ajouté le jour D1 puis modifié le jour D2 : le détail de l'étape affiche « Ajouté à ce chemin le D1 » ; une étape dont le fichier est ajouté un autre jour affiche sa propre date. | propriété |
| `ET-T66` | ET-R22 | Fichier d'une étape présent dans l'arborescence mais non suivi, ou ajouté à l'index sans commit : la ligne « Ajouté à ce chemin le … » est omise, code 0, le reste de la page est identique. | négatif |
| `ET-T67` | ET-R22, ET-R19 | Git absent du `PATH`, racine sans `.git`, racine dans un sous-dossier d'un autre dépôt, dépôt sans commit, `git` factice en échec : aucune ligne de date, code 0, aucune erreur. | négatif |
| `ET-T68` | ET-R22, Q27 | Fichier d'une étape renommé (`git mv` puis commit) : la date affichée est celle du commit de renommage, où le chemin actuel est apparu (Q27, option (a) : `--no-renames`, sans `--follow` ; le test consigne ce choix et vérifie que la commande ne contient pas `--follow`) ; fichier supprimé puis rajouté : la date la plus ancienne. | négatif |
| `ET-T69` | ET-R22, ET-R19 | Avec un `git` factice qui enregistre ses appels : au plus un appel `log` par étape ayant un fichier, aucun pour une étape sans fichier ; les arguments sont exactement la liste de 3.5, sans interpréteur de commandes ; aucune autre sous-commande que `rev-parse` et `log` (ET-T57, ET-T63). | propriété |
| `ET-T70` | ET-R22, ET-I9 | Même dépôt avec `TZ` et la date de la machine modifiées : page identique octet pour octet ; un commit dont la date de l'auteur diffère de celle du validateur (`committer`) affiche la date de l'auteur. | métamorphique |

## 6. Cas limites

- Le statut d'une décision peut citer plusieurs fichiers (`modifiée par A, B`) : tous doivent exister dans l'index.
- Un statut de spécification qui contient « avec réserves » mais sans section « Réserves à la validation » : erreur de cohérence (ET-T16).
- Une spécification sans section « Questions ouvertes » : zéro question, pas une erreur.
- Une porte sans critères (phase 6) : affichée « à définir ».
- Fichiers `_gabarit-*.md` : exclus des compteurs ; fichiers de `specs/outils/` : inclus.
- L'outil lit tous les fichiers `specs/**/*.md` qui existent, sans dossier obligatoire.
- Règle unique de reconnaissance des questions (3.4), avec deux limites : une question fermée qui garde un reste ouvert est classée fermée (son reste n'est visible que dans les réserves de sa spécification) ; « fermée par » dans les 150 premiers caractères d'une question ouverte la fait classer fermée à tort.
- Page très longue (une centaine de décisions) : la page reste lisible avec JavaScript désactivé (tableau complet, pas de pagination).
- Vue d'ensemble, tableau sans aucune citation entre fichiers : graphe sans arc plein, pas une erreur.
- Vue d'ensemble, tableau d'une seule étape : une couche, aucun arc.
- Vue d'ensemble, deux étapes qui citent le même fichier : voir Q18.
- Vue d'ensemble, fichier cité du tableau illisible (non UTF-8) : erreur (ET-R11), car sa lecture est nécessaire aux arcs.
- Date du premier commit, fichier non suivi, ajouté sans commit, ou dépôt sans historique : la ligne est omise (ET-T66, ET-T67).
- Date d'ajout, fichier renommé : date du renommage (Q27, ET-T68) ; fichier supprimé puis rajouté : date la plus ancienne.
- Caractères non ASCII (accents, `×`, `≥`) : page en UTF-8 avec déclaration de jeu de caractères.

## 7. Questions ouvertes

- **Q1** (validée par JF le 2026-11-21, en bloc) Dossier `specs/outils/` (nouveau, pour les spécifications d'outils de pilotage, distincts du noyau). Proposition : créer `specs/outils/` et l'ajouter à `CLAUDE.md` (organisation du dépôt) et au gabarit de contrôle de `tools/check_docs.py`. Bloque : l'emplacement final de ce fichier et la lecture de ses statuts par l'outil.
- **Q2** (fermée par décision de JF le 2026-11-21) `docs/etat.html` versionné ou ignoré par git. Réponse : ignoré (`.gitignore`), généré localement. Proposition d'origine : fichier dérivé, bruit dans chaque commit, conflit avec ET-R9 si la feuille de route change sans régénération.
- **Q3** (validée par JF le 2026-11-21, en bloc) Format de la section courante de la feuille de route (3.3) : tableau Ordre / Étape / Fichier / État, avec état déduit quand un fichier est cité. Proposition : celle de 3.3. Bloque : toute modification de `docs/feuille-de-route.md` et ET-T03, ET-T04, ET-T16. C'est la seule donnée nouvelle à maintenir à la main.
- **Q4** (fermée par décision de JF le 2026-11-21, par conséquence de Q2) Vérification par `tools/check_docs.py` d'une page périmée. Réponse : rien n'est ajouté à `check_docs.py`, la page n'étant pas dans le dépôt. Proposition d'origine : un avertissement, jamais une erreur, seulement si la page était versionnée.
- **Q5** (fermée par décision de JF le 2026-11-21, après réouverture) Régénération de la page. Réponse actuelle : hook Git local `post-commit`, versionné dans `.githooks/`, activé par la commande explicite `git config core.hooksPath .githooks`, qui lance `python3 tools/etat.py` (ET-R13). Réponse précédente, remplacée : non, régénération à la main. Texte reçu tronqué après « Ajouter des tests (hook sortant 0 même » : seules les exigences et tests explicites sont posés (ET-R13, ET-T34 à ET-T38) ; le reste est à confirmer par JF.
- **Q6** (fermée par décision de JF le 2026-11-21) Interactions de la page. Réponse : JavaScript intégré dans la page, oui, avec les contraintes de ET-R12 et ET-I8 (un seul `<script>` constant, sans donnée, page lisible sans JavaScript). Proposition d'origine, écartée : vues pré-générées sans script.
- **Q7** (validée par JF le 2026-11-21, en bloc) Vocabulaire de statut des spécifications : il n'existe pas de liste fermée dans `CLAUDE.md` ni dans un gabarit. Proposition : fixer les trois formes observées (3.2) et ajouter « proposée » seulement si JF la crée. Bloque : ET-T14, ET-T21.
- **Q8** (validée par JF le 2026-11-21, en bloc) Chemin du dépôt d'exemple et option de racine (`--root`). Proposition : `python3 tools/etat.py [--root DOSSIER]` ; sortie par défaut `docs/etat.html` sous la racine. Bloque : ET-T10 et suivants.
- **Q9** (fermée par décision de JF le 2026-11-21) Première ligne de la feuille de route indentée de quatre espaces. Réponse : JF a corrigé le fichier ; une première ligne indentée est désormais rejetée avec un message précis (ET-T16).
- **Q10** (validée par JF le 2026-11-21, en bloc) Ce qu'une question ou une réserve « bloque » : le texte actuel des spécifications le dit en prose libre. Proposition : extraction de la phrase après « Bloque : » ou « Bloquant : » quand elle existe, sinon « blocage non précisé » (ET-T07) ; pas de balisage nouveau. Bloque : ET-T07.
- **Q11** (validée par JF le 2026-11-21, en bloc) Glossaire : les termes « porte », « jalon », « phase », « réserve à la validation » sont utilisés ; vérifier leur présence dans `docs/glossaire.md` avant tout code. Bloque : écriture du script.
- **Q12** (fermée par décision de JF le 2026-11-21) Format des questions des cas d'usage. Réponse : une seule règle de reconnaissance (3.4), fichiers existants inchangés. Options d'origine, écartées : (a) garder deux règles ; (b) harmoniser les cas d'usage sur le format A (modifie des fichiers validés) ; (c) autre.
- **Q13** (fermée par décision de JF le 2026-11-21) Écarts du format A à la règle de JF (« Fermée par D1 » ; Q3 de `hasard-a-compteur.md` avec « Restent ouverts »). Réponse : même règle unique, fichiers inchangés ; « Fermée par D1 » est classée fermée ; le reste ouvert de Q3 reste une limite connue. Options d'origine, écartées : élargir les marqueurs, ajouter un marqueur de reste ouvert, corriger les deux lignes.
- **Q14** (fermée par décision de JF du 2026-11-21) Place de l'existant et doublon du bandeau. Proposition : l'en-tête (titre, date) reste en haut ; tout le reste de la page actuelle, encadré « Phase en cours » et bandeau compris, descend sans changement sous « Détail » ; le bandeau de la Vue d'ensemble est donc un second bandeau, plus compact, dont les cases renvoient au Détail. Le doublon est accepté pour ne rien modifier de l'existant. Bloque : ET-R14, ET-R15, ET-T39, ET-T40. Réponse : proposition retenue.
- **Q15** (fermée par décision de JF du 2026-11-21) Règle de la citation réciproque. Proposition : un seul arc, de l'étape d'ordre le plus bas vers l'étape d'ordre le plus haut, marqué « citation réciproque » ; l'autre sens est omis. Variante écartée : arc à deux pointes (plus lisible mais change la géométrie des flèches). Bloque : ET-R17, ET-T45. JF a parlé des « cas 7 et 8 » : lus comme les étapes 7 et 8 du tableau (noyau `no_std`, structure du dépôt), qui se citent réciproquement dans le dépôt réel ; confirmé par JF le 2026-11-21 : un seul arc 7 → 8. Réponse : proposition retenue.
- **Q16** (fermée par décision de JF du 2026-11-21) Calcul des couches et cycles. Proposition : 3.5 (longest-path sur les arcs allant d'un ordre bas vers un ordre haut ; arcs vers l'arrière tracés, hors calcul ; ordre dans une couche = ordre du tableau). Bloque : ET-R17, ET-T44, ET-T46. Réponse : proposition retenue.
- **Q17** (fermée par décision de JF du 2026-11-21) Étapes sans fichier. Proposition : un arc en pointillés depuis l'étape précédente du tableau ; l'étape se place une couche après elle. Variante : relier toutes les étapes sans fichier à la dernière étape avec fichier. Bloque : ET-T47. Réponse : proposition retenue.
- **Q18** (fermée par décision de JF du 2026-11-21) Détection des citations. Constat : l'outil ne détecte pas aujourd'hui les chemins cités dans le texte des fichiers (il lit seulement les cibles de « modifiée par » et « remplacée par ») ; la détection est donc nouvelle, non réutilisée. Proposition : sous-chaîne exacte du chemin (tel qu'écrit dans la feuille de route) dans le texte du fichier citant, sensible à la casse, fichiers du tableau seulement ; deux étapes citant le même fichier : erreur de format (ET-R11), car les citations deviendraient ambiguës. Bloque : ET-R17, ET-T43. Réponse : proposition retenue.
- **Q19** (fermée par décision de JF du 2026-11-21) Interaction du graphe avec un script constant. Proposition : nœuds = `<a href="#detail-etape-N">` dans le SVG ; arcs portant `data-de` et `data-vers` ; le script constant lit seulement ces attributs pour mettre en évidence (classe ajoutée aux arcs) et ouvrir le détail ; sans script, le lien mène au détail de la liste. Bloque : ET-R18, ET-T51, ET-T52. Réponse : proposition retenue.
- **Q20** (fermée par décision de JF du 2026-11-21) Lecture de Git. Proposition : sous-processus `git` (liste d'arguments, sans interpréteur de commandes) ; `rev-parse --show-toplevel` doit égaler la racine, sinon Git est ignoré (les dépôts d'exemple de `tests/tools/exemples/` sont dans le dépôt réel : sans cette règle, ils liraient son historique) ; `log --format=%ad --date=short HEAD`, date de l'auteur, tous les commits de `HEAD` (fusions comprises) ; tout échec omet la section. Bloque : ET-R19, ET-T53 à ET-T57. Réponse : proposition retenue.
- **Q21** (fermée par décision de JF du 2026-11-21) Plage et présentation du rythme. Proposition : les 60 derniers jours calendaires se terminant au jour du dernier commit (pas de lecture de l'horloge) ; les jours sans commit comptent zéro ; histogramme SVG accompagné d'un tableau texte replié (`<details>`) des mêmes valeurs, pour la lisibilité sans graphique. Bloque : ET-R19, ET-T53. Réponse : proposition retenue.
- **Q22** (fermée par décision de JF du 2026-11-21) Sens de « chronologie » dans la demande. Réponse : variante retenue, sans axe temps ni second schéma : la date du premier commit du fichier de chaque étape est affichée dans le détail de l'étape (ET-R22, 3.5). Proposition d'origine, écartée : aucune date, la chronologie étant la lecture du graphe de gauche à droite et la courbe du rythme.
- **Q23** (fermée par décision de JF du 2026-11-21) Couleurs, motifs et contraste des schémas. Proposition : spécifiée (acceptée, validée, retenue) : vert plein ; validée avec réserves : vert plein avec libellé « avec réserves » ; brouillon : contour en tirets, fond orange clair ; à écrire : contour en tirets, fond gris clair ; à faire : contour plein, fond blanc. Liste fermée de couleurs fixée dans le script, aucun rouge ; contraste texte/fond de 4,5 : 1 au moins, contours et arcs de 3 : 1 au moins (calcul WCAG fait dans le test ET-T50). Bloque : ET-R20, ET-T50. Réponse : proposition retenue.
- **Q24** (fermée par décision de JF du 2026-11-21) Phrase de synthèse. Proposition : « N étapes spécifiées (dont M avec réserves), K en brouillon, L à venir sur T » ; « spécifiée » regroupe acceptée, validée, retenue et validée avec réserves ; « brouillon » regroupe brouillon et proposée ; « à venir » regroupe à écrire et à faire. Bloque : ET-R16, ET-T41. Réponse : proposition retenue.
- **Q25** (fermée par décision de JF du 2026-11-21) Statut du document après cette modification. Réponse : le statut reste « validée avec réserves » ; il ne repasse pas en brouillon. Proposition d'origine : ne pas le modifier, JF disant s'il doit repasser en brouillon.
- **Q26** (fermée par décision de JF du 2026-11-21) Glossaire. Proposition : ajouter avant tout code « Vue d'ensemble », « étape » (de la feuille de route), « arc » et « citation » à `docs/glossaire.md`. Bloque : l'écriture du code de la Vue d'ensemble. Réponse : proposition retenue.
- **Q27** (fermée par décision de JF du 2026-11-21, option (a)) Fichier renommé : date affichée pour un fichier déplacé. Constat : par défaut `git log` détecte les renommages ; avec `--diff-filter=A`, un fichier renommé n'apparaît donc pas comme ajouté sous son nom actuel et la ligne serait omise. Réponse de JF : option (a) retenue, libellé « Ajouté à ce chemin le <date> ». Option (a) : `--no-renames`, sans `--follow` : la date est celle du commit où le chemin actuel est apparu (renommage compris) ; simple, déterministe, un appel. Option (b), écartée : `--follow` : date de l'ajout initial sous l'ancien nom, plus fidèle à l'âge de l'étape, mais dépendante de l'heuristique de détection de renommage (seuil de similarité) et limitée à un chemin. Effet visible : la date affichée d'une étape dont le fichier a été déplacé est celle du renommage.
- **Q28** (ouverte, posée le 2026-11-21) Distinction visuelle de « validée avec réserves ». Constat : par Q23, « spécifiée » et « validée avec réserves » ont la même couleur (vert plein) ; seul le mot « réserves » les distingue, écrit en blanc dans le segment et dans la pastille de légende (étape 2 bis, test dédié). Question : une distinction plus nette est-elle souhaitable sans rouge ? Option (a), proposée : statu quo, le mot suffit (état jamais porté par la couleur seule, texte à contraste suffisant) ; option (b) : motif propre aux réserves (hachures diagonales claires sur le vert, ajoutées à la liste de Q23) ; option (c) : teinte propre (vert plus clair, à ajouter à la liste fermée, contraste à recalculer). Proposition : option (a) tant que la barre reste lisible ; (b) si JF trouve la distinction insuffisante. Bloque : rien ; Q23 n'est pas modifiée sans décision de JF.
- **Q29** (ouverte, posée le 2026-11-21) Faux arcs par préfixe de chemin. Constat : la détection d'une citation (Q18) cherche le chemin du fichier d'une étape dans le texte ; un chemin se terminant par `.md` est aussi trouvé dans le même chemin suivi de `x` (extension `.mdx`), et un fichier qui cite son propre chemin augmenté d'un suffixe crée un arc depuis la première étape. Question : faut-il exiger que le chemin cité ne soit ni précédé ni suivi d'un caractère de chemin ? Proposition : oui, un chemin cité ne compte que s'il n'est ni précédé ni suivi d'un caractère de chemin (lettre, chiffre, `/`, `.`, `-`, `_`), la ponctuation finale d'une phrase restant tolérée à définir. Q18 reste inchangée jusqu'à la décision de JF. Bloque : rien.

## 8. Sources

Aucune règle de jeu ; aucune source bibliographique requise. Les exigences découlent de `CLAUDE.md` (statuts, vérification) et de `docs/feuille-de-route.md`.

## 9. À reporter après validation

- `CLAUDE.md`, section « Organisation du dépôt » : ajouter `specs/outils/` (spécifications des outils de pilotage).
- `.gitignore` : ajouter `docs/etat.html`.
- `docs/feuille-de-route.md` : ajouter la section « Étape en cours » au format de 3.3 (modification à faire par JF ou sur sa demande).
- `.githooks/post-commit` : créer le hook (ET-R13 et ET-T34 à ET-T38 validés par JF le 2026-11-21) ; création à l'étape 1 du plan de code (section 12), indépendante de la Vue d'ensemble.
- `docs/glossaire.md` : ajouter, s'ils sont absents, porte, jalon, phase, réserve à la validation ; et, pour la Vue d'ensemble, les termes de Q26 : ajoutés le 2026-11-21 (« Vue d'ensemble », « étape », « arc », « citation » ; équivalents anglais `overview`, `step`, `edge`, `citation` validés par JF le 2026-11-21).
- Exécution sur GitHub Actions (régénération et tests de l'outil à chaque push, qui compléterait le hook local, Git n'offrant pas de hook après un push) : **non décidée**. Liée à la réserve Q7 de `specs/noyau/outillage-du-depot.md` (systèmes d'exploitation et service d'intégration continue), qui doit être tranchée d'abord ; rien n'est créé en attendant.
- `tools/etat.py` et `tests/tools/` : code de la Vue d'ensemble (ET-R14 à ET-R21) et tests ET-T39 à ET-T64, y compris le fichier de référence de ET-T39 ; et ET-T65 à ET-T70 ; plan de la section 12 validé par JF le 2026-11-21 (étape 0 d'abord).

## 10. Réserves à la validation

- **JavaScript non testé automatiquement.** Les tests de la bibliothèque standard vérifient la structure de la page, pas le comportement du script (filtre, dépliage) : seul ET-T23, manuel, par JF, le couvre. Bloque : rien, mais la garantie est partielle.
- **Formats réels des spécifications possiblement divergents.** Les deux formes de questions de 3.4 sont connues ; d'autres peuvent apparaître. ET-T22, sur le dépôt réel, les révélera. Bloque : ET-T22.
- **Règle des 150 caractères : faux classements possibles.** Une question fermée qui garde un reste ouvert est classée fermée ; une question ouverte contenant « fermée par » dans ses 150 premiers caractères est classée fermée à tort. ET-T22 sur le dépôt réel les révélera, ainsi que la relecture des réserves de chaque spécification. Bloque : l'exactitude de la liste des questions ouvertes affichée (ET-R5).

- **Vue d'ensemble validée par JF le 2026-11-21** (ET-R14 à ET-R22, 3.5, ET-T39 à ET-T70, Q14 à Q27 fermées, plan de code de la section 12) : aucune réserve propre à la Vue d'ensemble ne subsiste, hors celles ci-dessous.
- **Fichier renommé** (Q27, fermée) : un fichier déplacé affiche la date du renommage, non celle de son ajout sous l'ancien nom ; c'est un choix assumé, consigné par ET-T68.
- **Détection des citations nouvelle** (Q18) : un chemin cité sous une autre forme (nom seul, lien relatif) n'est pas vu ; les arcs peuvent être incomplets. Bloque : l'exactitude du graphe, non son affichage.
- **Mise en évidence du graphe non testée automatiquement** : ET-T64, manuel, par JF, la couvre.
- **Rythme sans valeur avant plusieurs semaines** : la page le dit (3.5) ; aucune date n'en est tirée.

Rien dans cette spécification n'est marqué vérifié.

## 11. Précisions de mise en œuvre

Ajoutées à l'étape 2 du plan de code, à valider par JF.

- **Fenêtre de 150 caractères, lecture littérale.** Le marqueur (« fermée par » ou « validée par jf ») doit tenir entièrement dans les 150 premiers caractères de la ligne de la question. ET-T31 est lu ainsi.
- **Une seule erreur par exécution.** L'outil signale la première erreur rencontrée et s'arrête ; la page n'est pas écrite.
- **Numéro de ligne.** Il n'est donné que lorsque la ligne existe (par exemple, une section « Phase N » absente n'a pas de ligne).
- **Statuts des cas d'usage.** Ceux de `specs/cas-usage/` sont : « retenu comme cas de conception », en plus des statuts de spécification de 3.2.

Ajoutées à l'étape 2 bis (présentation), à valider par JF.

- **Ordre de la page.** En-tête (titre, date de mise à jour), encadré « Phase en cours » et « Étape en cours », bandeau des phases 0 à 6, tableau « De la décision au code », compteurs, détail des phases, tableau des décisions avec filtre, questions et réserves, sources. Le menu d'ancres suit cet ordre.
- **Bandeau et détail des phases.** Une pastille par phase (numéro, titre court, état en toutes lettres : « franchie », « en cours », « à venir », « à définir » pour la porte de la phase 6 ; « non franchie » pour la porte non franchie d'une phase antérieure à la phase en cours). Chaque pastille est un lien `<a href="#phase-N">` vers le `<details id="phase-N">` de la phase. Seul le détail de la phase en cours porte l'attribut `open`. Le script constant ouvre le `<details>` ciblé au clic sur une pastille et quand le fragment de l'URL change ; il ne contient aucune donnée (ET-I8).
- **Couleurs.** Vert : franchie ; orange : en cours ; gris neutre : à venir ou non franchie ; bleu-gris : à définir. Aucun rouge n'est utilisé : les décisions « remplacée » et « abandonnée » passent aussi au gris. Le libellé en toutes lettres reste toujours présent (ET-R6).
- **Accents graves.** Dans les textes lus (objectifs, livrables, critères de porte, étapes, sujets, questions, réserves, titres de sources), un segment entre accents graves devient `<code>…</code>`, après échappement de son contenu et du reste du texte. Aucun autre rendu Markdown n'est fait. Un accent grave sans fermeture reste tel quel.

Modification du 2026-11-21 (hook Git, ET-R13, ET-T34 à ET-T38, Q5), à valider par JF. Le statut du document n'est pas modifié. Validée par JF le 2026-11-21 (ET-R13, ET-T34 à ET-T38).

Modification du 2026-11-21 (Vue d'ensemble : ET-R14 à ET-R21, ET-I9, ET-I10, 3.5, ET-T39 à ET-T64, Q14 à Q26 ; correction de ET-T37 pour `|| true` ; ligne GitHub Actions en section 9), à valider par JF. Le contenu existant de la page n'est pas modifié (il descend sous « Détail », ET-R14). Validée en bloc par JF le 2026-11-21 ; le statut du document reste « validée avec réserves » (Q25).

Modification du 2026-11-21 (décision de JF : validation en bloc de la Vue d'ensemble ; fermeture de Q14 à Q26 ; ET-R22, ET-T65 à ET-T70, Q22 fermée et Q27 ouverte ; section 12 ; termes ajoutés à `docs/glossaire.md`), sans code. ET-R22, ET-T65 à ET-T70, Q27 et la section 12 sont à valider par JF.

Modification du 2026-11-21 (décision de JF : ET-R22, ET-T65 à ET-T70, Q27 et plan de code validés ; Q27 fermée, option (a), libellé « Ajouté à ce chemin le <date> » ; gris confirmé pour les décisions « remplacée » et « abandonnée », ce qui ne modifie pas la ligne « Couleurs » ci-dessus ; plan de code réécrit en six étapes ; termes de glossaire validés), sans code.

## 12. Plan de code de la Vue d'ensemble

Plan validé par JF le 2026-11-21. Règles communes à chaque étape :

- les tests de l'étape sont écrits d'abord et vus échouer avant le code ; le code est ensuite écrit jusqu'à ce qu'ils passent ;
- l'étape est livrée seule, avec tous les tests précédents toujours verts ; l'étape suivante ne commence qu'après la validation de JF ;
- `tests/tools/test_etat_depot_reel.py` est étendu, sur le dépôt réel, pour ce que l'étape ajoute (ET-T62 par parties) ; ET-T62 est complet à la fin de l'étape 4 ;
- compte rendu de chaque étape : la sortie des tests vue échouer puis verte, la liste des fichiers modifiés, et un `git status --short` ;
- aucun commit sans demande de JF ; commandes explicites : `python3 -m unittest discover -s tests/tools` puis `python3 tools/check_docs.py` ;
- le glossaire est complété avant le code (fait le 2026-11-21, équivalents anglais validés).

**Étape 0 — fichier de référence.** Avant toute modification de `tools/etat.py`, enregistrer le corps actuel de la page dans `tests/tools/exemples/` (référence de ET-T39). Livrable : le fichier de référence ; tests : ET-T39 écrit et vu échouer sur la structure à venir.

**Étape 1 — hook (indépendante de la Vue d'ensemble).**
- Livrables : `.githooks/post-commit` (ET-R13) ; ligne `docs/etat.html` dans `.gitignore` si absente.
- Tests : ET-T34 à ET-T37 ; ET-T38 manuel, par JF.

**Étape 2 — structure, bandeau, barre, textes imposés.**
- Livrables : en-tête, « Vue d'ensemble » (`#vue-ensemble`), « Détail » (`#detail`) ; bandeau des phases ; barre segmentée et phrase de synthèse ; menu d'ancres étendu ; textes imposés sur la porte et sur l'indisponibilité de Git.
- Tests : ET-T39 à ET-T42, ET-T18, ET-T24, ET-T25, ET-T49 (unicité des `id`, en partie), ET-T59 (en partie) ; non-régression des tests existants.

**Étape 3a — calculs du graphe, sans dessin.**
- Livrables : détection des citations (avec l'erreur de format pour deux étapes citant le même fichier), arcs pleins et en pointillés, citation réciproque (un seul arc), couches, ordre des nœuds, coordonnées calculées exposées en données.
- Tests : ET-T43 à ET-T47.

**Étape 3b — dessin.**
- Livrables : SVG statique avec `<title>` et `<desc>`, liste des détails sous le graphe, script constant de mise en évidence, liste fermée de couleurs et contraste.
- Tests : ET-T48 à ET-T52, ET-T24 et ET-T25 sur la page complète.
- Contrôles de mutation à réussir en 3b (à consigner dans le compte rendu) : (1) retirer l'attribut de tirets (`stroke-dasharray`) des segments et nœuds « brouillon » et « à écrire » doit faire échouer ET-T50 ; (2) ajouter une couleur rouge à `PALETTE` doit faire échouer ET-T50.

**Étape 4 — Git : rythme et date d'ajout du fichier.**
- Livrables : vérification de la racine, rythme sur 60 jours, ligne « Ajouté à ce chemin le <date> » dans le détail des étapes, phrase d'indisponibilité, journal d'appels du `git` factice.
- Tests : ET-T53 à ET-T58, ET-T65 à ET-T70, ET-T60, ET-T63 ; ET-T62 complet.

**Étape 5 — documentation et vérifications manuelles.**
- Livrables : `CLAUDE.md` (organisation du dépôt, `specs/outils/`) ; mise à jour de `docs/feuille-de-route.md` sur demande de JF ; documentation de l'outil.
- Tests : ET-T23 et ET-T64, manuels, par JF ; ET-T61.

Question ouverte du plan : exécution sur GitHub Actions (section 9, non décidée ; réserve Q7 de `specs/noyau/outillage-du-depot.md`).
