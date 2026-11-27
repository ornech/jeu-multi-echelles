# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/regles/licences-et-derogations.md
# (validée par JF le 2026-11-26), motif LI-M1. JF ajoute la marque de validation après relecture.

Fonctionnalité: Décision d'une autorité sur une demande de licence
  Une autorité décide d'accorder ou de refuser une licence selon son statut, la classe du demandeur et la classe de produit.

  Règle: Après l'annulation de la mesure générale, la politique se maintient par les licences (LI-M1)
    # Validée par JF le 2026-11-27
    # Le titre énonce le motif ; les exemples ne montrent que la consultation du statut. Une interdiction
    # n'a d'effet qu'appliquée par une force (docs/feuille-de-route.md, sujets planifiés).

    @simplification
    Exemple: Le statut refuse la licence pour un produit visé
      Étant donné une autorité dont le statut refuse les licences pour le sucre d'origine étrangère
      Quand un demandeur national demande une licence pour du sucre d'origine étrangère
      Alors la licence est refusée

    Exemple: Le même statut accorde la licence pour un produit non visé
      Étant donné une autorité dont le statut refuse les licences pour le sucre d'origine étrangère
      Quand un demandeur national demande une licence pour du coton d'origine étrangère
      Alors la licence est accordée
