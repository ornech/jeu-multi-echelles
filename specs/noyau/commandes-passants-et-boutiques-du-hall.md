# Commandes, circulation et boutiques du hall

- Statut : corrections demandées par JF le 2026-12-15.
- Source : DÉCISION DE CONCEPTION ; présentation locale du port existant.

## Commandes

Le propriétaire de l'interface distribue les touches avant leur consommation par les boutons Godot. Il calcule la disponibilité du personnage à partir des écrans ouverts (chargement, pilotage, MFD, Datapad, commerce, information). Fermer un écran restitue les commandes sauf si un autre écran couvre encore le jeu. Le focus laissé sur un bouton ou un champ masqué ne peut pas bloquer le personnage. Le personnage mort conserve son interdiction d'agir. Échap ferme l'écran supérieur même lorsqu'un contrôle détient le focus.

## Passants

Vivants, les passants suivent des trajets praticables entre pièces reliées par des portes. Ils poursuivent leur circulation en boucle et évitent de reprendre immédiatement la porte d'arrivée quand une autre issue est accessible ; une impasse impose de rebrousser chemin. Leur animation de marche suit leur déplacement et les portes s'ouvrent à leur approche. Le flux serveur ne les replace pas à leur départ ; une reconstruction conserve leur chemin et leur pièce courante. Un tir interrompt leur trajet normal au profit de la fuite déjà demandée. Les corps restent immobiles. Le serveur valide la pièce du tir et l'accessibilité de celle-ci depuis l'emplacement initial du passant, puis garde la victime dans la pièce où elle a été touchée.

## Hall

Les services déjà annoncés par le plan prennent la forme de boutiques disposées en rangées : façade, enseigne, cloisons, comptoir et accès public. Les boutiques laissent une allée centrale, une allée transversale et les accès périphériques libres. Aucun service supplémentaire n'est inventé. Les interactions existantes du vendeur et du terminal restent attachées à leur point d'accueil. Les cloisons dessinées sont des obstacles pour le joueur et les passants ; l'entrée de la boutique reste ouverte. La scène commune du hall permet d'ajuster cette disposition pour tous les ports.

L'accueil public est la grande salle desservant les quais : le moyeu des stations orbitales et le hall central des ports au sol. Les boutiques, leur borne, les six passants d'accueil et le policier de garde utilisent ce même module. Le second policier garde son poste. Le plan du terminal indique les services à cet accueil. Dans une station en anneau, les services publics ne sont plus cachés dans le hall de l'anneau derrière l'ascenseur. Le serveur et le client calculent cet emplacement depuis les modules du plan, y compris pour un plan déjà sauvegardé.

## Vérification

- Des événements clavier réellement injectés dans le viewport continuent de commander le personnage après une prise de focus par un bouton et après fermeture d'une borne.
- Un écran visible bloque les actions du personnage ; après fermeture, G et E fonctionnent sans redémarrage.
- Les passants vivants se déplacent sans traverser le mobilier ; le même flux ne les téléporte pas ; un mort ne bouge plus.
- Les boutiques n'obstruent pas les portes du hall et leur entrée est accessible depuis l'allée centrale.
- Sur la projection réelle de Kourou, le hall d'arrivée contient les trois boutiques et le policier vivant ; une capture de la scène unifiée les montre à leur position réelle.

## Fluidité des personnages à quai

Correction demandée le 2026-12-15 après constat d'à-coups dans le vaisseau avec quatre équipiers. Les recherches de chemin des passants utilisent un travailleur qui possède sa propre grille de navigation, depuis une copie immuable de la géométrie. Le fil d'affichage transmet des demandes et recueille les résultats sans attendre le calcul. Une destination remplacée ou un passant mort invalide le résultat ancien. La fermeture d'une scène annule les demandes restantes sans attendre leur calcul sur le fil d'affichage.

Les places possibles des équipiers sont réutilisées tant que le plan et l'activité restent identiques. Une reconstruction du plan invalide ces places. Apprendre le port à l'accostage ne doit pas provoquer une seconde reconstruction au paquet `aboard` suivant si le plan du vaisseau est identique. Ces corrections ne modifient ni les vitesses ni les règles de déplacement.

La vérification mesure séparément les mises à jour réseau, les équipiers et les passants. Elle couvre la circulation après calcul asynchrone, l'annulation d'un trajet devenu caduc et l'absence de seconde reconstruction après réception du port.
