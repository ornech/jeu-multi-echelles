# Présentation locale du bar

- Statut : essai validé par JF le 2026-12-21 (« Je valide »)
- Périmètre : présentation Godot des bars et des passants, sans fait envoyé au serveur

## Comportement

Chaque bar standard présente quatre petites tables rondes avec quatre tabourets autour de chacune. Le bar compact présente trois tables avec trois tabourets autour de chacune. Le comptoir, les tables et les tabourets partagent une finition bois et métal.

Un barman visible se tient derrière chaque comptoir. Un passant qui visite le bar tire une fois un nombre de verres compris entre un et quatre. Il rejoint le comptoir, prend un verre, puis rejoint un tabouret libre. Il boit chaque verre avec un mouvement de la main. Après trois verres, sa marche devient instable et il peut vomir. La visite ne change aucun stock et ne produit aucun message serveur.

Le tirage est stable pour une même identité de passant, visite et bar. Une nouvelle visite peut donner un autre nombre de verres.

## Vérification

Le test `client/tests/passer_bar.gd` vérifie les deux tailles de bar, les quantités de tables et de tabourets, la présence du barman, la marche avec verre et le cycle assis avec mouvement de boisson.
