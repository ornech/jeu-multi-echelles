# Décision : établissements au sol et stations orbitales

- **Date** : 2026-11-20
- **Statut** : acceptée ; phrase sur la gravité des stations (section des stations orbitales) remplacée par `2026-12-18-exception-pesanteur-des-stations.md`
- **Concerne** : architecture (section 10) ; exigences A3, A8, A10, A13 ; `2026-11-20-recrutement-autoselection.md` ; `2026-11-20-assistant-personnel.md` ; `2026-11-20-interface-visualisation.md`

## 1. Définition

Un établissement est un lieu habité durable, doté d'une autorité, même informelle. Il est au sol (surface d'une planète, d'une lune, d'un astéroïde) ou orbital (station).

Avant-poste, colonie, ville, station : ces mots décrivent un ordre de grandeur, pas une catégorie de règles. Le type se déduit des propriétés de l'établissement : population, fonctions, autorité, raccordement au réseau (`2026-11-20-reseaux-portee-limitee.md`), dépendance aux approvisionnements extérieurs. Les mêmes règles s'appliquent à tous.

## 2. Niveaux

| Niveau | Au sol | Orbital | Porte |
| --- | --- | --- | --- |
| Établissement | colonie, ville, avant-poste | station | juridiction, droit écrit, capacité de répression, économie, infrastructure critique |
| Quartier | quartier | section ou module | cohortes, rythme des publics, surveillance, accès |
| Lieu | bâtiment, rue, place | compartiment, coursive, quai | archétype, fonctions, publics, statut légal |
| Objet | objet utilisable | objet utilisable | propriétés, actions possibles (primitives, A10) |

Le niveau « lieu » correspond au champ `place` de l'enveloppe des faits.

## 3. Au sol et en orbite : ce qui diffère

Les règles sont communes ; les propriétés diffèrent.

- **Station orbitale** : c'est un système technique au même titre qu'un vaisseau. Ses systèmes (support vie, énergie, structure, sas) suivent `2026-11-20-systemes-vaisseau.md` et `2026-11-20-materiaux-et-reparations.md`. Les quais d'amarrage sont ses ports. La gravité (rotation ou microgravité) est une propriété de chaque section. Les sas sont les seuls points d'entrée physiques.
- **Établissement au sol** : protection contre les radiations (enfouissement, régolithe), atmosphère extérieure, véhicules de surface. Les points d'entrée sont plus nombreux, les plus éloignés étant moins contrôlés.
- **Infrastructure critique** : air, eau, énergie. Celui qui la contrôle détient un levier de pouvoir. Sa gouvernance est une organisation à statuts, comme toute ressource commune (ostrom1990governing).

## 4. Droit écrit et droit appliqué

- **Droit écrit** : textes en données, propres à chaque juridiction (A13, `2026-11-20-gouvernance-statuts.md`).
- **Droit appliqué** : ce qui est réellement poursuivi. Il dépend de la capacité de répression (effectifs, moyens, priorités), de la corruption et du rapport de force (pound1910law).
- Le droit appliqué n'est pas saisi à la main : il émerge de l'allocation des moyens de répression. La dissuasion dépend de la probabilité perçue d'être pris et de la sanction attendue (becker1968crime).
- Calibrage de la corruption par juridiction : indicateurs de perception, à sourcer (ti-cpi).

## 5. Délinquance située

- Un délit survient quand se rencontrent un auteur motivé, une cible convenable et l'absence de gardien capable (cohen1979social). Les rythmes des publics, l'éclairage et la surveillance de chaque quartier en sont les entrées.
- La délinquance se concentre sur un petit nombre de lieux (sherman1989hot, weisburd2015law). Les points chauds ne sont pas désignés à la main : ils émergent des propriétés des lieux et des publics.
- La police est un acteur parmi d'autres. Elle a ses croyances, ses priorités et ses moyens ; elle ne voit pas la vérité du moteur (A8).

## 6. Marchés et contrebande

- Les prix sont locaux. Chaque acteur ne connaît que ses croyances sur les prix ailleurs (A8).
- La contrebande n'est pas un contenu scripté : elle émerge des écarts de prix créés par les taxes, quotas et interdictions, rapportés au risque d'être pris (bhagwati1973theory).
- Les établissements de jeu sont des lieux de blanchiment possibles, selon des typologies documentées (gafi2009casinos).

## 7. Population, matérialisation et persistance

- Chaque quartier porte des cohortes, avec des distributions de profils (A3).
- Les PNJ sont matérialisés à partir des cohortes du quartier où ils apparaissent, selon `2026-11-20-recrutement-autoselection.md`. Un passant de quai n'a pas le profil d'un client de casino.
- **Règle de persistance** : un individu matérialisé reste individuel tant qu'un fait le rattache à une affaire en cours ou à un personnage (relation, dette, emploi, témoignage, mandat). Sinon, il est réabsorbé dans sa cohorte après un délai ; ses faits restent au journal (conservation, A2).

## 8. Archétypes de lieux

- Chaque lieu est une instance d'un archétype en données : quai ou sas, capitainerie, marché, entrepôt, chantier, taverne, casino, dortoir, clinique, poste de police, tribunal, banque, coursive de service, ruelle.
- Un archétype définit : fonctions, objets utilisables et leurs actions, publics selon l'heure, statut légal, contrôles, faits produits (échanges, perceptions, rumeurs).
- Chaque objet visible est un objet du monde (`2026-11-20-interface-visualisation.md`, section 4).
- Fiches : `specs/_gabarit-etablissement.md`, `specs/_gabarit-quartier.md`, `specs/_gabarit-archetype-lieu.md`.

## 9. Robots

- La loi locale s'applique aux robots : enregistrement, zones interdites, saisie de mémoire sur mandat, selon la juridiction.
- Le robot du joueur la respecte (lecture A, `2026-11-20-assistant-personnel.md`).

## 10. Lieux sensibles : ligne éditoriale

- Les lieux de prostitution existent dans le monde. Ils sont représentés par leur façade et par leurs effets (économie, renseignement, corruption, chantage) ; l'activité elle-même est hors champ.
- La traite des êtres humains n'est pas une activité jouable. Elle n'existe que comme fait rapporté (enquête, démantèlement), sans scène.
- Aucun mineur n'apparaît dans ces lieux ni dans ces activités.
- La classification d'âge (PEGI) reste une décision ouverte (architecture, section 15).

## 11. Feuille de route

- Phase 2 : marché d'une station (déjà prévu).
- Phase 3 : fiches de la station et de l'avant-poste au sol du cas C1 ; premiers archétypes de lieux ; règle de persistance prototypée.
- Phase 4 : le cas C1 doit passer, sur cet avant-poste.
- Phase 5 : la station et ses lieux dans la tranche verticale.

## Points ouverts

- Délai de réabsorption d'un individu matérialisé : à calibrer par prototype en phase 3.
- Distributions de population par quartier : travail de contenu, à sourcer autant que possible.
- Représentation à l'écran des établissements : relève de l'interface et du client, à décider séparément.
