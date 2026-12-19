# Ports compacts et accès aux kiosques

- Statut : consolidation des demandes de JF du 17 décembre 2026 dans la conversation sur la taille des stations et bases.
- Source : DÉCISION DE CONCEPTION ; dimensions de présentation provisoires dans les scènes et les données de recette.
- Remplacée, pour le hall, les kiosques, l'anneau et l'ascenseur, par `docs/decisions/2026-12-18-station-par-croissance.md` : le port n'a plus de hall ni de kiosques ; les comptoirs de faction sont dans les locaux « comptoir ». Le texte ci-dessous reste comme historique.
- Complète `specs/noyau/plans-des-lieux.md`, `specs/noyau/commandes-passants-et-boutiques-du-hall.md` et `specs/noyau/accueil-commercial-police-et-ambiance.md`. Les dispositions ci-dessous remplacent leur description antérieure de l'accueil et des entrées de boutiques.

## Répartition

Le port conserve les services de sa recette, ses quais, leurs coursives et leurs dégagements. Les services publics sont concentrés dans le grand hall ; des zones marchandes directement adjacentes accueillent les boutiques et les bars. Les services qui exigent un local fermé, notamment la clinique, le dortoir, l'atelier et les locaux de police, restent dans des pièces adjacentes. La répartition n'allonge pas une succession de couloirs pour installer des pièces espacées.

L'intérieur du hall est utilisé par des rangées de kiosques, avec allées publiques et accès périphériques praticables. Les rangées sont dimensionnées à partir des kiosques réellement présents, même lorsque les kiosques de service et de faction ont des dimensions différentes. Les kiosques ne se recouvrent pas. Les comptoirs de faction sont mitoyens, avec huit emplacements au plus dans la présentation actuelle. Leur absence d'offres n'empêche pas l'interaction avec leur vendeur ou leur terminal ; elle laisse leur catalogue vide.

La recette choisit des variantes compactes de hall, de zone marchande et de local. Les dimensions sont celles des scènes Godot et de leurs fiches générées, jamais une seconde géométrie écrite dans le générateur. L'implantation compacte est optionnelle pour conserver la lecture des recettes historiques. Le décompte des services inclut les kiosques intégrés au hall et aux zones marchandes.

## Accueil enregistré

Le plan matérialisé déclare son module d'accueil public par `public_hall`. Le serveur et le client respectent ce module pour les services et les personnages d'accueil. Les nouveaux ports choisissent leur hall central ; en orbite, celui-ci est dans l'anneau, le moyeu gardant les quais et l'accès par ascenseur. L'anneau et le moyeu restent reliés par cet ascenseur seulement.

Un plan historique sans ce champ conserve son comportement antérieur : hall central au sol, moyeu en orbite lorsqu'il est déclaré. Un accueil explicite prime sur cette déduction. Aucun plan déjà enregistré n'est régénéré pour lui appliquer les nouvelles dimensions. La lecture de l'accueil doit être identique après restauration du noyau.

## Comptoirs et circulation

Chaque comptoir est à l'intérieur du kiosque, contre sa porte d'entrée, et couvre toute sa largeur intérieure. Une plaque mate, légèrement usée et fixée au guichet porte son nom ; les noms des factions sont conservés et les comptoirs génériques sont numérotés. La plaque n'est ni lumineuse ni dessinée comme une enseigne flottante. Il ferme l'accès des passants et du joueur à l'espace du personnel. Le vendeur reste derrière le comptoir et fait face au côté public. La même géométrie est conservée après chacun des quatre quarts de tour possibles.

Depuis l'allée, la portée d'interaction se mesure jusqu'à la surface accessible du comptoir ou du terminal. Les deux actions restent sélectionnables séparément ; le terminal reste utilisable lorsque le vendeur est mort. Les copies de kiosques déclarées comme comptoirs commerciaux conservent leurs deux interactions existantes ; les autres services n'acquièrent pas d'action commerciale. Un comptoir éloigné ne devient pas interactif du seul fait de sa largeur.

Les arrivées du joueur, les apparitions de passants et les restaurations de positions utilisent du sol public. Si la disposition des kiosques change, un personnage auparavant placé dans un espace devenu privé rejoint le sol public de la même pièce. Les corps restent soumis à leur comportement existant.

Les passants choisissent des services accessibles, avec les poids de présentation du fichier `client/data/port_people.json`, et utilisent les passages explicitement déclarés, ascenseur compris. Les cellules sont exclues des destinations publiques. Les couloirs servent au transit ; un plan sans service permet une circulation locale. Ce classement est une présentation du prototype, sans nouvelle intention économique ni nouvelle règle du noyau.

## Vérification de consolidation

- `crates/places/tests/ports.rs` : mêmes services, absence de recouvrement, raccordements et dégagements sur les établissements et racines testés ; recettes historiques et renommage des modules compacts.
- `crates/kernel/tests/features/accueil_port_enregistre.feature` : priorité de l'accueil déclaré, compatibilité des plans historiques et restauration.
- `client/tests/port_compact.gd` : concentration des services dans le hall et les zones marchandes sur une projection serveur.
- `client/tests/port_counter_interaction.gd` : touche E sur chaque comptoir nommé, sans offre, jusqu'à huit factions, vendeur et terminal sélectionnables, mort du vendeur, arrivée et restauration.
- `client/tests/passer_circuit.gd` : circulation d'un passant entre deux services par un nœud, et reprise après restauration.

La passe de consolidation ne modifie aucune décision acceptée et n'ajoute aucune règle de jeu. La revue des fichiers de l'essai vérifie leurs usages et recherche les doublons ; son résultat est rapporté avec la fusion.

La recherche relève deux paires de scènes identiques : `client/lieux/hall_public.tscn` avec `client/lieux/hall_public_grand.tscn`, et `client/lieux/place_marchande.tscn` avec `client/lieux/place_marchande_moyenne.tscn`. Elles sont conservées et signalées sans déduplication automatique, conformément à la passe E4. Deux fonctions internes sans appel dans la circulation des passants sont retirées ; la compatibilité des plans historiques reste utilisée et conservée.
