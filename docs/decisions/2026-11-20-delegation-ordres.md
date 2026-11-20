# Décision : délégation et ordres aux PNJ

- **Date** : 2026-11-20
- **Statut** : acceptée
- **Concerne** : `docs/architecture.md` (exigences de calcul, cas d'usage) ; `docs/experience-joueur.md` (section 2)

## Contexte

Le système d'actions couvre ce que fait le joueur lui-même. Il ne couvre pas la délégation : confier une mission à un PNJ qui l'exécute seul, loin du joueur, avec ses propres limites. Or un capitaine passe l'essentiel de son temps à donner des ordres.

## Décision

### Nouvelle exigence non négociable — A11 : ordres et délégation

- Un ordre est un **plan structuré** : intention, étapes éventuellement conditionnelles, contraintes, moyens confiés, comptes rendus.
- Le PNJ exécute l'ordre avec **ses** croyances, **ses** compétences et **ses** intérêts, au moyen d'un planificateur (HTN ou GOAP, à choisir).
- Toute primitive d'action peut être exécutée par un autre acteur que le joueur, sur ordre.
- Les comptes rendus du PNJ sont des messages qui passent par les canaux d'information, avec délais ; ils peuvent être absents, incomplets ou faux.
- Les PNJ qui exécutent un ordre d'un joueur sont toujours simulés individuellement ; leur coût est pris en compte dans le budget de calcul (B2).

### Nouveau cas d'usage — C5 : mission confiée à l'équipage

Le joueur ordonne :

1. à un membre d'équipage de rester sur une planète pour recueillir des informations sur un coup à réaliser ;
2. à un autre de mener une série de tâches, puis, quand il aura réuni une somme donnée, d'acheter une amélioration du moteur chez un fournisseur.

Le cas doit couvrir au moins : l'échec de la mission ; une pièce non conforme (erreur, ordre ambigu ou fraude du vendeur) ; la capture du PNJ et son interrogatoire ; la fuite avec les crédits ; le compte rendu absent.

Primitives sollicitées : se déplacer, observer, transmettre, transférer une valeur, contracter, transformer, contraindre (subi). Mécanismes : vérité / croyances (A8), provenance (A9), ordres (A11).

## Conséquences

- Le système d'actions doit distinguer, dès sa conception, l'acteur qui exécute une action de celui qui l'a ordonnée.
- La matrice de couverture des cas d'usage gagne une colonne C5.
- L'interface doit permettre l'éditeur d'ordres structuré et le compte rendu de compréhension (`docs/experience-joueur.md`, sections 2.4 et 3.5).

## Références (à vérifier)

- Jensen et Meckling (1976), théorie de l'agence.
- Doctrine américaine ADP 6-0, *Mission Command* ; compte rendu de compréhension (*confirmation brief*).
- Orkin, GDC 2006, planification par objectifs (GOAP) dans *F.E.A.R.*
- Leeson, *The Invisible Hook* (2009), articles des pirates.
