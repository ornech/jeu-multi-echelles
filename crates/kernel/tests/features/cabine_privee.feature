# language: fr
# Décision de conception : specs/noyau/cabine-privee-du-commandant.md ; réponses de JF du 2026-12-16.
Fonctionnalité: Cabine privée du commandant joueur
  Le commandant d'un vaisseau dispose d'une cabine privée. Il peut y ranger ses objets
  personnels sans les rendre disponibles à l'équipage.

  Règle: Aucun équipier PNJ ne peut entrer dans la cabine privée
    # Validée par JF le 2026-12-16

    Exemple: La routine d'un PNJ ne le place pas dans la cabine privée
      Étant donné un vaisseau dont la cabine privée est "cabin_2"
      Et un équipier PNJ dont l'activité conduit à une cabine
      Quand le monde calcule la pièce de sa routine
      Alors la pièce calculée n'est pas "cabin_2"

    Exemple: Un ordre de travail ne conduit pas un PNJ dans la cabine privée
      Étant donné le capitaine joueur à bord du vaisseau
      Et un équipier PNJ présent dans une autre pièce
      Quand le capitaine ordonne à l'équipier de travailler dans "cabin_2"
      Alors l'intention est rejetée avec le motif "presence.private_cabin"
      Et l'équipier PNJ reste dans son lieu courant

    Exemple: Le capitaine joueur peut rejoindre sa cabine privée
      Étant donné un personnage joueur qui commande le vaisseau
      Et la cabine privée de ce vaisseau est "cabin_2"
      Quand le personnage joueur demande à rejoindre "cabin_2"
      Alors sa présence dans "cabin_2" est acceptée

  Règle: Les objets sont portés ou rangés dans le placard privé
    # Validée par JF le 2026-12-16

    Exemple: Le capitaine range un objet qu'il porte
      Étant donné le capitaine joueur dans sa cabine privée
      Et un objet personnel qu'il porte
      Quand il demande de ranger cet objet dans son placard
      Alors l'objet est rangé dans le placard
      Et l'objet n'est plus disponible pour son usage

    Exemple: Le capitaine reprend un objet rangé
      Étant donné le capitaine joueur dans sa cabine privée
      Et un objet personnel dans son placard
      Quand il demande de reprendre cet objet
      Alors l'objet est dans son inventaire porté
      Et l'objet est disponible pour son usage

    Exemple: Le placard accepte huit objets
      Étant donné le capitaine joueur dans sa cabine privée
      Et huit objets personnels dans son placard
      Et un neuvième objet dans son inventaire porté
      Quand il demande de ranger le neuvième objet
      Alors l'intention est rejetée avec le motif "personal_storage.full"
      Et l'objet reste dans son inventaire porté

    Exemple: Le capitaine ne peut pas déposer l'objet d'un autre personnage
      Étant donné le capitaine joueur dans sa cabine privée
      Et un objet qui appartient à un autre personnage
      Quand le capitaine demande de ranger cet objet dans son placard
      Alors l'intention est rejetée avec le motif "personal_storage.not_owner"
      Et l'objet reste à son emplacement courant

  Règle: Les objets personnels du capitaine sont persistants
    # Validée par JF le 2026-12-16

    Exemple: Le contenu du placard et l'inventaire porté sont restaurés
      Étant donné le pistolet et l'uniforme civil dans l'inventaire porté du capitaine joueur
      Et l'uniforme civil rangé dans son placard après un dépôt accepté
      Quand le monde est restauré depuis un instantané puis rejoué
      Alors le pistolet est dans l'inventaire porté
      Et l'uniforme civil est dans le placard

  Règle: Le capitaine peut équiper un uniforme personnel porté
    Exemple: Le capitaine équipe puis déséquipe son uniforme
      Étant donné le capitaine joueur dans sa cabine privée
      Et un uniforme personnel équipable qu'il porte
      Quand il demande à équiper cet uniforme
      Alors l'uniforme personnel est équipé
      Quand il demande à déséquiper son uniforme
      Alors l'uniforme personnel est déséquipé et reste porté

  Règle: Le lit de la cabine ne change pas le sommeil automatique
    # Validée par JF le 2026-12-16

    Exemple: Utiliser le lit ne crée pas de demande de sommeil
      Étant donné le capitaine joueur dans sa cabine privée
      Quand il interagit avec le lit
      Alors aucune intention de sommeil n'est émise
      Et son rythme automatique de sommeil reste inchangé
