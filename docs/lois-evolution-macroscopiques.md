# Prototype : premières lois d'évolution macroscopiques

- **Statut** : protocole expérimental, à calibrer
- **Date** : 2026-12-08
- **Réseau** : `docs/reseau-dependances-prototype.md`
- **Implémentation indépendante** : `tools/simulations/macro_world.py`
- **Paramètres expérimentaux** : `tools/simulations/macro_profile.json`

Ce document fixe le premier modèle testable, pas les règles définitives du
jeu. Les coefficients du profil sont choisis pour éprouver les dynamiques,
non pour prétendre représenter une économie réelle.

## 1. Régimes

| Régime | Variables du prototype | Loi expérimentale |
|---|---|---|
| accumulation | stocks, population, capacité nominale, technologie | la valeur persiste ; seuls les flux ou interventions la modifient |
| dissipation | mécontentement, pression criminelle, prix après un choc | retour partiel vers une cible à chaque période |
| amplification | mécontentement, perte de cohésion, perte de légitimité | l'écart de la source augmente l'écart de la cible au-delà d'un seuil |
| saturation | stock, capacité d'accueil, capacité d'intervention | la valeur reste dans ses bornes et les flux excédentaires sont non servis ou différés |
| inertie | prix, cohésion, légitimité, disponibilité | seule une fraction de l'écart à la cible est appliquée par période |
| récupération | disponibilité, stocks, cohésion, légitimité, pression criminelle | une capacité ou un approvisionnement restauré produit un retour progressif, pas un saut rétrospectif |

Une variable n'a qu'un régime dominant dans une expérience. Les effets des
autres régimes sont des termes de la loi, pas des variables supplémentaires.

## 2. Lois physiques

Les lois physiques ne consultent pas les croyances des acteurs.

Pour chaque implantation et chaque période :

```text
production_locale
  = capacité_nominale × disponibilité × capacité_technologique

stock_suivant
  = stock
  + production_locale
  + importations
  - exportations
  - consommation_effective
  - pertes
```

Les multiplications sont effectuées en parties par million dans le prototype.
Toutes les quantités sont tronquées à l'entier inférieur et bornées à zéro.

```text
demande = population × demande_par_habitant
consommation_effective = min(demande, stock + production_locale + importations)
pertes = stock × taux_de_perte
```

Le prix cible dépend de la couverture du stock. Le prix courant ne rejoint
qu'une fraction du prix cible afin de représenter l'inertie. La capacité
d'accueil ne crée pas directement de population : elle borne la population
vers laquelle la démographie peut converger.

## 3. Lois décisionnelles

Les décisions utilisent une observation retardée du stock, du prix, du
mécontentement et de la pression criminelle. L'acteur ne lit donc pas l'état
réel de l'implantation distante.

```text
surplus_connu = max(stock_connu - réserve, 0)
besoin_connu = max(réserve - stock_connu, 0)
flux_échangé = min(surplus_connu, besoin_connu)
              × fraction_commerciale
              × (1 - restriction_connue)
```

Une intervention est proposée seulement si le mécontentement ou la pression
criminelle observés dépassent le seuil du profil. La capacité disponible
réduit alors la pression avec inertie et son usage dégrade temporairement la
capacité d'intervention.

Une restriction commerciale peut donc empêcher une décision d'importer ou
d'exporter ; elle ne réécrit pas le stock. Le stock ne change qu'au moment du
bilan physique.

## 4. Lois sociales, politiques et sécuritaires

Les valeurs sont bornées dans `[0, 1 000 000]`.

```text
mécontentement_suivant
  = mécontentement
  + pénurie_relative
  + pression_du_prix
  - récupération

cohésion_suivante
  = cohésion + inertie × (1 - mécontentement / 2 - cohésion)

légitimité_suivante
  = légitimité
  + inertie × (cohésion - légitimité)
  - mécontentement / seuil_politique

pression_criminelle_suivante
  = pression_criminelle
  + inertie × (mécontentement / 2
               + (1 - cohésion) / 3
               - pression_criminelle)
  - intervention_effective
```

Dans le code expérimental, les expressions sont calculées en entiers et les
termes du profil déterminent les fractions d'inertie et de récupération.

La perte de légitimité ou la hausse de pression criminelle ne déclenche pas
automatiquement un changement de pouvoir ou un crime individuel. Elles
modifient la probabilité ou la condition d'un événement significatif futur.
Les événements de scénario et les interventions du joueur sont les seuls
déclencheurs explicites de cette première expérience.

## 5. Démographie et technologie

```text
variation_de_population
  = (capacité_d'accueil - population) × ajustement
  - mécontentement × ajustement
```

Cette relation représente une tendance agrégée. Elle ne génère ni naissance,
ni migration individuelle.

La capacité technologique reste constante dans les scénarios nominaux. Elle
agit sur la production et peut être modifiée uniquement par une future
expérience d'investissement ou de transfert technologique. Cette immobilité
est volontaire : elle permet d'isoler les boucles économiques et sociales.

## 6. Perturbations et interventions

Le profil comprend :

- scénario sans perturbation ;
- pénurie alimentaire ;
- panne industrielle ;
- embargo ;
- vague criminelle ;
- crise de légitimité ;
- propagation entre deux implantations ;
- approvisionnement décidé par le joueur ;
- intervention sécuritaire décidée par le joueur ;
- récupération après crise.

Une perturbation modifie un état existant à une date donnée. Elle ne crée pas
de population, d'acteur ou de micro-fait pour expliquer rétroactivement son
effet. Les événements du rapport sont uniquement les perturbations déclarées
et les franchissements de seuil utiles à l'observation.

## 7. Critères d'expérimentation

Le prototype doit fournir :

1. le même résultat à profil et racine identiques ;
2. des stocks et niveaux bornés ;
3. une trajectoire complète par implantation et par semaine ;
4. un bilan séparé de production locale, importations, exportations,
   consommation effective et pertes ;
5. des événements significatifs nommés ;
6. une différence observable entre crise sans intervention et crise
   influencée par le joueur ;
7. un temps d'exécution et un nombre de périodes mesurés.

La réussite ne signifie pas que les lois sont réalistes. Elle signifie que le
modèle produit des dynamiques persistantes, diversifiées, compréhensibles et
influencables sans simulation individuelle exhaustive.
