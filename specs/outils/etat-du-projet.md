# Composant d'outillage : état du projet (`docs/etat.html`)

- Statut : validé par JF le 2026-11-21, avec réserves (voir la section Réserves à la validation)
- Date : 2026-11-21
- Porte visée : aucune (outil de pilotage, hors noyau ; voir Q1)

## 1. Objet

Une page HTML autonome, `docs/etat.html`, générée par `python3 tools/etat.py`, montre à JF où en est le projet sans passer par un agent : phase en cours, portes franchies, étapes, compteurs, décisions, questions ouvertes. La page s'ouvre hors ligne (double-clic ou `xdg-open`) ; elle ne contient aucune ressource externe et un seul élément `<script>` intégré, sans attribut `src`, dont le texte est constant (identique quelles que soient les entrées) et qui ne contient aucune donnée lue dans un fichier : les données sont portées par le HTML (attributs échappés). Tout le contenu est présent dans le HTML ; le script ne fait que filtrer et déplier, et la page reste entièrement lisible avec JavaScript désactivé. Le script n'utilise que la bibliothèque standard de Python, comme `tools/check_docs.py`, et ne maintient aucune donnée propre, à l'exception de la section décrite en 3.3.

## 2. Exigences couvertes

Cet outil ne couvre aucune exigence A ou B de `docs/architecture.md`. Ses propres exigences sont numérotées `ET-R1` à `ET-R12` ; elles précisent le principe de `CLAUDE.md` « Vérification » et la feuille de route (`docs/feuille-de-route.md`).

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

Le filtre de ET-R4 et le dépliage de ET-R1 sont des améliorations par JavaScript : sans lui, toutes les décisions et tous les contenus de phase restent visibles. Le comportement du script n'est pas testé automatiquement (ET-T23, réserve en section 10).

## 3. Entrées et sorties

### 3.1 Tableau

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | index des décisions | tableau Fichier / Sujet / Statut de `docs/decisions/README.md` |
| entrée | spécifications | ligne `- Statut : …` (3e ligne) de chaque fichier `specs/**/*.md` existant, hors `_gabarit-*.md` ; sections « Questions ouvertes » et « Réserves à la validation » |
| entrée | bibliographie | champ `status` de chaque entrée de `docs/sources.bib` |
| entrée | feuille de route | date « Mise à jour », phase en cours, sections « Phase N » (objectif, livrables, porte), section courante (3.3) |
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

## 4. Invariants

- **ET-I1** : la page contient exactement un élément `<script>`, sans attribut `src`, aucun attribut `on…=`, aucune URL absolue, aucun `<link>`, `<img>`, `<iframe>` ou `<script>` à source externe.
- **ET-I2** : deux exécutions sur les mêmes fichiers produisent des octets identiques ; la sortie ne dépend ni de l'heure, ni de l'ordre de lecture du système de fichiers (tri explicite), ni de la machine.
- **ET-I3** : tout texte issu d'un fichier est échappé (`&`, `<`, `>`, `"`, `'`) avant insertion ; aucune insertion brute.
- **ET-I4** : tout état affiché porte son libellé en toutes lettres dans le texte de la page ; la couleur est redondante.
- **ET-I5** : en cas d'erreur, `docs/etat.html` n'est ni créé ni modifié (écriture seulement après construction complète en mémoire).
- **ET-I6** : la somme des compteurs par statut est égale au nombre d'objets lus (décisions, spécifications, sources) ; aucun objet n'est compté deux fois ni omis.
- **ET-I7** : l'outil ne modifie aucun fichier source (lecture seule hors `docs/etat.html`).
- **ET-I8** : le texte de l'élément `<script>` est constant : identique octet pour octet quelles que soient les entrées, et ne contient aucun texte lu dans un fichier. Les données (statut de chaque décision, état de chaque phase) sont portées par des attributs HTML échappés.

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
| `ET-T37` | ET-R13 | Le fichier `.githooks/post-commit` ne contient que l'appel à `python3 tools/etat.py` (et l'interpréteur, la sortie 0) : aucune condition, aucune boucle, aucune lecture de fichier ; contrôle textuel. | négatif |
| `ET-T38` | ET-R13 | Le hook est exécutable et, tant que `core.hooksPath` n'est pas configuré, aucun hook ne tourne : l'activation est la seule commande `git config core.hooksPath .githooks` (test manuel, par JF). | manuel |

## 6. Cas limites

- Le statut d'une décision peut citer plusieurs fichiers (`modifiée par A, B`) : tous doivent exister dans l'index.
- Un statut de spécification qui contient « avec réserves » mais sans section « Réserves à la validation » : erreur de cohérence (ET-T16).
- Une spécification sans section « Questions ouvertes » : zéro question, pas une erreur.
- Une porte sans critères (phase 6) : affichée « à définir ».
- Fichiers `_gabarit-*.md` : exclus des compteurs ; fichiers de `specs/outils/` : inclus.
- L'outil lit tous les fichiers `specs/**/*.md` qui existent, sans dossier obligatoire.
- Règle unique de reconnaissance des questions (3.4), avec deux limites : une question fermée qui garde un reste ouvert est classée fermée (son reste n'est visible que dans les réserves de sa spécification) ; « fermée par » dans les 150 premiers caractères d'une question ouverte la fait classer fermée à tort.
- Page très longue (une centaine de décisions) : la page reste lisible avec JavaScript désactivé (tableau complet, pas de pagination).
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

## 8. Sources

Aucune règle de jeu ; aucune source bibliographique requise. Les exigences découlent de `CLAUDE.md` (statuts, vérification) et de `docs/feuille-de-route.md`.

## 9. À reporter après validation

- `CLAUDE.md`, section « Organisation du dépôt » : ajouter `specs/outils/` (spécifications des outils de pilotage).
- `.gitignore` : ajouter `docs/etat.html`.
- `docs/feuille-de-route.md` : ajouter la section « Étape en cours » au format de 3.3 (modification à faire par JF ou sur sa demande).
- `.githooks/post-commit` : créer le hook (code, après validation de ET-R13 par JF) ; rien n'est créé tant que la modification n'est pas validée.
- `docs/glossaire.md` : ajouter, s'ils sont absents, porte, jalon, phase, réserve à la validation.

## 10. Réserves à la validation

- **JavaScript non testé automatiquement.** Les tests de la bibliothèque standard vérifient la structure de la page, pas le comportement du script (filtre, dépliage) : seul ET-T23, manuel, par JF, le couvre. Bloque : rien, mais la garantie est partielle.
- **Formats réels des spécifications possiblement divergents.** Les deux formes de questions de 3.4 sont connues ; d'autres peuvent apparaître. ET-T22, sur le dépôt réel, les révélera. Bloque : ET-T22.
- **Règle des 150 caractères : faux classements possibles.** Une question fermée qui garde un reste ouvert est classée fermée ; une question ouverte contenant « fermée par » dans ses 150 premiers caractères est classée fermée à tort. ET-T22 sur le dépôt réel les révélera, ainsi que la relecture des réserves de chaque spécification. Bloque : l'exactitude de la liste des questions ouvertes affichée (ET-R5).
- **Termes de glossaire à ajouter avant le code** (Q11). Bloque : l'écriture de `tools/etat.py`.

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

Modification du 2026-11-21 (hook Git, ET-R13, ET-T34 à ET-T38, Q5), à valider par JF. Le statut du document n'est pas modifié ; JF dit s'il doit repasser en brouillon.
