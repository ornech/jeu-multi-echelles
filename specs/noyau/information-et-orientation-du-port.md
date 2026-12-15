# Information et orientation dans le port

- Statut : demande de JF du 2026-12-15 ; première densité de bornes proposée pour essai, traitement des horaires absents en cours de choix.
- Portée : ports générés visitables, sans création d'horaire fictif par le client.
- Source des valeurs : DÉCISION DE CONCEPTION.

## Besoin jouable

Le voyageur trouve une borne dans le port. Elle présente le plan complet des modules, sa position, les quais numérotés et les services réellement présents. Un tableau des mouvements montre pour chaque vaisseau connu son immatriculation, sa provenance, sa destination, son quai et les heures prévues lorsque ces données existent. Une donnée inconnue est explicitement signalée. Les panneaux physiques désignent les coursives, les services et les groupes de quais suivant le même plan.

## Données et limites du premier incrément

- Le plan et les services viennent du plan du port envoyé par le serveur. Un service absent du plan n'est pas annoncé.
- La liste des vaisseaux présents vient de l'image du serveur. L'immatriculation est celle du fait d'enregistrement du vaisseau ; ni le nom ni sa classe ne la remplacent.
- Le client n'invente aucune heure ni destination. Une prévision ne devient visible que lorsqu'une donnée du monde la porte.
- Les bornes d'un même port affichent la même photographie du monde. Le joueur peut repérer son module et son quai dans le plan.
- Une borne est dans le hall et une borne dessert chaque groupe commencé de cinq quais, sur la galerie la plus proche par les accès du plan. Ce premier réglage est une DÉCISION DE CONCEPTION, modifiable dans la recette commune des ports. Les mines reportées n'ont pas de borne dans cet incrément.
- Le placement de plusieurs bornes et les panneaux de direction restent une donnée de recette ou de scène du port, vérifiée contre les portes et les accès ; aucun meuble ne bloque une coursive.
- Dans la borne, sélectionner un quai ou un service surligne le trajet praticable entre le module du joueur et la destination, y compris les ascenseurs et la couture de l'anneau tournant. Ces passages sont marqués sans tracer une ligne de marche à travers le vide. Les panneaux au sol identifient le hall, les coursives, les services et les quais adjacents.

## Vérification

1. Une borne du hall s'ouvre avec E et se ferme sans changement de lieu.
2. Le plan couvre tous les modules du port, les quais gardent leurs numéros, et le module du joueur est indiqué.
3. Le tableau n'annonce que les vaisseaux transmis par le serveur ; leur immatriculation correspond à leur enregistrement.
4. Les services indiqués se trouvent effectivement dans le plan et restent accessibles par les portes ou passages existants.
5. Une heure ou une destination absente est affichée comme inconnue, jamais calculée à partir du décor.
