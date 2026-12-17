# language: fr
# Origine : specs/noyau/ports-compacts.md
Fonctionnalité: Accueil public du plan de port enregistré

  Scénario: Le hall déclaré prime sur le moyeu orbital
    Étant donné le port "Essai" possède ce plan enregistré
      """
      {"on_ground":false,"public_hall":0,"ring":{"hub":7},"modules":[{"id":0},{"id":7,"function":"moyeu"}]}
      """
    Alors l'accueil public du port "Essai" est le module 0
    Et après restauration l'accueil public du port "Essai" est le module 0

  Scénario: L'identifiant explicite du hall est conservé
    Étant donné le port "Essai" possède ce plan enregistré
      """
      {"on_ground":true,"public_hall":3,"modules":[{"id":0},{"id":3}]}
      """
    Alors l'accueil public du port "Essai" est le module 3

  Scénario: Un ancien plan orbital garde son accueil au moyeu
    Étant donné le port "Essai" possède ce plan enregistré
      """
      {"on_ground":false,"ring":{"hub":7},"modules":[{"id":0},{"id":7,"function":"moyeu"}]}
      """
    Alors l'accueil public du port "Essai" est le module 7

  Scénario: Un ancien plan au sol garde son accueil central
    Étant donné le port "Essai" possède ce plan enregistré
      """
      {"on_ground":true,"modules":[{"id":0}]}
      """
    Alors l'accueil public du port "Essai" est le module 0
