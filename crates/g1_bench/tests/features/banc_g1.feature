# language: fr
# Conventions (étiquettes, nommage, formulation, découpage) : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
# Source : specs/noyau/banc-g1.md (validée par JF le 2026-11-23). BG-T01 (aucun commit ne modifie à la fois le banc et le noyau
# ou le monde jouet, BG-I1) et BG-T02 (le noyau ne dépend pas du banc) sont des contrôles de dépôt, pas des scénarios : voir plan de code.
# BG-T13 (état du dépôt consigné par le rapport, BG-I6) est un test Rust : tests/version.rs.
# Aucune règle n'est validée, sauf la règle M12 (réponse de JF du 2026-11-24, voir son commentaire) : la marque « Validée par JF » est posée par JF seul.

Fonctionnalité: Banc d'essai G1
  Le banc mesure ce que le noyau et le monde jouet actuels peuvent porter. Il rapporte ; il ne conclut pas.

  Règle: Une mesure de durée ne vient que d'une exécution dont la conservation et le déterminisme sont vérifiés (BG-I4, M8, M9)

    Exemple: Une exécution saine est retenue
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier
      Alors le bilan de chaque unité est nul à chaque tick
      Et deux exécutions de même racine de hasard donnent des FactLog identiques octet par octet
      Et les durées de l'exécution sont retenues

    Exemple: Une exécution dont la conservation est faussée est exclue
      Étant donné le profil de charge "p1-petit"
      Et la conservation volontairement faussée
      Quand le banc exécute le palier
      Alors les durées de l'exécution sont exclues des mesures
      Et le rapport signale l'échec de conservation

    Exemple: Une exécution parallèle qui diffère de l'exécution séquentielle est exclue
      Étant donné le profil de charge "p1-petit"
      Et un résultat parallèle volontairement différent du résultat séquentiel
      Quand le banc exécute le palier
      Alors les durées de l'exécution sont exclues des mesures
      Et le rapport signale l'échec de déterminisme

  Règle: Le rejeu reproduit l'état de génération, en entier et depuis un instantané (M3, M4)

    Exemple: Le rejeu complet reproduit l'état
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier
      Alors l'empreinte d'état du rejeu complet égale celle de la génération
      Et le rapport donne la vitesse de vérification de la chaîne et celle d'application, séparées

    Exemple: Le rejeu depuis un instantané égale le rejeu complet
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier
      Alors l'empreinte d'état du rejeu depuis un instantané égale celle du rejeu complet
      Et le rapport donne la durée de charge de l'instantané et la vitesse d'application de la suite

    Exemple: Un instantané qui ne correspond pas au FactLog est refusé
      Étant donné le profil de charge "p1-petit"
      Et un instantané confronté au FactLog d'une autre région
      Quand le banc exécute le palier
      Alors le rejeu depuis l'instantané est refusé
      Et les durées de l'exécution sont exclues des mesures

  Règle: La vérification du préfixe d'un instantané est mesurée, par région et en parallèle (M11)
    # Ajout du 2026-11-23, à valider par JF : specs/noyau/banc-g1.md (M11, BG-T14a, BG-T14b).

    Exemple: La vérification du préfixe est rapportée en séquentiel et en parallèle
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier
      Alors le rapport donne le nombre de faits du préfixe vérifiés
      Et le rapport donne la durée de vérification du préfixe en séquentiel et pour chaque nombre de threads du profil
      Et le rapport donne le facteur d'accélération de la vérification du préfixe

    Exemple: Un préfixe confronté à un autre FactLog est refusé
      Étant donné le profil de charge "p1-petit"
      Et un instantané confronté au FactLog d'une autre région
      Quand le banc exécute le palier
      Alors la vérification du préfixe est refusée
      Et les durées de la vérification du préfixe sont exclues des mesures

  Règle: Le rapport contient tout ce qu'il faut pour rejouer la mesure (BG-I3, BG-I5)

    Exemple: Le rapport consigne profil, machine, version et dispersion
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier avec 5 répétitions
      Alors le rapport contient le profil, la machine, la version du dépôt et la racine de hasard
      Et chaque mesure de durée porte sa médiane, son minimum et son maximum
      Et une dispersion supérieure à 20 % entre minimum et maximum est signalée

    Exemple: Un profil modifié change le rapport
      Étant donné le profil de charge "p1-petit"
      Et le même profil avec une autre racine de hasard
      Quand le banc exécute le palier pour chacun des deux profils
      Alors les deux rapports diffèrent par leur profil

    Exemple: Le rapport ne prononce aucun verdict
      Étant donné le profil de charge "p1-petit"
      Quand le banc exécute le palier
      Alors le rapport compare chaque mesure à la cible de la feuille de route
      Et le rapport ne contient aucun verdict de franchissement de porte

    Exemple: Un profil invalide est refusé
      Étant donné un profil de charge sans racine de hasard
      Quand le banc exécute le palier
      Alors le banc refuse avec le motif "profil invalide"
      Et aucune mesure n'est produite

  Règle: Le rapport de charge compare le débit mesuré au débit du modèle de charge (M10)

    Exemple: Le débit nécessaire en temps réel est comparé au débit mesuré
      Étant donné le profil de charge "p2-cible"
      Quand le banc exécute le palier
      Alors le rapport donne le débit nécessaire en temps réel pour 100 000 entités, avec le facteur de perception
      Et le rapport donne le rapport entre le débit mesuré en parallèle et ce débit nécessaire

    Exemple: Chaque palier nomme son facteur limitant
      Étant donné les profils de charge "p1-petit", "p2-cible" et "p3-million"
      Quand le banc exécute les trois paliers
      Alors le rapport nomme, pour chaque palier, un facteur limitant parmi calcul, mémoire, stockage et monde jouet

    Exemple: La mémoire dépassée n'est pas un échec du noyau
      Étant donné le profil de charge "p3-million"
      Et une limite de mémoire inférieure au besoin du palier
      Quand le banc exécute le palier
      Alors le banc s'arrête proprement
      Et le rapport consigne le pic de mémoire et le palier atteint
      Et l'arrêt n'est pas compté comme un échec du noyau

  Règle: Le coût des pierres tombales est mesuré (EN-T28)

    Exemple: Le coût mémoire par entité détruite est rapporté
      Étant donné le profil de charge "p1-petit"
      Et des entités détruites au cours de l'exécution
      Quand le banc exécute le palier
      Alors le rapport donne le coût mémoire mesuré des pierres tombales par entité détruite

  # Source : specs/noyau/banc-g1-stockage.md (validée par JF le 2026-11-24) ; mesure M12, sous la marque PROVISIONAL(g1-storage).
  # Règle M12 validée par JF le 2026-11-24 (Q6), à partir de ce commit : ne plus la modifier sans son accord explicite. Le nombre de faits du profil est fixé par JF après l'essai court. Les scénarios n'ont pas de définition d'étapes : @wip.
  @wip
  Règle: L'écriture durable des faits dans PostgreSQL est mesurée, sans conclure (M12, BG-I5)

    Exemple: Chaque combinaison de la grille est mesurée plusieurs fois
      Étant donné le profil de stockage "stockage-p1"
      Et une base PostgreSQL jetable nommée "g1_bench" sur la boucle locale
      Quand le banc de stockage exécute la grille
      Alors la grille compte 72 combinaisons de forme, d'organisation, d'écriture, de validation et de régions parallèles
      Et chaque combinaison donne la médiane, le minimum et le maximum d'au moins 3 répétitions

    Exemple: Le rapport donne le débit, la durée d'un tick et la taille par million de faits
      Étant donné le profil de stockage "stockage-p1"
      Et une base PostgreSQL jetable nommée "g1_bench" sur la boucle locale
      Quand le banc de stockage exécute la grille
      Alors le rapport donne, par combinaison, les faits écrits par seconde
      Et le rapport donne la durée d'écriture d'un tick, en médiane et en maximum
      Et le rapport donne la taille de la table et celle de l'index par million de faits, avec le nombre réel de faits écrits

    Exemple: Les octets relus donnent la même empreinte pour chaque forme
      Étant donné des faits réels du banc écrits sous la forme "bytea" puis sous la forme "json"
      Quand le banc de stockage relit les faits
      Alors les octets relus sont identiques aux octets écrits pour chaque forme
      Et leur empreinte SHA-256 égale celle du fait

    Exemple: Le témoin jsonb hors grille est un écart attendu, pas un échec
      Étant donné des faits réels du banc écrits sous la forme "jsonb" hors de la grille
      Quand le banc de stockage relit les faits
      Alors le témoin est classé "écart attendu" et non en échec
      Et il ne compte ni parmi les 72 combinaisons, ni dans les médianes, ni comme échec de l'aller-retour

    Exemple: Un octet différent à la relecture est un échec
      Étant donné des faits écrits dont un octet est volontairement altéré avant la relecture
      Quand le banc de stockage relit les faits
      Alors la combinaison est signalée en échec avec son premier fait différent
      Et les durées de la combinaison sont exclues des mesures

    Exemple: Le rapport décrit la machine, l'image et le commit sans conclure
      Étant donné le profil de stockage "stockage-p1"
      Et une base PostgreSQL jetable nommée "g1_bench" sur la boucle locale
      Quand le banc de stockage exécute la grille
      Alors le rapport décrit la machine, l'image de la base, sa version et le commit
      Et le rapport ne contient ni conclusion ni recommandation, y compris sur le schéma

    Exemple: Une base hors de la boucle locale ou d'un autre nom est refusée
      Étant donné une adresse de base hors de la boucle locale
      Quand le banc de stockage démarre
      Alors le banc refuse de se connecter, avec son motif
      Et aucune mesure n'est faite

    Exemple: Une base qui n'est pas nommée "g1_bench" est refusée
      Étant donné une base PostgreSQL nommée "production" sur la boucle locale
      Quand le banc de stockage démarre
      Alors le banc refuse de se connecter, avec son motif
      Et aucune mesure n'est faite
