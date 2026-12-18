# Décision : portée des vaisseaux, recalibrage d'abord, sauts ensuite

- **Date** : 2026-12-17
- **Statut** : proposée
- **Modifie** : aucune décision acceptée à ce stade ; l'étape 1 (section 2) modifiera des valeurs de `specs/noyau/gamme-de-propulsion.md` et du catalogue des classes, ce qui exigera l'accord de JF sur les valeurs
- **Concerne** : `2026-11-28-vol-carburant-et-panne.md` ; `2026-11-25-acceleration-des-vaisseaux.md` ; `2026-11-20-cadre-etendue-epoque.md` ; `2026-11-23-fiction-documentee-technologique.md` ; `2026-12-04-navigation-vers-stations-et-astres.md`
- **Origine** : demande de JF du 2026-12-17 (le carburant limite le rayon d'action ; les bases au-delà de Mars sont hors de portée ; piste d'un hyperdrive) ; choix de JF « les deux, par étapes » ; rédaction de Claude

## 1. Problème

Le cargo témoin éjecte à 1 000 km/s et dispose d'environ 215 km/s de variation de vitesse. À 1 g, accélération puis freinage, il atteint au plus environ 1,18 million de km (`specs/noyau/gamme-de-propulsion.md`, « Portée du cargo témoin »). Le coût en carburant croît comme la racine de la distance : au-delà de la Lune, les bases sont inaccessibles. Ces valeurs sont des CHOIX FICTIFS provisoires, non une conséquence du cadre.

## 2. Décision (choix de JF : deux étapes)

| Étape | Contenu | Statut |
| --- | --- | --- |
| 1. Recalibrage | rendre le système solaire jouable sans exception à la physique : relever la vitesse d'éjection (le cadre cite Daedalus, de l'ordre de 10 000 km/s), revoir réservoirs et classes, garder le plein gratuit aux escales ; la durée des longs trajets se traite par l'avance du monde (`specs/noyau/avance-du-monde.md`) | à spécifier ; valeurs à valider par JF |
| 2. Sauts (hyperdrive) | étudié seulement après l'étape 1, et d'abord pour des voyages hors du système | hors cadre tant qu'une décision acceptée ne consigne pas l'exception |

## 3. Ordres de grandeur (calculs de Claude, à contrôler)

Avec la formule de la fusée idéale et un trajet rectiligne, accélération constante puis freinage symétrique : variation de vitesse = 2 × racine(g × distance).

| Trajet à 1 g | Part de carburant à 1 000 km/s | Part de carburant à 10 000 km/s |
| --- | --- | --- |
| Mars–ceinture, 1 ua | environ 91 % | environ 22 % |
| 30 ua (Neptune) | hors de portée | environ 73 % ; environ 34 % à 0,1 g |

## 4. Conditions de l'étape 2, si elle est ouverte

- Exception à la physique consignée par une décision acceptée par JF, avec modification de la section « Portée du réalisme » de `CLAUDE.md` et de `docs/architecture.md`.
- Pas de violation de la conservation de l'énergie (`2026-11-23-fiction-documentee-technologique.md`, T2) : le saut a un coût.
- Positions pendant et après le saut définies dans le noyau (rendez-vous, secours, radar, poursuite).
- Effet sur la géopolitique de la distance évalué avant toute spécification.

## 5. Questions ouvertes (étape 1)

Vitesse d'éjection retenue ; classes concernées ; plafond de masse de carburant par classe ; régime de poussée par défaut pour les longs trajets.

Réponses du 2026-12-17 (`specs/noyau/propulsion-longue-portee.md`) : la masse restant exclue du jeu (`2026-12-11-masse-sans-effet.md`), la vitesse d'éjection ne sert qu'au calibrage hors données ; le propulseur longue portée déclare un débit (6 g/s) et un plafond d'accélération (780 mm/s²), et le plafond d'un vaisseau est le plus bas de la limite de vol et de ses modules. Polo seul ; pas de plafond de carburant par classe.

## 6. Constat sur la commande de poussée (2026-12-17, demande de JF)

JF signale que la gestion de la poussée des réacteurs dysfonctionne et doit être modifiable en temps réel. Constats de lecture du code, sans modification :

- Le noyau accepte la commande `thrust_setpoint` (`crates/kernel/src/kernel.rs`, `system_control_set`) et mémorise le niveau, mais le vol reste au profil `constant_acceleration` (`specs/noyau/vol-et-carburant.md`, section 4) : le niveau n'agit ni sur l'accélération, ni sur la consommation, ni sur la trajectoire. La commande est donc sans effet sur le monde.
- Le client n'envoie le niveau qu'au relâchement du levier et ignore toute commande tant que la précédente n'a pas reçu sa réponse (`client/scripts/main.gd`, `_propulsion_set`) : des changements rapprochés sont perdus.
- Le levier revient à zéro à chaque rafraîchissement et ne reflète pas le niveau réellement appliqué (`client/pilot/throttle_control.gd`).
- Les niveaux sont trois crans nommés ; le noyau porte des valeurs de repli codées en dur pour `idle`, `cruise` et `full`, contraires à la règle « aucune donnée du monde codée en dur ».

Ce chantier change une règle de vol (la poussée devient une entrée du profil) : il appelle une spécification validée par JF, liée au « régime de poussée par défaut » de la section 5.

Aucun code n'est écrit par cette décision.

Réponse de JF (2026-12-17) : il faut au moins deux modes de pilotage, AUTO et MANUEL ; la poussée et la portée sont spécifiées en parallèle. Spécifications proposées, à valider : `specs/noyau/pilotage-auto-manuel.md` et `specs/noyau/propulsion-longue-portee.md`.
