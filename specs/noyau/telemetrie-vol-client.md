# Composant : capture locale de télémétrie de vol (J5.1)

- Statut : validée par JF le 2026-12-28 (J5.1 seul et trois arbitrages recommandés).
- Origine : demande « J5 anticipé : instrumentation et outil de calibration des trajectoires », puis validation J5.1 et autorisation explicite d’un instantané facultatif du profil dans le message de vol.
- Portée : diagnostic local du client Godot. Le noyau conserve l’autorité sur le mouvement 2D ; aucun réglage physique, profil historique, MFD ou commande du cockpit ne change.

## Besoin vérifiable

Un pilote active la capture avant de lancer un vol. À chaque image réellement affichée, le client enregistre un horodatage monotone, le temps simulé, la dernière projection brute du noyau et son propre horodatage, le segment physique brut, la reconstruction Godot et les transformations utilisées pour dessiner la scène. Les positions, vitesses, poussées, directions, orientations visuelles, quaternions, angles, altitude, distance, vitesse relative, classification de phase et FPS portent des unités et une provenance explicites.

La visée cible du vaisseau, la visée cible de la caméra, l’orientation affichée avant la rotation de tourelle et l’orientation effective de la caméra sont des données **visuelles**. Le noyau ne fournit pas d’attitude 3D. Le client ne présente jamais une orientation dérivée comme une attitude physique.

La capture est désactivée par défaut et activée uniquement par `SILLAGE_NAV_CAPTURE=1` au démarrage de Godot. La boucle de rendu ne fait aucune entrée/sortie disque : elle remet ses échantillons à une file bornée ; un fil séparé sérialise et écrit. Chaque échantillon porte une séquence ; si la file déborde, les séquences manquantes et le nombre de pertes sont consignés. Les images non affichées pendant que la vue pilote est fermée sont comptées séparément.

Au premier message d’un vol, le client fige la route et la configuration reçue. Le message porte facultativement l’instantané complet du profil de navigation local ; les grandes valeurs entières sont transmises comme chaînes décimales pour conserver leur précision. Un client actuel peut aussi lire un ancien message qui n’a pas cet instantané. Le serveur local n’autorise aujourd’hui la sélection d’un profil qu’au démarrage : la configuration projetée au premier message est donc celle qui a servi au départ.

À l’amarrage, le fil d’écriture achève automatiquement un CSV et un JSON complets. La fermeture du client, une interruption du flux ou un changement de vol conservent les préfixes CSV et JSONL déjà écrits, avec un résultat signalant l’interruption lorsque la fermeture est normale. Les fichiers sont dans `user://navigation_captures/<run_id>/` ; le chemin absolu est annoncé à l’ouverture du vol. Un arrêt brutal du processus ne peut garantir l’écriture des échantillons encore dans la file mémoire.

## Contrôles

- Un vol issu de la fixture noyau produit des CSV/JSON lisibles après amarrage, avec profil figé, projections et poses visuelles distinctes.
- Une interruption conserve les préfixes écrits et le statut partiel.
- La somme des échantillons écrits et perdus égale celle des images soumises ; les trous de séquence coïncident avec les pertes.
- L’activation de la capture laisse identiques la pose affichée et la caméra sur une même suite d’images.
- Une mesure de temps par image est publiée avec capture désactivée et activée, sur le même scénario, avec sa limite méthodologique.
