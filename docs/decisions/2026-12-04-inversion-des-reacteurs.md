# Décision : inversion des réacteurs au lieu du retournement

- **Date** : 2026-12-04
- **Statut** : acceptée
- **Modifie** : `2026-11-28-trajectoire-a-bascule-libre.md` (sens de la bascule seulement : elle n'est plus un pivotement du vaisseau)
- **Origine** : demande de JF du 2026-12-04 : « je veux supprimer le retournement de l'appareil pour le freinage. Il sera remplacé par un renversement fictif des réacteurs. Du coup le vaisseau n'a plus besoin de se retourner pour l'approche et la destination reste toujours visible. Valide ce choix et code cela directement. » Rédaction de Claude.

## 1. Choix de JF

À la bascule, le vaisseau ne se retourne plus : ses réacteurs inversent le sens de leur poussée. Le nez reste tourné vers la destination pendant tout le vol, qui reste visible au pare-brise, au départ comme à l'approche.

## 2. Nature

Hypothèse technologique du cadre, au même titre que la propulsion par fusion : CHOIX FICTIF. Elle ne contredit aucune loi physique (T2 de `2026-11-23-fiction-documentee-technologique.md`) : la poussée, le débit de carburant et la consommation restent ceux de `vol-et-carburant.md`. Seule change l'orientation du vaisseau, que le noyau ne calcule pas.

Les deux directions de poussée d'un vol à bascule libre ne sont pas exactement opposées : l'écart restant est une correction de cap de quelques degrés, sans durée, comme l'était le pivotement.

## 3. Conséquences

1. Noyau : aucun changement. La trajectoire, sa bascule, les durées et la consommation sont inchangées ; aucun scénario validé ne change.
2. Spécifications : la simplification « pivotement à la bascule sans durée » (`vol-et-carburant.md`, `trajectoire-a-bascule-libre.md`) devient « inversion des réacteurs sans durée ».
3. Client : la page PROP annonce l'inversion des réacteurs et la correction de cap au lieu du pivot ; les textes « Bascule » deviennent « Inversion ». Le pare-brise visait déjà la destination.

## 4. Ce qui reste ouvert

- Une durée d'inversion des réacteurs, si un jour la manœuvre doit coûter du temps.
