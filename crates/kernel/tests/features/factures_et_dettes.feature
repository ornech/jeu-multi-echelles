# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/comptes-des-proprietaires.md
# et docs/decisions/2026-11-29-secours-payant.md (DÉCISION DE CONCEPTION). Montants des exemples : CHOIX FICTIF, en
# crédits (au millième). Scénarios validés par Claude sur délégation de JF du 2026-11-29 ; la marque de validation de JF
# reste à poser.

Fonctionnalité: Factures et dettes
  Le débiteur paie ce que sa caisse permet et doit le reste, sans qu'un crédit se crée ou se perde.

  Contexte:
    Étant donné à "B1" un stock de sucre de 1000 affiché à 15 crédits
    Et "Alma" se trouve à "B1"
    Et l'organisation "Atelier"
    Et la caisse du propriétaire "Alma" ouverte avec 1000 crédits
    Et la caisse du propriétaire "Atelier" ouverte avec 0 crédits

  Règle: Une facture que la caisse couvre passe du débiteur au créancier (PD-S1)
    # Validée par JF le 2026-11-29

    @simplification
    Exemple: Alma paie une facture
      Quand la facture de 400 crédits adressée par "Atelier" à "Alma" est enregistrée
      Alors la caisse de "Alma" contient 600 crédits
      Et la caisse de "Atelier" contient 400 crédits
      Et "Alma" n'a aucune dette
      Et le total des crédits est 1000

    @simplification
    Exemple: Une facture égale à la caisse la vide sans dette
      Quand la facture de 1000 crédits adressée par "Atelier" à "Alma" est enregistrée
      Alors la caisse de "Alma" contient 0 crédits
      Et "Alma" n'a aucune dette

    @simplification
    Exemple: Qui n'a pas de caisse n'est pas facturé
      Quand la facture de 10 crédits adressée par "Alma" à "B1" est enregistrée
      Alors la facture est refusée avec le motif "credit_unknown_account"

  Règle: Au-delà de la caisse, le débiteur paie ce qu'il a et doit le reste (PD-S2)
    # Validée par JF le 2026-11-29

    @simplification
    Exemple: Le montant manquant est inscrit comme dette
      Quand la facture de 1500 crédits adressée par "Atelier" à "Alma" est enregistrée
      Alors la caisse de "Alma" contient 0 crédits
      Et la caisse de "Atelier" contient 1000 crédits
      Et le total des crédits est 1000
      Et les dettes de "Alma" sont
        | créancier | montant |
        | Atelier   | 500     |

    @simplification
    Exemple: Avec une caisse vide, chaque facture ajoute une dette
      Étant donné la facture de 1500 crédits adressée par "Atelier" à "Alma" enregistrée
      Quand la facture de 200,5 crédits adressée par "Atelier" à "Alma" est enregistrée
      Alors la caisse de "Atelier" contient 1000 crédits
      Et les dettes de "Alma" sont
        | créancier | montant |
        | Atelier   | 500     |
        | Atelier   | 200,5   |

    @simplification
    Exemple: Une dette reste quand la caisse se remplit à nouveau
      Étant donné la facture de 1500 crédits adressée par "Atelier" à "Alma" enregistrée
      Quand la facture de 300 crédits adressée par "Alma" à "Atelier" est enregistrée
      Alors la caisse de "Alma" contient 300 crédits
      Et la caisse de "Atelier" contient 700 crédits
      Et "Atelier" n'a aucune dette
      Et les dettes de "Alma" sont
        | créancier | montant |
        | Atelier   | 500     |
