# Réseau de dépendances du prototype macroscopique

- **Statut** : accepté par JF le 2026-12-08, avec corrections
- **Date** : 2026-12-08
- **Référentiel accepté** : `docs/referentiel-etat-du-monde.md`
- **Objet** : réseau formel du premier prototype de simulation hybride
- **Coefficients définitifs, lois d'évolution et code** : hors périmètre

Ce document décrit les relations entre les 17 variables déjà retenues
pour le prototype. Il n'ajoute aucune variable d'état. Les intensités et les
délais sont des catégories de conception destinées à organiser le futur
calibrage.

## 1. Variables du prototype

| Code | Dimension | Variable d'état | Nature |
|---|---|---|---|
| E1 | économie | stocks | état persistant |
| E2 | économie | flux d'approvisionnement | flux |
| E3 | économie | consommation | flux ou demande par période |
| E4 | économie | prix | état persistant, mis à jour périodiquement |
| I1 | industrie | capacité nominale | paramètre d'état persistant |
| I2 | industrie | disponibilité | état persistant, évolutif |
| S1 | société | mécontentement | état persistant à dissipation ou amplification |
| S2 | société | cohésion | état persistant à dissipation ou amplification |
| P1 | politique | organisation au pouvoir | état institutionnel persistant |
| P2 | politique | légitimité | état persistant à dissipation ou amplification |
| Q1 | sécurité | pression criminelle | état persistant à amplification ou dissipation |
| Q2 | sécurité | capacité d'intervention | état persistant et capacité disponible |
| D1 | diplomatie | attitudes | état relationnel persistant |
| D2 | diplomatie | restrictions commerciales | état relationnel ou décision datée |
| M1 | démographie | population | état persistant, modifié par des flux |
| M2 | démographie | capacité d'accueil | état persistant ou paramètre de lieu |
| T1 | technologie | capacité technologique par domaine | état persistant |

`I1`, `M2` et les paramètres de domaine ne sont pas des flux. Ils peuvent être
déclarés dans les données initiales et modifiés par des événements ou des
investissements ultérieurs. Les indicateurs tels que croissance, pénurie,
stabilité ou risque ne sont pas des variables supplémentaires : ils sont des
vues calculées à partir de ce tableau.

## 2. Conventions de lecture

### Intensité potentielle

- **faible** : influence de contexte ; elle ne doit pas produire seule une crise ;
- **moyenne** : influence suffisante pour modifier une trajectoire sur plusieurs
  périodes ;
- **forte** : influence pouvant franchir un seuil ou interrompre un flux.

Ces catégories ne préjugent pas des valeurs numériques.

### Délais

- **immédiat** : même période ou même fait ;
- **court** : période suivante ou quelques périodes ;
- **long** : plusieurs périodes ou générations ;
- **conditionnel** : aucun effet tant qu'un seuil, une perception ou un événement
  n'est pas présent.

### Conditions générales

Une relation décisionnelle macroscopique n'est active que si :

1. sa source et sa cible existent dans le même périmètre de calcul ;
2. l'information nécessaire est disponible à l'organisation concernée ;
3. aucune restriction commerciale, capacité ou intervention ne bloque le flux ;
4. le seuil ou l'événement indiqué dans la relation est atteint.

Les relations **physiques** calculent l'état du monde indépendamment de ce que
les acteurs savent : stock, production locale, consommation effective, pertes,
capacité et récupération. Les relations **décisionnelles** passent par
l'information accessible à l'acteur : approvisionnement choisi, restriction,
intervention, changement de pouvoir et réaction diplomatique. Une relation
décisionnelle ne lit jamais une valeur réelle non connue.

Le prototype peut calculer l'effet agrégé directement. Il ne doit pas créer un
fait individuel pour chaque habitant, marchand ou criminel absent de la
simulation.

## 2 bis. Flux physiques et relations décisionnelles

| Relation | Nature | Source lue |
|---|---|---|
| production locale → stocks | physique | capacité nominale, disponibilité, technologie |
| importations → stocks | décisionnelle puis physique | prix et stocks connus, restrictions connues, capacité d'intervention |
| exportations → stocks | décisionnelle puis physique | surplus connu, demande et restrictions connues |
| consommation effective → stocks | physique | population, prix local, stock disponible |
| pertes → stocks | physique | disponibilité, perturbation et taux de perte du profil |
| stocks → prix | physique | stock réel et couverture de la période |
| prix connu → approvisionnement choisi | décisionnelle | dernière observation accessible à l'organisation |
| mécontentement connu → intervention | décisionnelle | observation retardée, seuil politique et capacité disponible |

Le bilan minimal d'un stock est donc :

```text
stock suivant = stock courant
              + production locale
              + importations
              - exportations
              - consommation effective
              - pertes
```

Ces six termes sont des flux de calcul ou des diagnostics de trajectoire ; ils
ne constituent pas six nouvelles variables persistantes.

## 3. Relations économiques et industrielles

| Source → cible | Sens | Intensité | Délai | Activation | Amplification / stabilisation | Intervention du joueur |
|---|---|---|---|---|---|---|
| E2 → E1 | les approvisionnements augmentent le stock | forte | immédiat à court | livraison conforme | rupture de transport amplifie la pénurie ; stock de sécurité stabilise | organiser, détourner ou intercepter un transport |
| E3 → E1 | la consommation diminue le stock | forte | immédiat à chaque période | demande effective | stock bas réduit la consommation servie ; réserve stabilise | blocus, achat, rationnement ou substitution |
| E1 → E4 | le stock modifie le prix | moyenne à forte | court | échéance du marché | pénurie et hausse de prix se renforcent ; stock de couverture stabilise | acheter, stocker, vendre ou ouvrir une route |
| E4 → E3 | le prix modifie la demande consommée | moyenne | court | prix connu et marché accessible | prix élevé réduit la demande, ce qui peut stabiliser le stock ; pénurie prolongée produit du mécontentement | subventionner, organiser une vente, mentir sur le prix |
| I1 → E2 | la capacité nominale autorise un flux d'approvisionnement | forte | court | installation et transport disponibles | capacité excédentaire amortit un choc ; capacité unique crée un goulet | investir, louer, saboter ou protéger une installation |
| I2 → E2 | la disponibilité réelle réduit ou autorise le flux | forte | immédiat à court | panne, maintenance, énergie et intrants disponibles | panne en chaîne amplifie la rupture ; maintenance et redondance stabilisent | réparer, prioriser, remplacer ou endommager |
| T1 → I1 | la capacité technologique rend certaines capacités industrielles possibles | moyenne à forte | long | domaine maîtrisé et composants accessibles | dépendances technologiques peuvent bloquer l'amélioration ; standardisation stabilise | transmettre, acheter, voler ou développer une technologie |
| E4 → I1 | un prix durable rend un investissement industriel possible ou impossible | faible à moyenne | long | caisse, politique d'investissement et opportunité connues | marge réinvestie augmente la capacité ; sous-investissement crée une spirale | financer, détourner la production ou imposer une priorité |
| E1 → I2 | un stock de pièces, énergie ou intrants soutient la disponibilité | moyenne | court | stock local accessible | réserve et fournisseurs multiples stabilisent ; rupture ralentit les réparations | réserver des pièces, vendre la réserve ou sécuriser la logistique |

### Boucle économique principale

```text
approvisionnement → stocks → prix → consommation → stocks
```

Le sens stabilisateur `prix → consommation → stocks` ne doit pas être
automatiquement considéré comme suffisant : une restriction commerciale ou une
capacité industrielle indisponible peut fermer la boucle de retour.

### Boucle industrielle

```text
technologie → capacité nominale → disponibilité → approvisionnement
          ↖ investissement rendu possible par les résultats économiques
```

Cette boucle doit rester lente. Elle ne doit pas remplacer l'action individuelle
de réparation, de transport ou de sabotage lorsqu'un joueur est directement
impliqué.

## 4. Relations sociales et démographiques

| Source → cible | Sens | Intensité | Délai | Activation | Amplification / stabilisation | Intervention du joueur |
|---|---|---|---|---|---|---|
| E1 → S1 | manque de biens essentiels augmente le mécontentement | moyenne à forte | court | stock insuffisant ou consommation non servie | privation répétée amplifie ; approvisionnement et distribution stabilisent | ravitailler, détourner, rationner ou informer |
| E4 → S1 | hausse durable des prix augmente le mécontentement | moyenne | court | bien important pour la cohorte | hausse visible et inégale amplifie ; aide ciblée stabilise | négocier un prix, payer, spéculer ou faire connaître une pénurie |
| S1 → S2 | mécontentement persistant réduit la cohésion | moyenne | court à long | seuil de mécontentement atteint | contagion et répression peuvent amplifier ; médiation et amélioration matérielle stabilisent | convaincre, organiser, réprimer ou soutenir |
| S2 → S1 | cohésion forte amortit la conversion d'un manque en crise | faible à moyenne | court | réseaux sociaux et normes favorables | confiance et entraide stabilisent ; fragmentation supprime l'amortissement | rejoindre un groupe, distribuer une aide ou semer une rumeur |
| M1 → E3 | la population détermine la demande agrégée | forte | périodique | population présente et catégorie consommatrice | croissance augmente la demande ; départs et mortalité la réduisent | déplacer des personnes, protéger un établissement ou provoquer un départ |
| M2 → M1 | la capacité d'accueil borne les arrivées et la croissance locale | forte | court à long | seuil d'accueil atteint | saturation amplifie le départ ; extension des infrastructures stabilise | construire, ouvrir, fermer ou réserver des logements |
| S1 → M1 | le mécontentement augmente les départs et réduit l'attractivité | moyenne | long | crise persistante et possibilité de départ | départs affaiblissent les services, ce qui amplifie la crise ; amélioration et sécurité stabilisent | offrir une protection, organiser une évacuation ou retenir les départs |
| I2 → M1 | la disponibilité industrielle influence les emplois et conditions matérielles | moyenne | long | activité industrielle significative | arrêt prolongé déclenche départs ; maintenance et reconversion stabilisent | employer, licencier, réparer ou déplacer une activité |

La population reste une grandeur agrégée. Une intervention individuelle ne
modifie M1 que par un fait significatif : transport de personnes, contrat,
violence, protection, événement politique ou autre mécanisme déjà spécifié.

## 5. Relations politiques et sociales

| Source → cible | Sens | Intensité | Délai | Activation | Amplification / stabilisation | Intervention du joueur |
|---|---|---|---|---|---|---|
| P1 → E2 | l'organisation au pouvoir autorise, taxe ou organise les flux | forte | immédiat à court | compétence et décision reconnues | restriction mal appliquée crée contournement ; administration efficace stabilise | obtenir une licence, contourner, faire pression ou changer le pouvoir |
| P1 → Q2 | le pouvoir affecte les moyens d'intervention | moyenne à forte | court | budget, chaîne de commandement et accès aux moyens | concentration peut être forte mais fragile ; délégation et réserves stabilisent | commander, corrompre, ravitailler ou neutraliser un service |
| P2 → P1 | une légitimité faible rend le pouvoir contestable | forte au seuil | court à long | seuil politique ou crise matérielle atteint | contestation et répression amplifient ; reconnaissance et résultats stabilisent | soutenir, contester, négocier, voter ou prendre le commandement |
| S1 → P2 | mécontentement persistant réduit la légitimité | moyenne à forte | court à long | public concerné informé et crise attribuée au pouvoir | crise visible amplifie ; amélioration ciblée et récit crédible stabilisent | fournir une preuve, créer une crise ou proposer une solution |
| S2 → P2 | cohésion sociale augmente la capacité du pouvoir à être reconnu | moyenne | long | organisation représentative ou institutions reconnues | cohésion stabilise ; fragmentation rend la légitimité locale et fragile | rejoindre, organiser, représenter ou diviser |
| P2 → S2 | légitimité reconnue soutient la coopération sociale | moyenne | long | décisions jugées conformes aux normes | confiance réciproque stabilise ; promesse rompue amplifie la rupture | tenir une promesse, dénoncer un abus ou négocier un compromis |
| P1 → D2 | le pouvoir décrète les restrictions commerciales | forte | immédiat après annonce, effet différé par l'information | juridiction compétente et décision publiée | restriction et contournement peuvent amplifier la tension ; licences stabilisent | obtenir une dérogation, contrevenir ou faire lever la restriction |

### Boucle politique

```text
conditions économiques → mécontentement → légitimité
       → organisation au pouvoir → restrictions et flux
       → conditions économiques
```

Cette boucle ne doit pas supposer que le pouvoir est remplacé dès qu'une
légitimité baisse. Le remplacement est un événement conditionnel, distinct de
l'indicateur de légitimité.

## 6. Relations de sécurité et de diplomatie

| Source → cible | Sens | Intensité | Délai | Activation | Amplification / stabilisation | Intervention du joueur |
|---|---|---|---|---|---|---|
| Q1 → Q2 | pression criminelle consomme ou détourne la capacité d'intervention | moyenne | court | incidents, menaces ou zones actives | surcharge diminue la présence et amplifie la pression ; priorisation stabilise | choisir une cible, demander une escorte ou détourner une force |
| Q2 → Q1 | capacité d'intervention réduit la pression criminelle lorsqu'elle atteint la zone | moyenne à forte | court | information fiable, présence et règles compatibles | retrait crée un vide ; patrouille et coopération stabilisent | fournir des informations, escorter, attaquer ou se cacher |
| S1 → Q1 | mécontentement et privation peuvent accroître le recrutement criminel | moyenne | court à long | opportunité, tolérance locale et absence d'intervention | recrutement et peur amplifient ; cohésion et débouchés stabilisent | recruter, protéger, financer ou dénoncer |
| Q1 → E2 | pression criminelle perturbe les approvisionnements | moyenne à forte | court | flux exposé et absence de protection suffisante | attaques réduisent les flux, ce qui nourrit le mécontentement ; escorte et routes alternatives stabilisent | convoyer, rançonner, détourner ou assurer le transport |
| D1 → D2 | attitude hostile ou rivale rend les restrictions plus probables | moyenne | court à long | décision politique et événement déclencheur | restriction, incident et hostilité s'amplifient ; commerce régulier stabilise | proposer un traité, provoquer un incident ou négocier |
| D2 → E2 | restrictions réduisent ou renchérissent les flux entre organisations | forte | court avec délai d'information | frontière, produit et juridiction concernés | pénurie et contrebande amplifient ; licences et routes alternatives stabilisent | contourner, déclarer, corrompre, transporter ou faire appliquer |
| Q1 → D1 | incident criminel attribué à une organisation dégrade l'attitude | moyenne | court à long | attribution suffisamment crédible | représailles et nouveaux incidents amplifient ; enquête et compensation stabilisent | fabriquer une preuve, enquêter, nier ou réparer |
| Q2 → D1 | intervention contre une organisation modifie l'attitude de la cible et de ses alliés | moyenne | court | acte perçu et attribution | riposte et alliances amplifient ; canal diplomatique stabilise | ordonner l'intervention, l'éviter ou la présenter autrement |
| T1 → Q2 | technologie disponible augmente la capacité d'intervention appropriée | moyenne | long | équipement compatible, production et formation disponibles | avantage technologique stabilise localement mais crée une course ; diffusion équilibrée réduit l'écart | vendre, voler, transférer ou saboter la technologie |

### Boucle sécuritaire et commerciale

```text
pression criminelle → flux d'approvisionnement → stocks et prix
       → mécontentement → recrutement criminel
```

Une seconde boucle agit par les restrictions :

```text
incident → attitude → restriction commerciale → pénurie
       → mécontentement → pression politique → nouvel incident possible
```

La causalité entre incident et attitude reste conditionnelle à l'information,
à l'attribution et à la décision d'une organisation ; elle n'est pas une
conversion automatique d'un fait en hostilité.

## 7. Technologie et interdépendances lentes

| Source → cible | Sens | Intensité | Délai | Activation | Amplification / stabilisation | Intervention du joueur |
|---|---|---|---|---|---|---|
| I1 → T1 | une base industrielle fournit les moyens d'adopter ou développer une technologie | faible à moyenne | long | ressources, compétences et accès aux composants | investissement cumulé amplifie ; pénurie et fuite des compétences stabilisent vers le bas | financer, protéger un laboratoire ou voler des plans |
| T1 → I2 | une technologie améliore la fiabilité ou la disponibilité des installations compatibles | moyenne | long | installation effectivement équipée | dépendance à une technologie rare amplifie la fragilité ; standards et redondance stabilisent | installer, maintenir, remplacer ou saboter |
| T1 → D2 | un avantage technologique peut rendre une restriction applicable ou contournable | faible à moyenne | long | contrôle, détection et moyens de transport disponibles | course technologique amplifie ; transparence ou accords stabilisent | fournir un outil de contournement ou renforcer le contrôle |
| T1 → Q1 | une technologie accessible peut modifier les moyens criminels | faible à moyenne | long | diffusion et opportunité criminelle | diffusion asymétrique amplifie ; contrôle des composants stabilise | vendre, confisquer, employer ou cacher la technologie |

La technologie ne reçoit pas une « progression automatique ». Le prototype
doit seulement pouvoir faire évoluer T1 après un événement ou une politique
explicitement activée.

## 8. Variables d'état, paramètres, flux et indicateurs

### États persistants

`E1`, `E4`, `I1`, `I2`, `S1`, `S2`, `P1`, `P2`, `Q1`, `Q2`, `D1`, `D2`,
`M1`, `M2` et `T1` sont des états persistants, avec des régimes distincts.
Ils doivent être restaurables et rejouables.

### Flux

`E2` et `E3` sont des flux par période. Les mouvements de population, les
transactions, les incidents, les décisions de pouvoir et les interventions
restent des faits événementiels qui modifient ces états ; ils ne deviennent pas
des variables macroscopiques supplémentaires.

### Paramètres

Les paramètres à fournir au prototype comprennent seulement :

- périodes d'évaluation et délais d'information ;
- seuils d'activation et de crise ;
- bornes des niveaux ;
- capacités nominales initiales et capacités d'accueil ;
- priorités politiques ou industrielles ;
- coefficients d'intensité à calibrer ultérieurement ;
- règles de conservation et unités des stocks et flux.

Ces paramètres ne sont pas des faits individuels et ne doivent pas être
transmis au moteur sous forme de coefficients d'action ; ils appartiennent au
modèle de prototype et à ses données.

### Indicateurs dérivés

Le prototype peut calculer sans les stocker :

- pénurie, couverture de stock et croissance du prix ;
- production disponible et utilisation de capacité ;
- stabilité sociale, stabilité politique et risque de crise ;
- solde migratoire, saturation d'accueil et dépendance commerciale ;
- pression sécuritaire nette ;
- interdépendance entre établissements ;
- avantage technologique relatif.

Un indicateur dérivé n'a pas d'influence propre : il agit seulement comme
lecture d'une ou plusieurs relations déjà validées.

## 9. Conditions de validation avant le prototype

Les points suivants sont désormais acceptés pour l'expérimentation :

- distinction physique / décisionnelle ;
- bilan séparé de production locale, importations, exportations, consommation
  effective et pertes ;
- régimes d'accumulation, dissipation, amplification, saturation, inertie et
  récupération ;
- relations sociales, politiques, diplomatiques et sécuritaires pouvant
  modifier une probabilité ou une condition, sans produire systématiquement un
  événement ;
- périmètre de 17 variables.

La validation restante concerne uniquement les résultats de l'expérimentation :

1. les trajectoires obtenues et leur diversité ;
2. les coefficients expérimentaux et leur sensibilité ;
3. les cinq boucles identifiées : économique, industrielle, sociale,
   politique et sécuritaire ;
4. les conditions d'information, d'attribution et de seuil ;
5. la liste des paramètres et des indicateurs dérivés ;
6. l'absence de variable supplémentaire nécessaire au premier prototype.

Les lois d'évolution et le protocole sont décrits dans
`docs/lois-evolution-macroscopiques.md`. Le noyau Rust et les données du monde
restent inchangés.
