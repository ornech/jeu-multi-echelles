# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md. Origine : specs/noyau/chargeur-de-regles.md (validée par JF le 2026-11-26),
# section 7 (scénarios 1 à 9). Décisions : 2026-11-25-forme-de-calcul-des-regles.md (K1 à K4), 2026-11-26-syntaxe-forme-de-calcul.md (F1 à F4).
# « Le fichier de règle de référence » est la règle du droit de douane en réduit (étapes evaded, declared, duty ; paramètres per_mille = 1000,
# evasion_share = 200, tariff_unit = 100 ; propriétés lues mass, rate, product, origin, tariff_table) ; il est défini dans les étapes.
# JF ajoute la marque de validation après relecture.

Fonctionnalité: Chargeur de règles
  Le chargeur lit un fichier de règle, en vérifie la forme et fournit l'évaluateur de ses expressions.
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
