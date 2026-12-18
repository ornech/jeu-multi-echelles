# Accueil commercial, police et ambiance du port

- Statut : demandes de JF du 2026-12-15 ; règles de comptoirs complétées par JF le 2026-12-16.
- Source : DÉCISION DE CONCEPTION ; complète les incidents, les comptoirs et l'orientation du port.

## Police

Un tir accepté dans une zone gardée déclenche immédiatement une nouvelle projection du port pour les clients abonnés. Les deux agents existants servent d'équipe d'intervention : ils restent dans le poste hors intervention, y apparaissent lors d'une alerte, portent un casque noir et marchent vers l'origine du tir. Le poste retenu appartient au même niveau physique que l'incident ; aucun trajet de policier entre niveaux n'est simulé. Après clôture, les survivants rentrent à pied dans ce poste avant de disparaître. Identités, blessures et décès restent côté serveur ; les réservistes ne calculent aucun déplacement au repos. Le rapport suit leur arrivée ; il ne précède pas le constat. Les trois sommations et le tir à quinze secondes restent applicables. Les passages d'ascenseur déclarés par le plan sont des trajets valides pour la présence signalée. Un refus du serveur est affiché au joueur.

## Comptoirs par faction

Le port peut accueillir jusqu'à huit comptoirs commerciaux de faction, même sans offre ni contrat actif : l'existence d'un contrat n'est pas une condition pour représenter une faction. Les factions candidates sont classées selon leur relation à l'organisation qui contrôle la station : alliance, amitié, puis neutralité. Les huit premières au plus occupent les comptoirs disponibles. Les stands sont mitoyens, sans espace perdu entre eux ; leurs entrées restent accessibles depuis les allées du hall. Chaque comptoir donne accès à tous les contrats actifs liés à sa station, quelle que soit la faction émettrice. Une station avec moins de comptoirs conserve ainsi l'accès à tous ses contrats.

L'offre enregistre explicitement son émetteur ; un contrat accepté conserve cette identité. L'offre initiale entre les stations de Kourou a pour émetteur le Consortium de Kourou. Provisoirement, la faction contrôlant la station acheteuse émet les offres automatiques au moment de leur publication. Une modification ultérieure du contrôle ne réécrit pas les offres existantes. L'absence d'offres pour une faction laisse son terminal vide et n'enlève ni son comptoir ni son vendeur.

Les anciennes offres techniques sans émetteur restent lisibles ; les offres du monde de départ et les nouvelles publications portent explicitement leur émetteur. Le plafond de huit est celui du hall du prototype et pourra être révisé avec un autre plan de station.

Le terminal du comptoir montre toutes les offres et tous les contrats actifs liés à sa station, avec origine et destination. Il ne crée pas d'offre pour remplir l'affichage. Chaque vendeur possède son propre état de blessure et de décès, suivant les points de vie et le délai des corps déjà définis pour les vendeurs. La mort supprime le dialogue du vendeur ; le terminal reste utilisable. La disposition des comptoirs laisse des allées et des entrées praticables.

### Commission commerciale — choix validé par JF le 2026-12-16

La commission est calculée à partir du nombre réel de comptoirs de la station, et non de sa taille physique, qui n'est pas encore une donnée exploitable du noyau. Pour `n` comptoirs (1 à 8), le taux est `11 − n` pour cent : 10 % à un comptoir, 9 % à deux, jusqu'à 3 % à huit. C'est une valeur de catalogue, statut CHOIX FICTIF.

La commission est prélevée séparément lors du paiement, sans modifier le montant brut, les champs ou les étapes du contrat de transport. Elle revient à la faction du comptoir utilisé lors de l'acceptation. Une affectation comptable séparée relie le contrat à cette faction jusqu'au paiement.

## Orientation

Le côté public du comptoir regarde l'entrée de sa boutique, y compris après rotation du module à l'accostage. Le vendeur est derrière le comptoir et regarde ce côté public. La même géométrie sert aux collisions, au dessin et à l'interaction.

## Ambiance dynamique

Des sons téléchargés, livrés avec leur provenance et leur licence, composent l'ambiance de station. Leur volume varie progressivement avec la pièce du joueur, la distance aux équipements et l'activité perceptible. L'ambiance s'atténue dans le vaisseau et disparaît pendant le vol. Les portes répondent à leur ouverture et à leur fermeture ; un tir réduit brièvement le fond des équipements pour rester audible. Aucun calcul audio ne doit réintroduire de recherche de chemin ni de reconstruction de scène par image. Les paramètres de mixage appartiennent aux données de présentation du client.

## Vérification

- Un tir accepté réveille l'abonnement avant le tick suivant ; les deux agents et leurs casques sont visibles dans la projection et la scène d'alerte.
- Les réservistes apparaissent au poste local, sortent à pied, rentrent puis disparaissent ; aucun marcheur ne subsiste au repos.
- Le plan autorise le passage d'ascenseur et refuse un saut entre modules non reliés.
- Les factions locales alliées, amies ou neutres disposent de comptoirs même sans contrat actif ; la sélection est déterministe, limitée à huit et ordonnée par relation.
- Jusqu'à huit stands occupent une disposition contiguë sans chevauchement, et chaque entrée est praticable depuis les allées.
- Tous les comptoirs d'une station montrent la même liste de contrats liés à cette station.
- Le taux calculé à partir du nombre de comptoirs va de 10 % (un) à 3 % (huit), par pas d'un point.
- Une commission versée après livraison revient à la faction du comptoir mémorisée à l'acceptation ; le paiement brut du contrat reste inchangé.
- Un décès de vendeur persiste et laisse son terminal disponible.
- Une rotation du port conserve le vendeur derrière le comptoir, face à l'entrée.
- Les lecteurs audio, leurs bus, leurs changements de volume et leur arrêt en vol sont testés ; les niveaux définitifs restent à écouter en jeu.

## Correction de l’intervention — demande de JF du 2026-12-15

L’intervention se concentre sur le tireur connu par le signalement accepté, et conserve cette cible lorsqu’il range son arme. Les agents suivent sa position actuelle dans le port au lieu de rester à l’origine du tir ou de choisir un passant armé. Ranger l’arme arrête la mise à feu sans clore l'intervention. Correction demandée par JF le 17 décembre 2026 : les agents approchent aussi un tireur armé pour le maîtriser avec le combat de mêlée existant. Ils le frappent à portée jusqu'à sa mise KO, puis le menottent ; l'arme sortie ne constitue pas un obstacle à cette arrestation.

Les trois sommations apparaissent dans la bulle existante du policier qui parle, une fois par événement. Un tir accepté produit le son, le projectile en fusion depuis le canon visible et l’impact, avec le même dessin que l’arme du joueur. Un paquet répété ne répète pas ces effets ; une reconnexion ne rejoue pas un vieux tir.

Les coups réutilisent les contacts de mêlée existants. Un policier mobilisé peut les porter contre le tireur ciblé sans avoir été frappé auparavant. Le menottage réutilise la portée d’interaction à pied existante. Provisoirement, le client observe un agent vivant et conscient à cette portée, dans la même pièce et sans mur entre eux, et transmet son numéro local. Le serveur vérifie la session, la station, le policier assigné vivant et conscient, l’identité du tireur et son état KO avant d’émettre `station.police.cuffed`. Le fait désarme le tireur ; il reste menotté quand son KO prend fin. L'escorte attend cette fin pour le faire marcher. La validation géométrique autoritaire remplacera cette observation, comme pour les touches déjà signalées par le client.

Le menottage reste un état du monde après reconnexion. Il bloque déplacements, arme et actions, tout en laissant les agents auprès de la cible. Aucune escorte, sanction ni libération automatique n’est ajoutée dans ce correctif. La cadence répétée reste à choisir ; le tir déjà prévu après les trois sommations est conservé.

Vérifier : cible inchangée en présence d’un tiers armé ; poursuite de la position actuelle ; approche avec l'arme sortie ou rangée ; coups jusqu'au KO sans perte de points de vie ; menottage refusé avant le KO, pour un tiers, un faux policier ou un policier KO ; menottes persistantes au rejeu et à la reconnexion ; trois bulles distinctes ; projectile et impact uniques par événement ; contrôles bloqués par les menottes et toujours restaurés après fermeture des interfaces ordinaires.

### Affectation et règlement de la commission

L’entrée au comptoir transmet la faction vendeuse ; le noyau vérifie sa présence parmi les comptoirs de la station. Le panier accepté produit une affectation séparée `commerce.commission.assigned` par contrat, avec faction et taux fixés à cette date. Une entrée sans faction conserve le comportement historique, sans commission. Le paiement brut existant est suivi d’une facture du transporteur envers la faction vendeuse. Les comptes insuffisants suivent le mécanisme de dette existant. Les montants entiers sont arrondis à l’inférieur. Le transport autonome sans passage par un comptoir ne produit aucune affectation.

Lors du premier accès à son comptoir, une faction sans compte reçoit un compte initialisé à zéro, enregistré par le moteur du monde ; cette ouverture ne crée aucun crédit.

### Vérification technique de clôture

Les contrôles suivants passent : parcours client–serveur d’acceptation, changement de comptoir puis livraison ; restauration d’un instantané puis paiement à la faction d’origine ; panier fractionné en plusieurs contrats et refus sans affectation supplémentaire ; paiement solvable et dettes lorsque les comptes sont vides, avec conservation des crédits. Le contrôle géométrique des huit boutiques confirme leur mitoyenneté, l’accès depuis les allées et le mobilier contenu dans chaque local. La compilation des 103 scripts Godot passe. Le rendu visuel en partie reste à apprécier par JF ; le contrôle géométrique ne constitue pas cette appréciation.
