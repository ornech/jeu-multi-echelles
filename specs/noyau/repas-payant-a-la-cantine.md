# Commander un repas à la cantine

- Statut : validée par JF après essai en jeu le 21 décembre 2026 (« ça marche. Je valide »). Les paramètres retenus sont un prix symbolique de 1 crédit, la faction au contrôle comme bénéficiaire et aucune consommation individuelle supplémentaire.
- Périmètre : repas du joueur dans une cantine de station ou de base.
- Complète `specs/noyau/cantines-et-repas-des-passants.md` ; distinct du geste gratuit à bord décrit dans `specs/noyau/repas-et-cafe-du-joueur.md`.
- Source : demande de JF dans la conversation sur les cantines ; tarif symbolique de 1 crédit fixé par JF ; statut DÉCISION DE CONCEPTION, provisoire.

## Parcours demandé

Le joueur commande un plateau repas au service de la cantine et le paie avec les crédits de son personnage. Il reçoit son plateau, le porte jusqu'à une place disponible et s'assoit avec lui pour manger. Le plateau et les gestes de repas réutilisent la présentation validée : plateau sur la table, geste de cuillère et plats vides après le repas.

Le prix doit être visible avant confirmation de la commande. Le paiement utilise le solde réel du personnage côté serveur ; le client ne débite pas une copie locale du solde. Une commande refusée ne remet pas de plateau et ne modifie aucun solde. La remise du plateau et le paiement doivent être traités ensemble ; répéter une même commande ne doit pas facturer deux fois le repas.

Le joueur et les passants utilisent des places compatibles avec le mobilier et la navigation. S'asseoir n'efface pas le plateau acheté.

## Frontière avec les habitants agrégés

Les passants visibles restent une présentation locale : leurs repas n'émettent aucune consommation individuelle ni aucun paiement individuel. La consommation des habitants de la station relève de leur cohorte agrégée, côté serveur.

Le repas du joueur reste couvert par la consommation de la cohorte : son achat et son animation ne prélèvent aucune denrée individuellement et ne déclenchent aucun second décompte.

## Prix provisoire retenu

Le plateau repas coûte **1 crédit symbolique**, tarif provisoire fixé par JF. Ce montant sera une donnée de tarif, exprimée selon la convention de crédit existante, et sera affiché avant confirmation.

- Statut : DÉCISION DE CONCEPTION.
- `provisoire` : tarif symbolique de validation du parcours.
- Remplacement : tarification définitive des repas, à définir et valider avant de remplacer ce tarif ; aucun calcul de prix local n'est introduit pour l'instant.

## Bénéficiaire retenu

Le bénéficiaire est toujours la faction qui contrôle la station ou la base. Le serveur détermine cette faction à partir du contrôle courant lorsqu'il accepte le paiement et crédite son compte. Le client ne choisit pas le bénéficiaire.

## Réalisation

Le tarif provisoire est une donnée de la recette du port dans `data/lieux/port.json`, transmise dans le plan enregistré sous `canteen_price_credits`. Un plan historique sans tarif ne propose pas de vente : aucun prix n'est inventé par le client et aucun plan matérialisé n'est régénéré.

L'intention `station.canteen.meal.order` donne seulement le module visité. Le noyau vérifie la session, la présence du personnage dans un module de cantine, le tarif et les crédits disponibles, puis détermine la faction bénéficiaire depuis le contrôle courant. Comme pour ses comptoirs commerciaux, la faction reçoit une caisse vide si elle n'en possède pas encore. Le reçu `station.canteen.meal.purchased` et la facture `credit.bill.issued` sont enregistrés ensemble. Le renvoi de la même intention est reconnu après reconnexion ou restauration ; un identifiant réutilisé avec un autre module est refusé.

Le client propose la commande au comptoir, affiche le prix et demande confirmation. Le plateau apparaît après acceptation serveur seulement, puis le solde est relu. Le joueur choisit une banquette accessible ; sa réservation partage celle des passants. Debout, il porte le plateau sans manger ; assis, le plateau repose sur la table et se vide. Il peut se lever avec les plats vides et les rapporter au service. Les changements de vue du bord conservent le geste local et relèvent le joueur sur son point d'accès.

Le reçu financier est persistant. Le plateau de cet incrément est une présentation locale, comme le geste de cuisine existant ; il n'introduit pas un nouveau type d'objet d'inventaire personnel ni d'effet nutritionnel. Une instance durable de plateau dans cet inventaire reste hors de ce module.

## Vérification attendue

- Une commande acceptée débite le personnage de 1 crédit et crédite la faction qui contrôle la station ou la base du même montant, sans création ni perte de crédits.
- Un refus et le renvoi d'une commande déjà traitée n'ajoutent aucun débit ni aucun plateau.
- Le joueur reçoit son plateau, le porte, rejoint une place et mange assis avec le plateau sur la table.
- Les repas des passants n'ajoutent aucune consommation individuelle au calcul de la cohorte.
- Aucun repas visible, y compris celui du joueur, ne provoque de prélèvement individuel dans le stock.

## Tests

- `crates/kernel/tests/features/repas_payant_cantine.feature` : paiement du prix symbolique sans consommation individuelle et refus sans fonds, sans dette ni plateau.
- `crates/server/tests/starting.rs` : faction bénéficiaire, conservation des crédits et des stocks, restauration, renvoi après reconnexion, session incorrecte, commande hors du module et fonds insuffisants.
- `client/tests/canteen_suite.gd` : affichage du prix, confirmation, absence de plateau avant acceptation, refus, réservation partagée des places, plateau sur la table, repas assis et retour du plateau vide.
