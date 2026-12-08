# Proposition : référentiel de l'état du monde

- **Statut** : accepté par JF le 2026-12-08 comme référentiel général de conception
- **Date** : 2026-12-08
- **Objet** : inventaire des variables d'état nécessaires à une simulation hybride
- **Périmètre** : économie, industrie, société, politique, sécurité, diplomatie, démographie, technologie
- **Formules d'évolution** : hors périmètre
- **Code et modification du noyau** : hors périmètre

Le périmètre du premier prototype est défini séparément dans
`docs/reseau-dependances-prototype.md`. L'acceptation de ce référentiel ne
vaut pas validation de ce périmètre expérimental ni de ses lois d'évolution.

Ce référentiel ne crée ni règle ni valeur de monde. Il propose les variables
qui pourront être retenues avant de définir leurs lois d'évolution. Une variable
proposée est une **DÉCISION DE CONCEPTION — proposée** ; une valeur déjà présente
garde le statut déclaré dans sa source (`CHOIX FICTIF`, `PROJECTION`, `SOURCE À
VÉRIFIER`, etc.).

## 1. Principes de sélection

1. Une variable est retenue seulement si elle produit une conséquence
   observable, une décision d'acteur ou une contrainte technique.
2. Une grandeur calculable depuis d'autres variables est une vue dérivée, pas
   une seconde variable d'état.
3. La portée est explicite : système, zone, établissement, organisation,
   cohorte ou individu.
4. Les quantités sont entières ou en unité fixe ; les proportions et niveaux
   sont des entiers bornés dont l'échelle devra être fixée dans une
   spécification ultérieure.
5. Une variable possède un propriétaire unique : une règle ou un fait source,
   conformément à `2026-11-26-proprietaire-de-variable-regle-ou-fait.md`.
6. La simulation peut calculer une conséquence macroscopique sans fabriquer
   des faits individuels qui n'ont pas été simulés. Les faits individuels
   restent nécessaires pour les actions, contrats, transactions et situations
   observées par les joueurs.

## 2. Échelles et temporalités communes

| Échelle | Usage proposé |
|---|---|
| Système solaire / zone | relations entre grands lieux, délais et flux interzones |
| Astre / région | implantation, ressources, sécurité et infrastructures |
| Établissement | population, stocks, capacité, pouvoir et situations visibles |
| Organisation | ressources contrôlées, capacité d'action, politique et relations |
| Cohorte | effectif agrégé, consommation, attitudes sociales et départs |
| Individu / vaisseau | joueur, personnage significatif, équipage, contrat et action concrète |

| Temporalité | Usage proposé |
|---|---|
| État durable | stock, capacité, population, propriété, statut institutionnel |
| Périodique | marché, production, démographie, maintenance, budget |
| À la demande | projection, croyance, position calculée, indicateur de tableau de bord |
| Événementiel | action individuelle, crise, changement de pouvoir, accident, traité |
| Dissipation / amplification | choc temporaire, rumeur, tension ou escalade ; régime déjà prévu dans l'architecture |

## 3. Économie

La base existe dans `ligne_de_marche.json`, les caisses, les contrats de
livraison, les services de ravitaillement, les achats et les règles de prix et
de demande. L’économie reste portée par les organisations existantes :
aucun agent économique séparé n'est proposé (`2026-12-08-economie-decentralisee.md`).

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| stock de bien | établissement × bien, entier dans l'unité du bien, durable et périodique | Oui : lignes de marché | pénurie, vente, prix, production, ravitaillement |
| flux produit / consommé / non servi | établissement × bien, entier par période, périodique | Oui, dans les faits de marché | mesure l'activité réelle et alimente prix, industrie et privation |
| prix affiché et ancienneté connue | établissement × bien, millièmes de crédit par unité, périodique ; la connaissance est à la demande | Oui : prix de marché ; ancienneté seulement dans les connaissances à compléter | arbitrage du joueur, commerce, rumeurs et décisions d'organisation |
| solde de caisse | organisation ou lieu, unité indivisible de crédit, durable | Oui : caisses | achats, contrats, salaires différés, solvabilité |
| obligations | organisation ou personnage, entier en crédit, événementiel et durable jusqu'au règlement | Partiel : dettes de dépannage et contrats | permet de distinguer trésorerie, dette et paiement ; manquant comme état unifié |
| contrat et réservation | organisation × bien × transport, quantité entière et échéances, événementiel | Oui : contrats et caissons, réservation à compléter | transforme un besoin en action logistique sans confondre offre et livraison |
| accessibilité économique connue | acteur, bien ou offre, booléen/état de connaissance, à la demande | Non : connaissances économiques partielles | empêche une décision PNJ de lire le marché réel |

**Variables non retenues comme état distinct :** richesse totale (vue des
caisses, stocks et obligations), prix moyen d'une zone (agrégation de prix
locaux), demande globale (somme des demandes locales), « santé économique »
(indicateur dérivé). Elles pourraient exister dans une projection, pas dans la
vérité du monde.

**Manques prioritaires :** fiche de l'entreprise agricole, propriété et
réservation des intrants, commandes en attente, définition des obligations
générales, et séparation formelle entre information vraie et prix connu par un
acteur.

## 4. Industrie

Le catalogue décrit les systèmes, modules, équipements, mines et réparations.
La spécification de l'entreprise agricole déclare déjà une capacité de cycle,
des intrants et une production, mais sa fiche de données n'est pas encore
stabilisée.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| capacité de production | installation ou organisation × bien, entier par période | Partiel : production de ligne et fiche agricole | limite les flux économiques ; dépend des installations, intrants et pannes |
| capacité disponible | installation, entier par période ou état durable | Non | exprime les indisponibilités sans réécrire la capacité nominale |
| intrants réservés et consommés | installation × bien, entier, événementiel | Spécifié pour l'agriculture, non généralisé | conservation et traçabilité d'un cycle |
| état de fonctionnement | installation / système, état discret borné, événementiel et durable | Oui pour composants et systèmes | production, sécurité, réparation, croyances de l'équipage |
| stock de pièces et moyens de réparation | organisation × établissement × pièce, entier | Partiel : catalogues, caisses et service de dépannage | maintenance et décisions de départ |
| capacité logistique | établissement, docks, soutes, caissons, entier | Oui : docks, classes, modules et caissons | limite les flux, contrats et ravitaillements |
| carnet de production / commandes | installation ou organisation, quantités et échéances, événementiel | Non | relie besoins, décisions et production sans inventer des micro-acteurs |

**Variable à éviter :** « niveau industriel » unique. Elle masquerait la
capacité par bien, les goulets d'étranglement et les pannes. Une projection
peut toutefois résumer ces variables pour le joueur.

**Manques :** capacité des installations non agricoles, disponibilité de
main-d'œuvre et d'énergie si elles ont une conséquence, maintenance planifiée,
et distinction entre capacité nominale, capacité disponible et production
réalisée.

## 5. Société

Les cohortes, catégories de population, organisations, équipages, personnages,
normes, réputation et croyances fournissent une base. Les décisions de
`cohortes.md` interdisent déjà d'exposer directement les effectifs agrégés au
joueur : il en voit les effets ou des croyances.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| effectif adulte / enfant | cohorte × établissement, personnes entières, périodique et événementiel | Oui : cohortes et démographie | travail, consommation, renouvellement, départs |
| composition sociale | établissement, effectifs par catégorie, durable | Oui, provisoire et très réduite | consommation, privation, tensions et recrutement |
| cohésion / troubles | cohorte ou établissement, niveau entier borné, périodique | Oui : seuils de départ, pas l'état courant explicite | départs, grèves, violence et crise |
| normes et valeurs actives | organisation, cohorte ou individu, référence de données, durable | Partiel : statuts et normes prévues ; valeurs concrètes manquantes | interprétation des événements, réputation, décision et légitimité |
| confiance / réputation par public et trait | acteur ou organisation × public × trait, niveau borné, événementiel avec dissipation | Spécifié conceptuellement, non stocké complètement | recrutement, diplomatie, coopération, enquête |
| croyances et assertions | acteur ou organisation, graphe daté avec source et fiabilité, événementiel | Architecture et cas d'usage ; données persistantes manquantes | seule base de décision accessible à l'acteur |
| mobilités et liens sociaux agrégés | cohorte × établissement ou organisation, effectif entier, événementiel | Partiel : mouvements de cohortes | migration, recrutement, soutien et propagation d'une crise |

**Redondances à éviter :** moral, loyauté, confiance et réputation ne doivent
pas devenir quatre jauges globales. La proposition est de les distinguer par
leur porteur et leur public : moral pour l'état interne d'une équipe, loyauté
pour un lien, réputation pour le jugement externe, croyance pour l'information
tenue.

**Manques :** modèle des connaissances accepté, distributions de traits pour
la matérialisation, normes propres aux catégories, et distinction entre
cohésion sociale et état démographique.

## 6. Politique

Le monde de départ décrit huit États, leurs administrations, quatre marines,
des organisations, des sièges et des statuts. Les règles d'engagement sont
déjà des données. Les statuts détaillés et les procédures de décision restent
incomplets.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| pouvoir effectif | établissement → organisation, lien unique, événementiel | Oui : `organisation_au_pouvoir` et données d'États | qui peut décider, percevoir et appliquer une règle |
| légitimité reconnue | organisation × public, niveau borné, événementiel | Non | stabilité du pouvoir, obéissance, contestation |
| statut institutionnel | organisation, fiche de statuts versionnée, durable | Partiel : `statuts.json` et fichiers Grist | règles de nomination, propriété, budget, succession |
| capacité de décision | organisation, droits et moyens disponibles, état dérivé | Partiel | transforme une décision politique en action faisable |
| budget public / dépenses engagées | organisation ou État, entier en crédit, périodique | Partiel : caisses | sécurité, infrastructure, diplomatie et services |
| politique publique | organisation ou État × domaine, choix en données, durable jusqu'à modification | Non unifiée | donne une direction sans coder une « intention d'État » implicite |
| crise de pouvoir | organisation ou établissement, état discret et événements associés | Non | situation de jeu : contestation, coup, succession, administration défaillante |

**Redondances à éviter :** État, faction, organisation et juridiction ne sont
pas des synonymes. L'État est une organisation politique ; la juridiction est
un périmètre de normes ; la faction est un regroupement politique éventuel.
Le référentiel doit conserver ces liens plutôt que recopier leurs attributs.

## 7. Sécurité

Les marines, règles d'engagement, transpondeurs, appels de détresse, systèmes
et incidents existent. La sécurité est cependant surtout décrite par des
capacités et des faits individuels, pas par un état macroscopique.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| capacité de surveillance | organisation × zone, niveau ou couverture bornée, durable et périodique | Partiel : radar, transpondeurs, marines | détection, délai d'information, diplomatie |
| capacité d'intervention | organisation × zone, effectif et moyens disponibles, entier | Partiel : marines et vaisseaux | rend crédibles contrôle, embargo et riposte |
| posture de sécurité | organisation × cible/attitude, état discret, durable | Oui : règles d'engagement | transforme attitude et événement perçu en réponse possible |
| niveau de menace perçu | organisation × zone ou cible, niveau borné, dissipation/amplification | Non comme état unifié | patrouilles, coûts, restrictions et décisions des acteurs |
| incidents actifs | zone ou relation, faits significatifs et gravité, événementiel | Partiel : détresses et faits d'action | crise sécuritaire sans inventer une suite de micro-incidents |
| état de contrôle d'un lieu ou flux | lieu/flux × juridiction, état discret, événementiel | Partiel : douane et licences spécifiées | interception, contournement, commerce et sécurité |

Les effectifs de marine ne suffisent pas à mesurer la sécurité : présence,
disponibilité, information, distance et règles d'engagement doivent rester
distinctes. Aucune valeur de « sécurité globale » n'est retenue comme état
primaire.

## 8. Diplomatie

Les attitudes asymétriques et leurs niveaux sont déjà définis dans
`attitudes.toml`. Cette variable est utile mais ne suffit pas à décrire une
relation diplomatique jouable.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| attitude déclarée | organisation × organisation, niveau ordinal borné, durable par faits datés | Oui : sept niveaux et valeurs initiales | posture politique et sécurité |
| relation matérielle | paire d'organisations, accords, flux ou restrictions, événementiel | Partiel : contrats, douanes, licences | distingue une neutralité formelle d'une interdépendance réelle |
| engagements diplomatiques | paire ou groupe, obligations et échéances, durable | Non | alliances, garanties, traités, sanctions |
| confiance diplomatique | paire d'organisations, niveau borné par public, dissipation | Non ; se relie au modèle de croyances | coopération, négociation, interprétation d'un incident |
| canal et délai d'information | paire de zones/organisations, durée et couverture | Partiel : portée des réseaux et délais physiques | propagation d'annonce, rumeur, crise et réponse |
| crise ou négociation en cours | paire/groupe, état discret avec parties et échéances | Non | situation de jeu issue d'une tension macroscopique |

**Redondance :** la confiance diplomatique n'est pas une seconde attitude.
L'attitude exprime une relation politique observable et déclarée ; la
confiance exprime ce qu'un acteur croit de la fiabilité de l'autre.

## 9. Démographie

La démographie est la dimension la plus avancée : effectifs, enfants, taux,
départs, privation et dette de naissances sont spécifiés. Elle doit rester
distincte de la société : la démographie produit des effectifs ; la société
décrit leur organisation et leurs relations.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| adultes et enfants | cohorte × établissement, personnes entières, périodique | Oui | main-d'œuvre, consommation, générations |
| naissances à rattraper | cohorte, personnes entières, accumulation puis diminution | Oui dans la règle, état du noyau | trace différée d'une crise sans faits individuels |
| entrées et sorties | cohorte, personnes entières par motif, événementiel | Oui : mouvements et départs | population, travail, tensions et conservation |
| capacité d'accueil | établissement, personnes entières, durable | Non | migrations, saturation, conditions de vie |
| attractivité / répulsion | établissement × catégorie, niveau dérivé ou état à définir | Non | situations de migration ; ne pas confondre avec un taux de départ |
| structure par âge utile | cohorte ou classe d'âge, effectifs entiers, périodique | Non : enfants/adultes seulement | vieillissement, compétences et mortalité plus réalistes |

La capacité d'accueil et l'attractivité sont proposées comme variables à
examiner, pas comme décisions déjà prises : elles n'existent pas dans les
données actuelles.

## 10. Technologie

Le catalogue contient des classes de vaisseaux, systèmes, équipements,
modules, robots, conventions et versions. Il décrit surtout ce qui existe et
est installé ; il ne décrit pas encore le changement technologique.

| Variable d'état proposée | Portée, unité, temporalité | Donnée existante | Rôle et dépendances |
|---|---|---|---|
| technologie disponible | organisation ou zone × domaine, référence de version, durable | Partiel : catalogue et installations | distingue le catalogue connu de la capacité réellement accessible |
| maturité d'une technologie | domaine × organisation/zone, niveau ordinal borné, durable | Non | fiabilité, coût, capacité industrielle et avantage politique |
| capacité de recherche / ingénierie | organisation ou établissement × domaine, entier ou niveau borné, périodique | Non | produit des améliorations sans simuler chaque chercheur |
| dépendances et compatibilités | technologie × technologie/système, graphe de données, durable | Partiel : classes, systèmes et préréglages | limite les installations et rend les choix industriels cohérents |
| disponibilité des composants | organisation/zone × composant, entier ou état, périodique | Oui pour les composants installés, non pour le marché complet | maintenance, production, commerce et sécurité |
| obsolescence / dette technique | installation ou organisation × domaine, niveau borné, accumulation | Non | pannes, coût de réparation et pression à investir |

**Variables non retenues :** « niveau technologique de la civilisation » et
« technologie moyenne d'une population ». Elles écraseraient les écarts entre
organisations et ne produiraient pas directement de décision observable.

## 11. Réseau de dépendances initial

Sans définir de formule, les dépendances à conserver sont :

```text
démographie → société → consommation → économie
industrie → stocks / capacités → économie
technologie → industrie et sécurité
économie → budget → politique, industrie et sécurité
société → légitimité et recrutement → politique
politique → normes, budgets et postures → sécurité
sécurité → flux, confiance et diplomatie
diplomatie → flux, sécurité et accès aux technologies
actions individuelles → faits significatifs → toutes les dimensions concernées
```

Le graphe est intentionnellement orienté par dépendances, non par calculs :
une relation dans ce schéma ne fixe ni causalité automatique ni formule.

## 12. Données disponibles, absentes et redondantes

### Déjà disponibles

- établissements, rattachements astronomiques, docks et populations de départ ;
- États, organisations, marines, attitudes et règles d'engagement ;
- cohortes, catégories, consommation, départs et démographie ;
- marchés, stocks, flux, prix, caisses, crédits, cargaisons et contrats ;
- vaisseaux, équipages, systèmes, composants, modules, capacités de vol et
  services de ravitaillement ou de dépannage ;
- faits, états courants, régimes temporels, projections d'histoire et
  empreintes de rejeu.

### Manquantes ou incomplètes

- fiche de capacité industrielle et d'entreprise hors du cas agricole ;
- obligations économiques et réservations génériques ;
- modèle accepté des croyances, de la réputation et de la confiance ;
- statuts institutionnels renseignés et légitimité observée ;
- capacité de sécurité par zone, menace perçue et incidents actifs ;
- traités, engagements et crises diplomatiques ;
- capacité d'accueil et structure d'âge détaillée ;
- recherche, maturité, disponibilité et obsolescence technologiques ;
- vues de synthèse permettant au joueur de percevoir les conséquences sans
  recevoir la vérité agrégée.

### Redondances à supprimer ou à garder comme vues

- richesse totale, puissance globale, sécurité globale, technologie globale :
  indicateurs dérivés, pas variables primaires ;
- État / faction / organisation / juridiction : liens typés, pas copies ;
- moral / loyauté / confiance / réputation : porteurs et publics différents ;
- production, capacité nominale, capacité disponible, flux réalisé :
  quatre notions distinctes ;
- effectif, population totale et population active : l'effectif par cohorte est
  la source ; les totaux sont des vues.

## 13. Proposition de validation

Valider d'abord :

1. la liste des variables primaires et les redondances écartées ;
2. les portées et unités, notamment les niveaux bornés ;
3. les variables qui doivent être visibles seulement comme croyances ;
4. le réseau de dépendances ;
5. les variables manquantes à documenter avant toute loi d'évolution.

Après validation seulement, ouvrir un travail séparé pour le réseau formel,
puis un prototype Python indépendant. Aucune formule, règle Rust ou
modification du noyau n'est proposée par ce document.
