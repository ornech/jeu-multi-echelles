# Composant du noyau : recalibrage de la portée, propulseur longue portée

- Statut : **validée par JF le 2026-12-17** (réponses en section 7), amendée le même jour à sa demande (plafond par propulseur, sans masse) ; valeurs proposées par Claude, CHOIX FICTIFS provisoires
- Date : 2026-12-17
- Porte visée : aucune en propre ; dérogation de phase listée dans `docs/feuille-de-route.md` (« Portée des vaisseaux »)
- Origine : demande de JF (« le carburant limite le rayon d'action ; les bases derrière Mars ne sont pas accessibles »), étape 1 de `docs/decisions/2026-12-17-portee-et-sauts.md`
- Cadre : `specs/noyau/gamme-de-propulsion.md`, `specs/noyau/calibrage-polo.md`, `specs/noyau/calibrage-des-autres-classes.md`, `specs/noyau/vol-et-carburant.md`, `specs/noyau/pilotage-auto-manuel.md` (régime AUTO modifiable)
- Source des règles : `aucune` ; CHOIX FICTIFS provisoires. La vitesse d'éjection de 10 000 km/s est de l'ordre de celle du projet Daedalus ; la page de [@bond1978daedalus] n'est pas lue (**SOURCE À VÉRIFIER**), et rien ici ne la présente comme vérifiée.

## 1. Objet

La masse n'existe pas dans le jeu (`docs/decisions/2026-12-11-masse-sans-effet.md`, consigne de JF du 2026-12-11). Un vaisseau brûle débit × (accélération ÷ plafond) × durée. Le Polo standard (deux propulseurs à 608 g/s, plafond 1 g) brûle donc 1 216 g/s à pleine accélération : son réservoir de 24 t ne couvre qu'une fraction d'ua. Aucune base derrière Mars n'est atteignable avec un plein : le plein est gratuit aux escales, mais il faut arriver à l'escale.

Cette spécification ajoute un **propulseur longue portée**, choisi **sans modifier les propulseurs existants** ni les réacteurs et radiateurs de la gamme. Elle ne crée ni exception à la physique ni saut : c'est un choix de catalogue (`CLAUDE.md`, « Portée du réalisme »). Les sauts (hyperdrive) sont l'étape 2 ; ils ne sont pas traités ici.

## 2. Le compromis : économe mais lent

Un propulseur plus économe sans contrepartie rendrait le standard inutile. Dans le calibrage (débit = poussée ÷ vitesse d'éjection, décision du 2026-12-11, point 4), relever la vitesse d'éjection d'un facteur 10 **à puissance de jet égale** divise par 10 la poussée et par 100 le débit (`gamme-de-propulsion.md`, section 3 : puissance = poussée × vitesse d'éjection ÷ 2). Réacteur, générateur et radiateur restent ceux de la configuration actuelle. Ce calcul ne sert qu'à fixer les valeurs du catalogue : ni poussée, ni vitesse d'éjection, ni masse n'entrent dans les données ou dans un calcul du noyau.

La contrepartie devient une donnée sans masse : **chaque propulseur peut déclarer une accélération maximale**. C'est le compromis temps contre carburant décidé le 2026-11-25 (« rapide ou économique »).

## 3. Règle : plafond d'un vaisseau

1. Propriété de module nouvelle, `max_acceleration`, en mm/s², agrégation **minimum**, non exigée ; son identifiant est lu dans la convention de vol, jamais écrit dans le code.
2. Plafond d'un vaisseau = la plus petite valeur entre la limite de vol (`limite_de_vol.json`, 9 810 mm/s²) et la `max_acceleration` agrégée de ses modules. Un vaisseau dont aucun module ne la déclare garde la limite de vol.
3. Ce plafond remplace la limite de vol partout où elle sert au vaisseau : borne de l'accélération programmée (refus `flight_acceleration_too_high`), dénominateur de la consommation (brûlé = débit × accélération ÷ plafond × durée) et accélération maximale lue par le pilotage (`pilotage-auto-manuel.md`).
4. Monter un propulseur longue portée à côté d'un propulseur standard bride donc tout le vaisseau au plus lent : c'est voulu, le pilote choisit sa configuration au chantier.

## 4. Propulseur proposé

Un seul propulseur nouveau, au catalogue (`data/catalogue/equipements/`), sur le modèle de `thruster` :

| Propriété | `thruster` (actuel) | longue portée (proposé) |
| --- | ---: | ---: |
| `fuel_flow` | 608 g/s | 6 g/s |
| `max_acceleration` | non déclarée (limite de vol, 9 810 mm/s²) | 780 mm/s² (≈ 0,08 g) |
| Calibrage (hors données) | 1 000 km/s, 608 kN | 10 000 km/s, ≈ 60,8 kN |

Statut : CHOIX FICTIF, provisoire `propulsion_range_calibration` (même `remplace_par` que `thruster_pf_m_long_range`). La fiche porte un identifiant nouveau ; 6 g/s est l'arrondi entier de 6,08 (1,3 %) ; 780 mm/s² est l'ordre de grandeur de 2 × 60,8 kN rapporté à l'ancienne masse du Polo, retenu comme CHOIX FICTIF sans masse.

Les vaisseaux conservent leurs emplacements : un préréglage « longue portée » du Polo (`polo.longue_portee`) monte deux propulseurs longue portée à la place des deux standard (données, pas code). Un Polo sur quatre le reçoit à la genèse, selon `choix-du-prereglage.md`. Aucun nom de classe ou d'équipement n'est écrit dans le noyau.

## 5. Effet sur le Polo (deux propulseurs), calcul de Claude à contrôler

Trajet rectiligne, accélération puis freinage symétriques à la pleine accélération du vaisseau, gravité ignorée (`vol-et-carburant.md`).

| Trajet (ordre de grandeur) | Distance | Standard à 1 g : durée, brûlé | Longue portée à 0,08 g : durée, brûlé |
| --- | ---: | ---: | ---: |
| Mars → ceinture proche | 1,5 ua | 3,5 j ; ≈ 368 t | 12,4 j ; ≈ 12,9 t |
| Mars → ceinture éloignée | 3 ua | 5,0 j ; ≈ 520 t | 17,6 j ; ≈ 18,2 t |
| Mars → région de Jupiter | 5 ua | 6,4 j ; ≈ 672 t | 22,7 j ; ≈ 23,5 t |
| Mars → Saturne | 9 ua | 8,6 j ; ≈ 901 t | 30,4 j ; ≈ 31,5 t |

Le réservoir témoin (24 t) suffit donc jusqu'à environ 5 ua. Au-delà, les réservoirs multiples du catalogue (`fuel_tank_x4`, …) font le complément ; aucun nouveau réservoir n'est proposé. Le plein aux escales reste gratuit et sans limite (`2026-11-28-cadrage-du-transport.md`).

Le standard ne fait pas ces trajets à pleine accélération : il part et tombe en panne sèche (`vol-et-carburant.md`, section 3.5) ; la programmation n'est pas refusée. À accélération plus basse, il consomme moins mais reste bien plus lent que le longue portée à carburant égal. À 0,08 g, un trajet de plusieurs jours du monde est normal : l'avance du monde (`specs/noyau/avance-du-monde.md`) le traite sans mécanisme nouveau.

## 6. Ce qui ne change pas, invariants et critères d'acceptation

Inchangés : la formule de consommation linéaire, le plein gratuit, le secours payant, la dérive à sec, les propulseurs existants et tous les préréglages actuels. Aucun d'eux ne déclare `max_acceleration`. Le préréglage longue portée, tiré pour une part des Polo (`choix-du-prereglage.md`), change l'état zéro : les empreintes de référence du monde de départ sont recalculées une fois.

- **PL-I1** Le plafond d'un vaisseau est la plus petite valeur entre la limite de vol et les `max_acceleration` de ses modules.
- **PL-I2** Aucune valeur d'accélération, de débit ni nom de propulseur ou de propriété dans le code.
- **PL-T1** Le Polo à deux propulseurs longue portée atteint, plein fait, une station à 3 ua ; le carburant brûlé est conforme à la section 5 (± 2 %).
- **PL-T2** Le même trajet à pleine accélération avec le propulseur standard finit en panne sèche avant l'arrivée.
- **PL-T3** Une accélération au-dessus du plafond du vaisseau est refusée (`flight_acceleration_too_high`), même sous la limite de vol.
- **PL-T4** Le monde de départ rejoue avec les mêmes empreintes d'une exécution à l'autre ; elles ne changent qu'une fois, à l'entrée du préréglage longue portée.

Les scénarios sont dans `crates/kernel/tests/features/propulsion_longue_portee.feature` ; ils reprennent PL-I1 et PL-T1 à PL-T3. PL-T4 est une garantie technique : les tests Rust d'empreintes de référence existants (`crates/kernel/tests/canonical_reference.rs` et ceux du monde de départ) restent verts, leurs valeurs recalculées une fois à l'entrée du préréglage longue portée. Toute simplification reste étiquetée provisoire dans les données et les `.feature` (`@simplification`).

## 7. Réponses de JF

Réponses du 2026-12-17 : vitesse d'éjection de 10 000 km/s ; accélération maximale d'environ 0,08 g (puissance de jet égale) ; débit de 6 g/s arrondi ; préréglage « portée étendue » pour le Polo seul. Un seul propulseur étendu de taille M, tranché par Claude selon l'expérience du joueur (JF : « ce qui compte, c'est l'expérience de jeu ») : le joueur ne voit que ce qu'un vaisseau utilise ; une autre taille s'ajoutera avec la classe qui en aura besoin.

Réponse du 2026-12-17, après relecture : la masse étant exclue du jeu (consigne du 2026-12-11), la contrepartie est un plafond d'accélération déclaré par propulseur (option recommandée). Les sections 1 à 6 ont été réécrites en conséquence.

Aucune question restante.

## 8. Termes à ajouter au glossaire avec le code

« Plafond d'accélération » (`acceleration cap`) : la plus haute accélération programmable pour un vaisseau (section 3). À ajouter avant le code.

## 9. Sources

[@bond1978daedalus] : ordre de grandeur de la vitesse d'éjection de Daedalus ; **a-verifier**, page non lue. Aucune autre référence.
