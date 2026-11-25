# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9.
# Dérogation limitée du 2026-11-23 : règles non validées, exécutées sans @wip pour les règles 1 à 3 pendant la mise en place.
#
# Statut des valeurs (catalogue data/catalogue/, un statut et une source par valeur) :
#  - Rendement de la foreuse : PROJECTION (Mueller et al. 2016, ≥ 2,7 t par jour).
#  - Temps moyen entre pannes de base, 56,47 h : SOURCE À VÉRIFIER (Sekgetho 2025).
#  - Facteur de fiabilité, 40 (multiplie le temps entre pannes, soit 2 258,8 h) : FICTION DOCUMENTÉE PROVISOIRE.
#  - Durée de réparation, 2 h : FICTION DOCUMENTÉE PROVISOIRE ; terrestre 10 à 45 h (Rahimdel et Ghodrati 2024).
#  - Disponibilité et temps de réparation, référence : Ramdass et Phuluwa.
#  - Classe spectrale S : Bus-DeMeo (DeMeo et al. 2009), SOURCE À VÉRIFIER.
#  - Réserve de l'astéroïde : DÉCISION DE CONCEPTION (réserve finie, entière).
#  - Une réparation = un lot de pièces ; source provisoire de 100 lots : DÉCISION DE CONCEPTION.
#  - Capacité du stock 60 jours : DÉCISION DE CONCEPTION, à recaler sur la capacité des vraquiers.
#  - Écart toléré entre versions détaillée et atomique, 5 % : DÉCISION DE CONCEPTION.
#  - Motifs de validation des exemples : CHOIX FICTIF.

@phenomene-mine @calibration
Fonctionnalité: Production d'une mine de minerai brut sur un astéroïde de classe S
  Une foreuse extrait du minerai brut d'un astéroïde réel de classe S et le dépose dans un stock sur place.
  Elle tombe en panne, se répare avec des pièces, et s'arrête quand le stock est plein.

  Contexte:
    Étant donné un astéroïde réel de classe S
    Et une mine équipée d'une foreuse dont le modèle vient du catalogue
    Et un stock sur place de capacité maximale de 60 jours de production

  Règle: Le stock augmente selon le rendement du modèle de foreuse (Mueller 2016, PROJECTION)

    Exemple: La foreuse produit pendant 10 heures
      Quand la foreuse fonctionne pendant 10 heures
      Alors le stock est égal à 10 fois le rendement horaire du modèle de foreuse
      Et la réserve de l'astéroïde a diminué du même poids

    Exemple: Une durée négative est refusée
      Quand la foreuse fonctionne pendant -1 heures
      Alors la requête de simulation est refusée avec le motif "durée négative"

  Règle: Stock plein, la foreuse s'arrête et n'ajoute rien (DÉCISION DE CONCEPTION)

    Exemple: Stock plein, aucune production
      Étant donné un stock plein
      Quand la foreuse devrait produire pendant 10 heures
      Alors aucune production n'est ajoutée
      Et la foreuse est à l'arrêt pour stock plein

    Exemple: Le stock ne dépasse jamais sa capacité
      Quand la foreuse fonctionne pendant 100 jours
      Alors le stock est égal à sa capacité maximale
      Et la foreuse est à l'arrêt pour stock plein

  @simplification
  Règle: Une panne se répare avec des pièces de la source provisoire (FICTION DOCUMENTÉE PROVISOIRE, Rahimdel 2024)
    # Remplacée plus tard par le réapprovisionnement par cargo.

    Exemple: Réparation avec des pièces
      Étant donné une foreuse en panne
      Et des pièces fournies par la source provisoire
      Quand 2 heures du monde se sont écoulées
      Alors la foreuse fonctionne à nouveau
      Et les pièces consommées sont retirées de la source

    Exemple: Sans pièce, pas de réparation
      Étant donné une foreuse en panne
      Et une source provisoire sans pièce
      Quand 2 heures du monde se sont écoulées
      Alors la foreuse reste en panne : sans pièce, pas de réparation

  @wip @sans-precedent
  Règle: La version atomique concorde avec la version détaillée à 5 % près (DÉCISION DE CONCEPTION)

    Exemple: Un an de production
      Étant donné une même racine de hasard pour les deux versions
      Quand on simule un an du monde en version détaillée
      Et on simule un an du monde en version atomique
      Alors l'écart de production est inférieur ou égal à 5 %
