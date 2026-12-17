# Composant : cabine privée du commandant joueur

- **Statut** : validée par JF le 2026-12-16 (spécification et scénarios acceptés après questions fermées)
- **Date** : 2026-12-16
- **Porte visée** : dérogation ponctuelle acceptée pour traiter ce module pendant le jalon Commerce ; `docs/decisions/2026-12-16-exception-cabine-privee.md`
- **Suppose** : `specs/noyau/presence-a-bord.md`, `specs/noyau/bord-du-vaisseau.md`, `specs/noyau/amenagement-des-classes.md`, `specs/noyau/sante-des-equipiers-et-uniformes.md`
- **Statut des valeurs** : cabine `cabin_2` du Polo et capacité 8 : DÉCISION DE CONCEPTION ; pistolet et uniforme civil de départ : CHOIX FICTIF

## 1. Objet

Donner au capitaine joueur une cabine privée dans son vaisseau, dont il contrôle la porte, et un placard persistant pour ses objets personnels.

La cabine privée ne constitue pas un logement accessible à l'équipage : aucun PNJ n'y entre, quelle que soit la position de la porte. Le lit est décoratif ; le rythme automatique de sommeil existant reste la seule règle de repos.

## 2. Périmètre

Inclus :

- exactement une cabine privée par vaisseau commandé par un joueur, réservée à ce personnage ;
- sur chaque classe commandable, une pièce `quarters` est désignée pour cette cabine ; sur le Polo, il s'agit de `cabin_2` ;
- porte intérieure à ouverture et fermeture explicites par le capitaine joueur ;
- interdiction d'accès des PNJ à cette pièce, y compris par la routine, les ordres ou un déplacement ;
- inventaire personnel porté et placard persistant ;
- transfert d'un objet entre l'inventaire porté et le placard ;
- huit objets au maximum dans le placard, comptés individuellement ;
- un pistolet et un uniforme civil dans l'inventaire porté initial du personnage joueur ;
- un objet n'est disponible pour son usage que s'il est porté ; un objet rangé dans le placard n'est pas disponible.

Hors périmètre :

- dormir volontairement dans le lit ou modifier le rythme personnel de sommeil ;
- acquisition, vente, perte, vol, échange entre personnages ou destruction d'objets ;
- capacité ou poids de l'inventaire porté ;
- nouveaux effets du pistolet ou de l'uniforme civil au-delà de leur disponibilité lorsqu'ils sont portés ;
- apparence détaillée des cabines privées des classes autres que le Polo.

## 3. Comportement

### 3.1 Cabine et porte

Les données du plan de chaque classe commandable par un joueur identifient exactement une pièce de genre `quarters` réservée au capitaine joueur. Sur le plan actuel du Polo, il s'agit de `cabin_2`. Cette valeur appartient au plan et n'est pas codée en dur dans la logique du noyau ou du client. Une routine PNJ qui n'a plus de cabine publique applique le repli de lieu déjà défini par `specs/noyau/routine-de-l-equipage.md`.

Le capitaine joueur ouvre et ferme la porte avec l'interaction contextuelle. Une porte fermée bloque son passage ; une porte ouverte lui permet de franchir le seuil. La commande de porte est locale à la vue du joueur et ne crée pas de fait : l'accès effectif à la pièce reste vérifié par le monde lors de la demande de déplacement. La vue est reconstruite porte fermée à la connexion.

Aucun PNJ ne peut se tenir dans la cabine privée ni y entrer. Le contrôle porte sur l'état initial, les routines, les ordres et les demandes de changement de pièce. La porte ouverte ne modifie jamais cette interdiction.

### 3.2 Objets personnels

Un objet est une instance individuelle d'un type défini dans les données du monde. Une instance a un propriétaire personnage et se trouve soit dans son inventaire porté, soit dans le placard privé de sa cabine. Les objets déplacés conservent leur identité et leur propriétaire.

Le placard commence vide. Le joueur peut choisir un objet qu'il porte pour le déposer, puis choisir un objet rangé pour le reprendre. Le personnage doit commander le vaisseau et se trouver dans la cabine privée pour utiliser le placard. Aucun PNJ ne peut transférer, consulter ou utiliser son contenu.

Le huitième objet peut être rangé. Une tentative de dépôt supplémentaire est refusée sans déplacer l'objet. La capacité de l'inventaire porté n'est pas limitée par ce composant.

Un objet rangé n'est pas porté et ne peut pas être utilisé. Le reprendre le rend disponible comme objet porté. Aucun autre effet n'est ajouté par ce composant.

Les objets de départ du personnage sont un pistolet et un uniforme civil, chacun une instance distincte. Leur statut est CHOIX FICTIF. Ils commencent dans l'inventaire porté ; aucun objet ne commence dans le placard.

### 3.3 Persistance

Les dépôts et les retraits sont des changements du monde conservés par des faits. Après reconnexion, redémarrage ou rejeu, chaque objet se trouve au même emplacement et appartient au même personnage. Une requête refusée ne change ni l'inventaire ni le contenu du placard.

### 3.4 Sommeil

Le lit apparaît dans l'aménagement de la cabine. Il ne propose aucune action de sommeil. Le rythme automatique de sommeil accepté dans `docs/decisions/2026-11-20-facteurs-humains.md` reste inchangé.

## 4. Vérifications d'affichage

- La scène Polo montre un lit et un placard visibles dans `cabin_2` ; la porte est distincte des portes ordinaires.
- Le capitaine peut ouvrir et fermer la porte par l'interaction contextuelle ; un équipier PNJ ne déclenche pas l'interaction et ne franchit pas le seuil, même porte ouverte.
- Le placard affiche les objets portés et rangés, permet le dépôt et le retrait, et indique le refus quand il contient déjà huit objets.
- Aucun libellé d'interaction du lit n'apparaît ; le lit reste décoratif.

## 5. Invariants

- **CP-I1.** Chaque vaisseau commandé par un joueur a exactement une cabine réservée à son capitaine ; celle-ci est désignée dans les données de plan.
- **CP-I2.** Aucun PNJ n'est ni placé ni autorisé à se déplacer dans la cabine privée.
- **CP-I3.** Seul le personnage joueur qui commande le vaisseau peut actionner la porte et manipuler le placard.
- **CP-I4.** Un objet personnel possède un seul propriétaire et un seul emplacement à la fois.
- **CP-I5.** Le placard contient au plus huit objets individuels.
- **CP-I6.** Un objet n'est disponible pour son usage que dans l'inventaire porté.
- **CP-I7.** Le transfert entre inventaire et placard conserve l'identité et le propriétaire de l'objet.
- **CP-I8.** Dépôt, retrait, rejet, rejeu et reconnexion préservent l'état exact des objets.
- **CP-I9.** Le lit ne modifie pas le rythme de repos du personnage.

## 6. Critères d'acceptation

Les scénarios proposés sont dans `crates/kernel/tests/features/cabine_privee.feature`. Ils couvrent l'accès au local, le dépôt et le retrait, la limite de huit, la disponibilité, les objets initiaux et le rejeu.

## 7. Choix reçus de JF

- Une cabine par vaisseau, réservée au capitaine joueur.
- Polo : `cabin_2`.
- Le joueur ouvre et ferme explicitement la porte.
- Aucun PNJ n'entre, même lorsque la porte est ouverte.
- Lit décoratif ; sommeil automatique inchangé.
- Inventaire personnel générique, objets individuels définis en données.
- Placard persistant, capacité de huit objets ; inventaire porté sans limite dans ce composant.
- Objets initiaux : un pistolet et un uniforme civil, choix fictifs, portés au départ.
- Un objet rangé n'est pas disponible pour l'usage.

## 8. Choix techniques proposés

- Les types d'objets sont transmis au noyau comme faits de définition ; leur format de stockage en amont n'est pas fixé par cette spécification.
- Le changement d'emplacement d'un objet est autoritaire côté noyau ; le client ne fait qu'afficher la vue reçue et soumettre le transfert demandé.
- La commande d'ouverture de porte reste locale à la vue, comme la position précise du joueur à bord aujourd'hui. Le noyau vérifie néanmoins l'autorisation de rejoindre la pièce privée.

## 9. Validation

Les choix de la section 7 et les scénarios de `crates/kernel/tests/features/cabine_privee.feature` sont validés par JF le 2026-12-16.
