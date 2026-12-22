# Composant du noyau : crédits et achats entre stations

- Statut : validée par JF le 2026-11-28
- Amendement du 2026-12-03, à la demande de JF : la convention de crédit (unité des comptes, motif d'ouverture) passe dans les données (§3.1, 3.3, 3.6, CA-I7, CA-T12)
- Amendement du 2026-12-22, grille du commerce validée par JF : renflouement hebdomadaire des caisses de station (§3, CA-I1, CA-T13)
- Date : 2026-11-28
- Porte visée : aucune en propre ; ajoutée au transport par `docs/decisions/2026-11-28-achats-en-credits.md` (acceptée)
- Complète `specs/noyau/cargaison.md` ; modifie le périmètre de `specs/noyau/marche-de-station.md` (« ni achat, ni monnaie »)
- Suppose : `specs/noyau/conservation.md` (grand livre) et `specs/noyau/marche-de-station.md` (prix affiché)
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION ; sourçage écarté par JF le 2026-11-28

## 1. Objet

Donner à chaque station une caisse en crédits, et permettre à une station d'acheter à une autre le contenu d'un caisson : la marchandise et le paiement passent ensemble, sans qu'aucun crédit se crée ni se perde.

Le composant ne décide rien : qui achète, quoi et quand relève du service de ravitaillement.

Hors périmètre : service de ravitaillement, seconde station dans le monde de référence, vol, recettes des stations, salaires, achats des habitants, rémunération du porteur, dettes, provenance par affaire, caisses de personnages ou d'organisations, ce qu'un acteur sait des caisses, courbes, client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| ce qui se compte est entier ; lois de conservation testées | `specs/noyau/conservation.md`, CO-I1, CO-I2, CO-I6 |
| unité indivisible du crédit : 1/1000 ; trois décimales à l'affichage | `specs/noyau/conservation.md`, section 1 et Q2 |
| caisses, paiements, prix, propriété, caisse insuffisante | `docs/decisions/2026-11-28-achats-en-credits.md` |
| aucune donnée du monde dans le code | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| aucune chaîne affichable dans le noyau (A12) | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Comportement

### 3.1 Données

| Donnée | Contenu | Fichier |
| --- | --- | --- |
| unité | identifiant `credit`, désignation, décimales affichées (3), statut, source | `data/catalogue/unite.json` |
| motif comptable | `credit.initial`, sens : création | `data/catalogue/motif_comptable.json` |
| convention de crédit | identifiants lus par le composant : unité des comptes (`credit`), motif d'ouverture (`credit.initial`) ; DÉCISION DE CONCEPTION | `data/catalogue/convention_de_credit.json` |
| caisse | lieu, unité, solde initial en millièmes de crédit, statut, source | `data/monde-reference/caisse.json` |

Ces données entrent dans le modèle de données par une vue 13, « crédits » : entités UNITÉ et CONVENTION_DE_CRÉDIT ; association OUVRIR_CAISSE entre un lieu et une unité, portant le solde initial, le statut et la source, avec au plus une caisse par lieu (unicité du lieu) ; sa table s'appelle « caisse ». Les tables, la définition SQL et les contrôles du chargeur en sont déduits comme pour les autres vues.

Monde de référence : la caisse de B1 s'ouvre avec 10 000 000 crédits, soit 10 000 000 000 millièmes (CHOIX FICTIF). La colonie des Serres d'Utopia, qui remplace le Comptoir de Stickney, ouvre la sienne avec le même montant (`specs/noyau/colonie-et-navette.md`).

### 3.2 Soldes

Les soldes sont tenus par le grand livre de `specs/noyau/conservation.md`, un solde par lieu pour l'unité `credit`, dans l'état de la région. L'ouverture d'une caisse est une création au motif `credit.initial` ; un achat est un transfert.

Une station peut déclarer un **niveau de renflouement**. À chaque échéance de son marché, si son solde est inférieur à ce niveau, une création de monnaie l'y ramène ; s'il est supérieur, rien n'est repris. Une station sans niveau n'est jamais renflouée. Provisoire (section 4) : ce renflouement tient lieu des revenus de la population et des impôts, que le monde ne calcule pas encore.

### 3.3 Faits

Genre `world`, émetteur : moteur du monde, version 1.

| Type | Champs | Effet |
| --- | --- | --- |
| `ledger.unit.defined` (définition) | unité, désignation, décimales, motif de création | déclare une unité |
| `credit.convention.defined` (définition) | unité des comptes, motif d'ouverture, motif de création | nomme ce que lit le composant ; après les unités et les motifs |
| `credit.account.opened` | station, solde initial | ouvre la caisse et crée le solde |
| `cargo.container.purchased` | caisson, station vendeuse, station acheteuse, bien, quantité, prix unitaire | remplit le caisson depuis le stock vendeur ; transfère le montant ; le contenu appartient à l'acheteuse |
| `credit.refill.declared` | station, niveau | fixe le niveau de renflouement, une seule fois |
| `credit.account.refilled` | station, montant | crée le montant manquant, à l'échéance du marché ; produit par le noyau |

Les faits de caisse et d'achat ont la forme commune : champs entiers à plat. Le montant n'est pas un champ : il vaut **quantité × prix unitaire**, exact, sans arrondi (le prix affiché est en millièmes de crédit par unité du bien).

Le prix unitaire doit être le prix affiché de la ligne vendeuse au moment du fait. Une échéance postérieure change le prix affiché sans changer le montant payé.

À ce stade, ces faits sont injectés par l'état initial, un scénario ou un test. Leur producteur en jeu est spécifié avec le service de ravitaillement.

### 3.4 Propriété d'un contenu

Un contenu de caisson porte une station propriétaire :

| Fait | Propriétaire |
| --- | --- |
| `cargo.container.loaded` (sans achat, inchangé) | la station du chargement |
| `cargo.container.purchased` | la station acheteuse |
| `cargo.container.unloaded` | le contenu disparaît dans le stock de la propriétaire |

Le déchargement n'est accepté que chez la propriétaire. La condition d'amarrage du vaisseau reste celle de la cargaison.

### 3.5 Requêtes

Aucune n'écrit de fait.

| Requête | Résultat |
| --- | --- |
| solde d'une station | entier, en millièmes de crédit |
| quantité payable (acheteuse, vendeuse, bien) | solde de l'acheteuse divisé par le prix affiché chez la vendeuse, arrondi vers le bas ; sans limite si le prix est nul |

L'achat réduit choisi par JF se fait ainsi : celui qui achète prend le plus petit de la quantité voulue et de la quantité payable. Un achat qui dépasse le solde est refusé, jamais réduit en silence.

### 3.6 Contrôles

Un fait refusé ne change ni l'état ni le FactLog.

| Code de refus | Fait | Cas |
| --- | --- | --- |
| `ledger_unit_exists` | unité | unité déjà définie |
| `ledger_bad_unit` | unité | décimales hors de 0 à 18 |
| `credit_convention_exists`, `credit_unit_undefined`, `unknown_reason` | convention | seconde convention ; unité non définie ; motif d'ouverture absent ou de mauvais sens |
| `credit_unit_undefined` | ouverture | convention de crédit non définie |
| `credit_unknown_station` | ouverture | lieu non créé |
| `credit_account_exists` | ouverture | la station a déjà une caisse |
| `credit_bad_amount` | ouverture, niveau | solde initial ou niveau négatif |
| `credit_unknown_account` | achat, niveau | acheteuse, vendeuse ou station du niveau sans caisse |
| `credit_refill_exists` | niveau | la station a déjà un niveau |
| `purchase_same_station` | achat | acheteuse et vendeuse identiques |
| `market_unknown_line` | achat | l'une des deux n'a pas de ligne pour ce bien |
| `purchase_price_mismatch` | achat | prix unitaire différent du prix affiché chez la vendeuse |
| `purchase_unaffordable` | achat | montant supérieur au solde de l'acheteuse |
| `cargo_not_owner` | déchargement | la station n'est pas la propriétaire du contenu |
| `depassement` | ouverture, achat | solde ou montant hors de la capacité d'un entier |

Un achat subit en plus les refus d'un chargement chez la vendeuse (`specs/noyau/cargaison.md`, section 3.5) : caisson inconnu ou occupé, vaisseau non amarré, quantité hors capacité, unité différente, stock insuffisant. Une ouverture à solde nul est admise.

Le composant ne protège ni la réserve voulue de la vendeuse ni la caisse de l'acheteuse au-delà du solde : ce sont des règles de conduite du service de ravitaillement.

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `instant_payment` | prix distant connu et paiement fait à l'instant, quelle que soit la distance | les messages avec leurs délais et le modèle des connaissances |
| `no_station_income` | les habitants consomment sans payer ; une station n'encaisse que ses ventes | salaires et achats des habitants |
| `station_refill` | la caisse d'une station est ramenée chaque semaine à un niveau fixe par création de monnaie | salaires, achats des habitants et taxes |
| `no_debt` | aucun achat à crédit | les obligations (`specs/noyau/conservation.md`, CO-I9) |
| `no_provenance` | solde non ventilé par affaire | la provenance (CO-I3 à CO-I5), avant la porte G3 |
| `free_carrier` | le transport n'est pas payé | la rémunération du porteur |

Elles sont déclarées ici et par l'étiquette `@simplification` des scénarios. La simplification « un caisson et son contenu n'ont pas de propriétaire » de la cargaison est remplacée par la section 3.4 ; seules les stations sont propriétaires.

## 5. Invariants

- **CA-I1** La somme des soldes en crédits égale la somme des soldes initiaux augmentée des renflouements.
- **CA-I2** Aucun solde n'est négatif.
- **CA-I3** Un achat accepté déplace à la fois la marchandise et le montant ; un achat refusé ne déplace rien.
- **CA-I4** Tout contenu de caisson a une station propriétaire et ne rejoint que son stock.
- **CA-I5** Mêmes faits, mêmes soldes et mêmes propriétaires, au rejeu complet comme depuis un instantané.
- **CA-I6** Un monde sans caisse ni caisson garde les empreintes de référence figées.
- **CA-I7** Aucun montant, aucune station et aucun bien n'est nommé dans le code du noyau.

Aucun identifiant du catalogue n'est nommé non plus : l'unité des comptes et le motif d'ouverture viennent de la convention de crédit, comme ceux du vol (`specs/noyau/vol-et-carburant.md`, FL-I7). Seuls les motifs du marché restent une convention entre les données et le code.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CA-T01 | 3.1, 3.2 | Le monde de référence ouvre les caisses de B1 et de la colonie à 10 000 000 000 millièmes chacune, au motif `credit.initial`. | acceptation |
| CA-T02 | 3.3 | Un achat retire la quantité du stock vendeur, la met dans le caisson et transfère quantité × prix. | acceptation |
| CA-T03 | CA-I1, CA-I2 | Sur des suites tirées au hasard d'achats, de déchargements et d'échéances, la somme des soldes est constante et aucun solde n'est négatif après chaque fait. | propriété |
| CA-T04 | CG-I1 | Sur les mêmes suites, le bilan de chaque bien est nul. | propriété |
| CA-T05 | 3.5 | Pour des soldes et des prix tirés au hasard, un achat de la quantité payable est accepté et un achat d'une unité de plus est refusé. | propriété |
| CA-T06 | CA-I4, 3.4 | Un contenu n'est reçu que par sa propriétaire, qu'il vienne d'un achat ou d'un chargement. | acceptation |
| CA-T07 | CA-I3, 3.6 | Pour chaque code de la section 3.6, le fait est refusé avec ce code, et l'état et le FactLog sont inchangés. | négatif |
| CA-T08 | 3.3 | Après un achat, une échéance change le prix affiché sans changer les soldes. | acceptation |
| CA-T09 | CA-I5 | Rejeu complet et rejeu depuis un instantané donnent les mêmes soldes, les mêmes propriétaires et le même fait suivant. | métamorphique |
| CA-T10 | CA-I6 | Les empreintes de référence existantes sont inchangées. | porte |
| CA-T11 | 3.1 | Le chargeur refuse une caisse sans statut, un solde négatif ou décimal, un lieu inconnu et deux caisses pour un lieu. | négatif |
| CA-T12 | CA-I7 | La garde des identifiants de catalogue ne trouve dans le noyau, hors les motifs du marché, aucun identifiant de donnée, pas même ceux des conventions de crédit et de population. | négatif |
| CA-T13 | CA-I1 | À l'échéance de son marché, une caisse sous son niveau y est ramenée ; une caisse au-dessus, ou sans niveau, ne change pas. Second niveau et niveau négatif sont refusés. | exemple |

## 7. Scénarios d'acceptation

À écrire en Gherkin après validation de cette spécification.

| Id | Règle |
| --- | --- |
| CA-S1 | un achat déplace la marchandise d'un côté et les crédits de l'autre, sans en créer |
| CA-S2 | une station n'achète que ce que sa caisse permet |
| CA-S3 | un achat impossible est refusé : prix différent, même station, caisse absente, vaisseau non amarré chez la vendeuse |
| CA-S4 | un caisson ne se décharge que chez la propriétaire de son contenu |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| caisse | `CreditAccount` (déjà au glossaire : « compte de crédits ») |
| achat | `Purchase` |
| propriétaire d'un contenu | `owner` |
| quantité payable | `affordable quantity` |

## 9. Sources

Aucune : règles de conception sans source, composant technique.
