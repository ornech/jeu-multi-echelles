# Composant du noyau : création sans amarrage

- Statut : abandonnée le 2026-12-03 (`docs/decisions/2026-12-03-attente-et-docks.md`, accord de JF) ; scénarios, fait v2, schéma et code retirés. Conservée pour l'historique ; ne fait plus foi.
- Date : 2026-12-02
- Porte visée : G3
- Origine : `docs/decisions/2026-12-02-creation-de-vaisseaux-sans-amarrage.md` (acceptée)

## 1. Objet

Permettre à la genèse la création d'un vaisseau sans quai ni trajectoire initiale, avec une localisation approximative provisoire. Le lieu intérieur que le vaisseau constitue reste distinct de cette localisation extérieure. Ce composant ne définit ni la répartition des flottes ni la position détaillée des vaisseaux.

## 2. Création et rejeu

Les comportements validés figuraient dans `creation_sans_amarrage.feature`, retiré le 2026-12-03. Le repère extérieur représente une localisation approximative et non une position précise. Il est obligatoire dans le fait de création sans amarrage.

Pour préserver le rejeu, le fait `vessel.registration.completed` version 1 et son schéma restent inchangés. La version 2 proposée reprendrait ses champs et ajouterait `approximate_place`, identifiant du repère extérieur : elle porterait **soit** `moored_at`, **soit** `approximate_place`, jamais les deux ni aucun des deux. Ainsi, elle permettrait aussi d'immatriculer avec équipage un vaisseau initialement à quai. Les contrôles de la version 1 restent applicables aux champs conservés ; le repère approximatif doit être un lieu existant, différent du lieu intérieur. Le noyau conserve la distinction entre les deux versions lors de leur lecture : un fait v1 ne devient jamais une création sans quai. Le fait enregistré n'est pas réécrit.

La décision `2026-12-02-commandement-equipage-embarquement.md` impose aussi un équipage unique par vaisseau ; la vue 1 impose au moins un membre. Pour satisfaire ces liens dès la création, la v2 porterait l'identifiant d'un nouvel équipage et les identifiants de ses membres déjà créés, non vides et distincts. Le même fait créerait le vaisseau, l'équipage et leur lien, et affecterait les membres ; un membre inconnu ou déjà affecté à un autre équipage, ou un identifiant d'équipage déjà utilisé, serait refusé. Les membres restent des données de départ : aucun effectif ni nom n'est imposé par le noyau.

La création d'un **nouveau monde** n'exige aucune migration v1 : ses données produisent directement des faits v2 complets. Cette séparation ne dispense pas de fournir les identifiants et membres de chaque équipage.

Les faits v1 ne portent pas l'équipage. Leur rejeu doit reproduire l'état ancien sans ajouter de membres ni modifier les faits ; c'est la garantie JI-T08 de `specs/noyau/journal-et-instantanes.md`. La mise en service d'un monde ancien dont l'équipage manque est un sujet distinct : une correction ultérieure ne rend pas rétroactivement complet le fait initial au regard de MCD-26. La transition, les données nécessaires et le cas d'un rejeu depuis instantané après suppression de faits restent à préciser et à valider avant toute mise en œuvre ; aucun équipage ne peut être inventé à partir du fait v1.

Pour le monde de départ, le chargeur vérifie l'unicité de chaque immatriculation parmi les vaisseaux initiaux et son utilisation comme nom initial, conformément à la décision acceptée. Une identité dupliquée ou un nom initial différent entraîne le refus du chargement ; aucune règle générale sur les noms ultérieurs n'en découle.

La localisation approximative est une simplification provisoire, remplacée par une position détaillée : ses données de départ déclarent `provisoire` et le phénomène de remplacement. Les valeurs d'identité et de localisation initiales sont des **CHOIX FICTIFS**, sans source. Le noyau ne fixe pas de valeur du monde ; le format général de stockage des catalogues et données du monde n'est pas décidé ici. La résolution ne supprime pas le fait de création historique.

## 3. Localisation et opérations

Les choix de cette section ont été validés par délégation de JF le 2026-12-02 : repère existant sans quai ; refus des opérations exigeant une position précise ou un amarrage avant résolution ; résolution explicite par le moteur, sans simulation initiale ni quai déduit.

La consultation du repère et celle de l'intérieur restent possibles selon leurs règles habituelles. La consultation d'une position précise, la programmation d'un départ et l'amarrage ne doivent pas réussir à partir du seul repère. Une requête refusée ne modifie ni l'état ni le FactLog ; un fait invalide n'est pas enregistré et ne modifie pas l'état. Le rejet d'une intention pour une règle du jeu reste un fait `action.failed`, conformément à `docs/decisions/2026-11-20-faits-systeme-et-securite.md`.

### Résolution proposée

Le moteur enregistre un fait de résolution distinct, à partir de données détaillées explicitement fournies, jamais calculées à partir du repère seul. Proposition de charge utile : identifiant du vaisseau, corps central connu servant de repère, coordonnées `x` et `y` en mètres et composantes de vitesse en millimètres par seconde. Ce sont des entiers signés ; l'instant de référence est le temps du monde de l'enveloppe du fait. Le plan et le corps central sont ceux de `specs/noyau/positions-orbitales.md`. Le nom du fait et ses motifs sont à inscrire au glossaire avant le code.

Le moteur refuse un vaisseau inconnu, une localisation qui n'est plus approximative, un corps central inconnu ou des données absentes ou hors plage ; aucun fait de résolution n'est alors enregistré. La résolution remplace le repère courant par une localisation détaillée connue à l'instant du fait, sans créer d'amarrage ni de trajectoire. Elle ne préjuge pas de la cohérence géographique avec le repère approximatif : aucun seuil de distance n'a été défini.

Une position instantanée ne suffit pas à calculer les positions aux instants suivants : aucune immobilité ni trajectoire n'est supposée. Les mouvements, la navigation et l'amarrage depuis cette localisation détaillée ne sont pas définis par ce composant ; ils restent soumis à leurs propres conditions et spécifications. La résolution n'exige pas de quai.

## 4. Modèle et vérification

La vue 2a et MCD-8 distinguent le repère approximatif courant des liens d'amarrage et de vol. Une localisation détaillée sans quai ni trajectoire n'est pas un amarrage ni un vol ; sa représentation et ses opérations ultérieures restent à compléter avec leur premier module.

Les tests techniques vérifieront les deux versions et leur rejeu, l'autorisation de l'émetteur, l'instantané, la conservation des données et le refus sans noyau partiellement chargé. Les valeurs numériques des exemples sont des données de test fictives. Aucun code n'est autorisé avant validation de la spécification, des scénarios et du plan de code.
