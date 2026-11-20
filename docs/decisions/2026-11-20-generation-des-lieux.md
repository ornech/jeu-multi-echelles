# Décision : génération des lieux à la demande

- **Date** : 2026-11-20
- **Statut** : acceptée
- **Concerne** : `2026-11-20-etablissements.md` ; `2026-11-20-recrutement-autoselection.md` ; `2026-11-20-format-des-faits.md` ; exigences A1, A2, A4, A7, A8, A15

## 1. Principe

Un lieu n'est détaillé que lorsque quelqu'un en a besoin. Avant, il n'existe que comme statistique dans la fiche de son quartier (archétype et nombre). C'est le principe de la matérialisation des PNJ, appliqué aux lieux (évaluation paresseuse, A4) : un lieu jamais vu ne coûte ni calcul ni stockage.

## 2. Deux générateurs

| | Générateur de fiches | Générateur de décor |
| --- | --- | --- |
| Entrée | statistiques de l'établissement, du quartier et de l'archétype ; modules ; faits existants | fiche du lieu telle que le personnage la connaît |
| Sortie | fiche du lieu en données (plan, objets, accès, traces) | scène affichée |
| Où | serveur, moteur du monde | client |
| Dépend du moteur graphique | non | oui |

Le générateur de fiches produit la vérité du lieu. Le client ne reçoit que ce que le personnage en a perçu (A15) ; le générateur de décor relève de `2026-11-20-frontiere-client.md`.

## 3. Déclenchement

La fiche est générée au premier besoin de détail :

- un personnage ou une bulle entre dans le lieu ;
- un PNJ individualisé doit y agir ;
- un plan du lieu est produit, vendu ou volé ;
- un témoin décrit le lieu.

Une cohorte ne déclenche jamais de génération : elle n'a pas besoin de la géométrie d'un lieu.

## 4. Règles de génération

1. **Déterminisme.** La structure est tirée avec le hasard à compteur, clé (graine, établissement, lieu, type de tirage « génération ») (A1). Elle ne dépend pas du moment de la première visite : le lieu est le même quel que soit le premier arrivant. L'état du lieu (occupants, stocks, dégâts) vient des faits.
2. **Respect des faits établis.** La génération reçoit comme contraintes les faits qui portent déjà sur le lieu (un vol au coffre implique un coffre). Même règle que pour le passé des PNJ matérialisés. Une croyance fausse n'est pas une contrainte : seuls les faits du monde en sont.
3. **Validation.** Chaque fiche générée passe des validateurs : issues, accès, sas, objets atteignables, cohérence avec l'archétype. En cas d'échec, nouveau tirage avec le compteur suivant, de façon reproductible.
4. **Priorité.** Fiche écrite à la main, puis contraintes issues des faits, puis statistiques. Les lieux de la tranche verticale, des scénarios et les repères (section 6) s'écrivent à la main, dans le même format.

## 5. Fixité : un lieu généré ne l'est qu'une fois

- La fiche produite est enregistrée comme un fait par le moteur du monde, avec la version du générateur et des modules utilisés (conservation, A2).
- **Un lieu généré est fixe. Il n'est jamais régénéré** : ni par une nouvelle version du générateur, ni par une nouvelle version d'un module, ni par un changement des statistiques, ni à la demande d'un joueur ou d'un administrateur.
- La fiche enregistre le contenu effectif du lieu, pas seulement une référence aux modules : modifier un module ne change aucun lieu déjà matérialisé.
- Un lieu n'évolue que par des faits du monde : dégâts, réparations, travaux, changement d'occupant, démolition.
- Un lieu matérialisé n'est jamais réabsorbé, contrairement aux PNJ (`2026-11-20-etablissements.md`, section 7) : il reste au journal même si personne n'y revient.
- Une erreur de génération découverte après coup se corrige par un fait de compensation, consigné (`2026-11-20-format-des-faits.md`), jamais par une régénération.
- L'apparence à l'écran (graphismes du client) peut évoluer sans changer le lieu : la fiche est la vérité, l'apparence n'est que sa représentation.

## 6. Variété et mémorisation

Un générateur peut produire des millions de plans différents qui paraissent tous identiques au joueur (compton2016generator). Un lieu reste en mémoire par ce qui s'y est passé, par qui l'occupe et par ce qui le distingue de son voisinage. Une part de répétition est réaliste (deux quais se ressemblent) : l'intérêt vient des situations et des personnes, le décor en est le support. Cinq couches :

1. **Modules faits main assemblés.** Les pièces et blocs sont conçus à la main, en données ; le générateur les choisit et les agence (yu2016spelunky). Plusieurs variantes par archétype.
2. **Identité de l'établissement.** Signature propre à chaque établissement : matériaux, couleurs, entretien, signalétique dans la langue locale (A14), style selon la culture, la faction, l'époque de fondation et la richesse. Cohérence à l'intérieur, contraste entre établissements.
3. **Repères faits main.** Chaque quartier a au moins un lieu unique écrit à la main. Le repérage dans une ville s'appuie sur des repères, des nœuds, des limites, des quartiers et des parcours (lynch1960image).
4. **Histoire et occupant.** Le lieu porte les traces des faits de son établissement (incendie, émeute, changement de faction, réparations de fortune). L'occupant, PNJ matérialisé, le façonne selon ses normes, sa richesse et ses activités. Ces traces sont de l'information utilisable, notamment pour l'enquête (A8), pas de la décoration.
5. **Mesure de la variété.** Analyse de l'étendue des sorties du générateur par lots, sur des indicateurs (densité, longueur des parcours, nombre d'issues, etc.) (smith2010analyzing). Un archétype aux sorties trop resserrées échoue au test. JF valide un échantillon par archétype avant mise en service.

La génération libre, sans modules, est réservée aux espaces sans enjeu (coursives techniques, gaines).

## 7. Statistiques et format

- Distributions par archétype, selon les propriétés de l'établissement : support (sol ou orbite), richesse, âge, culture, faction. Sourcées autant que possible : organisation des stations (nasa1977settlements), organisation des lieux de vie (alexander1977pattern).
- Les gabarits Markdown de `specs/` servent à la conception par les humains.
- La fiche de lieu et les modules sont en données (JSON), validés par des schémas dans `schemas/lieux/`, à écrire en phase 3. C'est le format produit par le générateur de fiches et consommé par le client.

## 8. Méthodes de génération

Base : assemblage de modules faits main. Options, à évaluer par prototype en phase 3 : grammaires de formes (stiny1972shape, muller2006procedural), propagation de contraintes sur tuiles (gumin2016wfc), graphes de pièces. Panorama : shaker2016procedural.

## 9. Tests

- Génération en lot sans interface (A7) : des milliers de lieux par archétype ; invariants, reproductibilité, mesure de la variété.
- Fixité : un lieu matérialisé, relu après changement de version du générateur ou d'un module, est identique.

## Points ouverts

- Schémas de la fiche de lieu et des modules ; type de fait de matérialisation d'un lieu.
- Indicateurs de variété et seuils, par archétype.
- Distributions par archétype et modules : travail de contenu.
