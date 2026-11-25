# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md. Origine : specs/regles/droits-de-douane-et-contournement.md
# (validée par JF le 2026-11-25), motifs DD-M1 à DD-M3. Source : heckscher1922continental (a-verifier), Part II, chap. I et III.
# Unité du tarif : 100 kg. Taux en francs par 100 kg (sucre brun : 50 national et 75 étranger en 1802-1803 ; 80 et 100 en 1806).
# Chaque règle porte @wip jusqu'à son code ; JF ajoute la marque de validation après relecture.

Fonctionnalité: Droits de douane à l'importation et part contournée
  Un flux qui franchit la frontière d'une juridiction ayant décrété un tarif paie un droit sur sa part déclarée.
  Le tarif est un fait décrété du monde, jamais une valeur de la règle.

  @wip
  Règle: Le droit monte d'un tarif décrété à l'autre (DD-M1)

    Exemple: Le même flux de sucre brun national paie plus sous le tarif de 1806 que sous celui de 1802
      Étant donné une part contournée de 200 pour mille
      Et un flux national de 10 000 kg de sucre brun
      Quand le flux franchit la frontière sous le tarif de 1802 à 50 francs par 100 kg
      Et le même flux franchit la frontière sous le tarif de 1806 à 80 francs par 100 kg
      Alors le droit dû sous le tarif de 1802 est de 4 000 francs
      Et le droit dû sous le tarif de 1806 est de 6 400 francs

  @wip
  Règle: À tarif égal en vigueur, un flux étranger paie plus qu'un flux national (DD-M2)

    Exemple: Sucre brun sous le tarif de 1802
      Étant donné une part contournée de 200 pour mille
      Et un tarif de 1802 à 50 francs par 100 kg pour l'origine nationale et 75 francs pour l'origine étrangère
      Quand un flux national de 10 000 kg de sucre brun franchit la frontière
      Et un flux étranger de 10 000 kg de sucre brun franchit la frontière
      Alors le droit dû pour le flux national est de 4 000 francs
      Et le droit dû pour le flux étranger est de 6 000 francs

  @wip @simplification
  Règle: Une part du flux contourne le droit et la masse totale se conserve (DD-M3)
    # Simplification provisoire : la part contournée (200 pour mille) est une décision de conception,
    # remplaçable par une série sourcée de contrebande sans toucher à la règle.

    Exemple: Un flux de 10 000 kg
      Étant donné une part contournée de 200 pour mille
      Et un tarif à 50 francs par 100 kg pour l'origine nationale
      Quand un flux national de 10 000 kg de sucre brun franchit la frontière
      Alors la masse contournée est de 2 000 kg
      Et la masse déclarée est de 8 000 kg
      Et le droit dû est de 4 000 francs

    Exemple: L'arrondi ne perd aucune masse
      Étant donné une part contournée de 200 pour mille
      Et un tarif à 50 francs par 100 kg pour l'origine nationale
      Quand un flux national de 10 001 kg de sucre brun franchit la frontière
      Alors la masse contournée est de 2 000 kg
      Et la masse déclarée est de 8 001 kg
      Et la somme des masses déclarée et contournée est de 10 001 kg
      Et le droit dû est de 4 000 francs
