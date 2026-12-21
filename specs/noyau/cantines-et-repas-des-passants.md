# Cantines et repas des passants

- Statut : consolidation de l'essai validé par JF le 21 décembre 2026 dans la conversation sur les cantines.
- Source : CHOIX FICTIF pour les dispositions ; DÉCISION DE CONCEPTION pour la présentation locale des repas.
- Périmètre : client Godot, en complément de `specs/noyau/ports-compacts.md`.

## Besoin validé

Une même scène de cantine offre plusieurs dispositions de tables et de banquettes. Les passants viennent au service, prennent un plateau, s'assoient à une place accessible, mangent, puis rapportent leur plateau vide et reprennent leur circulation.

## Mobilier

Les scènes `client/lieux/cantine.tscn` et `client/lieux/compact_cantine.tscn` gardent leur enveloppe, leurs accès et leur mobilier de service. Elles fournissent les modèles de table et de banquette ; les centres et les orientations des groupes sont lus dans `client/data/canteen_layouts.json`. Chaque table conserve deux banquettes. Trois dispositions sont proposées pour chaque taille.

Le compositeur injecte l'identité du port et du module. Le choix de présentation est déterministe, indépendant des visites et de l'ordre de chargement. Une disposition explicite permet la comparaison dans l'aperçu. Le placement du mobilier précède la rotation du module entier.

Les meubles restent dans la pièce, sans chevauchement. Le chemin entre l'entrée et le comptoir reste praticable et chaque banquette dispose d'un point d'accès atteignable depuis le service. Les validations couvrent les deux tailles, les trois dispositions et les quatre rotations.

## Repas

Le contrôleur reçoit le plan, les pièces concernées, les paramètres de présentation et les fonctions de navigation. Les points de service, de retour, d'accès et d'assise viennent du mobilier réel. Une banquette reçoit une réservation locale au plus ; si aucune place n'est disponible, le passant poursuit son parcours. Le service accueille une personne à la fois, sans file physique dans cette présentation.

Assis, le personnage fait face au bord de la table. Le plateau est entièrement sur la surface de la table, à un emplacement fixe devant sa place, indépendant de l'orientation précédente de sa marche. Un geste de cuillère alterne entre l'assiette et la bouche. La quantité dessinée de nourriture diminue pendant le repas. Au lever et jusqu'au retour du plateau, les plats restent visibles et vides.

Un tir, un combat, un KO, un décès, la disparition du passant ou une reconstruction de navigation annulent l'activité et libèrent les réservations. Un convive assis reprend la marche depuis son point d'accès praticable. Lors d'un changement de vue, il est restauré debout et le repas n'est pas repris.

Les durées et distances d'approche sont des paramètres locaux dans `client/data/canteen_activity.json`. Cette animation ne consomme aucun stock et n'émet aucune intention économique ni aucun fait serveur. La consommation du stock relève de la cohorte agrégée des habitants de la station, côté serveur, comme JF l'a précisé lors de la validation. Les PNJ visibles ne déclenchent aucune consommation individuelle supplémentaire. Le module n'ajoute pas de règle sur la faim ou l'alimentation.

## Aperçu et limites

`client/canteen_preview.tscn` montre les mêmes modules, avatars et contrôleur que le port. Ses commandes permettent de comparer taille et disposition, mettre en pause, accélérer, interrompre par un tir et recommencer. Ses textes utilisent le catalogue de langue du client.

La portée conservée est la présentation du client actuel. Le choix de mobilier n'est pas encore enregistré dans la fiche persistante du lieu : il ne remplace pas le générateur de fiches ni la fixité définis par `docs/decisions/2026-11-20-generation-des-lieux.md`. La modification d'un lieu matérialisé par des faits du monde reste hors de ce module. Le noyau et le protocole restent ceux existants.

## Vérification de consolidation

`client/tests/canteen_suite.gd`, appelé par la suite habituelle `client/tests/run_tests.gd` et par le lanceur ciblé `client/tests/passer_canteen.gd`, vérifie :

- les 24 combinaisons de taille, disposition et rotation, leurs passages et chaque place accessible ;
- le déterminisme du mobilier, ses limites et l'absence de recouvrement ;
- les réservations, leur saturation et leur libération ;
- un cycle complet de repas, le plateau réellement dessiné sur la table, le mouvement de la main, la diminution de nourriture et les plats vides au retour ;
- l'interruption d'un repas par un tir et le retour sur du sol praticable ;
- les changements de taille et de disposition dans l'aperçu et leurs traductions.

La revue de code mort est limitée aux fichiers de l'essai : aucun nouvel élément inutilisé relevé. La revue des doublons relève le dessin du plateau dans `client/deck/avatar.gd` et dans `client/deck/deck_drawing.gd` ; le premier accompagne les personnages, le second les tables du vaisseau. Ils sont conservés sans déduplication automatique. Les choix validés ne modifient aucune décision acceptée.
