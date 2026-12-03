# Composant : outil d'édition du monde (interface graphique)

- Statut : proposée, à valider par JF
- Date : 2026-12-02
- Porte visée : G3
- Origine : demande de JF du 2026-12-02 (« une interface graphique permettant d'agir directement sur les données dont on débat », ergonomique, très visuelle, « pas de listing interminable »)

## 1. Objet

Agir sur les données du monde (États, organisations, attitudes, droits de douane, règles d'engagement, répartition de la population, classes de vaisseaux) sans lire de liste. L'outil n'écrit jamais en base : chaque action émet un fait de modification (`specs/noyau/etats-marines-et-attitudes-de-depart.md`, §6), validé par le noyau, rejouable et annulable.

## 2. Principe d'ergonomie

Jamais plus d'une dizaine d'éléments en texte. Le reste se montre par la forme : position, taille, couleur, intensité. Une information utile doit se voir sans clic ; le détail s'ouvre sur sélection.

## 3. Vues

| Vue | Ce qu'on voit | Ce qu'on y fait |
| --- | --- | --- |
| Carte des relations | Graphe : un nœud par État ou grande organisation (taille = habitants), un arc par attitude (couleur de l'alliance au conflit ouvert, flèche = sens) | Cliquer un arc pour changer l'attitude ; glisser d'un nœud à l'autre pour en créer une |
| Carte du système | Lune, Mars, orbite terrestre, ceinture ; zones colorées par État ; flottes en points | Sélectionner un territoire ou une flotte ; voir qui contrôle quoi |
| Fiche d'une entité | Panneau latéral : jauges (population, flotte, droits), curseurs de douane, mini-graphe de ses attitudes | Régler un droit de douane au curseur ; changer son rattachement |
| Matrice d'engagement | Grille postures × attitudes, cases colorées ; une case = une règle d'engagement | Cliquer une case pour poser, changer ou retirer une posture ; seuil au curseur |
| Répartition | Barres empilées par lieu (affiliés, civils), anneaux par famille d'organisation | Voir l'équilibre ; déplacer une valeur au curseur, totaux recalculés |
| Classes de vaisseaux | Classes par rôle ; classe sélectionnée avec ses caractéristiques, emplacements, systèmes et modules | Corriger une classe et prévisualiser la modification avant son application |
| Historique | Frise des faits de modification, filtrable par entité | Annuler un fait ; comparer deux dates |

## 4. Règles de l'outil

- **Aperçu avant application** : toute modification montre sa conséquence (arcs, totaux, incohérences de règles d'engagement) avant d'émettre le fait.
- **Contrôle** : une valeur incohérente (« ouvrir le feu » en neutralité, population négative, totaux qui ne tombent pas juste) est refusée avec la raison affichée sur l'élément.
- **Un fait par action** ; auteur et motif obligatoires (le motif se choisit dans une courte liste ou se saisit).
- **Lecture seule par défaut** ; l'édition est un mode explicite.
- **Chaîne affichable** : aucune chaîne en dur ; clés de libellé (internationalisation, A12).

## 5. Correction d'une classe de vaisseau

L'outil permet de corriger les caractéristiques d'une classe et d'en transmettre la modification au moteur par un fait de définition mis à jour. La correction est soumise aux contrôles de la fiche et du noyau ; l'outil n'écrit pas directement en base.

Selon `specs/noyau/catalogue-du-monde.md`, section 3, la nouvelle définition s'applique aux créations postérieures à son tick. Les vaisseaux existants ne changent que par un fait explicite. L'aperçu distingue donc la classe modifiée des vaisseaux déjà créés, sans leur appliquer automatiquement la correction.

## 6. Questions ouvertes

1. Technologie : Godot, comme le client, avec un agent Rust local qui émet les faits (recommandé : mêmes outils que `tools/deck`), ou application web.
2. Ordre des vues : je recommande carte des relations, puis fiche d'entité avec douane, puis matrice d'engagement, puis les trois autres.
3. Les faits de modification et leurs noms n'existent pas encore ; leur spécification précède le code.
4. Présentation et contrôles détaillés des classes et préréglages ; traitement, par faits explicites, des vaisseaux existants et des équipements devenus incompatibles.
