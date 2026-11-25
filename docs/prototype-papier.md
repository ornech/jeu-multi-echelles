# Prototype papier : boucle de jeu et objectifs du joueur

- **Statut** : proposée (2026-11-25)
- **Feuille de route** : étape 16 (`docs/feuille-de-route.md`) ; point D5 et règle F8 de `docs/decisions/2026-11-22-methode-juste-a-temps.md`.
- **Cartes** : `docs/prototype-papier-cartes.md` (annexe).

## 0. Cadre et interdits

L'intérêt du jeu ne se vérifie pas par un scénario Gherkin mais par ce prototype (F8). Il précède tout nouveau détail sur le robot (D5).

- **Aucun code.** Rien dans `regles/`, `specs/`, `schemas/`, `crates/`. Aucun `.feature`.
- **Valeurs du prototype.** Crédits, seuils, pourcentages, cartes et statuts sont **CHOIX FICTIF** : des valeurs de prototype, pas des valeurs du monde. Aucune n'entre dans le jeu sans être sourcée.
- **Gel jusqu'à G1** (graines, statuts d'organisations, seconde organisation) : non touché ; ce document ne crée aucune donnée du monde.
- **Vocabulaire.** Logbook, jamais « journal » seul. On écrit « carte de situation ». Sur table, une carte de situation tient le rôle qu'aura une graine dans le jeu (`docs/decisions/2026-11-23-mecanisme-graines.md`) : amener au joueur, depuis l'état d'une organisation, une situation à traiter. Elle n'en reprend ni le cycle de vie ni les étapes.
- **Inspiration.** L'ambiance s'inspire de la série *The Expanse* (James S. A. Corey). Aucune règle n'en découle ; la série n'est pas une source.

## 1. Objet et protocole

- **Livrable** : un prototype jouable sur table (fiches, cartes, d100) avec ses règles et son protocole de test. Méthode : prototypage papier [@fullerton2024gdw].
- **Périmètre** : une seule échelle, celle du point de départ : le capitaine et son petit vaisseau (`docs/decisions/2026-11-25-point-de-depart-capitaine.md`, proposée).
- **Durée** : une partie = une semaine du monde = 7 tours. 1 tour = 1 jour du monde = environ 1 h réelle (k = 24, `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`, k inchangé).
- **Joueurs** : JF en solo ; Claude tient le rôle d'un second joueur.
  - **Limite** : une IA vérifie que les règles tiennent ; elle ne juge pas l'intérêt du jeu. Seul JF, puis de vrais joueurs, le jugent.
  - Phase en groupe (JF meneur, 1 à 3 joueurs) : reportée au moment où des joueurs seront disponibles.
- **Critères de réussite d'une partie** :
  1. au moins un vrai choix par tour ;
  2. le nombre de tours passés à attendre sans rien décider.
- **Vrai choix** : arbitrage, incertitude ou conséquence durable (règle de conception de `docs/decisions/2026-11-20-liberte-d-action.md`).

## 2. Hypothèses testées

Le prototype répond à trois faiblesses relevées le 2026-11-24 :

1. Une situation produite par le monde ne garantit pas que le joueur ait un choix à faire.
2. Un retour d'information lent et incertain peut faire perdre le sentiment d'agir.
3. Les premières heures doivent tenir seules.

### Point de vigilance de l'hypothèse 2 : le transit

Le prototype utilise comme hypothèse l'accélération de `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md`, **proposée et non acceptée** : 1 g (≈ 9,81 m/s²), poussée continue, accélération puis freinage. Formule : t = 2 √(d / a) ; 1 ua = 1,496 × 10¹¹ m ; k = 24. Une partie dure 7 tours ; un tour vaut environ un jour du monde.

Calcul pour Mars–ceinture (distance SOURCE À VÉRIFIER : elle varie avec les positions) :

| Distance | t à 1 g (jours du monde) | Temps réel (k = 24) |
| --- | --- | --- |
| 0,7 ua (1,047 × 10¹¹ m) | ≈ 2,4 | ≈ 2,4 h |
| 1,0 ua | ≈ 2,9 | ≈ 2,9 h |
| 1,5 ua (2,244 × 10¹¹ m) | ≈ 3,5 | ≈ 3,5 h |

À 0,3 g, les durées sont multipliées par ≈ 1,8 : de 4,4 à 6,4 jours.

**Régimes de trajet Mars–ceinture** (arrondis du calcul ci-dessus ; consommations CHOIX FICTIF) :

| Régime | Durée | Carburant |
| --- | --- | --- |
| Rapide (1 g) | 3 tours | 2 unités par tour |
| Économique (≈ 0,3 g) | 5 tours | 1 unité par tour |

Le régime rapide coûte 6 unités et le régime économique 5 : le temps s'échange contre le carburant, et les deux tours gagnés pèsent sur un calendrier de 7 tours.

**Pointe à 3 g** : au plus un tour par trajet, coûte 3 unités de carburant. Pour chaque équipier, d100 ≤ 20 donne une blessure légère et son moral baisse de 1. CHOIX FICTIF, en attendant des sources physiologiques : aucune valeur de tolérance n'est retenue.

Le paquet « Bord » (annexe) occupe les jours de transit.

### Faiblesses hors du prototype

Deux faiblesses relèvent d'une décision de JF et non du prototype :

- le monde qui avance pendant l'absence du joueur ;
- la liberté totale qui attire les prédateurs. Le choix de l'organisation de départ (section 3) y répond en partie.

## 3. Deux départs opposés, deux capitaines

Le joueur choisit l'organisation à laquelle il prête allégeance au départ. Ce choix est fondamental pour JF ; ce n'est pas une jauge morale (`liberte-d-action`, point 1).

**Capitaine allié à la Fondation Phobos**
- Indépendant, sous contrat de transport avec la fondation.
- Propriétaire de son vaisseau, avec un prêt à rembourser. **Le prêteur est la fondation : CHOIX FICTIF, à confirmer par JF.**
- Revenus réguliers : livraisons payées au contrat.
- Sanctions possibles : amende, perte du contrat, retrait des droits d'escale. La rétrogradation ne s'applique qu'aux membres PNJ de la fondation.

**Capitaine pirate**
- Propriétaire de son vaisseau, allié d'une horde.
- Capital de départ plus élevé (un bon coup passé, justifié par la préhistoire).
- Revenus irréguliers : le butin.

**Zones de contact** : les docks et le marché noir de la Station Stickney ; les transports de minerai, que le capitaine de la fondation peut effectuer et que la horde attaque.

## 4. Fondation Phobos et Station Stickney

Tout ce qui suit est CHOIX FICTIF, sauf mention.

- **Lieu.** La station est construite sur Phobos ; elle s'appelle Station Stickney, d'après le plus grand cratère de Phobos (RÉEL). Phobos est la plus grande et la plus proche des deux lunes de Mars (RÉEL). L'orbite de Mars a été choisie pour sa proximité avec la ceinture (DÉCISION DE CONCEPTION).
- **Activités.** Port d'escale et de commerce entre Mars et la ceinture ; chantier de réparation ; centre de recherche ; usine de traitement du minerai.
- **Direction.** Un directeur nommé par un conseil, avec la police de station sous ses ordres. Cohérent avec le dirigeant unique de `docs/decisions/2026-11-23-statuts-organisations.md`.
- **Population.** Quelques milliers d'habitants, de deux sortes : les membres (logés, payés, soumis aux statuts) et les visiteurs (équipages, marchands), qui n'ont que des droits d'escale et paient tout.
- **Air, eau, vivres.** Contrôlés par la fondation, fournis aux membres, vendus aux visiteurs.
- **Quartiers.** Docks (visiteurs) ; zones de travail (chantier, usine, laboratoire) ; habitations (membres). Une vie en marge existe aux docks : marché noir, bar louche.
- **Classes des membres.** Trois : manœuvres (mine, cargo), techniciens (chantier, usine), cadres (laboratoire, port). La direction est hors classe. Chaque membre a un poste attribué et peut demander à en changer.
- **Règles.** Armes interdites dans la station. Tout vaisseau qui arrive est contrôlé. Chaque membre doit un temps de service à la station.
- **Sanctions des membres.** Infraction légère : amende. Récidive : rétrogradation d'une classe (moins payée, métier plus dur : mineur, pilote de cargo de minerai). Infraction grave : rétrogradation à la classe la plus basse, et détention.
- **Rivaux** (génériques, sans nom) : un syndicat de dockers ; une compagnie minière concurrente.

## 5. La horde

- **Forme.** Association lâche de capitaines égaux, propriétaires de leurs vaisseaux, qui ne se réunissent qu'au port libre. Trois ou quatre vaisseaux, dont celui du joueur ; une quarantaine de personnes. Pas de chef de la horde.
- **Mode de vie.** Nomade : elle vit sur ses vaisseaux. Le port libre de la ceinture est hors de toute juridiction : on s'y ravitaille, on y revend, on y partage. Modèle : Nassau vers 1716–1718 [@woodard2007republic], à vérifier. Pas de base cachée : option écartée par JF.
- **Articles du bord.** Chaque équipage signe des articles inspirés de ceux de Bartholomew Roberts (1721), rapportés par Johnson [@johnson1724general] et analysés par Leeson [@leeson2009invisible]. Contenu cité de mémoire, **à vérifier sur le texte** :
  - vote de chacun sur les affaires importantes ;
  - partage par parts : capitaine et quartier-maître 2 parts, autres officiers 1,5 ou 1,25, les autres 1 ;
  - indemnité prélevée sur le fonds commun pour un membre mutilé au service ;
  - fraude envers la compagnie : abandon sur une île (*marooning*) ; vol entre camarades : sanction, puis débarquement ;
  - désertion au combat : mort ou abandon ;
  - querelles interdites à bord, réglées à terre.
  - La peine de mort relève de la question PEGI ouverte (`liberte-d-action`). Sur table, elle est seulement mentionnée.
- **Écart au modèle de Roberts, à consigner.** Chez Roberts, le capitaine est élu et révocable. Ici il est propriétaire et ne peut pas être révoqué par vote : l'équipage mécontent peut partir, protester ou se mutiner (`2026-11-20-moral-loyaute-remuneration.md`, §4 et §5). **CHOIX FICTIF, à confirmer par JF.**
- **Proies.** Les transports de minerai entre la ceinture et Stickney. La compagnie rivale peut payer un capitaine de la horde pour attaquer les transports de la fondation (modèle des lettres de marque).
- **Ravitaillement.** Carburant et pièces s'obtiennent en achetant au port ou en abordant un vaisseau. Points faibles : la rareté des proies et le risque de chaque abordage.

## 6. Survie des organisations

Principe validé par JF : un groupe social n'a qu'une vocation, survivre. Appuis, à vérifier : écologie des populations d'organisations [@hannan1977population] ; dépendance aux ressources [@pfeffer1978external].

Sur table : chaque organisation a trois ressources vitales, sur une piste de 0 à 10. Le seuil d'alerte est à 3. Sous ce seuil (valeur 2 ou moins), ses statuts déclenchent une action pour rétablir la ressource, et une carte de son paquet est tirée (la carte dont le déclencheur correspond, sinon une carte « Tirage »).

| Organisation | Ressources (valeur de départ) |
| --- | --- |
| Fondation | approvisionnements (6), crédits (7), effectifs (6) |
| Horde (somme des vaisseaux) | carburant et pièces (4), butin (5), membres (6) |
| Syndicat | adhérents (6), caisse de grève (3), soutien des dockers (6) |
| Compagnie rivale | minerai livré (5), crédits (6), contrats (4) |

- **Érosion.** Chaque tour, pour chaque organisation, un d100 ≤ 30 fait baisser d'un point la ressource choisie par le meneur.
- **Menaces.** Elles naissent des ressources passées sous leur seuil (une carte de situation). Pour le pirate s'ajoutent les sanctions des articles du bord. Pas de liste fixe.
- **Rétablissement.** Une option choisie qui rétablit la ressource (livraison de vivres, crédits versés) la remonte de 1 à 3 points, au choix du meneur.

## 7. Le joueur, son équipage et son vaisseau

**Fiche personnage** : crédits, dette, contrat ou allégeance, ambition, réputation par public (direction, dockers, horde, port libre, compagnie rivale).

**Fiche équipage** : 2 à 4 PNJ. Pour chacun : nom, poste, compétence (signal visible seulement, `2026-11-20-recrutement-autoselection.md`), moral (0–10), loyauté (0–10), rémunération.
- Moral : se dissipe vers sa base. Loyauté : s'accumule lentement, s'effondre en cas de trahison découverte (`moral-loyaute-remuneration`).
- Côté fondation, le joueur choisit au départ entre salaire et parts pour son équipage : décision intéressante déjà nommée.
- Côté pirate, les articles du bord s'appliquent.

**Fiche vaisseau** (les deux départs) : systèmes (état perçu ; état réel caché, tenu par le meneur), écarts à la MEL, alarmes, carburant, soute.

| Départ | Crédits | Dette | Revenu | Équipage |
| --- | --- | --- | --- | --- |
| Fondation | 500 | prêt 20 000, remboursement 600 au tour 7 | 300 par livraison au contrat | 3 PNJ |
| Horde | 1 500 | aucune | part du butin | 3 PNJ |

**Mise en place** (ajustement de jouabilité, CHOIX FICTIF) : le vaisseau est à quai à Stickney au tour 1. Il transporte la cargaison du contrat (fondation) ou un butin à revendre (horde). Le meneur tire deux cartes « Tirage » de paquets différents, qui forment la situation du tour 1. La carte B1 (départ avec un défaut) se joue au premier départ. Le joueur peut partir pour la ceinture quand il veut ; un aller-retour rapide dure 6 tours, un aller-retour économique 10 : il dépasse la partie.

**Ambitions** (`liberte-d-action` : déclarées et consignées au Logbook). Une courte liste par départ, plus du texte libre.
- Fondation : rembourser le prêt ; obtenir un contrat exclusif ; acheter un second vaisseau ; entrer au conseil de la fondation.
- Horde : obtenir une lettre de marque ; devenir le capitaine le plus influent de l'association ; réunir assez pour se retirer ; acquérir un vaisseau plus grand.
- Effet (mécanisme de test seulement) : à la phase Monde, si la carte du paquet « Personnel » n'a aucun lien avec l'ambition, on la remet et on en tire une seconde, une seule fois.

## 8. Le robot

D5 interdit tout nouveau détail sur le robot. Sur table, il ne fait que ce qui est décidé :
- il tient le Logbook ;
- il informe et guide ;
- il désapprouve un acte illégal sans s'y opposer ;
- il accomplit de petites tâches simples.

On note en jouant ce qui manque.

**Hypothèses du prototype, à ne pas reporter dans les décisions :**
- Le robot du pirate est modifié illégalement : il peut mentir aux autres, jamais à son maître.
- S'il est découvert au contrôle d'arrivée à Stickney, il est saisi et la machine est détruite ; la police conserve le module de mémoire comme preuve.

Points à reporter, si JF les retient, par `/changer-decision`, sur :
- `2026-11-20-assistant-personnel.md` ;
- `2026-11-21-complement-robot-assistant.md` ;
- `2026-11-22-personnage-unique-et-journal-transmis.md`, point 7 ;
- `2026-11-21-succession-et-captivite.md`, point 11.

## 9. Déroulement d'un tour

1. **Monde.** Le meneur applique l'érosion et contrôle les seuils. Il tire une carte par organisation sous son seuil, une carte « Bord » si le vaisseau est en transit, et une carte « Personnel », filtrée par l'ambition.
2. **Décisions.** Le joueur décide des actions du capitaine et des ordres donnés à l'équipage. Au départ d'un trajet, il choisit le régime (rapide ou économique, section 2). En transit, il peut décider une pointe à 3 g.
3. **Conséquences.** Un d100 par option risquée. Réussite si d100 ≤ 80 (risque faible), 55 (moyen) ou 30 (élevé). Une option sans niveau de risque se résout sans dé.
4. **Relevé.** Le joueur remplit une ligne de la feuille de relevé.

**Feuille de relevé**, une ligne par tour :

| Tour | Cartes tirées | Vrai choix (oui/non) | Nature (arbitrage, incertitude, conséquence durable) | Attente sans décision (oui/non) |
| --- | --- | --- | --- | --- |

## 10. Points ouverts, sans les trancher

- **Constitution des règles.** JF trouve l'exigence de source trop lourde pour l'exploration. Piste évoquée : n'exiger une source que pour ce que la simulation calcule, et laisser libres les choix de conception. Non décidée ; demande une décision à part.
- Les deux faiblesses non testées (section 2).
- Les hypothèses sur le robot (section 8).
- Le prêteur du capitaine de la fondation (section 3) et l'écart au modèle de Roberts (section 5) : à confirmer par JF.
- La horde sans chef face au dirigeant unique de `2026-11-23-statuts-organisations.md` : sur table, chaque vaisseau a son capitaine ; la horde n'est qu'une association. À reprendre au dégel après G1.
