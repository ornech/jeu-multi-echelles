# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/credits-et-achats.md
# (validée par JF le 2026-11-28). Règles de paiement : docs/decisions/2026-11-28-achats-en-credits.md (DÉCISION DE
# CONCEPTION, provisoire). Scénarios validés par JF le 2026-11-28. Stations, stocks, prix, caisses et vaisseau des exemples : CHOIX FICTIF. Quantités en
# kilogrammes, montants en crédits (au millième), prix par kilogramme.
# La réception d'un achat chez l'acheteuse demande l'arrivée d'un vaisseau : elle sera ajoutée avec le vol.

Fonctionnalité: Achats entre stations en crédits
  Une station paie à une autre ce qu'elle lui prend, sans qu'un crédit ni un kilogramme se crée ou se perde.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité          | agrégation | exigée |
      | mass               | unit.kilogram  | somme      | oui    |
      | container_slots    | unit.container | somme      | non    |
      | container_capacity | unit.kilogram  | minimum    | non    |
    Et ces modèles d'équipement avec leurs valeurs
      | modèle | mass  | container_slots | container_capacity |
      | hull   | 15000 |                 |                    |
      | hold   | 3500  | 4               | 10000              |
    Et un vaisseau "Navette" amarré à "B1" avec ces modules
      | modèle | quantité |
      | hull   | 1        |
      | hold   | 1        |
    Et à "B1" un stock de sucre de 228000 affiché à 15 crédits
    Et à "Stickney" un stock de sucre de 5000 affiché à 20 crédits
    Et la caisse de "B1" ouverte avec 10000000 crédits
    Et un caisson "C1" vide dans la soute de "Navette"

  Règle: Un achat déplace la marchandise d'un côté et les crédits de l'autre, sans en créer (CA-S1)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: Stickney achète un caisson de sucre à B1
      Étant donné la caisse de "Stickney" ouverte avec 10000000 crédits
      Quand l'achat par "Stickney" de 10000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Alors le stock de sucre à "B1" est 218000
      Et le caisson "C1" contient 10000 de sucre
      Et le contenu du caisson "C1" appartient à "Stickney"
      Et la caisse de "Stickney" contient 9850000 crédits
      Et la caisse de "B1" contient 10150000 crédits
      Et le total des crédits est 20000000
      Et la quantité totale de sucre est 233000

    @simplification
    Exemple: Un prix au millième est payé exactement
      Étant donné à "P1" un stock de sucre de 5000 affiché à 15,3 crédits
      Et la caisse de "P1" ouverte avec 0 crédits
      Et la caisse de "Stickney" ouverte avec 200 crédits
      Et un vaisseau "Aube" amarré à "P1" avec ces modules
        | modèle | quantité |
        | hull   | 1        |
        | hold   | 1        |
      Et un caisson "A1" vide dans la soute de "Aube"
      Quand l'achat par "Stickney" de 7 de sucre à "P1" dans "A1" au prix de 15,3 crédits est enregistré
      Alors la caisse de "Stickney" contient 92,9 crédits
      Et la caisse de "P1" contient 107,1 crédits

  Règle: Une station n'achète que ce que sa caisse permet (CA-S2)
    # Validée par JF le 2026-11-28

    @simplification
    Plan du scénario: La quantité que la caisse permet de payer
      Étant donné la caisse de "Stickney" ouverte avec <caisse> crédits
      Quand la quantité de sucre que "Stickney" peut payer à "B1" est demandée
      Alors la quantité payable est <quantité>
      Et la demande n'enregistre aucun fait

      Exemples:
        | caisse | quantité |
        | 90000  | 6000     |
        | 100    | 6        |
        | 14     | 0        |

    @simplification
    Exemple: L'achat réduit à la caisse est accepté
      Étant donné la caisse de "Stickney" ouverte avec 90000 crédits
      Quand l'achat par "Stickney" de 6000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Alors le caisson "C1" contient 6000 de sucre
      Et la caisse de "Stickney" contient 0 crédits
      Et la caisse de "B1" contient 10090000 crédits

    @simplification
    Exemple: Un kilogramme de plus est refusé
      Étant donné la caisse de "Stickney" ouverte avec 90000 crédits
      Quand l'achat par "Stickney" de 6001 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Alors l'achat est refusé avec le motif "purchase_unaffordable"
      Et la caisse de "Stickney" contient 90000 crédits
      Et le stock de sucre à "B1" est 228000
      Et le caisson "C1" est vide

  Règle: Un achat impossible ne déplace rien (CA-S3)
    # Validée par JF le 2026-11-28

    Exemple: Un prix différent du prix affiché est refusé
      Étant donné la caisse de "Stickney" ouverte avec 10000000 crédits
      Quand l'achat par "Stickney" de 10000 de sucre à "B1" dans "C1" au prix de 14 crédits est enregistré
      Alors l'achat est refusé avec le motif "purchase_price_mismatch"
      Et la caisse de "Stickney" contient 10000000 crédits
      Et le stock de sucre à "B1" est 228000

    Exemple: Une station ne s'achète pas à elle-même
      Quand l'achat par "B1" de 10000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Alors l'achat est refusé avec le motif "purchase_same_station"
      Et la caisse de "B1" contient 10000000 crédits
      Et le stock de sucre à "B1" est 228000

    Exemple: Une acheteuse sans caisse est refusée
      Quand l'achat par "Stickney" de 10000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Alors l'achat est refusé avec le motif "credit_unknown_account"
      Et le stock de sucre à "B1" est 228000

    Exemple: Un vaisseau absent de la station vendeuse ne reçoit rien
      Étant donné la caisse de "Stickney" ouverte avec 10000000 crédits
      Quand l'achat par "B1" de 1000 de sucre à "Stickney" dans "C1" au prix de 20 crédits est enregistré
      Alors l'achat est refusé avec le motif "cargo_not_docked"
      Et la caisse de "B1" contient 10000000 crédits
      Et le stock de sucre à "Stickney" est 5000

  Règle: Un caisson ne se décharge que chez la propriétaire de son contenu (CA-S4)
    # Validée par JF le 2026-11-28

    @simplification
    Exemple: Un caisson acheté ne revient pas à la vendeuse
      Étant donné la caisse de "Stickney" ouverte avec 90000 crédits
      Et l'achat par "Stickney" de 6000 de sucre à "B1" dans "C1" au prix de 15 crédits est enregistré
      Quand le déchargement de 6000 de sucre de "C1" à "B1" est enregistré
      Alors le mouvement de cargaison est refusé avec le motif "cargo_not_owner"
      Et le stock de sucre à "B1" est 222000
      Et le contenu du caisson "C1" appartient à "Stickney"

    @simplification
    Exemple: Un caisson chargé sans achat reste à la station du chargement
      Étant donné le chargement de 1400 de sucre dans "C1" à "B1" est enregistré
      Et le contenu du caisson "C1" appartient à "B1"
      Quand le déchargement de 1400 de sucre de "C1" à "B1" est enregistré
      Alors le stock de sucre à "B1" est 228000
      Et la caisse de "B1" contient 10000000 crédits
