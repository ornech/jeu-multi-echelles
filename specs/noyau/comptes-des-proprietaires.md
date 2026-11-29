# Composant du noyau : comptes des propriétaires et dettes

- Statut : validée par Claude sur délégation de JF du 2026-11-29, accord compris pour les scénarios de la section 7
- Date : 2026-11-29
- Code : fait le 2026-11-29 (PD-T01 à T07, scénarios de la section 7 réussis)
- Porte visée : aucune en propre ; quatrième module du secours, avant le service de dépannage
- Met en œuvre `docs/decisions/2026-11-29-secours-payant.md` (acceptée : le propriétaire paie ; le montant manquant est inscrit comme dette) et `docs/decisions/2026-11-29-deroulement-du-secours.md` (acceptée : soldes de départ, dette inscrite seulement)
- Complète `specs/noyau/credits-et-achats.md`, qui ne donnait de caisse qu'aux stations
- Suppose : `specs/noyau/conservation.md` (grand livre ; CO-I9, CO-I10)
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Donner une caisse aux personnages et aux organisations, et enregistrer une **facture** : le débiteur paie ce que sa caisse permet, le reste devient une **dette**.

Exemple : Alma a 1 000 crédits et reçoit une facture de 1 500 crédits. Ses 1 000 crédits passent au créancier, et elle lui doit 500 crédits.

Le composant ne décide rien : qui facture, combien et quand relève du service de dépannage.

Hors périmètre : service de dépannage, prix ; remboursement, échéance, plafond et conséquences d'une dette ; compensation entre dettes croisées ; achats à crédit ; salaires et recettes ; caisse du service des vaisseaux d'une organisation ; ce qu'un acteur sait des caisses et des dettes ; courbes, carte et client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| ce qui se compte est entier ; lois de conservation testées | `specs/noyau/conservation.md`, CO-I1, CO-I2, CO-I6 |
| une dette n'est pas un solde négatif ; son inscription ne crée aucun crédit | `specs/noyau/conservation.md`, CO-I6, CO-I9 |
| le différé de paiement est un fait du monde | `specs/noyau/conservation.md`, CO-I10 |
| aucune donnée du monde dans le code | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |

## 3. Comportement

### 3.1 Données

| Donnée | Contenu | Fichier |
| --- | --- | --- |
| caisse d'un personnage | personnage, unité, solde initial en millièmes de crédit, statut, source | `data/monde-reference/caisse_de_personnage.json` |
| caisse d'une organisation | organisation, mêmes champs | `data/monde-reference/caisse_d_organisation.json` |

La vue 13 du modèle de données reçoit deux associations, OUVRIR_CAISSE_DE_PERSONNAGE et OUVRIR_CAISSE_D_ORGANISATION, sur le modèle de OUVRIR_CAISSE : au plus une caisse par personnage et par organisation. Les tables, la définition SQL et les contrôles du chargeur en sont déduits.

Monde de référence : Alma (propriétaire de l'Aube) et la régie qui possède la Navette ouvrent leur caisse à 100 000 crédits, soit 100 000 000 millièmes (CHOIX FICTIF, `docs/decisions/2026-11-29-deroulement-du-secours.md`).

### 3.2 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers.

| Type | Champs | Effet |
| --- | --- | --- |
| `credit.owner_account.opened` | propriétaire, solde initial | ouvre la caisse d'un personnage ou d'une organisation et crée le solde, au motif `credit.initial` |
| `credit.bill.issued` | débiteur, créancier, montant (millièmes) | transfère au créancier le plus petit du montant et du solde du débiteur ; inscrit le reste comme dette |

Un monde qui définit les types de faits des caisses définit ceux-ci. Aucune règle n'émet ces faits. Le premier est admis dans l'état initial ; le second est injecté par une source, puis écrit par le service de dépannage.

Le montant d'une facture est un fait : il est calculé par qui facture, jamais par ce composant. La facture est elle-même l'accord de paiement différé de CO-I10.

Le débiteur et le créancier sont deux détenteurs de caisse différents, station, personnage ou organisation.

### 3.3 Dettes

Chaque facture qui n'est pas entièrement payée ajoute une dette : débiteur, créancier, montant restant, heure du fait. Les dettes ne se fusionnent pas, ne se compensent pas et ne changent plus. Le bénéficiaire d'un paiement futur est le créancier.

### 3.4 Requêtes

Aucune n'écrit de fait.

| Requête | Résultat |
| --- | --- |
| solde d'un détenteur | celui de `specs/noyau/credits-et-achats.md`, étendu aux personnages et organisations ; absent sans caisse |
| dettes d'un détenteur | les dettes dont il est débiteur, dans l'ordre de leur inscription : créancier, montant, heure |

### 3.5 Refus

Un fait refusé ne change ni l'état ni le FactLog.

| Code | Fait | Cas |
| --- | --- | --- |
| `credit_unit_undefined` | ouverture, facture | unité `credit` non définie |
| `credit_unknown_owner` | ouverture | entité qui n'est ni un personnage ni une organisation |
| `credit_account_exists` | ouverture | le propriétaire a déjà une caisse |
| `credit_bad_amount` | ouverture, facture | solde initial négatif ; montant inférieur à 1 |
| `unknown_reason` | ouverture | motif `credit.initial` absent du registre |
| `credit_unknown_account` | facture | débiteur ou créancier sans caisse |
| `credit_same_holder` | facture | débiteur et créancier identiques |
| `depassement` | ouverture, facture | somme des soldes ou des dettes hors de la capacité d'un entier |

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `no_repayment` | une dette n'est ni remboursée, ni plafonnée, ni sanctionnée | les rentrées des propriétaires, puis le remboursement |
| `no_deadline` | une dette n'a ni échéance ni statut ; le bénéficiaire est le créancier | les juridictions et les plaintes (CO-I10) |
| `instant_payment` | paiement à l'instant, quelle que soit la distance | les messages avec leurs délais |

La simplification `no_debt` de `specs/noyau/credits-et-achats.md` reste vraie pour les achats : un achat au-delà du solde est refusé. Seule une facture crée une dette.

## 5. Invariants

- **PD-I1** La somme des soldes en crédits égale la somme des soldes initiaux : ni une facture ni une dette ne crée ou ne détruit de crédit.
- **PD-I2** Aucun solde n'est négatif ; aucune dette n'est nulle ou négative.
- **PD-I3** Pour chaque facture, montant payé + dette ajoutée = montant facturé ; une dette n'est ajoutée que si le débiteur reste à zéro.
- **PD-I4** Mêmes faits, mêmes soldes et mêmes dettes, au rejeu complet comme depuis un instantané.
- **PD-I5** Un monde sans caisse de propriétaire ni facture garde les mêmes états et les empreintes de référence.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PD-T01 | 3.1 | Le monde de référence ouvre les caisses d'Alma et de la régie à 100 000 000 millièmes chacune. | acceptation |
| PD-T02 | PD-I1 à I3 | Sur des suites tirées au hasard de factures entre stations, personnages et organisations, les invariants tiennent après chaque fait. | propriété |
| PD-T03 | 3.5 | Chaque refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| PD-T04 | PD-I4 | Rejeu complet et rejeu depuis un instantané donnent les mêmes soldes et les mêmes dettes. | métamorphique |
| PD-T05 | 3.2 | Une règle qui émet un de ces faits est refusée. | négatif |
| PD-T06 | 3.1 | Le chargeur refuse une caisse de propriétaire sans statut, un solde négatif ou décimal, un propriétaire inconnu et deux caisses pour un propriétaire. | négatif |
| PD-T07 | PD-I5 | Les empreintes de référence existantes sont inchangées. | porte |

## 7. Scénarios d'acceptation

`crates/kernel/tests/features/factures_et_dettes.feature`.

| Id | Règle |
| --- | --- |
| PD-S1 | une facture que la caisse couvre passe du débiteur au créancier |
| PD-S2 | au-delà de la caisse, le débiteur paie ce qu'il a et doit le reste |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| propriétaire (d'un vaisseau ou d'une caisse) | `owner` |
| facture | `bill` |
| dette | `debt` |
| débiteur | `debtor` |
| créancier | `creditor` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION.
