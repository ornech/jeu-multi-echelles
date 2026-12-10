# Décision acceptée : manutention et livraison physique des caissons cargo

- **Date** : 2026-12-02
- **Statut** : acceptée par JF le 2026-12-10 (arbitrage A4 de `2026-12-10-jalon-commerce.md`)
- **Modifie** : [2026-11-28-choix-du-transport.md](./2026-11-28-choix-du-transport.md), pour les livraisons contractuelles décrites ici
- **Concerne** : [cargaison.md](../../specs/noyau/cargaison.md), hors de son périmètre actuel
- **Origine** : réponses de JF sur les emplacements, l'axe de circulation, la reconnexion et le paiement à la livraison.

## 1. Décision proposée

| Repère | Choix |
| --- | --- |
| CC1 | Dans une soute, chaque emplacement numéroté correspond au caisson portant le même numéro ; un emplacement ne reçoit qu'un caisson. |
| CC2 | Un seul caisson est déplacé ou déchargé à la fois. |
| CC3 | La soute possède un axe de circulation réservé, simple, dégagé et jamais encombré, reliant les emplacements à la porte cargo. Le trajet vers la porte est le plus court chemin libre défini pour l'aménagement. |
| CC4 | Un caisson engagé sur l'axe l'occupe jusqu'à sa livraison au quai ou son retour à son emplacement d'origine. Aucun autre caisson ne peut s'y engager entre-temps. |
| CC5 | La position géométrique exacte sur l'axe n'est pas nécessaire à l'état du monde. Il suffit de connaître le caisson concerné, son emplacement d'origine, l'opération en cours (déchargement ou retour) et si l'axe est occupé. |
| CC6 | Une déconnexion met l'opération en pause sans libérer l'axe : le caisson reste en « déchargement en cours » ou en « retour en cours ». Après reconnexion, y compris après redémarrage du serveur, cet état logique est restauré ; sa progression géométrique ne l'est pas. Le client Godot rend visible le caisson et l'occupation de l'axe. |
| CC7 | Le joueur peut terminer le déchargement au quai ou renvoyer le caisson à son emplacement afin de libérer l'axe. Livrer le caisson lui-même libère son emplacement à bord. |
| CC8 | Pour une livraison rémunérée, le lieu de livraison est le destinataire du caisson. La livraison au quai valide automatiquement le contrat et déclenche le montant fixe inscrit dans ce contrat. |

Statut des choix : **DÉCISION DE CONCEPTION**, sans source requise par JF.

## 2. Portée et points non tranchés

- Le lien entre ces livraisons contractuelles et le ravitaillement automatique sans paiement de la décision du 2026-11-28 reste à décider. Cette proposition ne modifie pas ce service automatique.
- Le payeur, le compte crédité et les autres règles comptables du contrat restent à spécifier.
- La persistance après redémarrage exige un FactLog durable. Le principe de stockage PostgreSQL est proposé dans [2026-11-24-support-du-journal-postgresql.md](./2026-11-24-support-du-journal-postgresql.md) ; cette proposition ne choisit ni schéma ni mécanisme de stockage.
- La géométrie et les données de l'axe sont à définir dans une spécification ; leur format et leur stockage ne sont pas décidés ici.

## 3. Conséquences

- Le client ne décide pas de la position ni de l'état du caisson : il affiche la projection fournie par le serveur.
- Le mouvement et la livraison doivent être spécifiés et validés avant tout code. Les exigences de la future spécification devront devenir des tests.
