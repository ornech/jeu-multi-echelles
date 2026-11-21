# Composant d'outillage : état du projet (`docs/etat.html`)

- Statut : brouillon, à valider par JF
- Date : 2026-11-21
- Porte visée : aucune (outil de pilotage, hors noyau ; voir Q1)

## 1. Objet

Une page HTML autonome, `docs/etat.html`, générée par `python3 tools/etat.py`, montre à JF où en est le projet sans passer par un agent : phase en cours, portes franchies, étapes, compteurs, décisions, questions ouvertes. La page s'ouvre hors ligne (double-clic ou `xdg-open`) ; elle ne contient aucun script ni ressource externe. Le script n'utilise que la bibliothèque standard de Python, comme `tools/check_docs.py`, et ne maintient aucune donnée propre, à l'exception de la section décrite en 3.3.

## 2. Exigences couvertes

Cet outil ne couvre aucune exigence A ou B de `docs/architecture.md`. Ses propres exigences sont numérotées `ET-R1` à `ET-R12` ; elles précisent le principe de `CLAUDE.md` « Vérification » et la feuille de route (`docs/feuille-de-route.md`).

| Exigence | Énoncé | Source de données |
| --- | --- | --- |
| ET-R1 | Bandeau des phases 0 à 6 : phase en cours, portes franchies ; un clic (ou Entrée/Espace) sur une phase affiche ses livrables et les critères de sa porte. | `docs/feuille-de-route.md`, en-tête et sections « Phase N » |
| ET-R2 | Étapes de la phase en cours, avec l'état de chacune : acceptée, validée avec réserves, proposée, brouillon, à écrire, à faire. | section courante de la feuille de route (3.3) ; statuts des fichiers cités |
| ET-R3 | Compteurs : décisions par statut ; spécifications par statut ; cas d'usage validés ou retenus ; sources par statut (a-verifier, consultee, verifiee). | `docs/decisions/README.md` ; lignes « Statut » de `specs/**/*.md` ; `docs/sources.bib` |
| ET-R4 | Tableau des décisions, filtrable par statut. | `docs/decisions/README.md` |
| ET-R5 | Questions ouvertes et réserves à la validation, avec ce qu'elles bloquent. | sections « Questions ouvertes » et « Réserves à la validation » de `specs/**/*.md` |
| ET-R6 | Chaque état est dit en toutes lettres, jamais par la seule couleur. | — |
| ET-R7 | Navigation complète au clavier ; aucune action réservée à la souris. | — |
| ET-R8 | Aucune donnée nouvelle à maintenir, sauf la section de 3.3. | — |
| ET-R9 | Même entrées, même sortie, octet pour octet ; aucune date de génération (la date affichée est « Mise à jour » de la feuille de route). | — |
| ET-R10 | Tout texte lu dans un fichier est échappé avant d'entrer dans le HTML. | — |
| ET-R11 | Statut inconnu, fichier absent ou format illisible : message d'erreur précis (fichier, ligne, cause), code de sortie non nul, aucune page écrite ni modifiée. | — |
| ET-R12 | Page autonome : aucun `<script>` ni ressource externe (pas de CDN, pas de police distante, pas d'URL `http`). Les interactions reposent sur des éléments HTML natifs (`<details>`, ancres, formulaires, CSS). | — |

Le filtre de ET-R4 et l'affichage de ET-R1 doivent donc fonctionner sans script (voir Q6 sur ce compromis).

## 3. Entrées et sorties

### 3.1 Tableau

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | index des décisions | tableau Fichier / Sujet / Statut de `docs/decisions/README.md` |
| entrée | spécifications | ligne `- Statut : …` (3e ligne) de chaque `specs/**/*.md`, hors fichiers `_gabarit-*.md` ; sections « Questions ouvertes » et « Réserves à la validation » |
| entrée | bibliographie | champ `status` de chaque entrée de `docs/sources.bib` |
| entrée | feuille de route | date « Mise à jour », phase en cours, sections « Phase N » (objectif, livrables, porte), section courante (3.3) |
| sortie | page | `docs/etat.html`, UTF-8, un seul fichier |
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

## 4. Invariants

- **ET-I1** : la page ne contient ni balise `<script>`, ni attribut `on…=`, ni URL absolue, ni `<link>` ou `<img>` à source externe.
- **ET-I2** : deux exécutions sur les mêmes fichiers produisent des octets identiques ; la sortie ne dépend ni de l'heure, ni de l'ordre de lecture du système de fichiers (tri explicite), ni de la machine.
- **ET-I3** : tout texte issu d'un fichier est échappé (`&`, `<`, `>`, `"`, `'`) avant insertion ; aucune insertion brute.
- **ET-I4** : tout état affiché porte son libellé en toutes lettres dans le texte de la page ; la couleur est redondante.
- **ET-I5** : en cas d'erreur, `docs/etat.html` n'est ni créé ni modifié (écriture seulement après construction complète en mémoire).
- **ET-I6** : la somme des compteurs par statut est égale au nombre d'objets lus (décisions, spécifications, sources) ; aucun objet n'est compté deux fois ni omis.
- **ET-I7** : l'outil ne modifie aucun fichier source (lecture seule hors `docs/etat.html`).

## 5. Critères d'acceptation

Les tests utilisent `unittest` (bibliothèque standard) et des dépôts d'exemple minimaux dans `tests/tools/exemples/<cas>/`, qui reproduisent l'arborescence `docs/`, `specs/` (voir Q8 pour le chemin de la racine, passé en paramètre). Le script expose une fonction `build(root) -> str` et un `main(argv)`.

| Id | Exigence ou invariant | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| `ET-T01` | ET-R1 | Sur l'exemple nominal, la page contient sept éléments de phase (0 à 6), celui de la phase en cours est étiqueté « phase en cours » en toutes lettres, G0 « franchie le … ». | propriété |
| `ET-T02` | ET-R1 | Chaque élément de phase contient ses livrables et les critères de sa porte, lus dans la feuille de route d'exemple (la phase 6, « à définir après G5 », est affichée telle quelle). | propriété |
| `ET-T03` | ET-R2 | La section courante d'exemple produit les six états possibles, chacun écrit en toutes lettres, dans l'ordre de la colonne « Ordre ». | propriété |
| `ET-T04` | ET-R2, 3.3 | Un état déduit du statut du fichier cité est égal à celui de la famille attendue (spécification validée avec réserves ; décision acceptée ; brouillon). | propriété |
| `ET-T05` | ET-R3, ET-I6 | Les compteurs de l'exemple (décisions, spécifications, cas d'usage, sources) sont égaux aux valeurs attendues, et leur somme égale le nombre d'objets. | propriété |
| `ET-T06` | ET-R4 | Le tableau des décisions contient une ligne par décision de l'index, avec son statut en toutes lettres, et un filtre par statut qui fonctionne sans script (voir Q6). | propriété |
| `ET-T07` | ET-R5 | Les questions ouvertes et les réserves d'une spécification d'exemple apparaissent, rattachées à leur spécification, avec la mention de ce qu'elles bloquent quand le texte la donne ; une réserve sans mention de blocage est affichée « blocage non précisé ». | propriété |
| `ET-T08` | ET-R6, ET-I4 | Dans la page d'exemple, chaque élément portant une classe de couleur d'état contient aussi le libellé de cet état dans son texte. | propriété |
| `ET-T09` | ET-R7 | Tout élément interactif de la page est focalisable nativement (`<a href>`, `<summary>`, `<select>`, `<button>`) ; aucun `tabindex` positif ; aucun gestionnaire de souris seule. | propriété |
| `ET-T10` | ET-R9, ET-I2 | Deux appels de `build` sur le même exemple sont identiques octet pour octet ; l'ordre des fichiers fourni par un système de fichiers simulé (inversé) ne change pas la sortie. | métamorphique |
| `ET-T11` | ET-R9 | La page ne contient aucune date autre que celles lues dans les fichiers ; changer la date de la machine ne change pas la sortie (horloge neutralisée dans le test). | négatif |
| `ET-T12` | ET-R10, ET-I3 | Un exemple dont une décision, un sujet, une question et un titre de source contiennent `<script>alert(1)</script>` et `"&'` produit une page où ces textes sont échappés et où la balise n'apparaît pas. | négatif |
| `ET-T13` | ET-R11 | Un exemple avec un statut de décision inconnu (« approuvée ») donne un code non nul et un message contenant le fichier, la ligne et le statut fautif. | négatif |
| `ET-T14` | ET-R11 | Même contrat pour un statut de spécification inconnu et pour un statut de source inconnu (`verified`). | négatif |
| `ET-T15` | ET-R11 | Même contrat pour un fichier absent (`docs/sources.bib`, `docs/decisions/README.md`, `docs/feuille-de-route.md`), pour chacun des trois. | négatif |
| `ET-T16` | ET-R11 | Même contrat pour un format illisible : tableau de décisions sans colonne Statut ; section courante absente ; « Phase » hors de 0 à 6 ou différente de l'en-tête ; fichier cité en 3.3 inexistant ; « État » renseigné avec un fichier ; fichier non UTF-8. | négatif |
| `ET-T17` | ET-I5 | Sur chaque cas de ET-T13 à ET-T16, `docs/etat.html` préexistant reste inchangé (octets et date de modification), et absent il n'est pas créé. | négatif |
| `ET-T18` | ET-R12, ET-I1 | La page d'exemple ne contient ni `<script`, ni `on[a-z]+=`, ni `http://`, `https://`, `//cdn`, ni `src=` ou `href=` vers l'extérieur du document. | propriété |
| `ET-T19` | ET-R8, ET-I7 | Après exécution, l'arborescence d'exemple est identique à l'entrée, hors `docs/etat.html`. | propriété |
| `ET-T20` | ET-R8 | Le script n'importe que des modules de la bibliothèque standard (analyse de ses instructions `import`). | propriété |
| `ET-T21` | 3.2 | Chaque texte brut de la table 3.2 est classé dans la famille indiquée ; un texte voisin (casse, accent manquant) est rejeté. | propriété |
| `ET-T22` | ET-R1 à R5 | Sur le dépôt réel, `python3 tools/etat.py` se termine par le code 0 (test d'intégration, exécuté à part des exemples). | porte |

## 6. Cas limites

- La première ligne de `docs/feuille-de-route.md` commence aujourd'hui par quatre espaces (`    # Feuille de route…`) : le script doit tolérer ou signaler ce format ; à couvrir par ET-T16 (voir Q9).
- Le statut d'une décision peut citer plusieurs fichiers (`modifiée par A, B`) : tous doivent exister dans l'index.
- Un statut de spécification qui contient « avec réserves » mais sans section « Réserves à la validation » : erreur de cohérence (ET-T16).
- Une spécification sans section « Questions ouvertes » : zéro question, pas une erreur.
- Une porte sans critères (phase 6) : affichée « à définir ».
- Fichiers `_gabarit-*.md` : exclus des compteurs ; fichiers de `specs/outils/` : inclus.
- Dossier `specs/outils/` créé ; chemin absent de `specs/` (futur dépôt) : spécification lue seulement si le dossier existe, sauf `specs/noyau`, `specs/cas-usage`, `specs/regles` (voir Q1).
- Page très longue (une centaine de décisions) : la page reste lisible sans script (tableau, pas de pagination).
- Caractères non ASCII (accents, `×`, `≥`) : page en UTF-8 avec déclaration de jeu de caractères.

## 7. Questions ouvertes

Chacune porte une proposition, **à valider par JF**.

- **Q1** Dossier `specs/outils/` (nouveau, pour les spécifications d'outils de pilotage, distincts du noyau). Proposition : créer `specs/outils/` et l'ajouter à `CLAUDE.md` (organisation du dépôt) et au gabarit de contrôle de `tools/check_docs.py`. Bloque : l'emplacement final de ce fichier et la lecture de ses statuts par l'outil.
- **Q2** `docs/etat.html` versionné ou ignoré par git. Proposition : ignoré (`.gitignore`), regénéré localement ; raisons : fichier dérivé, bruit dans chaque commit, conflit avec ET-R9 si la feuille de route change sans régénération. Bloque : l'écriture de `.gitignore`.
- **Q3** Format de la section courante de la feuille de route (3.3) : tableau Ordre / Étape / Fichier / État, avec état déduit quand un fichier est cité. Proposition : celle de 3.3. Bloque : toute modification de `docs/feuille-de-route.md` et ET-T03, ET-T04, ET-T16. C'est la seule donnée nouvelle à maintenir à la main.
- **Q4** Vérification par `tools/check_docs.py` : signaler une page périmée (par exemple si `docs/etat.html` existe et que son contenu diffère de `build(root)`, ou si sa date de modification précède celle d'un fichier source). Proposition : ne rien ajouter à `check_docs.py` si Q2 retient « ignoré » (la page n'est pas dans le dépôt), sinon un avertissement, jamais une erreur. Bloque : la spécification d'une éventuelle évolution de `check_docs.py`.
- **Q5** Régénération automatique par un hook git. Proposition : non ; commande explicite `python3 tools/etat.py`, conformément à la règle « commandes explicites, pas de scripts opaques ». Bloque : rien d'immédiat.
- **Q6** Interactions sans script (ET-R12) : `<details>` pour l'affichage des phases ; filtre des décisions par ancres et `:target` ou par formulaire GET sans script. Le filtre sans script impose de pré-générer une vue par statut. Proposition : un jeu de liens « Tous · acceptée · proposée · … » vers des vues pré-générées dans la même page. Alternative à écarter ou retenir : autoriser un script en ligne minimal (contredit « aucun script »). Bloque : ET-T06 et ET-T09.
- **Q7** Vocabulaire de statut des spécifications : il n'existe pas de liste fermée dans `CLAUDE.md` ni dans un gabarit. Proposition : fixer les trois formes observées (3.2) et ajouter « proposée » seulement si JF la crée. Bloque : ET-T14, ET-T21.
- **Q8** Chemin du dépôt d'exemple et option de racine (`--root`). Proposition : `python3 tools/etat.py [--root DOSSIER]` ; sortie par défaut `docs/etat.html` sous la racine. Bloque : ET-T10 et suivants.
- **Q9** Première ligne de la feuille de route indentée de quatre espaces : corriger le fichier (proposition) ou tolérer. Bloque : ET-T16.
- **Q10** Ce qu'une question ou une réserve « bloque » : le texte actuel des spécifications le dit en prose libre. Proposition : extraction de la phrase après « Bloque : » ou « Bloquant : » quand elle existe, sinon « blocage non précisé » (ET-T07) ; pas de balisage nouveau. Bloque : ET-T07.
- **Q11** Glossaire : les termes « porte », « jalon », « phase », « réserve à la validation » sont utilisés ; vérifier leur présence dans `docs/glossaire.md` avant tout code. Bloque : écriture du script.

## 8. Sources

Aucune règle de jeu ; aucune source bibliographique requise. Les exigences découlent de `CLAUDE.md` (statuts, vérification) et de `docs/feuille-de-route.md`.
