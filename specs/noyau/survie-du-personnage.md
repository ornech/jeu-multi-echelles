# Survie du personnage joué : faim, sommeil, rétablissement

Statut : proposée par Claude le 2026-12-23, dans le cadre du mandat de JF (« ouvre les 3 chantiers »). Valeurs à confirmer par JF.

## Objet
Donner au personnage un rythme de vie : manger, dormir, se rétablir. Un besoin négligé rend moins capable ; il ne tue jamais. Attendu exécutable : `crates/kernel/tests/features/faim_et_sommeil_du_personnage.feature`.

## Règles
- **Portée** : les personnages joués seulement. Les autres suivent `specs/regles/fatigue.md`.
- **Faim et fatigue** montent avec le temps passé éveillé. Chacune a trois états : nulle, gênante, critique. Elles ne retirent aucun point de vie.
- **Manger** (cuisine du bord ou cantine) efface la faim. **Un café** retarde la fatigue, une fois par intervalle.
- **Dormir** est au choix du joueur (`docs/decisions/2026-11-20-facteurs-humains.md`). Le sommeil efface la fatigue ; la faim continue de monter. Un dormeur n'agit pas et peut se réveiller à tout moment ; il se réveille seul quand le repos ne lui apporte plus rien, ni vigueur ni point de vie.
- **Points de vie** : le sommeil en rend, sauf en état de faim critique. La clinique reste le moyen immédiat et payant.
- **Hors de combat** (0 point de vie) : le personnage reste à terre un délai fixe, puis se relève avec un point de vie. Il n'y a pas de mort définitive du personnage joué.
- **Absence du joueur** : à la dernière déconnexion, le personnage mange et dort seul. Une absence ne coûte rien. Seul le serveur déclare l'absence et le retour, d'après les sessions ouvertes ; il refait le rapprochement à chaque avance du monde.
- **Ce que voit le joueur** : trois jauges toujours visibles dans la barre basse (santé, faim, sommeil), sans chiffre. Le noyau donne ce qui reste de chaque besoin, de 100 (rien ne manque) à 0 (seuil critique atteint) ; la jauge change de couleur quand le besoin est gênant, puis critique (choix de JF du 2026-12-23).

## Effets, appliqués par le client
| État | Fatigue | Faim |
|---|---|---|
| gênante | signalée à l'écran, visée moins stable | signalée à l'écran |
| critique | marche plus lente, visée très instable, somnolence | marche plus lente, plus de guérison par le sommeil (noyau) |

**Somnolence** (demande de JF du 2026-12-25) : à fatigue critique, le personnage laissé 4 s sans action s'assoupit là où il est : sa tête oscille, une bulle « Zzzz… » s'affiche et la vigueur remonte, jusqu'à 10 % au plus. Marcher ou presser une touche le réveille aussitôt : la fatigue n'immobilise jamais. Le vrai repos demande une couchette. Pour le noyau, c'est un sommeil ordinaire ; le client le limite (`needs` de `client/data/bord.json`).

## Valeurs
`data/monde-depart/sante.json`, clé `besoins` (DÉCISION DE CONCEPTION, provisoire). Un tick vaut 2,5 s réelles.

| Valeur | Ticks | Temps réel |
|---|---|---|
| fatigue gênante / critique | 1080 / 1200 | 45 / 50 min |
| faim gênante / critique | 720 / 1440 | 30 / 60 min |
| nuit complète après 50 min d'éveil | 75 | environ 3 min |
| café : fatigue retirée / intervalle | 60 / 240 | 2 min 30 / 10 min |
| sommeil par point de vie | 60 | 2 min 30 |
| hors de combat | 24 | 1 min |

## Simplifications provisoires
- Le repas et le café du bord ne consomment aucun vivre : remplacé par les stocks du bord.
- En l'absence du joueur, le personnage mange sans payer ni consommer : remplacé par la vie autonome du personnage.

## Mécanique
Rien ne tourne à chaque tick : les niveaux sont arrêtés aux faits `character.rest.changed`, `character.meal.eaten`, `station.canteen.meal.purchased`, et extrapolés entre deux.
