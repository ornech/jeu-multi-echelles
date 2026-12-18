# Terminal d’information et orientation dans le port

- Statut : demande de JF du 2026-12-15 ; signalétique physique reprise selon son retour du 2026-12-16. Première densité de bornes proposée pour essai, traitement des horaires absents en cours de choix.
- Portée : ports générés visitables, sans création d'horaire fictif par le client.
- Source des valeurs : DÉCISION DE CONCEPTION.

## Besoin jouable

Le voyageur trouve un terminal d’information dans le port. Elle présente le plan complet des modules, sa position, les quais numérotés et les services réellement présents. Un tableau des mouvements montre pour chaque vaisseau connu son immatriculation, sa provenance, sa destination, son quai et les heures prévues lorsque ces données existent. Une donnée inconnue est explicitement signalée. Les panneaux physiques désignent les coursives, les services et les groupes de quais suivant le même plan.

## Données et limites du premier incrément

- Le plan et les services viennent du plan du port envoyé par le serveur. Un service absent du plan n'est pas annoncé.
- La liste des vaisseaux présents vient de l'image du serveur. L'immatriculation est celle du fait d'enregistrement du vaisseau ; ni le nom ni sa classe ne la remplacent.
- Le client n'invente aucune heure ni destination. Une prévision ne devient visible que lorsqu'une donnée du monde la porte.
- Les bornes d'un même port affichent la même photographie du monde. Le joueur peut repérer son module et son quai dans le plan.
- Une borne est dans le hall et une borne dessert chaque groupe commencé de cinq quais, sur la galerie la plus proche par les accès du plan. Ce premier réglage est une DÉCISION DE CONCEPTION, modifiable dans la recette commune des ports. Les mines reportées n'ont pas de borne dans cet incrément.
- Le placement de plusieurs bornes et les panneaux de direction restent une donnée de recette ou de scène du port, vérifiée contre les portes et les accès ; aucun meuble ne bloque une coursive.
- Dans la borne, sélectionner un quai ou un service surligne le trajet praticable entre le module du joueur et la destination, y compris les ascenseurs et la couture de l'anneau tournant. Ces passages sont marqués sans tracer une ligne de marche à travers le vide. Les panneaux au sol identifient le hall, les coursives, les services et les quais adjacents.

## Signalétique physique — demande de JF du 2026-12-16

Le marquage au sol identifie les sas de quai avant qu'on y entre : côté coursive ou hall, devant chaque accès direct à un dock, une flèche courte pointe vers le sas et indique « QUAI N° 004 » avec son numéro réel. Aucun panneau de secteur n'est répété à chaque porte ; les portes ordinaires ne portent pas de plaque de destination. Le marquage reste entièrement dans le local et ne dessine aucun trait entre des pièces. Aucun marquage au sol « HALL CENTRAL » n'est utilisé. Les panneaux de service restent discrets. À distance, un trait bleu lumineux signale leur emplacement ; le panneau de service apparaît quand le joueur s'en approche (1,8 m par défaut). Aucun texte de lieu ne traverse les pièces.

## Vérification

1. Une borne du hall s'ouvre avec E et se ferme sans changement de lieu.
2. Le plan couvre tous les modules du port, les quais gardent leurs numéros, et le module du joueur est indiqué.
3. Le tableau n'annonce que les vaisseaux transmis par le serveur ; leur immatriculation correspond à leur enregistrement.
4. Les services indiqués se trouvent effectivement dans le plan et restent accessibles par les portes ou passages existants.
5. Une heure ou une destination absente est affichée comme inconnue, jamais calculée à partir du décor.
6. Chaque sas de quai est identifié au sol depuis l'espace qui le dessert, avant d'y entrer. Les portes ordinaires n'affichent pas de secteur ou de plaque de destination. Aucun trait ne relie plusieurs pièces et aucun marquage de sol ne nomme le hall central. Les panneaux de service correspondent aux comptoirs réellement présents.

## Carte interactive — demande de JF du 2026-12-15

L’interface porte désormais le nom « Terminal d’information ». La carte offre le zoom à la molette, ancré sous le pointeur, les boutons +/− et le déplacement par glissement. « Vue complète » cadre tous les modules ; « Ma position » recentre le repère du joueur. Un clic sur un lieu en donne le nom, le secteur et les services annoncés, et surligne le trajet connu. Les listes de services et de mouvements permettent toujours de sélectionner leur destination sur la carte.

La position précise du joueur est transmise par la scène qui compose le terminal. La transformation entre le plan du serveur et la scène unifiée conserve les rotations et translations de l’accostage. En l’absence de position précise, le repère reste au centre du module connu. Une mise à jour de position ou de trafic ne réinitialise pas le zoom ni le cadrage.

Le dessin utilise des couleurs distinctes pour le joueur, la sélection, les services et les quais, des noms lisibles selon le niveau de zoom, une échelle en mètres et un panneau de désignation. Les informations restent accessibles par sélection même lorsque le dézoom rend un nom trop petit. L’interface s’adapte aux fenêtres courantes, sans transmettre les gestes de carte aux commandes du personnage. Fermer le terminal restitue les commandes du jeu.

Vérifier le zoom sous le pointeur, le glissement, la sélection, le recentrage, la position après rotation de l’accostage, la conservation de la vue lors des mises à jour et les dimensions à 800×600, 1100×700 et 1600×900.
