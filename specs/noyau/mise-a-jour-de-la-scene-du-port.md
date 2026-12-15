# Actualiser le port sans déplacer le personnage

- Statut : correction du gel et du retour involontaire au vaisseau signalés par JF le 15 décembre 2026.
- Portée : affichage Godot, aucune modification des règles du monde.

La réception d’un plan du port déjà connu, notamment lors de la reprise du flux réseau, conserve la scène existante. Le tick du paquet ne change pas la géométrie. Le personnage reste dans le hall à sa position affichée, avec le même zoom et les mêmes commandes.

Une modification effective du plan ne constitue pas un nouvel embarquement. Si sa pièce reste accessible, le personnage conserve position, orientation et état d’affichage. La première connexion et un changement de classe de vaisseau conservent leur placement initial existant.

Les contrats, blessures et autres états des comptoirs ne reconstruisent pas la scène. Lorsque la liste des factions représentées change, seul le mobilier de l’accueil est actualisé : les compteurs physiques, leurs vendeurs, leurs interactions et leurs collisions doivent refléter les nouvelles données. Le vaisseau, les portes, la caméra, le personnage, les passants et la grille de navigation du port sont conservés. Les cellules de navigation de l’accueil et les copies utilisées par les recherches de chemin sont actualisées. Une position devenue occupée par un nouveau meuble est dégagée localement dans la même pièce.

Vérifier sur une projection réelle : paquet identique après coupure/reprise ; plan réellement modifié ; ajout puis retrait d’un comptoir ; collisions et chemins cohérents ; maintien du joueur, du zoom et de son arme ; commandes encore actives. Les mises à jour ordinaires gardent les mêmes objets de scène et de navigation, ce qui exclut leur reconstruction coûteuse pendant la marche.
