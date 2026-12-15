# Analyse des contradictions du monde initial

Analyse descriptive des données du monde de départ. Les intensités macroscopiques sont des lectures expérimentales des variables existantes, pas de nouvelles variables de monde.

- implantations analysées : **50**
- population déclarée dans les implantations : **275000**

## Répartition géographique

| État | Implantations | Population des implantations | Population déclarée de l'État | Écart |
|---|---:|---:|---:|---:|
| tycho | 5 | 50000 | 50000 | 0 |
| serenitatis | 5 | 35000 | 35000 | 0 |
| shackleton | 4 | 20000 | 20000 | 0 |
| tharsis | 8 | 55000 | 55000 | 0 |
| hellas | 7 | 35000 | 35000 | 0 |
| kourou | 3 | 25000 | 25000 | 0 |
| lagrange | 3 | 15000 | 15000 | 0 |
| ceres | 3 | 12000 | 12000 | 0 |

Les implantations hors État représentent **28000** habitants dans la ceinture. Ce rattachement politique incomplet est conservé comme tension de départ ; il n'est pas corrigé par le prototype.

## Organisations et moyens relationnels

| Type | Famille | Nombre | Membres par organisation | Vaisseaux |
|---|---|---:|---:|---:|
| equipage_independant | equipage_petits_groupes | 1493 | 6 | 1493 |
| equipe_miniere | commerce_industrie | 600 | 25 | 0 |
| compagnie_marchande | commerce_industrie | 45 | 400 | 750 |
| bande_pirate | reseaux | 30 | 40 | 42 |
| entreprise_industrielle | commerce_industrie | 30 | 1500 | 0 |
| mercenaires | armee_ordre | 30 | 60 | 28 |
| syndicat | reseaux | 22 | 800 | 0 |
| groupe_religieux | reseaux | 45 | 200 | 0 |
| syndicat_criminel | reseaux | 16 | 150 | 24 |
| administration | etat_administration | 12 | 3000 | 0 |
| secours | etat_administration | 10 | 300 | 30 |
| agence_scientifique | etat_administration | 6 | 500 | 0 |

Les organisations criminelles, pirates, industrielles, scientifiques, syndicales et militaires sont donc présentes dans les données initiales. Le prototype n'en fait pas encore des propriétaires ou acteurs distincts dans les lois macroscopiques : leurs effets sont seulement représentés par les états d'implantation.

## Tensions initiales dérivées

| Tension | Intensité maximale | Intensité moyenne | Implantations au-dessus du seuil |
|---|---:|---:|---:|
| dépendance économique | 336000 | 82193 | aucune |
| rivalité politique | 0 | 0 | aucune |
| concurrence industrielle | 0 | 0 | aucune |
| dépendance technologique | 0 | 0 | aucune |
| inégalité sociale | 0 | 0 | aucune |
| pression démographique | 0 | 0 | aucune |
| criminalité | 0 | 0 | aucune |
| rivalité territoriale | 0 | 0 | aucune |

### Interprétation

- L'hétérogénéité industrielle est directement visible dans les capacités nominales différentes par État, mais aucune relation de concurrence industrielle n'est présente dans les données relationnelles de départ.
- La dépendance économique apparaît dans les implantations dont la production disponible ne couvre pas la demande ou le stock de sécurité.
- La pression démographique initiale reste faible tant que la population reste sous la capacité d'accueil.
- La dépendance technologique et l'inégalité sociale ne sont pas différenciées par les données initiales du prototype.
- La criminalité, les rivalités politiques et territoriales existent dans les données relationnelles, mais ne sont pas toutes projetées dans les états macroscopiques initiaux.

## Contradictions relationnelles déjà présentes

- attitudes initiales par niveau : `{'rivalite': 3, 'neutralite': 7, 'mefiance': 2, 'hostilite': 1, 'alliance': 1}` ;
- rivalités ou hostilités explicites : `[('tycho', 'serenitatis', 'rivalite'), ('serenitatis', 'tycho', 'rivalite'), ('tharsis', 'hellas', 'rivalite'), ('type:bande_pirate', 'marines', 'hostilite')]` ;
- les 30 bandes pirates et 16 syndicats criminels du catalogue organisationnel existent, mais la pression criminelle macroscopique commence à zéro ;
- les relations d'attitude de Tycho, Serenitatis, Tharsis, Hellas et Cérès ne sont pas encore reliées à une restriction ou à une capacité d'intervention dans le prototype.

## Dépendances économiques explicites

| Implantation | Bien | Production | Consommation | Déficit |
|---|---|---:|---:|---:|
| Station capitale de Kourou | textile | 0 | 57000 | 57000 |
| Station capitale de Kourou | sugar | 0 | 57000 | 57000 |
| Colonie de Tycho | metal | 0 | 114000 | 114000 |

Le monde initial décrit donc déjà des situations de ravitaillement, de concurrence industrielle, de rivalité politique et de sécurité. Leur absence dans certaines trajectoires provient principalement du pont causal manquant entre les données relationnelles et les états macroscopiques, plutôt que d'un seuil à abaisser.

## Configurations contrastées

Le profil `macro_initial_conditions_profile.json` compare la référence à trois configurations compatibles avec les contradictions observées : rivalités politiques et sécurité, dépendance économique et industrielle, inégalités/démographie/technologie. Les lois restent inchangées ; seuls les états initiaux existants et les relations de restriction sont contrastés.

Les situations exploitables sont produites seulement lorsqu'une manifestation fournit effectivement un lieu, une organisation, un objectif, des actions, des contraintes et des conséquences. Aucun quota de crise ou de mission n'est appliqué.
