# Décision : les séries qu'une règle déclare et que le noyau tient

- **Date** : 2026-11-28
- **Statut** : acceptée, modifiée par `2026-11-28-passe-detruit.md` (une règle qui réclame un passé détruit est refusée : section 3, « règle ajoutée à un monde en cours », et section 8)
- **Complète** : `2026-11-27-faits-conserves-et-acces-du-joueur.md` (acceptée)
- **Touche** : `2026-11-25-forme-de-calcul-des-regles.md` (acceptée, K2) ; `2026-11-26-proprietaire-de-variable-regle-ou-fait.md` (acceptée, A2)
- **Origine** : idée de JF du 2026-11-28 (« une règle peut générer elle-même son archivage ») ; JF valide les quatre ajustements de la section 2, puis demande de régler les pièges, de rédiger la décision et de coder sans autre validation ; rédaction de Claude

## 1. Contexte

Les faits ordinaires sont supprimés après leur durée de garde (7 jours réels, soit 168 jours du monde avec un facteur de temps de 24). Une règle qui a besoin du passé, par exemple d'une tendance de prix sur un an du monde, ne peut pas le recalculer depuis les faits.

Exemple : « le prix moyen de l'eau à chaque station, par semaine, sur les 52 dernières semaines ».

## 2. Décision (validée par JF)

1. **Aucune lecture en base par une règle.** La série fait partie de l'état du noyau, couvert par l'instantané vérifié. Une base peut en recevoir une copie pour l'affichage ou l'analyse, à sens unique.
2. **Aucun seuil d'ancienneté.** La règle lit toujours sa série, quel que soit l'âge de la donnée. Aucun fait n'est rejoué.
3. **La règle déclare, le noyau tient.** Deux déclarations de même définition donnent une seule série.
4. **Des totaux entiers** (montants et quantités). La moyenne se calcule à la lecture, par la règle.

## 3. Pièges : parades retenues (choix de Claude, à la demande de JF)

| Piège | Parade |
| --- | --- |
| règle ajoutée à un monde en cours, ou monde neuf : aucun passé | la règle déclare obligatoirement son comportement tant que la série est incomplète : **attendre** (elle ne s'applique pas) ou **partiel** (elle s'applique dès une période complète et lit le nombre de périodes couvertes) ; aucune valeur par défaut |
| période en cours, encore incomplète | une règle ne lit que des périodes terminées |
| règle modifiée | la définition d'une série (type de fait et sa version, clés, valeur, poids, période) est son identité : la changer ouvre une série vide ; changer seulement la fenêtre garde les données ; une version de règle enregistrée avant son entrée en vigueur remplit sa série d'avance |
| réglages de conservation de l'administrateur | une série n'est pas un fait : aucun réglage de conservation ne la vise ni ne la tronque |
| décision d'acteur : la série du moteur est exacte et immédiate | les règles de décision d'acteur et d'information ne peuvent pas déclarer de série, tant que le modèle de ce qu'un acteur peut savoir n'existe pas |

Limite de la dernière parade : elle interdit la lecture directe. Elle n'empêche pas une règle dynamique d'écrire une valeur de série dans un fait qu'une règle de décision lirait. Cela se règle avec le modèle des connaissances ; d'ici là, point à contrôler (`docs/feuille-de-route.md`, « Points à contrôler »).

Écarté à ce stade : un historique initial fourni en données. Aucune règle n'en a besoin et aucune valeur n'existe. À décider avec la première règle qui ne peut ni attendre ni se contenter d'un passé partiel.

## 4. Proposition de Claude, à confirmer : les résumés hebdomadaires

La décision sur la conservation prévoit des résumés par semaine gardés 52 semaines, au contenu ouvert. Proposition : les tenir par ce même mécanisme. Les séries lues par une règle sont obligatoires ; celles qui ne servent qu'au joueur restent réglables. Rien n'est codé pour les résumés.

## 5. Ce que cela change aux décisions acceptées

| Décision | Avant | Après |
| --- | --- | --- |
| forme de calcul, K2 | l'expression porte sur des propriétés lues et des paramètres | elle porte aussi sur les valeurs des séries que la règle déclare ; la période et la fenêtre sont des paramètres (A3 inchangée) ; aucune opération nouvelle |
| propriétaire d'une variable, A2 | chaque variable du monde a un propriétaire | les noms d'une série sont locaux à la règle qui la déclare, comme un paramètre : ce ne sont pas des variables du monde |
| faits conservés, §2.1 | les calculs utilisent l'état courant | inchangé : une série est de l'état courant |

Les statuts des deux premières sont mis à jour à l'acceptation. Le code a été fait avant celle-ci, à la demande de JF.

## 6. Conséquences

| Avantage | Coût ou piège |
| --- | --- |
| une règle dispose d'un passé long après la suppression des faits | une grandeur non déclarée à temps est perdue : les faits supprimés ne reviennent pas |
| taille bornée par les clés et la fenêtre, sans lien avec l'âge du monde | une fenêtre longue sur beaucoup de clés alourdit l'instantané |
| une seule valeur pour une même grandeur | une série qu'aucune version en vigueur ne lit plus reste alimentée |

## 7. Questions ouvertes

- Historique initial en données (section 3).
- Retrait d'une série que plus aucune version de règle ne lira.
- Contenu des résumés hebdomadaires (section 4).
- Copie en base pour l'affichage : à spécifier avec son premier lecteur.
- Accès d'un acteur à une série, avec les délais du réseau.

## 8. Réponses de JF du 2026-11-28 (après le compte rendu du code)

| Point | Réponse |
| --- | --- |
| limite sur les acteurs (section 3) | à noter comme tâche à contrôler |
| grandeur non déclarée à temps (sections 3 et 6) | refusé en l'état : un mécanisme doit la conserver, et le moteur doit signaler un fait détruit avant que sa donnée soit stockée ; à traiter par une décision séparée |
| reste, dont les parades de la section 3, la proposition de la section 4 et les changements de la section 5 | validé : JF accepte la décision |
