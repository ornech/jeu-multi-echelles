# Classes de vaisseaux du monde de départ

- Statut : noms, rôles, dotations de principe et bases des douze classes validés par JF ; fiches et préréglages provisoires établis, équipements de mission et bilans à vérifier ; modifiée par `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md` (2026-12-03) ; Nansen et Slocum (vaisseau de départ du joueur) ajoutées sur choix de JF du 2026-12-23
- Date : 2026-12-02
- Porte visée : G3
- Origine : choix de JF du 2026-12-02 ; `docs/decisions/2026-11-29-module-et-systeme-embarque.md`, `docs/decisions/2026-11-29-prereglages-et-emplacements.md` et `docs/decisions/2026-12-02-architecture-electrique-vaisseau.md` (acceptées)
- Statut des dotations de catalogue : **CHOIX FICTIF** ; source facultative

## 1. Objet

Consigner les classes et les dotations de principe choisies pour le monde de départ. Les configurations de propulsion figurent dans `specs/noyau/gamme-de-propulsion.md` et la fiche provisoire de Polo dans `specs/noyau/calibrage-polo.md`. JF a validé la première base des autres classes dans `specs/noyau/calibrage-des-autres-classes.md` ; leurs équipements de mission restent à définir.

Un système embarqué est un équipement fonctionnel ; un module est un espace installé à bord. La classe définit les emplacements et les places de module ; un préréglage décrit une configuration, tandis que chaque vaisseau liste ses propres systèmes et modules.

## 2. Socle commun proposé et validé

Les vaisseaux habités disposent d'une propulsion et de réserves de carburant, d'un générateur, de radiateurs, d'un support de vie, de moyens de navigation et de communication, d'un sas, de protections contre les radiations et les débris, et de matériel de secours. Leur réseau électrique suit la décision sur l'architecture électrique.

La limite de propulsion à fusion de 1 g continu est une **DÉCISION DE CONCEPTION provisoire** (`docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`) ; elle ne garantit pas que chaque vaisseau chargé puisse atteindre cette accélération. La masse, l'alimentation et l'évacuation de chaleur contraignent la configuration.

## 3. Classes et dotations de principe

| Classe | Rôle | Dotation en plus du socle commun |
| --- | --- | --- |
| Slocum | Cargo d'un seul pilote, vaisseau de départ | Un siège, un caisson, un placard personnel ; ni couchette, ni cuisine, ni arme : le pilote dort dans les stations. |
| Nansen | Petit cargo | Deux ou trois personnes, deux caissons, un poste de tir ; plan et valeurs provisoires dérivés du Polo. |
| Polo | Cargo léger | Soute à caissons, équipements d'arrimage et de manutention, espace équipage compact, matériel de réparation courant. |
| Hellas | Cargo lourd | Grandes soutes à caissons, manutention renforcée, contrôle de cargaison, atelier et espaces de vie. |
| Gagarine | Transport de passagers | Cabines ou espaces passagers, sanitaires, réserves adaptées, infirmerie, équipements d'évacuation et de secours. |
| Pallas | Transport de minerai | Soutes à vrac, équipements de chargement et de déchargement, contrôle des poussières et arrimage. |
| Encelade | Transport de glace et de fluides | Cuves ou soutes isolées selon la cargaison, pompes et raccords de transfert, contrôle des fuites et des températures. |
| Cérès | Extraction minière | Capteurs de prospection rapprochée, équipements d'extraction et de manutention, stockage tampon, atelier et sas de travail. Pallas transporte le minerai. |
| Hopper | Remorquage et secours | Moyens de remorquage et d'amarrage, matériel de réparation, équipements de transfert de personnes, espace médical et réserves de secours. |
| Hypatie | Recherche scientifique | Capteurs d'observation, laboratoire, stockage d'échantillons, espace de travail et moyens de déploiement d'instruments. |
| Cassini | Patrouille de police | Capteurs de surveillance et d'identification, communications, équipement d'inspection, sas d'intervention et espace sécurisé pour les personnes retenues. Armement éventuel à définir. |
| Jackson | Corvette | Capteurs militaires, communications sécurisées, poste de coordination, protection de l'équipage ; équipements militaires à définir. Mission proposée : patrouille et protection locale. |
| Terechkova | Frégate | Dotation de principe de la corvette, avec espaces de commandement, de maintenance et de vie adaptés à des missions plus longues ; équipements militaires à définir. |
| Copernic | Croiseur | Espaces de commandement et de coordination, capteurs, communications, atelier, infirmerie et protection renforcée ; équipements militaires à définir. Mission proposée : bâtiment lourd capable de coordonner une force. |

## 4. Points à définir

- JF a validé le 2026-12-02 l'attribution automatique des classes aux vaisseaux des organisations et de leur équipement de base. Il a également validé le principe d'une localisation approximative provisoire sans amarrage imposé à la création ; la décision `docs/decisions/2026-12-02-creation-de-vaisseaux-sans-amarrage.md` est acceptée. Son application reste à spécifier ; les vaisseaux du monde de départ ne sont pas encore immatriculés ni équipés dans le noyau.
- Chaque vaisseau du monde de départ doit recevoir une immatriculation unique, utilisée comme nom initial, selon l'accord de JF du 2026-12-02. Elle peut employer un préfixe de l'État ou de l'organisation auquel appartient le vaisseau ; cela ne préjuge pas d'un rattachement qui n'aurait pas encore été établi.
- Les affectations, identités et localisations initiales sont des **CHOIX FICTIFS**, sans source ; la localisation approximative est une simplification provisoire à remplacer par des positions détaillées.
- Vérifier les dimensions, masses, effectifs, capacités, emplacements, places de module et performances provisoires de chaque classe ou équipement ; statut obligatoire pour chaque valeur.
- Compléter les fiches des systèmes embarqués et modules propres aux missions et leurs préréglages compatibles avec les contraintes de chaque classe.
- Vérification et mise en données des configurations de propulsion validées : `specs/noyau/gamme-de-propulsion.md`, section 4.
- Composition des quatre marines et affectation des classes aux autres organisations du monde de départ.
- Pour cette répartition, JF a validé le 2026-12-02 le principe suivant : retenir les classes compatibles avec la mission et l'équipage disponible, puis tirer selon une courbe de Gauss sur la masse de coque, dont le centre augmente avec le nombre de membres de l'organisation. À choix comparables, une petite organisation a moins de chances d'obtenir un gros vaisseau ; les petites flottes ne présentent pas nécessairement une cloche visible. Le plafond de six gros vaisseaux s'applique à l'État et à sa marine réunis.
- Copernic est réservée aux États ; sa masse de coque doit être revue pour devenir celle de la classe la plus lourde, fixée à 2 400 t le 2026-12-03 (`docs/decisions/2026-12-03-lieux-et-classes-du-depart.md`, point 7). Les paramètres de la courbe, les classes concernées par le plafond et le sourçage restent à définir. Cette répartition n'est pas encore appliquée.
- Polo est une classe distincte du cargo léger existant et peut accueillir les six membres d'un équipage indépendant (JF, 2026-12-02). Sa fiche provisoire reprend le plan et les dimensions du cargo témoin ; ses aménagements restent à vérifier. Le cargo léger existant garde son équipage prévu de 1 à 4 personnes (`docs/decisions/2026-11-29-prereglages-et-emplacements.md`, PR9). L'affectation effective des classes aux vaisseaux reste à définir.
- Armement éventuel : aucune catégorie d'armement n'est encore définie ; une décision et une spécification précèdent sa première introduction.
- Correction d'une classe : les nouvelles définitions s'appliquent aux créations ultérieures ; un vaisseau existant ne change que par un fait explicite (`specs/noyau/catalogue-du-monde.md`, section 3). L'outil d'édition des classes reste à spécifier.
