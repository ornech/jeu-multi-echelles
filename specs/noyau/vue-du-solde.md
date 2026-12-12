# Composant du noyau : vue du solde

- Statut : validée par Claude sur délégation de JF du 2026-12-12 (« oui, valide et code »)
- Date : 2026-12-12
- Porte visée : aucune en propre ; jalon Commerce (phase 3 bis)
- Complète `specs/noyau/datapad.md` (R4 : « Tant qu'aucune vue du solde n'existe… ») et `specs/noyau/comptes-des-proprietaires.md` (caisse d'un personnage joué)
- Suppose : `specs/noyau/credits-et-achats.md` (unité et échelle d'affichage du crédit), `docs/decisions/2026-11-22-transport-et-format-du-protocole.md` (vues, refus)
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Donner au personnage la lecture de son propre solde : une vue `balance`, en lecture seule, qui répond avec le contenu de la caisse du personnage et ce qu'il peut dépenser.

Exemple : Alma, personnage joué, a 1 000 crédits ; un dépôt de 200 crédits est bloqué sur un contrat accepté. Elle lit « Solde 1 000, disponible 800 ».

Hors périmètre : solde d'un autre titulaire (station, organisation, équipier), dettes, factures et historique des mouvements, courbes, retard de réseau (le client garde la dernière lecture, `datapad.md` R11).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| ce qui se compte est entier | montants en millièmes de crédit, entiers |
| le serveur n'envoie que les croyances du personnage (A15) | seule la caisse du personnage est lue |
| aucune chaîne affichable dans le noyau ni le serveur (A12) | la vue porte des nombres et l'échelle d'affichage ; le client compose le texte |
| aucune donnée du monde dans le client | l'échelle d'affichage vient de l'unité du monde |

## 3. Comportement

- R1. La requête `query` de vue `balance` n'a pas d'autre champ que `request`.
- R2. La réponse est une vue `balance` avec `tick`, `payment_decimals` (échelle d'affichage de l'unité des comptes, comme pour `delivery_contracts`), `balance` (contenu de la caisse du personnage) et `available` (le solde moins les dépôts bloqués sur des parties de contrat acceptées), en millièmes de crédit, entiers.
- R3. Un personnage sans caisse reçoit le refus `balance.no_account`. Ce refus ne révèle rien : il ne concerne que le personnage lui-même.
- R4. La lecture n'émet aucun fait et ne dépend ni du lieu ni du vaisseau du personnage.
- R5. Deux lectures au même état donnent la même réponse.
- R6. Le client Datapad, page Crédits, affiche le solde et, s'il diffère, le disponible, en convertissant les millièmes à l'échelle reçue ; sans lecture il garde « Solde : non lu » ; sur refus il affiche le motif traduit. Le client ne calcule aucun total.
- R7. L'agent de vues du client Rust accepte `balance`.

## 4. Tests

| Test | Exigence | Description | Niveau |
| --- | --- | --- | --- |
| VS-T01 | R2 | Un personnage joué lit son solde et son disponible (égaux sans dépôt ; l’écart dû à un dépôt bloqué vient de `credit_available`, déjà couvert par les scénarios de caution du contrat). | noyau |
| VS-T02 | R3 | Un personnage sans caisse reçoit `balance.no_account`. | noyau |
| VS-T03 | R5 | Deux lectures au même état sont identiques ; la lecture ne change pas le FactLog. | noyau |
| VS-T04 | R1, R2 | La vue `balance` traverse la session : requête, réponse avec l'échelle du monde. | bout en bout |
| VS-T05 | R6 | La page Crédits montre solde et disponible ; refus : motif ; jamais lu : « non lu ». | client |
