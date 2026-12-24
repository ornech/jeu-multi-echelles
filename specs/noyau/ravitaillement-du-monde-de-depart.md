# Composant : ravitaillement du monde de départ

- Statut : validée par JF le 2026-12-04 (« je valide », avec l'exclusion du vaisseau d'un personnage contrôlé)
- Date : 2026-12-04
- Porte visée : G3
- Origine : `specs/noyau/genese-du-monde-de-depart.md` (validée, section 6 : migration des stations du monde de référence) ; étape « le monde vivant, vu par le joueur » de `docs/feuille-de-route.md` (test de bout en bout : un vaisseau du service de ravitaillement part au tick prévu) ; réponses de JF du 2026-12-04 (migration réduite au ravitaillement ; route Kourou ↔ Tycho ; un Polo tiré au hasard ; valeurs du monde de référence ; première échéance à une heure du monde)
- Suppose : `specs/noyau/service-de-ravitaillement.md`, `specs/noyau/marche-de-station.md`, `specs/noyau/credits-et-achats.md`, `specs/noyau/cargaison.md`, `specs/noyau/cohortes.md`, `specs/noyau/serveur-sur-le-monde-de-depart.md`

## 1. Objet

Donner au monde de départ une première activité autonome : un cargo qui fait la navette entre la Station capitale de Kourou et la Colonie de Tycho, achète et livre des marchandises, sans joueur. Le service, les marchés et les caisses sont ceux du monde de référence, transposés ; le composant du service ne change pas.

Hors périmètre : les autres stations, marchés et services du monde de référence (relais) ; la consommation par habitant des catégories du monde de départ ; le passage des tests du monde de référence sur le monde de départ ; l'avance du monde par le serveur (brique 1 de l'étape suivante).

## 2. Données

Nouveau fichier `data/monde-depart/ravitaillement.toml`, lu par `starting_world`. Les valeurs reprennent le monde de référence (réponse de JF) ; seule la première échéance change.

**Service** (une table `[[service]]`) :

| Champ | Valeur | Origine dans le monde de référence |
| --- | --- | --- |
| `premier`, `second` | Station capitale de Kourou, Colonie de Tycho | Relais des Quais, Serres d'Utopia |
| `classe` | `polo` | la Navette (`light_freighter`) |
| `acceleration` | 9 810 mm/s² | `service_de_ravitaillement.json` |
| `duree_par_caisson` | 900 000 ms | idem |

**Dépannage** (tables `[[depannage]]`, 2026-12-24) : un dépanneur par table, avec son établissement (la base), les classes parmi lesquelles il est tiré, puis `acceleration`, `prix_du_carburant`, `marge_de_carburant` et `duree_du_plein` (`specs/noyau/service-de-depannage.md`, sections 3.1 et 3.11). Valeurs CHOIX FICTIF.

**Marchés** : les lignes de marché de Kourou et de Tycho viennent de la cartographie économique T0 (`economie-quantification-t0.json`), aux prix de la grille du commerce validée par JF le 2026-12-22 ; le fichier du ravitaillement n'ajoute que les lignes que la cartographie ne porte pas. (Mise à jour du 2026-12-23 : les trois lignes par établissement de la version initiale sont remplacées.)

**Ports au sol de la Terre** (JF, 2026-12-24) : les neuf bases ont un marché. Ce qu'elles reçoivent de leur arrière-pays (vivres, textiles, sucre) et ce qu'elles y envoient (métaux, électronique, produits médicaux) est donné par base dans `echanges_avec_la_terre`, CHOIX FICTIF. Une arrivée est une production sans industrie ni intrant, donc sans effet sur la part des autres stations ; un envoi est une consommation. Les arrivages partent à la moitié du prix de référence (`prix_initial_des_arrivages_pour_mille`), le plancher où leur marché descendrait de lui-même : au prix plein, les stocks de Mars prennent toutes les commandes à partir de la troisième semaine.

**Première échéance** : 3 600 000 ms (une heure du monde) pour les six lignes, au lieu d'une semaine ; la période reste d'une semaine (réponse de JF : un premier départ quelques minutes réelles après le démarrage, à k = 24).

**Caisses** (tables `[[caisse]]`) : une par établissement, solde initial de 50 crédits par habitant, complété chaque semaine à ce niveau (`specs/noyau/credits-et-achats.md`) ; l'unité est celle que nomme la convention de crédit du catalogue.

Statuts : service et première échéance DÉCISION DE CONCEPTION (réponses de JF du 2026-12-04) ; lignes et caisses CHOIX FICTIF, comme dans le monde de référence. *Simplification provisoire* (`provisoire` et `remplace_par` dans le fichier) : valeurs réglées pour des stations d'environ 50 000 habitants, remplacées par un calibrage propre à Kourou et Tycho.

**Consommation.** Les catégories de population du monde de départ ne déclarent aucune consommation par habitant : la consommation de référence de chaque ligne est donc celle de la ligne (`specs/noyau/cohortes.md`, section 3.2, point 2). C'est le comportement existant, non une règle nouvelle.

## 3. Développement par `starting_world`

Après les vaisseaux, les équipages et l'attribution des comptes :

1. **Porteur.** Les candidats sont les vaisseaux à quai au premier établissement, de la classe du service, dont aucun membre d'équipage n'est contrôlé par un compte, rangés par identifiant. Un candidat est tiré par le hasard à compteur : racine de la genèse, type de tirage `ravitaillement`, rang du service dans le fichier.
2. **Caissons.** Le porteur reçoit autant de lignes `caisson` que de places de caissons de sa classe, rangées dans le module de soute de son préréglage.
3. **Lignes** `ligne_de_marche`, `caisse` et `service_de_ravitaillement`, aux identifiants de la suite unique du monde de départ.
4. **Transporteurs du monde.** Chaque organisation d'un type portant `solde_de_transporteur` (`data/monde-depart/peuplement.toml`) reçoit une ligne `caisse_d_organisation` à ce solde, et chacun de ses vaisseaux à quai reçoit les caissons vides de sa classe, sauf si sa soute en contient déjà. Soldes CHOIX FICTIF, provisoires : 5 000 crédits pour un équipage indépendant, 50 000 pour une compagnie marchande. Sans eux, aucun transporteur PNJ ne couvre sa caution (`contractualisation.md`, section 3.5) et les offres de fret expirent toutes.

Le porteur garde son équipage, son propriétaire, son réservoir plein et son dock : aucun vaisseau ni personnage n'est ajouté, aucun total de la genèse ne change.

Exclure les vaisseaux d'un personnage contrôlé garantit que le joueur reste à quai quand le cargo part : il le voit partir, il ne part pas avec lui.

## 4. Import dans le noyau

`world` lit ces lignes avec ses lecteurs actuels (marché, crédit, cargaison, ravitaillement). L'état zéro admet désormais les objets qu'elles décrivent, après ceux qu'ils citent, contrôlés comme les faits correspondants du monde de référence : lignes de marché, ouvertures de caisse, caissons, services de ravitaillement, services de dépannage. Aucun fait n'est inscrit pour eux (`2026-12-03-etat-zero-du-monde.md`, point 1). Les soldes initiaux des caisses sont la monnaie de départ : la conservation se vérifie à partir d'eux.

## 5. Refus

| Cas | Motif |
| --- | --- |
| fichier illisible, champ manquant ou inconnu | `genesis.supply_file_malformed` |
| établissement du service, d'une ligne ou d'une caisse inconnu | `genesis.unknown_place` |
| classe inconnue du catalogue | `genesis.unknown_class` |
| aucun vaisseau candidat au premier établissement | `genesis.no_carrier_available` |
| classe sans place de caissons, ou préréglage sans module de soute | `genesis.carrier_without_hold` |

Les refus du composant (`supply_*`, `market_*`, `credit_*`) s'appliquent à l'import comme à l'amorçage : un objet refusé refuse tout l'état zéro.

## 6. Garanties à traduire en tests et scénarios

| Repère | Garantie |
| --- | --- |
| RM-T01 | L'état zéro contient un service entre Kourou et Tycho dont le porteur est un Polo à quai à Kourou, au réservoir plein, avec 4 caissons vides dans sa soute. |
| RM-T02 | Aucun membre d'équipage du porteur n'est contrôlé par un compte ; même racine, même porteur. |
| RM-T03 | Kourou et Tycho ont chacun au moins trois lignes de marché et une caisse ; la première échéance est à une heure du monde. |
| RM-T04 | Le FactLog après la genèse ne contient toujours que les définitions puis un point de contrôle (GE-T02) ; les totaux de la genèse sont inchangés (GE-T03, GE-T05). |
| RM-T05 | En avançant le monde jusqu'à la première échéance, puis jusqu'à la fin des chargements, le porteur charge à Kourou des caissons de biens consommés à Tycho, payés par sa caisse, fait le plein et part pour Tycho ; il n'est plus à quai à Kourou. |
| RM-T06 | Chaque cas de la section 5 refuse la genèse avec son motif. |
| RM-T07 | La somme des soldes des caisses est la même avant et après les achats (conservation). |

## 7. Choix confirmés par JF le 2026-12-04

- Un fichier `ravitaillement.toml` séparé, plutôt que des tables ajoutées à `lieux.toml` : il se retire d'un bloc quand le calibrage propre viendra.
- Le porteur exclut les vaisseaux d'un personnage contrôlé (section 3).
- Les catégories gardent zéro consommation par habitant ; la ligne fait foi.
