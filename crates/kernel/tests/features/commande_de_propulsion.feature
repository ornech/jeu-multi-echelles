# language: fr
# Source : specs/noyau/commande-de-propulsion.md, validée par JF le 2026-12-07.
# Les valeurs de consigne et les résultats de poussée sont des données de test.
# Les scénarios restent @wip jusqu'à l'implémentation du système de propulsion.

Fonctionnalité: Commande du système de propulsion
  Une intention demande une consigne générale à un moteur ou à un groupe ;
  la poussée effective résulte ensuite de la simulation du système.

  Règle: Une consigne vise un moteur ou un groupe déclaré
    # Validée par JF le 2026-12-07
    Exemple: Une consigne est adressée à un moteur
      Étant donné le vaisseau "Aube" possède le moteur "tribord"
      Et le moteur "tribord" accepte une consigne de 30 pour cent
      Quand le personnage demande 30 pour cent de propulsion à "tribord"
      Alors la consigne demandée de "tribord" est 30 pour cent
      Et la poussée effective de "tribord" est produite par la simulation

    Exemple: Une consigne est adressée à un groupe de moteurs
      Étant donné le vaisseau "Aube" possède les moteurs "tribord" et "babord"
      Et le groupe "principaux" contient "tribord" et "babord"
      Et le groupe "principaux" accepte une consigne de 30 pour cent
      Quand le personnage demande 30 pour cent de propulsion au groupe "principaux"
      Alors la consigne demandée du groupe "principaux" est 30 pour cent
      Et chaque moteur du groupe tente de suivre cette consigne
      Et la poussée effective du groupe est produite par la simulation

    Exemple: Une cible absente est refusée
      Étant donné le vaisseau "Aube" ne possède pas le moteur "inconnu"
      Quand le personnage demande 30 pour cent de propulsion à "inconnu"
      Alors l'intention est rejetée avec le motif "propulsion_target_unknown"

  Règle: La poussée effective peut différer de la consigne
    # Validée par JF le 2026-12-07
    Exemple: La montée en puissance est progressive
      Étant donné le vaisseau "Aube" possède le moteur "tribord"
      Et le moteur "tribord" accepte une consigne de 30 pour cent
      Et la montée en puissance du moteur "tribord" est progressive
      Quand le personnage demande 30 pour cent de propulsion à "tribord"
      Et le monde avance jusqu'au tick 1
      Alors la consigne effective de "tribord" est inférieure ou égale à 30 pour cent
      Et la projection indique la poussée effective de "tribord"

    Exemple: Une limite empêche d'atteindre la consigne
      Étant donné le vaisseau "Aube" possède le moteur "tribord"
      Et le moteur "tribord" est limité à 20 pour cent
      Et le moteur "tribord" accepte une consigne de 30 pour cent
      Quand le personnage demande 30 pour cent de propulsion à "tribord"
      Et le monde avance jusqu'au tick 1
      Alors la consigne demandée de "tribord" est 30 pour cent
      Et la poussée effective de "tribord" est au plus 20 pour cent
