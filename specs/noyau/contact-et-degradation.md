# Contact de mêlée et dégradation

- Statut : demande validée par JF le 15 décembre 2026 (« ordre 1 »), complétée le 16 décembre 2026 pour les terminaux d'information et le marquage déclaratif des meubles réparables.
- Portée : personnage joueur, PNJ présents et meubles ou terminaux du vaisseau et du port.

Espace tire quand le pistolet est sorti et donne un coup de poing quand il est rangé. Le geste vise le pointeur et ne touche que la première cible rencontrée à courte portée dans la même pièce, sans traverser une paroi. Un geste dans le vide n'enregistre aucun dégât. Le client rapporte provisoirement le contact ; le serveur contrôle la session, le lieu et la cible. La position exacte sera vérifiée par une autorité de déplacement ultérieure.

Cinq coups de poing reçus mettent un PNJ ou un joueur KO pendant cinq minutes **réelles**. Un coup ne retire aucun point de vie et ne peut pas tuer. Un PNJ agressé au poing ne fuit pas : il cesse son activité, s'approche du joueur dans la pièce et riposte au poing s'il est à portée. La riposte n'a lieu que si les deux sont dans la même pièce et qu'aucun n'est KO. Un technicien interrompu au poing cesse sa réparation et la reprend après la période de calme prévue pour son service. Le joueur KO perd le contrôle du personnage. Le PNJ KO reste visible au sol, ne marche ni ne sert un comptoir et reprend ses activités après l'échéance. Le combat au poing ne déclenche pas l'intervention de la police ; un tir garde ses conséquences existantes. L'état et l'échéance restent identiques après reconnexion ou reprise du serveur.

Le 2026-12-22, JF valide une projection des contacts relative au personnage qui consulte `aboard` (BV-I4). Les identifiants internes des personnages et du lieu restent dans les faits et le noyau. La vue fournit `attacker_is_me` pour distinguer une riposte dirigée contre le joueur de celle concernant une autre personne. Pour une cible joueur (`kind = 8`), seul le joueur concerné reçoit cet état, avec `target_is_me = true` et sans champ `target`. Les autres cibles gardent leur désignation locale dans `target`, avec `target_is_me = false`. Le client en déduit ses KO et les ripostes sans connaître son identifiant d'entité.

Chaque terminal et meuble de décor a un état partagé. Un tir ou cinq coups de poing qui le touchent le rendent « cassé ». L'objet reste visible et bloque toujours le passage, mais ses interactions ne fonctionnent plus. Les coups sur un objet déjà cassé n'ajoutent pas de dégât.

Un objet marqué réparable dans sa scène reçoit le même état partagé. Après quinze secondes, un technicien du Service de maintenance apparaît dans une pièce de service (ou, si le plan n'en déclare pas, dans une autre pièce accessible), rejoint l'objet et annonce son état « en service ». À son arrivée, le client demande la réparation au serveur ; seul le fait accepté de remise en service efface l'état cassé et réactive les interactions. Le délai de quinze secondes et la marche sont des choix d'affichage du client. L'existence et le trajet exacts du technicien restent provisoirement observés par le client ; le serveur contrôle la session, la présence dans le lieu, la pièce et le fait que l'objet est encore cassé. Le terminal d'information du port est le premier meuble rendu réparable. Tout autre meuble explicitement déclaré réparable réutilise ce comportement ; un meuble qui n'est pas marqué conserve son état cassé sans dépêche automatique.

Les objets et les PNJ sont identifiés par le lieu et une cible stable. Pour les PNJ, le serveur vérifie l'existence et la disponibilité de la cible. Pour les objets, il vérifie la pièce annoncée et un identifiant non nul ; la géométrie et l'existence précise du meuble restent provisoirement attestées par le client. Aucun contact n'est accepté dans un lieu inaccessible.

## Vérification

1. Espace avec arme rangée touche une cible proche, et laisse sans effet une cible lointaine ou séparée par un mur.
2. Les quatre premiers coups laissent le PNJ actif et provoquent sa riposte ; le cinquième le met KO cinq minutes réelles, puis il reprend son activité. Un joueur atteint cinq fois subit le même KO et perd le contrôle. Le résultat persiste à la reconnexion.
3. Le poing ne crée aucun fait de coup de feu et ne lance pas la police.
4. Chaque objet supporte quatre contacts de poing ; le cinquième, ou un tir, le casse. Son écran ne s'ouvre plus et son dessin le montre clairement.
5. Un terminal d'information cassé conserve cet état à la reconnexion, puis reçoit un technicien après quinze secondes. Son déplacement vers l'objet est visible ; l'objet indique « EN SERVICE » à son arrivée, puis redevient fonctionnel lorsque le serveur accepte la remise en service.
6. Un meuble marqué réparable emprunte le même parcours ; un meuble cassable non marqué réparable ne déclenche pas automatiquement de technicien.
