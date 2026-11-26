# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md. Origine : specs/noyau/chargeur-de-regles.md (validée par JF le 2026-11-26),
# section 7 (scénarios 1 à 13). Décisions : 2026-11-25-forme-de-calcul-des-regles.md (K1 à K4), 2026-11-26-syntaxe-forme-de-calcul.md (F1 à F4).
# « Le fichier de règle de référence » est la règle du droit de douane en réduit (étapes evaded, declared, duty ; paramètres per_mille = 1000,
# evasion_share = 200, tariff_unit = 100 ; propriétés lues mass, rate, product, origin, tariff_table ; déclencheur goods.flow.arrived ;
# étape écrite duty ; une émission, duty.assessed, avec les champs declared_mass et duty) ; il est défini dans les étapes.
# JF ajoute la marque de validation après relecture.

Fonctionnalité: Chargeur de règles
  Le chargeur lit un fichier de règle et en vérifie la forme ; le noyau évalue la règle chargée.
  Un fichier ne produit une règle que s'il passe tous les contrôles ; il n'y a pas de chargement partiel.

  Règle: Un fichier conforme est chargé et évalué, les quotients arrondis vers le bas

    Exemple: La part contournée d'un flux de 10 000 kg
      Étant donné le fichier de règle de référence
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 50
      Alors le fichier est chargé
      Et l'étape « evaded » vaut 2000
      Et l'étape « declared » vaut 8000

    Exemple: Le quotient d'un flux de 1 004 kg est arrondi vers le bas
      Étant donné le fichier de règle de référence
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 1004 et rate = 50
      Alors l'étape « evaded » vaut 200
      Et l'étape « declared » vaut 804

    Exemple: Le quotient d'une valeur négative est arrondi vers moins l'infini
      Étant donné le fichier de règle de référence
      Quand le chargeur lit ce fichier et évalue la règle avec mass = -1 et rate = 50
      Alors l'étape « evaded » vaut -1

  Règle: Un nombre ne s'écrit jamais dans une expression

    Exemple: Un littéral numérique est refusé
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « floor_div(mass * 200, per_mille) »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « litteral_numerique »

    Exemple: Un flottant en valeur de paramètre est refusé
      Étant donné le fichier de règle de référence
      Et le paramètre « evasion_share » de ce fichier vaut le flottant 0.2
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « flottant »

  Règle: Une expression ne lit que des noms déclarés plus haut

    Exemple: Un nom non déclaré est refusé
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « floor_div(mass * unknown_share, per_mille) »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « nom_non_declare »

    Exemple: Une étape qui lit une étape postérieure est refusée
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « floor_div(declared * evasion_share, per_mille) »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « nom_non_declare »

  Règle: Seules les opérations admises sont acceptées

    Exemple: Une opération hors liste est refusée
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « min(mass, evasion_share) »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « operation_inconnue »

  Règle: Un paramètre provisoire nomme le phénomène qui le remplacera

    Exemple: Un paramètre provisoire sans remplacement est refusé
      Étant donné le fichier de règle de référence
      Et le paramètre « evasion_share » de ce fichier est provisoire sans remplacement
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « provisoire_sans_remplacement »

    Exemple: Un paramètre provisoire avec son remplacement est accepté
      Étant donné le fichier de règle de référence
      Et le paramètre « evasion_share » de ce fichier est provisoire, remplacé par « série de contrebande »
      Quand le chargeur lit ce fichier
      Alors le fichier est chargé

  Règle: Une erreur d'évaluation nomme l'étape et ne produit aucune valeur de repli

    Exemple: Une division par zéro
      Étant donné le fichier de règle de référence
      Et le paramètre « tariff_unit » de ce fichier vaut 0
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 50
      Alors l'évaluation échoue à l'étape « duty » avec la cause « division_par_zero »

    Exemple: Une clé absente d'une table
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « lookup(tariff_table, product, origin) »
      Et la table « tariff_table » associe (1, 2) à 50
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000, product = 1, origin = 3 et rate = 50
      Alors l'évaluation échoue à l'étape « evaded » avec la cause « cle_absente »

    Exemple: Une clé présente d'une table
      Étant donné le fichier de règle de référence
      Et l'étape « evaded » de ce fichier s'écrit « lookup(tariff_table, product, origin) »
      Et la table « tariff_table » associe (1, 2) à 50
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000, product = 1, origin = 2 et rate = 50
      Alors l'étape « evaded » vaut 50

  Règle: L'évaluation rend les faits que la règle déclare produire

    Exemple: Les champs du fait rendu portent les valeurs des étapes
      Étant donné le fichier de règle de référence
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 50
      Alors le seul fait rendu est « duty.assessed »
      Et le champ « declared_mass » du fait « duty.assessed » vaut 8000
      Et le champ « duty » du fait « duty.assessed » vaut 4000

    Exemple: Une condition à 1 rend le fait « quand »
      Étant donné le fichier de règle de référence
      Et ce fichier produit « licence.granted » quand « rate » et « licence.denied » sauf quand « rate »
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 1
      Alors le seul fait rendu est « licence.granted »

    Exemple: Une condition à 0 rend le fait « sauf quand »
      Étant donné le fichier de règle de référence
      Et ce fichier produit « licence.granted » quand « rate » et « licence.denied » sauf quand « rate »
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 0
      Alors le seul fait rendu est « licence.denied »

    Exemple: Une condition qui vaut 2 est une erreur
      Étant donné le fichier de règle de référence
      Et ce fichier produit « licence.granted » quand « rate » et « licence.denied » sauf quand « rate »
      Quand le chargeur lit ce fichier et évalue la règle avec mass = 10000 et rate = 2
      Alors l'évaluation échoue à l'émission « licence.granted » avec la cause « condition_non_booleenne »

  Règle: Les sorties d'une règle sont cohérentes avec ses étapes et ses lectures

    Exemple: Une émission qui cite un nom inconnu est refusée
      Étant donné le fichier de règle de référence
      Et le champ « duty » de l'émission de ce fichier cite « unknown »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « sortie_inconnue »

    Exemple: Un déclencheur que la règle ne déclare pas lire est refusé
      Étant donné le fichier de règle de référence
      Et le déclencheur de ce fichier est « tariff.decreed@1 »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « declencheur_non_lu »

    Exemple: Un nom écrit qu'aucune émission ne cite est refusé
      Étant donné le fichier de règle de référence
      Et ce fichier déclare écrire « evaded »
      Quand le chargeur lit ce fichier
      Alors le fichier est refusé avec le motif « ecriture_sans_fait »
