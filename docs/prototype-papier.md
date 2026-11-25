# Prototype papier : boucle de jeu et objectifs du joueur

- **Statut** : proposée (2026-11-25), révisée le 2026-11-25 (version 6)
- **Feuille de route** : étape 16 (`docs/feuille-de-route.md`) ; D5 et F8 de `docs/decisions/2026-11-22-methode-juste-a-temps.md`.
- **Annexes** : cartes `docs/prototype-papier-cartes.md` ; éléments du monde sans carte `docs/prototype-papier-monde.md`.

Toutes les valeurs sont CHOIX FICTIF sauf mention contraire.

## 0. Cadre et interdits

- **Aucun code**, aucun `.feature`, rien dans `regles/`, `specs/`, `schemas/`, `crates/` ; aucune valeur n'entre dans le jeu sans source.
- **Gel jusqu'à G1** (graines, statuts d'organisations) : non touché. Sur table, une carte de situation tient le rôle d'une graine (`docs/decisions/2026-11-23-mecanisme-graines.md`), sans son cycle de vie.
- *The Expanse* inspire l'ambiance ; ce n'est pas une source.

## 1. Objet et protocole

- **Livrable** : un prototype jouable sur table (fiches, cartes, d100) avec ses règles et son protocole de test [@fullerton2024gdw].
- **Périmètre** : le capitaine d'un petit vaisseau (`docs/decisions/2026-11-25-point-de-depart-capitaine.md`, acceptée).
- **Temps.** Un tour = la prochaine décision. On note l'heure du monde à chaque tour, puis on avance jusqu'à l'événement suivant (une carte tirée ou une arrivée). Une partie couvre une semaine du monde, soit environ 7 h réelles (k = 24, inchangé) : c'est le cycle des obligations.
- **Joueurs** : JF en solo, Claude en second joueur (il vérifie que les règles tiennent, ne juge pas l'intérêt). Phase en groupe : reportée.
- **Critères de réussite** : (1) décisions par heure réelle ; (2) plus long intervalle sans décision, en temps réel.
- **Vrai choix** : arbitrage, incertitude ou conséquence durable (`docs/decisions/2026-11-20-liberte-d-action.md`).

## 2. Hypothèses testées, constat et géographie

**Constat de JF.** Avec un tour fixe d'un jour, le transit Mars–ceinture remplit la partie : même à 1 g, il dure 2,4 à 3,5 h réelles. Une boucle de jeu fondée sur ce trajet est injouable. C'est le premier résultat du prototype.

**Second constat de JF (2026-11-25).** Avec des livraisons jouées, la boucle redevient une corvée (« livrer des colis pour payer l'équipage »), contraire à « le répétitif se délègue, le décisif se joue » (`docs/decisions/2026-11-20-liberte-d-action.md`). Les livraisons courantes sont donc déléguées (section 7).

Faiblesses testées (2026-11-24) : une situation ne garantit pas un choix ; un retour lent fait perdre le sentiment d'agir ; les premières heures doivent tenir seules. Les autres (monde sans le joueur, prédateurs) ne sont pas testées.

### Amas locaux

La boucle se joue là où les trajets sont courts ; Mars–ceinture est une expédition rare.

- **Consortium : l'espace martien.** Stickney (Phobos), une station sur Deimos, une station en orbite basse, un port de surface (génériques). Rayons orbitaux : Phobos ≈ 9 376 km, Deimos ≈ 23 460 km, rayon de Mars ≈ 3 390 km (RÉEL, à vérifier [@nasa2024marssatfact]) ; orbite basse à 400 km d'altitude. Le contrat porte sur des livraisons locales, déléguées.
- **Horde : une région de la ceinture.** Le port libre, deux mines, un point de passage des vraquiers. Distances de 1 à 5 millions de km (ordre de grandeur à vérifier).
- **La longue route.** Les vraquiers (PNJ) font Mars–ceinture ; les deux départs se rencontrent aux arrivées. Un capitaine peut tenter l'expédition (carte H7).

### Durées

Calcul : t = 2 √(d / a), hypothèse de `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` (acceptée ; 1 g : DÉCISION DE CONCEPTION, provisoire) : 1 g, ou 0,3 g en régime économique.

| Trajet | d (km) | 1 g | 0,3 g |
| --- | --- | --- | --- |
| Orbite basse – Phobos | 5 586 | 25 min | 46 min |
| Phobos – Deimos | 14 084 | 40 min | 73 min |
| Orbite basse – Deimos | 19 670 | 47 min | 86 min |
| Surface – orbite basse | navette | 1 h | 1 h |
| Ceinture, lieux proches | 10⁶ | 5,6 h | 10,2 h |
| Ceinture, lieux éloignés | 5 × 10⁶ | 12,5 h | 22,9 h |
| Expédition Mars–ceinture | 0,7 à 1,5 ua | 2,4 à 3,5 jours | 4,4 à 6,4 jours |

- **Régimes** : rapide (1 g) ou économique (0,3 g) à chaque départ ; le temps s'échange contre le carburant. Consommation par jour du monde de poussée : 2 unités (rapide), 1 unité (économique) ; le meneur arrondit en fin de journée.
- **Pointe à 3 g** : une par trajet au plus, 3 unités de carburant. Pour chaque équipier, d100 ≤ 20 : blessure légère et moral −1. Aucune valeur physiologique n'est sourcée.

### Actions et tirages

- **Durée sur place** : action courte 30 min ; affaire à quai 2 h ; chargement ou déchargement 4 h.
- **Cartes** : chaque jour à 06:00 : érosion, contrôle des seuils, cartes des organisations sous leur seuil, une carte « Personnel » ; à chaque arrivée : une carte du paquet de l'organisation qui contrôle le lieu (désignée par le meneur) ; en transit de plus de 6 h, si le joueur reste à bord : une carte « Bord » toutes les 6 h.

### Long transit

Au choix du joueur, noté au relevé :
- **se déconnecter** : le temps saute jusqu'à l'arrivée ; le robot tient le Logbook ; le second tire les cartes « Bord » et les résout selon les ordres permanents (`docs/decisions/2026-11-20-delegation-ordres.md`) ; le joueur lit le résultat à l'arrivée ;
- **rester à bord** : une carte « Bord » toutes les 6 h du monde.

## 3. Deux départs opposés

Le joueur choisit son allégeance ; ce n'est pas une jauge morale (`liberte-d-action`, point 1).

- **Capitaine sous contrat du Consortium Limtoc** : propriétaire de son vaisseau, prêt à rembourser auprès d'un tiers, distinct du consortium (banque ou compagnie de crédit, générique ; non suivi comme organisation, sans ressources). Livraisons locales payées au contrat, déléguées par ordre permanent. Sanctions : amende, perte du contrat, retrait des droits d'escale.
- **Capitaine pirate** : propriétaire, allié d'une horde, capital plus élevé (un bon coup passé), revenu irrégulier : le butin.
- **Liberté et statuts** (principe de JF, 2026-11-25 ; aucune décision créée). Le joueur peut tout faire ; un conflit avec des statuts entraîne une conséquence, jamais un blocage (`docs/decisions/2026-11-20-mel-et-depart.md`, §3 ; `docs/decisions/2026-11-20-liberte-d-action.md`). Sur table, une violation des statuts déclenche la règle statutaire correspondante, appliquée par le meneur au nom de l'organisation.

## 4. Consortium Limtoc et Station Stickney

- **Nom.** Consortium Limtoc, organisation de type consortium ; nom tiré du cratère Limtoc de Phobos, lui-même nommé d'après les *Voyages de Gulliver* (RÉEL, à vérifier [@iau2024gazetteer]). « Fondation » est un type d'organisation, jamais un nom propre.
- **Lieu.** Station Stickney, sur Phobos, d'après son plus grand cratère (RÉEL). Orbite de Mars choisie pour sa proximité avec la ceinture (DÉCISION DE CONCEPTION).
- **Direction.** Un directeur nommé par un conseil, police de station sous ses ordres (`docs/decisions/2026-11-23-statuts-organisations.md`).
- **Règles.** Armes interdites ; tout vaisseau qui arrive est contrôlé ; air, eau et vivres fournis aux membres, vendus aux visiteurs.
- **Rivaux** (génériques) : un syndicat de dockers ; une compagnie minière concurrente. Docks et marché noir : lieu de contact.
- Activités, population, quartiers, classes, sanctions : `docs/prototype-papier-monde.md`.

## 5. La horde

- **Forme.** Trois ou quatre capitaines égaux, propriétaires de leurs vaisseaux, réunis seulement au port libre ; une quarantaine de personnes ; pas de chef ; nomade, hors de toute juridiction. Modèle : Nassau, 1716–1718 [@woodard2007republic], à vérifier.
- **Articles du bord**, inspirés de Roberts (1721) [@johnson1724general ; @leeson2009invisible], cités de mémoire, **à vérifier sur le texte**, sauf le vote, écarté : parts (capitaine et quartier-maître 2, autres officiers 1,5 ou 1,25, autres 1) ; indemnité du fonds commun pour un mutilé ; fraude : abandon sur une île ; vol entre camarades : sanction puis débarquement ; désertion au combat : mort ou abandon ; querelles réglées à terre. Peine de mort : question PEGI ouverte, mentionnée seulement. Ajouts : « pas de proie, pas de paie » ; **pas de vote** : le capitaine décide seul.
- **Capitaine et équipage** (DÉCISION DE CONCEPTION, JF, 2026-11-25). Au départ, le joueur est propriétaire de son vaisseau et a une autorité absolue sur son équipage. Un capitaine n'est élu que sur un vaisseau abordé et conquis (une prise), parmi l'équipage de prise. L'équipage garde les réactions de `2026-11-20-moral-loyaute-remuneration.md` (§4 et §5) : partir, protester, se mutiner.
- **Proies et ravitaillement.** Les vraquiers de minerai ; la compagnie rivale peut payer un capitaine pour attaquer ceux du consortium (lettres de marque). Carburant et pièces : achat au port libre ou abordage.

## 6. Survie des organisations

Un groupe social n'a qu'une vocation, survivre [@hannan1977population ; @pfeffer1978external], à vérifier. Chaque organisation a trois ressources sur une piste de 0 à 10. Seuil d'alerte : 3 ; à 2 ou moins, ses statuts déclenchent une action de rétablissement et une carte de son paquet est tirée (déclencheur correspondant, sinon « Tirage »).

| Organisation | Ressources (départ) |
| --- | --- |
| Consortium | approvisionnements (6), crédits (7), effectifs (6) |
| Horde (somme des vaisseaux) | carburant et pièces (4), butin (5), membres (6) |
| Syndicat | adhérents (6), caisse de grève (3), soutien des dockers (6) |
| Compagnie rivale | minerai livré (5), crédits (6), contrats (4) |

- **Érosion** : chaque jour à 06:00, d100 ≤ 30 par organisation : −1 sur la ressource choisie par le meneur.
- **Rétablissement** : une option qui rétablit la ressource la remonte de 1 à 3 points (meneur).

## 7. Le joueur, son équipage et son vaisseau

- **Fiches.** Personnage : crédits, dette, allégeance, ambition, réputation par public. Équipage (2 à 4 PNJ) : poste, compétence (signal visible), moral et loyauté (0–10), rémunération (salaire côté consortium ; parts selon les articles du bord côté pirate). Vaisseau : systèmes (état perçu ; état réel caché, tenu par le meneur), écarts à la MEL, alarmes, carburant, soute.

| Départ | Crédits | Dette | Revenu | Équipage |
| --- | --- | --- | --- | --- |
| Consortium | 500 | prêt 20 000 (tiers), remboursement 600 au jour 7 | 50 par livraison réussie | 3 PNJ |
| Horde | 1 500 | aucune | part du butin (équipage payé en parts seulement) | 3 PNJ |

- **Livraisons déléguées** (JF, 2026-11-25). Elles se font par ordre permanent (`docs/decisions/2026-11-20-delegation-ordres.md`, A11), exécuté par le second et l'équipage ; le joueur ne les joue pas. Il peut modifier l'ordre à tout moment : la modification compte comme une décision.
- **Revenu.** Calculé une fois par jour à 06:00 avec la phase Monde, du jour 2 au jour 7 (6 calculs) : livraisons réussies × 50. Livraisons du jour : 1, plus 1 si d100 ≤ 33 (CHOIX FICTIF, ajustable). Une « journée perdue » donne 0 ; un « incident défavorable » retire 200 à la caisse (cartes).
- **Équilibrage.** Sans incident : 6 à 12 livraisons, soit 300 à 600 de revenu et 800 à 1 100 en caisse pour 600 dus : le remboursement réussit toujours (typique : 8 livraisons, 900). Un incident : minimum 600, réussite. Deux incidents : −400, soit 400 à 700 en caisse ; ils sont compromis sauf s'il y a au moins 10 livraisons (probabilité d'environ 10 % : P(au moins 4 jours à 2 livraisons sur 6, p = 0,33)). Les journées perdues pèsent moins qu'un incident.
- **Économie du pirate** (CHOIX FICTIF, à équilibrer). L'équipage ne reçoit que des parts ; moral de départ 6, loyauté 5.
  - *Abordage tenté* (cartes H1, H6) : coût 100 (carburant, munitions). Réussite : d100 ≤ 55 (« moyen ») ; la reddition exigée (« élevé », d100 ≤ 30) ne coûte que ces 100 en cas d'échec.
  - *Butin d'une réussite*, d100 selon la cargaison : 1–20 pauvre (vivres, pièces) 800 ; 21–60 minerai ordinaire 1 800 ; 61–90 minerai riche 2 600 ; 91–100 équipement, métaux rares 4 000. Parts : capitaine 2 sur 5, soit 40 % (articles du bord : capitaine 2, trois PNJ à 1).
  - *Échec d'un abordage* : blessés et indemnités 150 (fonds commun, pris sur la caisse), dégâts 150, plus les 100 de la tentative.
  - *Entretien* : 300 par semaine, prélevés au jour 7 (vaisseau, droits du port libre).
  - *Échéance « pas de proie, pas de paie »* : au jour 7, sans aucune réussite dans la semaine, réclamation de l'équipage, moral −3 pour chacun. Chaque PNJ de moral ≤ 3 agit si d100 ≤ 60 : un seul, il part ; deux ou plus, mutinerie (le capitaine perd le vaisseau ou l'autorité, à jouer). Une réussite dans la semaine : moral +1.
  - *Calcul.* Butin moyen = 0,2×800 + 0,4×1 800 + 0,3×2 600 + 0,1×4 000 = 2 060 ; part du capitaine ≈ 824, soit environ deux semaines du revenu typique d'un capitaine du consortium (8 livraisons × 50 = 400). Semaine typique, deux abordages tentés dont un réussi : 824 − 2×100 − 300 (échec) − 300 (entretien) = +24 : caisse à peu près stable. Espérance de deux tentatives : 2×(0,55×824 − 100 − 0,45×300) − 300 ≈ +136. Aucune prise en deux tentatives : 0,45² ≈ 20 % ; mutinerie sachant l'absence de prise : au moins deux des trois à d100 ≤ 60, soit 3×0,6²×0,4 + 0,6³ ≈ 65 % ; un départ au moins : 1 − 0,4³ ≈ 94 %. Sans tentative du tout, la mutinerie est donc probable (≈ 65 %) ; avec deux tentatives, elle touche ≈ 13 % des semaines.
- **Mise en place.** Vaisseau à quai au jour 1, 06:00, avec la cargaison du contrat ou un butin. Le meneur tire deux cartes « Tirage » de paquets différents ; B1 se joue au premier départ.
- **Ambitions** (au Logbook). Consortium : rembourser le prêt ; contrat exclusif ; second vaisseau ; conseil. Horde : lettre de marque ; capitaine le plus influent ; se retirer riche ; vaisseau plus grand. Carte « Personnel » sans lien avec l'ambition : une seconde est tirée, une fois.

## 8. Le robot

Sur table, il tient le Logbook, informe et guide, désapprouve un acte illégal sans s'y opposer, fait de petites tâches ; on note ce qui manque (D5).

**Hypothèses, à ne pas reporter** : le robot du pirate est modifié illégalement (il peut mentir aux autres, jamais à son maître) ; découvert au contrôle d'arrivée, il est saisi, la machine détruite, la police garde le module de mémoire.

**À reporter**, si JF les retient, par `/changer-decision` : `2026-11-20-assistant-personnel.md` ; `2026-11-21-complement-robot-assistant.md` ; `2026-11-22-personnage-unique-et-journal-transmis.md`, point 7 ; `2026-11-21-succession-et-captivite.md`, point 11.

## 9. Déroulement d'un tour

1. **Monde** : tirages de la section 2 à l'heure du monde courante.
2. **Décisions** : actions du capitaine, modification de l'ordre permanent, ordres à l'équipage, régime au départ, pointe à 3 g, mode en long transit.
3. **Conséquences** : un d100 par option risquée, réussite si d100 ≤ 80 (risque faible), 55 (moyen) ou 30 (élevé) ; sans niveau de risque, sans dé.
4. **Relevé**, une ligne par tour : heure du monde ; lieu ; cartes tirées ; vrai choix (oui/non) ; nature (arbitrage, incertitude, conséquence durable) ; intervalle depuis la décision précédente ; mode en long transit. Une activité déléguée (livraisons courantes) ne compte jamais comme une décision ; le plus long intervalle sans décision se mesure sur le temps réel.

## 10. Points ouverts

- Exigence de source jugée lourde pour l'exploration : décision à part, non décidée.
- Fin de lignée : un capitaine endetté pourrait provoquer sa fin de lignée pour repartir sans dette ; voir `2026-11-22-nouveau-depart-apres-fin-de-lignee.md`, « Risque d'abus », et `2026-11-25-point-de-depart-capitaine.md`.
- Organisations (sujet de la feuille de route, au dégel après G1) : donnée d'entrée, le principe de la section 3 « conséquence, jamais blocage » (violation des statuts → règle statutaire appliquée par l'organisation).
- Économie du pirate (section 7) : seuils et valeurs à équilibrer par essais.
- Horde sans chef face à `2026-11-23-statuts-organisations.md` : au dégel après G1.
- Hypothèses robot : section 8. Note PEGI : la peine de mort reste ouverte (section 5). Base cachée de la horde : écartée par JF.
