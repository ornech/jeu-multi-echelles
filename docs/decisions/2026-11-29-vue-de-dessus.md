# Décision : la vue de dessus remplace la coupe pour l'intérieur d'un vaisseau

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29), modifiée par `docs/decisions/2026-11-30-vue-trois-quarts-du-vaisseau.md` (VD1 seulement) ; déclencheur fixé par `docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md`
- **Modifie** : `2026-11-20-interface-visualisation.md`, §1 seulement, à l'acceptation ; `docs/experience-joueur.md`, statut de la question 3.1, à l'acceptation
- **Concerne** : `2026-11-26-client-godot.md` (C3 : une nouvelle vue exige une décision de JF) ; `2026-11-20-frontiere-client.md` §2 (décor assemblé à partir des données) ; `2026-11-29-mfd-et-installations-de-bord.md` (IB4, IB5 : une installation se consulte sur place) ; `2026-11-29-vue-du-vaisseau.md` (autre vue, écran DATA)
- **Origine** : message de JF du 2026-11-29 (vue du dessus, décor immersif, sans 3D de haut vol) et réponses aux questions fermées du même jour : intérieur vu de dessus ; 2D en couches ; recette d'apparence côté client ; assets CC0 avec provenance ; la vue de dessus remplace la coupe
- **Raison du changement** : JF veut voir l'intérieur d'un vaisseau de dessus, avec des éléments de décor immersifs et sans 3D lourde ; il choisit que cette vue remplace la coupe latérale.

## 1. Problème

`2026-11-20-interface-visualisation.md`, §1, a choisi la vue en coupe latérale comme point de vue de l'intérieur. JF demande une vue du dessus, avec du décor, techniquement légère. Une nouvelle vue du client exige une décision de JF au titre de C3 de `2026-11-26-client-godot.md`. Le catalogue ne porte aucune forme, aucune position ni aucune couleur : l'apparence n'existe pas encore.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| VD1 | L'intérieur d'un vaisseau se voit en **plan, de dessus**, à la place de la coupe latérale. |
| VD2 | Le rendu est en **2D en couches** : sprites, ombres et lumières peintes ou en calques ; aucun moteur 3D à l'exécution. |
| VD3 | L'apparence des pièces est décrite par une **recette côté client** ; les données du monde ne changent pas. |
| VD4 | Les assets sont sous licence **CC0**, avec une fiche de provenance (auteur, URL, licence, date, empreinte). |
| VD5 | Le dossier « Ultimate Modular Sci-Fi - Feb 2021 » (Quaternius) fourni par JF le 2026-11-29 est la première source retenue ; son `License.txt`, fourni par JF le 2026-11-29, déclare **CC0 1.0 Universal** [@quaternius2021scifi]. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| portée | seule la section 1 de `2026-11-20-interface-visualisation.md` change ; A15, §4 (« aucun élément purement décoratif ») et §5 (panneaux) restent entiers |
| étendue | la décision couvre l'intérieur d'un **vaisseau** ; la coupe des stations et les autres usages restent en l'état jusqu'à une décision sur leur vue |
| contenu du plan | un pont à la fois ; le choix du pont, la superposition des calques et le déplacement du personnage restent à spécifier |
| installations | le plan rend visible la règle IB5 : une installation se consulte à son emplacement, et le personnage s'y rend |
| décor | les effets (lumière, poussière, reflets) sont de l'affichage ; tout objet physique reste une entité du monde, donc vient du serveur (§4) |
| assets 3D | les fichiers `.blend`, `.fbx` et `.obj` sont rendus en sprites hors du jeu ; le jeu ne charge aucune 3D |
| choix global | cette décision tranche le rendu de cette vue, pas le choix 2D ou 3D de la ligne « Technologie du client » de `docs/feuille-de-route.md` |
| recette | trame par classe et ancrages normalisés, un sprite par sorte d'emplacement ; la forme exacte reste à spécifier |

## 4. Ce que cette décision ne dit pas

Le contenu exact de la vue, la forme du message, la trame de chaque classe, la fabrication des sprites et les tests : à écrire juste à temps, en une spécification courte validée par JF. Aucune spécification ni aucun code avant l'acceptation de cette décision.

## 5. Points ouverts

| Sujet | Question |
| --- | --- |
| provenance | emplacement et format de la fiche de provenance des assets |
| ponts | pont affiché, superposition, déplacement du personnage entre ponts |
| recette | format de la trame et test qui vérifie que chaque identifiant catalogué a une apparence |
| déclencheur | phase 5 (ligne « Technologie du client ») ou dérogation accordée par JF |

## 6. Conséquences

| Fichier | Dépendance | Action |
| --- | --- | --- |
| `2026-11-20-interface-visualisation.md` | §1, point de vue | statut seul : « acceptée, modifiée par » cette décision, à l'acceptation ; le texte daté n'est pas réécrit |
| `docs/experience-joueur.md` | question 3.1, statut | renvoi à cette décision, à l'acceptation |
| `docs/feuille-de-route.md` | ligne « Technologie du client » ; sujets écartés du client | ajouter la vue de dessus comme sujet couvert, à l'acceptation |
| `docs/glossaire.md` | « vue en coupe », « générateur de décor » | ajouter « vue de dessus » et le terme de la recette avant le code |
| `docs/sources.bib` | pack d'assets | entrée `quaternius2021scifi` ajoutée, statut `a-verifier` |
| `specs/` | aucune spécification de cette vue | à écrire juste à temps, 3 000 mots au plus |
| `docs/architecture.md` | §11, direction artistique | aucune : la direction artistique reste ouverte |

## 7. Modification de la feuille de route (à appliquer après acceptation)

1. **Sujets planifiés, ligne « Technologie du client »** : ajouter le renvoi à cette décision pour la vue de l'intérieur d'un vaisseau.
2. **Client Godot, sujets écartés** : ajouter une ligne « Vue de dessus de l'intérieur d'un vaisseau », couverte par cette décision, avec le déclencheur à fixer par JF.
