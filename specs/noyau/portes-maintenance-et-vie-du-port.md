# Portes, maintenance et vie du port

- Statut : demandes de JF du 15 décembre 2026 ; réglages confirmés par JF : réparation aléatoire de 5 à 10 secondes réelles, reprise après 15 secondes sans nouveau tir perçu, passants triplés et technicien à 3 points de vie.
- Portée : incrément sur les mécanismes existants ; aucune simulation supplémentaire de population.

## Portes et maintenance

Chaque porte possède deux boîtiers, un de chaque côté, fixés au mur hors du passage. Un seul tir de pistolet détruit le boîtier touché. Cette destruction ferme la porte et bloque son fonctionnement avec l’état « à réparer ». La panne et son rétablissement doivent être partagés et conservés par le serveur.

Une panne appelle le Service de maintenance de la faction qui contrôle le lieu. Le technicien, visible en jaune, apparaît depuis une pièce de service du lieu, rejoint à pied un côté accessible de la porte et effectue la réparation. Il réutilise la réaction des passants aux coups de feu : quitter la pièce, attendre le délai retenu, puis reprendre la mission. Le joueur peut aussi réparer ; l’intervention concurrente ne doit ni doubler ni annuler une réparation terminée. La durée est tirée par le hasard à compteur du serveur, puis conservée dans le fait de début. Un tir perçu interrompt le travail ; la reprise attend quinze secondes sans nouveau tir. Le technicien possède trois points de vie. Sa mort laisse la porte à réparer par le joueur ; aucun remplacement automatique n’est inventé dans cet incrément.

## Passants

L’effectif est triplé pour essai : dix-huit passants d’accueil et trois par quai (27 à 78 par port dans le monde de départ). Les trajets continuent de relier des pièces accessibles, mais les choix successifs et de petits écarts latéraux évitent les axes parfaitement répétés. Ces écarts sont calculés dans le travailleur existant lors de la recherche d’un trajet, jamais avec de nouvelles recherches par image. Leur amplitude relève de la présentation du client. Chaque segment reste praticable, conserve ses entrées et sorties, et ne coupe ni cloison ni meuble. Une fuite conserve la priorité et son trajet direct.

## Hall

Les façades et cloisons des boutiques réutilisent les textures du sol et des parois du port. Le dessin des cloisons correspond exactement à leur collision, au-dessus du mobilier, y compris après rotation de l’accostage. Les grands rectangles plats et leurs bordures décoratives sont supprimés. Les enseignes identifient les boutiques sans masquer leurs accès.

## Information aux quais

Chaque quai possède un terminal d’information en plus des bornes du hall et des coursives. Le terminal réutilise l’écran existant, propose le plan et la position du joueur, et reste identifiable à toutes les rotations. Son implantation appartient à la scène du module de quai ; aucun exemplaire n’obstrue une porte, la passerelle ou le centre du passage.

## Vérification

Deux boîtiers par porte hors du passage ; panne et réparation persistantes ; intervention et fuite de maintenance ; réparation par le joueur ; reprise après le délai retenu. Trajets variés, praticables et continuant entre pièces. Textures cohérentes avec les collisions des boutiques. Un terminal utilisable par quai, après les rotations et mises à jour du port, sans reconstruction supplémentaire.

## Contrat provisoire de contact

Comme pour le menottage et les touches déjà acceptées, le client observe le déplacement et l’arrivée de la maintenance ; le serveur contrôle le lieu, les accès, l’état de l’agent, les tirs connus et l’échéance. Les réparations, interruptions et morts sont des faits persistants. Provisoirement, la politique commune est importée des paramètres des plans initiaux, tous issus de la même recette ; elle s’applique aussi aux portes du vaisseau. Une autorité de position remplacera ces observations. Le PNJ de maintenance est une manifestation d’un habitant du lieu, sans création d’effectif ; sa mort retire un habitant comme celle d’un passant.
