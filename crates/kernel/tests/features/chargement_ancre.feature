# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/chargement-ancre.md
# (validée par JF le 2026-11-23), invariants CA-I1 à CA-I7. Complète specs/noyau/journal-et-instantanes.md (JI-I2, JI-I9).
#
# Vocabulaire : « préfixe » = faits antérieurs au point de contrôle ; « suite » = faits postérieurs ;
# « tête attendue » = empreinte de chaîne fournie par l'appelant, conservée hors du journal.
# Chaque règle porte @wip jusqu'à son code ; JF ajoute la marque de validation après relecture.
#
# Hors périmètre : canonicalisation directe (spécification séparée), arbre de Merkle (reporté),
# vérification par segments (B2, différée), conservation de la tête attendue (persistance, Q1),
# déclenchement de la vérification du préfixe (serveur, Q2).
# Le test de propriété sur N racines de hasard (CA-T01, CA-T09, CA-T11) reste un test Rust ; les exemples ci-dessous
# en fixent un cas lisible.

Fonctionnalité: Chargement d'un instantané ancré au point de contrôle
  Charger un instantané authentifie l'état par le point de contrôle et la suite, sans relire le préfixe.
  La vérification du préfixe est une opération distincte.

  Règle: Le chargement lit la suite seulement ; son coût ne dépend pas du préfixe (CA-I1)

    Exemple: Deux journaux de préfixes différents, même suite, même nombre de faits lus
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et un journal de faits de région avec 5 000 faits avant le point de contrôle et les mêmes 10 faits après
      Quand l'instantané de chacun est chargé avec sa tête attendue
      Alors le nombre de faits lus est le même pour les deux journaux
      Et ce nombre ne dépasse pas la suite augmentée du point de contrôle

    Exemple: Le chargement échoue sans lire le préfixe quand la suite est fausse
      Étant donné un journal de faits de région avec 5 000 faits avant le point de contrôle et 10 faits après
      Et un fait de la suite dont un octet est altéré
      Quand l'instantané est chargé avec la tête attendue du journal d'origine
      Alors le chargement est refusé
      Et aucun fait du préfixe n'a été lu

  Règle: Pour un journal intègre, l'état chargé égale celui du rejeu complet (CA-I4)

    Exemple: Journal intègre
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Quand l'instantané est chargé avec la tête attendue, puis la suite est appliquée
      Alors l'empreinte d'état obtenue égale celle du rejeu complet du journal

    Exemple: Instantané sur le dernier fait du journal
      Étant donné un journal de faits de région dont le dernier fait est le point de contrôle
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement réussit
      Et la suite est vide
      Et l'empreinte d'état obtenue égale celle du rejeu complet du journal

    Exemple: Le point de contrôle suit l'en-tête
      Étant donné un journal de faits de région dont le point de contrôle est le premier fait après l'en-tête
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement réussit
      Et l'empreinte d'état obtenue égale celle du rejeu complet du journal

  Règle: La suite est vérifiée du point de contrôle à la tête attendue (CA-I2)

    Exemple: Un fait altéré dans la suite est refusé en désignant ce fait
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et le quatrième fait de la suite dont un octet est altéré
      Quand l'instantané est chargé avec la tête attendue du journal d'origine
      Alors le chargement est refusé
      Et le refus désigne le quatrième fait de la suite

    Exemple: Une tête attendue différente est refusée
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Quand l'instantané est chargé avec une tête attendue qui n'est pas celle du journal
      Alors le chargement est refusé

    Exemple: Une suite tronquée est refusée
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et le dernier fait de la suite retiré
      Quand l'instantané est chargé avec la tête attendue du journal d'origine
      Alors le chargement est refusé

    Exemple: Le même journal altéré donne toujours le même refus
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et le quatrième fait de la suite dont un octet est altéré
      Quand l'instantané est chargé deux fois avec la tête attendue du journal d'origine
      Alors les deux refus sont identiques et désignent le même fait

  Règle: L'état chargé est authentifié par le point de contrôle (CA-I3)

    Exemple: Un octet de l'état de l'instantané est altéré
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et un instantané dont un octet de l'état est altéré
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement est refusé

    Exemple: Un instantané confronté au journal d'une autre région
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et un instantané pris sur une autre région
      Quand l'instantané est chargé avec la tête attendue du journal
      Alors le chargement est refusé

    Exemple: Un instantané dont le point de contrôle désigne un fait ordinaire
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et un instantané dont l'identifiant de point de contrôle désigne un fait qui n'est pas un point de contrôle
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement est refusé

    Exemple: Un instantané dont le temps du monde diffère de celui du point de contrôle
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et un instantané dont le temps du monde diffère de celui du point de contrôle
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement est refusé

  Règle: Le préfixe est engagé, non vérifié, au chargement ; sa vérification est distincte (CA-I5, CA-I6)

    Exemple: Le résultat du chargement dit que le préfixe n'est pas vérifié
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement réussit
      Et le résultat indique que le préfixe n'est pas vérifié
      Et ce résultat ne se confond pas avec celui d'une vérification complète

    Exemple: Un fait altéré du préfixe n'est pas vu au chargement mais l'est à la vérification du préfixe
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Et le dixième fait du préfixe dont un octet est altéré
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement réussit
      Et l'état chargé est identique à celui du journal d'origine
      Et la vérification du préfixe est refusée en désignant le dixième fait du préfixe

    Exemple: Chargement et vérification du préfixe réussis valent la vérification complète
      Étant donné un journal de faits de région avec 50 faits avant le point de contrôle et 10 faits après
      Quand l'instantané est chargé avec la tête attendue, puis le préfixe est vérifié
      Alors les deux opérations réussissent
      Et la vérification complète de la chaîne du journal réussit aussi

  Règle: Le point de contrôle est retrouvé sans balayer le journal (CA-I7)

    Exemple: Point de contrôle au premier tick, à un tick intermédiaire et au dernier
      Étant donné un journal de faits de région de plusieurs ticks, avec un point de contrôle à chaque tick
      Quand l'instantané du premier, d'un tick intermédiaire et du dernier tick est chargé avec la tête attendue
      Alors chacun des trois chargements réussit
      Et le point de contrôle utilisé est celui désigné par l'instantané

    Exemple: Un instantané dont le point de contrôle n'existe pas dans le journal
      Étant donné un journal de faits de région de plusieurs ticks, avec un point de contrôle à chaque tick
      Et un instantané qui désigne un point de contrôle absent du journal
      Quand l'instantané est chargé avec la tête attendue
      Alors le chargement est refusé
