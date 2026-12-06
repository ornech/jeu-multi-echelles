# Composant : plan et aménagement d'une classe de vaisseau

- **Statut** : validée par JF (2026-12-06)
- **Date** : 2026-12-06
- **Porte visée** : travaux du client sous dérogation (`C3`)
- **Décision servie** : `docs/decisions/2026-12-06-fonctions-et-objets-installes.md` (proposée)
- **Suppose** : `specs/noyau/classes-et-prereglages.md`, `specs/noyau/bord-du-vaisseau.md`, `specs/noyau/amenagement-des-classes.md`
- **Remplace pour le flux de travail** : la génération ASCII et l'assemblage automatique des pièces
- **Source des règles** : aucune ; données et affichage de conception

## 1. Objet

Ce composant permet de concevoir une classe de vaisseau dans Godot, de
visualiser son intérieur et de transmettre au chargeur Rust un plan proposé.
JF peut modifier directement les pièces, les portes et les objets installés,
puis vérifier le résultat dans le client.

Le plan décrit la géométrie et la circulation. Les fonctions du vaisseau sont
portées par des systèmes embarqués ou des modules installés, qui peuvent être
placés dans n'importe quelle pièce compatible. Une catégorie fonctionnelle ne
crée jamais une pièce à elle seule.

Le prototype `tools/deck` reste une référence visuelle ; son plan codé en dur,
ses états locaux, ses sons et ses démonstrateurs ne deviennent pas la source
du monde.

## 2. Périmètre

### Inclus

- pièces rectangulaires du plan ;
- portes intérieures et extérieures ;
- axe longitudinal et symétrie transversale déclarée pour une classe ;
- aperçu de la coque et des pièces ;
- aménagement propre à une classe ;
- objets installés, meubles, placards et équipements affichés ;
- association d'un écran à l'objet qui le déclare ;
- export d'une proposition de plan vers le chargeur Rust ;
- deux variantes visuelles du Polo, dont une compacte.

### Exclu

- comportement de l'électricité ;
- production, stockage et répartition de l'énergie ;
- panne, incendie et états des systèmes ;
- changement d'équipement en cours de jeu ;
- objets cassables ou déplaçables par le joueur ;
- pièces rondes ;
- génération automatique de plans ;
- plan ASCII comme flux de production.

## 3. Données de la classe

La fiche de classe conserve ses dimensions de coque, ses catégories
fonctionnelles, ses emplacements de systèmes, ses places de modules et son
plan géométrique validé.

Le plan contient :

- des pièces identifiées ;
- le genre visuel de chaque pièce ;
- leur rectangle en mètres entiers ;
- les portes intérieures et extérieures ;
- les règles géométriques propres à la classe, dont la symétrie transversale
  si elle est déclarée.

Le plan ne déduit pas de pièce à partir des catégories. Une pièce `engine_room`
peut contenir plusieurs objets de catégories différentes. Une pièce
`cargo_hold` peut contenir une soute et ses caissons sans devenir une pièce
`system_room`.

## 4. Aménagement Godot

Une scène `client/interieurs/<classe>.tscn` représente l'aménagement visuel
d'une classe.

La scène comprend une racine d'aménagement, un nœud par pièce, un nœud par
porte, des nœuds d'objets installés et de mobilier comme enfants de leur
pièce, ainsi que les lumières et réglages visuels.

Chaque objet installé porte au minimum :

- son identifiant ou sa sorte ;
- la pièce qui le contient ;
- sa position et sa taille ;
- son apparence ;
- son caractère solide ou traversable ;
- le cas échéant, son identifiant d'interaction ;
- le cas échéant, l'écran déclaré par sa fiche.

L'éditeur doit permettre de :

1. charger le plan officiel de la fiche ;
2. modifier les rectangles et les portes ;
3. ajouter, déplacer et redimensionner les objets ;
4. afficher le même rendu que la vue de bord ;
5. vérifier les débordements, les chevauchements et les portes bloquées ;
6. produire un fichier temporaire de proposition ;
7. appeler directement le chargeur Rust ;
8. écrire uniquement les données acceptées après confirmation explicite.

Le plan reçu dans le message `aboard` reste prioritaire sur la scène. La scène
fournit l'aménagement visuel ; elle ne peut pas inventer une pièce absente du
plan reçu.

## 5. MFD et objets

Un MFD est ouvert parce qu'un objet installé le déclare, ou parce qu'il est
déclaré comme écran commun par le protocole. Le genre de la pièce ne suffit
jamais à créer un MFD.

Exemples :

- un ordinateur de navigation déclare l'écran de navigation ;
- un système de propulsion déclare l'écran de propulsion ;
- le système électrique déclarera l'écran électrique dans sa propre
  spécification ;
- un module de soute peut déclarer un écran consultable à son emplacement.

Cette spécification ne définit pas encore les états ou les actions de ces
écrans.

## 6. Polo compact

La proposition visuelle de référence est :

| Élément | Rectangle |
| --- | --- |
| Cockpit centré à l'avant | `[0, 2, 3, 5]` |
| Sas central | `[3, 3, 1, 3]` |
| Cabine bâbord | `[5, 1, 2, 2]` |
| Salle commune | `[4, 3, 4, 3]` |
| Cabine tribord | `[5, 6, 2, 2]` |
| Soute centrale, deux caissons | `[8, 0, 5, 9]` |
| Salle des machines arrière | `[13, 3, 5, 3]` |

La coque proposée mesure 18 × 9 m. La symétrie transversale est autour de
`y = 4,5`. Les volumes et les accès extérieurs sont organisés en miroir ; le
sas possède deux ouvertures extérieures symétriques et la soute deux vantaux
cargo symétriques. Les portes intérieures destinées aux personnes font 1 × 1
m, à l'exception des portes du sas et des passages techniques définis par les
données de la classe. La console du cockpit est installée dans l'avancée
demi-hexagonale vitrée ; elle peut donc se trouver hors du rectangle de la
pièce, mais entièrement dans le polygone de cette avancée. Cette avancée est
également praticable : le joueur et les PNJ peuvent franchir le trait de la
cloison avant et atteindre le bord du nez.

## 7. Invariants

- **PA-I1.** Une catégorie fonctionnelle ne crée aucune pièce automatiquement.
- **PA-I2.** Un objet installé est rattaché à une pièce.
- **PA-I3.** Le plan reçu du serveur est la géométrie utilisée en jeu.
- **PA-I4.** L'éditeur et la vue de bord utilisent le même code de rendu.
- **PA-I5.** Un écran provient d'un objet qui le déclare, jamais du seul genre
  d'une pièce.
- **PA-I6.** Une modification refusée ne change aucune fiche de catalogue.
- **PA-I7.** La variante Polo compacte respecte la symétrie transversale
  déclarée.
- **PA-I8.** Aucun plan de production ne dépend d'une grille ASCII ou d'un
  générateur automatique de pièces.

## 8. Critères d'acceptation

| Id | Exigence | Test |
| --- | --- | --- |
| PA-T01 | PA-I1 | Une classe dont toutes les catégories sont vraies peut avoir moins de pièces que de catégories. |
| PA-T02 | PA-I2 | Deux objets de catégories différentes peuvent être placés dans la même salle des machines. |
| PA-T03 | 4 | Un objet placé dans une pièce apparaît à la position et à la taille de la scène. |
| PA-T04 | 4 | Un objet qui déborde d'une pièce ou bloque une porte est refusé ou signalé. |
| PA-T05 | PA-I3 | Une scène d'aménagement ne peut pas ajouter au client une pièce absente du message `aboard`. |
| PA-T06 | PA-I5 | Un MFD est disponible lorsque l'objet qui le déclare est installé, indépendamment du genre de sa pièce. |
| PA-T07 | PA-I6 | Une vérification refusée laisse la fiche de classe inchangée. |
| PA-T08 | PA-I7 | Le plan compact du Polo est invariant par réflexion autour de son axe transversal. |
| PA-T09 | PA-I8 | Aucun test de production du plan n'appelle le parseur ASCII ou un générateur automatique de pièces. |
| PA-T10 | 4 | L'aperçu Godot du Polo et le rendu de la vue de bord utilisent les mêmes pièces, portes et objets. |

## 9. Questions ouvertes

- format définitif des objets installés dans la fiche de classe ou dans la scène ;
- liste des interactions autorisées par type d'objet ;
- spécification de l'électricité et de son écran ;
- pièces rondes et circulation non rectangulaire.

## 10. Statut

Cette spécification est proposée. Aucun code de production ne doit être écrit
sur sa base avant validation de JF et mise en cohérence des décisions qu'elle
remplace.
