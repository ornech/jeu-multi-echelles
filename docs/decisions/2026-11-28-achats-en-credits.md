# Décision : les stations achètent leurs marchandises en crédits

- **Date** : 2026-11-28
- **Statut** : acceptée
- **Modifie** : `2026-11-28-choix-du-transport.md` (section 2, ligne « paiement » ; section 4, point 1)
- **Origine** : réponses de JF du 2026-11-28 à des questions fermées ; rédaction de Claude ; acceptée par JF le 2026-11-28

## 1. Raison du changement

La décision du transport faisait passer la marchandise d'un stock à l'autre sans paiement, et la spécification du marché excluait achats et monnaie. JF juge que c'est une dette à solder immédiatement : les stations achètent leurs ressources en crédits.

## 2. Décision

Statut des règles : DÉCISION DE CONCEPTION, simple et provisoire, sans source (sourçage écarté par JF le 2026-11-28) ; elles ne comptent pour aucune porte.

| Point | Choix |
| --- | --- |
| caisses | chaque station a la sienne, même entre stations d'une même régie |
| paiements | de la station acheteuse à la station vendeuse seulement ; la somme des crédits ne change pas |
| prix et moment | prix affiché chez le vendeur au chargement, payé aussitôt |
| propriété | le contenu acheté appartient à l'acheteuse dès le chargement ; un contenu chargé sans achat reste à la station où il a été chargé |
| livraison | un caisson ne se décharge que chez la station propriétaire de son contenu |
| caisse insuffisante | l'achat est réduit à ce que la caisse permet ; aucune dette, aucun solde négatif |
| caisse de départ | 10 000 000 crédits par station (CHOIX FICTIF) |

## 3. Ordre des travaux

1. Crédits et achats (`specs/noyau/credits-et-achats.md`).
2. Vol et carburant (`2026-11-28-vol-carburant-et-panne.md`).
3. Service de ravitaillement et seconde station.

Le point 1 s'ajoute aux trois spécifications du transport ; la cargaison est faite.

## 4. Conséquences

1. Dans le monde prévu, B1 est la seule acheteuse (déficit de sucre de 11 400 kg par semaine) et ne vend rien au Comptoir de Stickney. Au prix de référence, elle dépense environ 171 000 crédits par semaine du monde et vide sa caisse en 58 semaines environ.
2. Ruinée, B1 manque d'environ 20 % de son sucre ; la règle de départ pour privation s'applique. À observer sur les courbes avant d'ajouter des recettes.
3. Les habitants consomment sans payer et le porteur n'est pas rémunéré.
4. La provenance par affaire des soldes (`2026-11-20-provenance-etiquetage.md`) n'est pas écrite avec cette première version ; elle reste due avant la porte G3.
5. La spécification de la cargaison, validée, est modifiée sur la propriété des contenus et le déchargement ; ses scénarios validés restent vrais.

Aucun code n'est écrit par cette décision.
