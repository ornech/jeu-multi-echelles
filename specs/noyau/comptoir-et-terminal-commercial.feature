# Validée par JF le 2026-12-10 ; à déplacer dans crates/kernel/tests/features/ avec le code.
# Origine : specs/noyau/comptoir-et-terminal-commercial.md
# language: fr

@validated
Fonctionnalité: Comptoir et terminal commercial

  Règle: Les offres ne se consultent et ne s'acceptent qu'au comptoir

    Scénario: Offres visibles depuis le comptoir
      Étant donné un personnage présent dans le comptoir d'une station qui publie une offre
      Quand il ouvre le terminal commercial
      Alors la vue contient l'offre, son comptoir destinataire, sa rémunération et sa caution

    Scénario: Aucune offre depuis le vaisseau
      Étant donné un personnage à bord de son vaisseau, à quai
      Quand il demande la vue des offres
      Alors la vue des offres est vide

    Scénario: Acceptation refusée hors comptoir
      Étant donné un personnage à bord de son vaisseau, à quai
      Quand il soumet un panier contenant une offre ouverte
      Alors l'intention est refusée avec le motif "delivery_not_at_counter"
      Et aucun contrat n'est créé

    Scénario: Un contrat nomme son comptoir destinataire
      Étant donné un personnage présent dans le comptoir d'une station qui publie une offre
      Quand il valide un panier contenant cette offre
      Alors le contrat créé porte le comptoir destinataire de l'offre

  Règle: Les prix distants sont des relevés datés du personnage

    Scénario: Relevé à l'ouverture du terminal
      Étant donné un personnage présent dans un comptoir
      Quand il ouvre le terminal commercial
      Alors un relevé de prix est enregistré pour chaque bien de la station au tick courant

    Scénario: Prix distant daté
      Étant donné un personnage qui a ouvert le terminal d'une première station au tick 100
      Et qui a ouvert le terminal d'une seconde station au tick 500
      Quand la vue du terminal de la seconde station est produite
      Alors le prix de la première station est présenté avec le tick 100

    Scénario: Station jamais relevée
      Étant donné un personnage qui n'a jamais ouvert le terminal d'une station distante
      Quand la vue du terminal est produite
      Alors cette station n'apparaît pas dans les prix distants

  Règle: Le panier est validé en un lot, tout ou rien

    Scénario: Panier valide
      Étant donné un panier de deux offres ouvertes compatibles avec la capacité du vaisseau
      Quand le personnage valide le panier
      Alors deux contrats indépendants sont créés
      Et le reste de chaque offre est diminué de la quantité acceptée

    Scénario: Offre devenue indisponible
      Étant donné un panier de deux offres dont la première est prise par un autre transporteur avant la validation
      Quand le personnage valide le panier
      Alors aucun contrat n'est créé
      Et la réponse est un panier révisé qui signale la première offre comme indisponible
      Et la seconde offre reste inchangée

    Scénario: Quantité réduite
      Étant donné un panier dont une ligne dépasse le reste de son offre au moment de la validation
      Quand le personnage valide le panier
      Alors aucun contrat n'est créé
      Et le panier révisé propose le reste disponible pour cette ligne

    Scénario: Capacité cargo dépassée
      Étant donné un vaisseau dont la capacité cargo est déjà engagée par un contrat accepté
      Quand le personnage valide un panier qui dépasse la capacité restante
      Alors aucun contrat n'est créé
      Et le panier révisé signale l'incompatibilité de capacité

    Scénario: Validation reproductible
      Étant donné deux mondes identiques et le même panier
      Quand le panier est validé dans chacun
      Alors les contrats et les faits produits sont identiques
