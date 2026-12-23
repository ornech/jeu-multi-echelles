# Repas et café du joueur (geste local)

Statut : proposée par Claude le 2026-12-12 ; portée et lieu choisis par JF (« geste local d'abord », « distributeur dans la salle de repos »). Non validée.

## Objet
Donner au personnage une interaction de vie à bord : se servir un café ou un plateau repas à la cuisine de la salle de repos, puis le consommer assis (banquette de la salle de repos).

## Règles
- **Geste local** : comme l'assise, se servir et tenir l'objet ne produisent ni intention ni fait. Seule la consommation achevée est déclarée au monde ; ses effets sont dans `survie-du-personnage.md`. Aucun vivre n'est consommé (provisoire).
- La cuisine (meuble `galley` de la pièce de genre `common`) offre l'action « se servir » ; elle ouvre un menu à chiffres (1 café, 2 plateau repas, 0 annuler).
- Le personnage tient l'objet servi (pose d'avatar correspondante). Assis, il le consomme pendant `consume_s` secondes, puis l'objet disparaît.
- L'objet est perdu si le personnage quitte la pièce où il a été servi, ou à la déconnexion de la vue.
- Les banquettes de la salle de repos peuvent être occupées (assise locale).

## Données (réglages client, `client/data/bord.json`, clé `galley`)
| Valeur | Statut |
|---|---|
| `items` : poses servies (`coffee`, `meal`) | CHOIX FICTIF |
| `consume_s` : 20 s | DÉCISION DE CONCEPTION |

Textes dans `client/locale/fr.po` (`client.galley.*`, `client.interaction.galley`).

## Test
`test_aboard_interactions` (client/tests/run_tests.gd) : l'action est offerte, le menu s'ouvre, l'objet est servi, n'est pas consommé debout, l'est assis.
