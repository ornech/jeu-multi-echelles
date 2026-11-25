# Prototype papier : cartes de situation

Annexe de `docs/prototype-papier.md`. Toutes les cartes sont **CHOIX FICTIF**. Forme : déclencheur | situation | options (niveau de risque). Une option sans niveau de risque se résout sans dé. Les livraisons courantes du consortium sont déléguées (ordre permanent) : une carte agit sur les livraisons du jour (« journée perdue » : revenu du jour nul) ou sur la caisse (« incident » : −200 crédits). « Tirage » : la carte n'a pas de déclencheur de ressource.

## Consortium (vue par un capitaine sous contrat)

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| F1 | Approvisionnements < 3 | transport urgent de vivres demandé | accepter (prime ; incident : un autre contrat est retardé) ; refuser |
| F2 | Crédits < 3 | hausse des droits d'escale, prélevée sur la caisse | payer (incident) ; négocier (moyen) ; faire escale ailleurs (journée perdue) |
| F3 | Effectifs < 3 | transporter des recrues depuis Mars | accepter ; refuser |
| F4 | Tirage | contrôle d'arrivée renforcé | s'y soumettre ; corrompre l'inspecteur (moyen) |
| F5 | Tirage | un cargo du consortium ne répond plus, entre Deimos et l'orbite basse | signaler ; partir à sa recherche (élevé, prime possible ; l'ordre permanent est suspendu : journée perdue) |
| F6 | Tirage | la police demande de transporter un détenu | accepter ; refuser |
| F7 | Tirage | pièces à livrer d'urgence à la station de Deimos | accepter (prime ; hors ordre permanent : journée perdue) ; refuser |
| F8 | Tirage | renouvellement du contrat | accepter les conditions ; renégocier (moyen) ; approcher la compagnie rivale |

## Horde (vue par un capitaine allié)

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| H1 | Carburant et pièces < 3 | réclamation de l'équipage : carburant et pièces manquent ; abordage ou achat au port libre | ordonner l'abordage (moyen) ; ordonner l'achat (coûte du butin) |
| H2 | Butin < 3 | grogne de l'équipage | proposer une cible risquée (élevé) ; avancer de l'argent sur ses fonds ; laisser partir les mécontents |
| H3 | Membres < 3 | recrutement au port libre | recruter un inconnu (moyen) ; recruter un déserteur du consortium (informations, moyen) |
| H4 | Tirage | la compagnie rivale offre de payer l'attaque des cargos du consortium | accepter seul ; porter l'offre à l'assemblée du port libre ; refuser |
| H5 | Tirage | un équipier est accusé d'avoir caché du butin | appliquer les articles ; le défendre (réputation en jeu) |
| H6 | Tirage | cargo intercepté | aborder (moyen) ; exiger la reddition (élevé) ; renoncer |
| H7 | Tirage | revendre le butin à Stickney (expédition Mars–ceinture) | entrer soi-même (contrôle d'arrivée : risque de saisie du robot) ; passer par un intermédiaire des docks (moyen) |
| H8 | Tirage | réclamation de l'équipage : un équipier blessé au combat demande son indemnité | payer sur le fonds commun ; contester (le capitaine décide seul ; moral −1) |

## Bord (pendant l'expédition ou un long transit)

Elles appliquent des décisions acceptées, données entre crochets. Les valeurs sont CHOIX FICTIF. Elles servent en transit dans les deux modes (section 2 du document principal), non pour les livraisons déléguées. B1 se joue au départ, hors tirage.

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| B1 | Départ | un équipement en panne, hors de la MEL ou en limite | partir quand même ; rester et réparer (affaire à quai, 2 h) [`2026-11-20-mel-et-depart.md`] |
| B2 | Tirage | alarme dont la fiabilité est douteuse | la croire (détour, carburant) ; l'ignorer (moyen) [`2026-11-20-mel-et-depart.md`, §2] |
| B3 | Tirage | réclamation de l'équipage sur la paie | céder ; négocier ; sanctionner [`2026-11-20-moral-loyaute-remuneration.md`] |
| B4 | Tirage | le second conteste une décision | maintenir ; suivre son avis [`2026-11-20-mel-et-depart.md`, §4, gradient d'autorité] |
| B5 | Tirage | consommation de carburant supérieure à la prévision | réduire la poussée (trajet plus long) ; maintenir (moyen) |
| B6 | Tirage | un vaisseau inconnu suit la trajectoire | changer de cap ; appeler ; ignorer (moyen) |
| B7 | Tirage | vol constaté dans la soute | enquêter (moyen) ; fermer les yeux ; fouiller l'équipage (loyauté −1) |
| B8 | Tirage | message reçu avec retard (délai de communication) | agir sur l'information ; attendre une confirmation |

## Syndicat des dockers

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| S1 | Caisse < 3 | collecte | cotiser ; refuser (réputation dockers −1) |
| S2 | Soutien < 3 | menace de grève, déchargements bloqués (voir C3) | attendre (journée perdue) ; décharger ailleurs ; payer des briseurs de grève (moyen) |
| S3 | Adhérents < 3 | recrutement parmi les équipages de passage | laisser recruter son équipage ; s'y opposer (moral −1) |
| S4 | Tirage | rumeur : la grève serait financée par la compagnie rivale | enquêter (moyen) ; diffuser la rumeur ; l'ignorer |
| S5 | Tirage | docks bloqués, prix des vivres en hausse pour les visiteurs | payer ; se fournir au marché noir (moyen) |
| S6 | Tirage | un délégué arrêté demande à être exfiltré | accepter (élevé) ; refuser |
| S7 | Tirage | la direction et le syndicat négocient | servir d'intermédiaire ; rester à l'écart |
| S8 | Tirage | contrebande tolérée aux docks contre une part | y participer (moyen) ; la dénoncer |

## Compagnie minière rivale

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| C1 | Minerai livré < 3 | elle cherche des transporteurs | contrat mieux payé : accepter (remplace l'ordre permanent, rompt le contrat avec le consortium) ; refuser |
| C2 | Contrats < 3 | elle achète les horaires des cargos du consortium | vendre (moyen) ; refuser ; prévenir la direction |
| C3 | Crédits < 3 | matériel à bas prix d'origine douteuse | acheter (moyen : pièce non conforme) ; refuser |
| C4 | Tirage | elle cherche un intermédiaire vers la horde | accepter ; refuser ; informer la police |
| C5 | Tirage | indices de sabotage à la mine du consortium | enquêter (moyen) ; signaler ; se taire |
| C6 | Tirage | elle cherche un informateur à Stickney | accepter ; refuser |
| C7 | Tirage | elle veut racheter un contrat de minerai | faciliter contre commission ; s'y opposer |
| C8 | Tirage | conflit de concession sur un astéroïde, témoin requis | témoigner pour le consortium ; pour la compagnie (contre paiement) ; refuser |

## Personnel (filtré par l'ambition)

| N° | Déclencheur | Situation | Options |
| --- | --- | --- | --- |
| P1 | Tirage | un supérieur offre un meilleur contrat contre un service douteux | accepter ; refuser |
| P2 | Tirage | un ancien camarade réapparaît avec une dette | payer ; refuser ; l'utiliser |
| P3 | Tirage | vaisseau d'occasion à vendre | acheter (crédits) ; s'associer (moyen) |
| P4 | Tirage | rumeur sur soi, vraie ou fausse | démentir ; ignorer ; retourner la rumeur (moyen) |
| P5 | Tirage | association proposée pour une contrebande | accepter (moyen) ; refuser |
| P6 | Tirage | le robot consigne au Logbook un fait compromettant | annoter ; laisser tel quel (annotation décidée, `2026-11-21-journal-original-copie-acces.md`) |
| P7 | Tirage | offre de rachat de sa dette par un tiers | accepter (nouveau créancier) ; refuser |
| P8 | Tirage | mission proposée dans la zone frontière | accepter (élevé) ; refuser |
