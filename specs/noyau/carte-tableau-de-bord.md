# Composant : tableau de bord d'une station et d'un vaisseau (outil de développement)

- Statut : validée par JF le 2026-11-28 (question fermée) ; code fait le 2026-11-28 (TB-T01 à T09)
- Date : 2026-11-28
- Porte visée : aucune (travail anticipé, comme la carte)
- Décision servie : `docs/decisions/2026-11-28-prehistoire-sans-graines.md` (acceptée)
- Complète `specs/noyau/prehistoire-histoire-et-carte.md`, dont il remplace le §3.4 (valeurs, courbes) pour l'affichage
- Origine : demande de JF du 2026-11-28 (la fiche « ne fait pas vraiment dashboard ») ; réponses du même jour à des questions fermées : panneau droit élargi, tuiles et courbes

## 1. Objet

Quand une station ou un vaisseau est sélectionné et qu'une histoire est chargée, le panneau droit de la carte devient un tableau de bord à la date affichée. L'outil montre la vérité du monde ; il n'est jamais une surface de jeu.

Hors périmètre : vaisseaux en vol, destination et position en route (deuxième brique de la préhistoire) ; tableau de bord d'un astre ; actions sur le monde.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| A12 | `docs/decisions/2026-11-20-internationalisation.md` |
| la carte lit des fichiers, sans connexion | `docs/decisions/2026-11-26-carte-3d-et-priorites.md`, D1 |
| valeurs et courbes d'une station | `specs/noyau/prehistoire-histoire-et-carte.md`, §3.4 |

## 3. Comportement

### 3.1 Panneau

| Sélection | Panneau droit |
| --- | --- |
| station ou vaisseau, histoire chargée | tableau de bord, élargi (largeur réglable) |
| astre, ou sans histoire | fiche et largeur actuelles |

Le tableau de bord défile s'il dépasse la fenêtre. De haut en bas : en-tête, fait choisi dans le fil s'il y en a un, tuiles, simplifications provisoires.

### 3.2 Tuile et mesure

Une **tuile** est un cadre titré. Une **mesure** y montre :

| Élément | Règle |
| --- | --- |
| valeur | en grand : le dernier point à la date affichée ou avant |
| écart | différence avec la valeur sept jours plus tôt, signée, avec ▲, ▼ ou = ; absent si cette date précède l'histoire |
| courbe | toute l'histoire, entre la plus petite et la plus grande valeur, toutes deux écrites ; une série constante est tracée à mi-hauteur ; repère à la date affichée |

Hors de l'histoire, la tuile le dit : ni valeur, ni écart, ni repère.

### 3.3 Station

En-tête : nom, corps.

| Tuile | Contenu |
| --- | --- |
| caisse | une mesure : solde |
| population, une par catégorie | deux mesures : adultes, enfants |
| bien, une par bien du marché | deux mesures : stock, prix ; la demande non servie, mise en évidence, si elle n'est pas nulle |
| à quai | les vaisseaux amarrés à la date affichée ; un clic sélectionne le vaisseau |

### 3.4 Vaisseau

En-tête : nom, immatriculation, type, propriétaire, pavillon ; station d'amarrage à la date affichée (un clic la sélectionne), ou « pas à quai ».

| Tuile | Contenu |
| --- | --- |
| carburant | une mesure : quantité à bord ; la capacité du réservoir et une barre de remplissage |
| soute | un cadre par caisson : bien, quantité, capacité, barre de remplissage et station destinataire, ou « vide » |
| caractéristiques | masse des modules, poussée, vitesse d'éjection : valeurs que donne le noyau (`specs/noyau/cargaison.md`, §3.3) |
| systèmes | par catégorie de système, les modules installés et leur état ; un état autre que « opérationnel » est mis en évidence |

### 3.5 Fichier d'histoire, version 2

Le lanceur ajoute la partie `vaisseaux`, déduite du FactLog comme les autres :

| Contenu | Détail |
| --- | --- |
| par vaisseau immatriculé | identifiant, nom, immatriculation, type, pavillon, nom du propriétaire |
| caractéristiques | masse, poussée, vitesse d'éjection, capacité du réservoir, capacité d'un caisson ; absente si aucun module ne la déclare |
| systèmes | catégorie ; modules installés : modèle et état |
| points | à l'immatriculation puis à chaque changement : station d'amarrage ou aucune, carburant à bord, contenu de chaque caisson |

Un point donne l'état après tous les faits de son instant. La carte refuse la version 1 et, pour la partie ajoutée, les mêmes causes qu'au §3.4 de la spécification complétée, vaisseau inconnu compris ; elle garde alors le reste.

### 3.6 Libellés et réglages

Types de vaisseaux, modèles de modules, catégories de systèmes, états et pavillons ont leur libellé dans le fichier `.po` de la carte ; sans libellé, l'identifiant est affiché. Largeurs, hauteurs, tailles de texte et couleurs sont dans `display_settings.json`, DÉCISION DE CONCEPTION.

## 4. Simplifications

Aucune n'est ajoutée. Le tableau de bord reprend celles du noyau qu'il montre : l'état d'un module est ignoré dans les caractéristiques (`specs/noyau/cargaison.md`, §3.3).

## 5. Invariants

- **TB-I1** La carte ne calcule aucune conséquence : hors les valeurs lues, elle ne produit que la différence de deux valeurs, les extrêmes d'une série et la part remplie d'une capacité.
- **TB-I2** Aucun nom ni identifiant du monde dans le code du lanceur ni de la carte, hors les types de faits que le lanceur lit.
- **TB-I3** Chaque valeur d'un point de vaisseau est celle que donne le noyau à cet instant.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| TB-T01 | 3.5, TB-I3 | Sur un monde fictif où le carburant, les caissons et l'amarrage changent, chaque vaisseau et chaque point égalent ce que donne le noyau. | propriété |
| TB-T02 | 3.1 | Le panneau est élargi pour une station ou un vaisseau avec histoire, et inchangé pour un astre ou sans histoire. | exemple |
| TB-T03 | 3.2, 3.3 | À des dates tirées au hasard, chaque tuile de station montre la valeur et l'écart attendus. | propriété |
| TB-T04 | 3.2 | Chaque courbe passe par les points entre ses extrêmes écrits, une série constante à mi-hauteur, avec le repère à la date. | propriété |
| TB-T05 | 3.4 | À des dates tirées au hasard, le tableau d'un vaisseau montre son amarrage, son carburant, ses caissons, ses caractéristiques et ses systèmes. | propriété |
| TB-T06 | 3.3, 3.4 | Un clic sur un vaisseau à quai le sélectionne, et un clic sur sa station revient à elle. | exemple |
| TB-T07 | 3.2 | Hors de l'histoire, aucune valeur, aucun écart ni repère. | exemple |
| TB-T08 | 3.5 | La version 1 et chaque cause de refus de la partie ajoutée donnent leur message et gardent le reste. | négatif |
| TB-T09 | 3.6 | Chaque type de vaisseau, modèle, catégorie de système, état et pavillon du monde de référence a son libellé. | propriété |

Les tests de la carte qui portent sur les valeurs et les courbes de l'ancienne fiche (PH-T09 à T11) sont adaptés à ces règles.

## 7. Termes à ajouter au glossaire avec le code

tableau de bord (`dashboard`), tuile (`tile`), mesure (`measure`).

## 8. Choix techniques à la réalisation

| Point | Choix |
| --- | --- |
| courbe | chaque valeur est tracée en palier jusqu'au point suivant, puis jusqu'à la fin de l'histoire : la courbe suit la règle de la valeur affichée, et une valeur qui n'a jamais changé reste visible |
| avant le premier point d'une série | « — », sans écart |
| modules d'un système | les modèles identiques dans le même état sont comptés ensemble |
| unités | quantités et carburant en tonnes, monnaie en crédits, prix en crédits par kilogramme |
| vaisseau à quai absent de la carte | son bouton est montré, inactif |
| §3.5, « vaisseau inconnu compris » | sans objet : aucune partie du fichier ne désigne un vaisseau par renvoi |
| §3.6 | les propriétés et leurs unités ont aussi leur libellé, vérifié par TB-T09 |
| noyau | `Replay` relit un FactLog et répond sur les vaisseaux : le lanceur ne recalcule rien |

## 9. Sources

Aucune : l'outil ne porte ni règle de jeu ni technique à justifier.
