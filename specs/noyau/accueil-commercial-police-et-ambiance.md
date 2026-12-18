# Accueil commercial, police et ambiance du port

- Statut : demandes de JF du 2026-12-15 ; émetteurs de l'offre initiale et des offres automatiques confirmés le même jour.
- Source : DÉCISION DE CONCEPTION ; complète les incidents, les comptoirs et l'orientation du port.

## Police

Un tir accepté dans une zone gardée déclenche immédiatement une nouvelle projection du port pour les clients abonnés. Les deux agents existants servent d'équipe d'intervention : ils restent dans le poste hors intervention, y apparaissent lors d'une alerte, portent un casque noir et marchent vers l'origine du tir. Le poste retenu appartient au même niveau physique que l'incident ; aucun trajet de policier entre niveaux n'est simulé. Après clôture, les survivants rentrent à pied dans ce poste avant de disparaître. Identités, blessures et décès restent côté serveur ; les réservistes ne calculent aucun déplacement au repos. Le rapport suit leur arrivée ; il ne précède pas le constat. Les trois sommations et le tir à quinze secondes restent applicables. Les passages d'ascenseur déclarés par le plan sont des trajets valides pour la présence signalée. Un refus du serveur est affiché au joueur.

## Comptoirs par faction

Une faction qui possède une offre ou un contrat actif au départ ou à destination du port y possède un comptoir et un vendeur. L'offre enregistre explicitement son émetteur ; un contrat accepté conserve cette identité. L'offre initiale entre les stations de Kourou a pour émetteur le Consortium de Kourou. Provisoirement, la faction contrôlant la station acheteuse émet les offres automatiques au moment de leur publication. Une modification ultérieure du contrôle ne réécrit pas les offres existantes.

Les anciennes offres techniques sans émetteur restent lisibles ; les offres du monde de départ et les nouvelles publications portent explicitement leur émetteur.

Le terminal du comptoir montre les offres et contrats de sa faction, avec origine et destination. Il ne crée pas d'offre pour remplir l'affichage. Chaque vendeur possède son propre état de blessure et de décès, suivant les points de vie et le délai des corps déjà définis pour les vendeurs. La mort supprime le dialogue du vendeur ; le terminal reste utilisable. La disposition des comptoirs laisse des allées et des entrées praticables.

## Orientation

Le côté public du comptoir regarde l'entrée de sa boutique, y compris après rotation du module à l'accostage. Le vendeur est derrière le comptoir et regarde ce côté public. La même géométrie sert aux collisions, au dessin et à l'interaction.

## Ambiance dynamique

Des sons téléchargés, livrés avec leur provenance et leur licence, composent l'ambiance de station. Leur volume varie progressivement avec la pièce du joueur, la distance aux équipements et l'activité perceptible. L'ambiance s'atténue dans le vaisseau et disparaît pendant le vol. Les portes répondent à leur ouverture et à leur fermeture ; un tir réduit brièvement le fond des équipements pour rester audible. Aucun calcul audio ne doit réintroduire de recherche de chemin ni de reconstruction de scène par image. Les paramètres de mixage appartiennent aux données de présentation du client.

## Vérification

- Un tir accepté réveille l'abonnement avant le tick suivant ; les deux agents et leurs casques sont visibles dans la projection et la scène d'alerte.
- Les réservistes apparaissent au poste local, sortent à pied, rentrent puis disparaissent ; aucun marcheur ne subsiste au repos.
- Le plan autorise le passage d'ascenseur et refuse un saut entre modules non reliés.
- Deux émetteurs actifs donnent deux comptoirs et deux vendeurs ; chacun ne présente que ses contrats.
- Un décès de vendeur persiste et laisse son terminal disponible.
- Une rotation du port conserve le vendeur derrière le comptoir, face à l'entrée.
- Les lecteurs audio, leurs bus, leurs changements de volume et leur arrêt en vol sont testés ; les niveaux définitifs restent à écouter en jeu.

## Correction de l’intervention — demande de JF du 2026-12-15

L’intervention se concentre sur le tireur connu par le signalement accepté, et conserve cette cible lorsqu’il range son arme. Les agents suivent sa position actuelle dans le port au lieu de rester à l’origine du tir ou de choisir un passant armé. Ranger l’arme arrête la mise à feu sans clore l’intervention. Correction demandée par JF le 17 décembre 2026 : les agents approchent aussi un tireur armé pour le maîtriser avec le combat de mêlée existant. Ils le frappent à portée jusqu’à sa mise KO, puis le menottent ; l’arme sortie ne constitue pas un obstacle à cette arrestation.

Les trois sommations apparaissent dans la bulle existante du policier qui parle, une fois par événement. Un tir accepté produit le son, le projectile en fusion depuis le canon visible et l’impact, avec le même dessin que l’arme du joueur. Un paquet répété ne répète pas ces effets ; une reconnexion ne rejoue pas un vieux tir.

Les coups réutilisent les contacts de mêlée existants. Un policier mobilisé peut les porter contre le tireur ciblé sans avoir été frappé auparavant. Le menottage réutilise la portée d’interaction à pied existante. Provisoirement, le client observe un agent vivant et conscient à cette portée, dans la même pièce et sans mur entre eux, et transmet son numéro local. Le serveur vérifie la session, la station, le policier assigné vivant et conscient, l’identité du tireur et son état KO avant d’émettre `station.police.cuffed`. Le fait désarme le tireur ; il reste menotté quand son KO prend fin. L’escorte attend cette fin pour le faire marcher. La validation géométrique autoritaire remplacera cette observation, comme pour les touches déjà signalées par le client.

Le menottage reste un état du monde après reconnexion. Il bloque déplacements, arme et actions, tout en laissant les agents auprès de la cible. Aucune escorte, sanction ni libération automatique n’est ajoutée dans ce correctif. La cadence répétée reste à choisir ; le tir déjà prévu après les trois sommations est conservé.

Vérifier : cible inchangée en présence d’un tiers armé ; poursuite de la position actuelle ; approche après rangement ; contact refusé pour un tiers, un faux policier ou une arme sortie ; menottes persistantes au rejeu et à la reconnexion ; trois bulles distinctes ; projectile et impact uniques par événement ; contrôles bloqués par les menottes et toujours restaurés après fermeture des interfaces ordinaires.
