# Décision : vie de l'équipage à bord (routine, ordres, paroles)

- **Date** : 2026-12-05
- **Statut** : proposée
- **Modifie** : `2026-12-04-presence-a-bord.md` (PB1 : la pièce de départ ne vaut plus que pour un personnage contrôlé par un joueur ; les équipiers PNJ suivent leur routine dès l'état zéro)
- **Origine** : demande de JF du 2026-12-04 (« importer le comportement des équipiers du prototype » : quarts suivis automatiquement, travail dans leur zone, ordres du joueur, reprise de l'occupation, dialogues avec une étiquette plus élaborée, logique de déplacement à revoir) ; réponses de JF aux questions fermées du 2026-12-04 et du 2026-12-05
- **Concerne** : `2026-11-20-facteurs-humains.md` (quarts, heure de bord) ; `2026-11-20-delegation-ordres.md` (A11, ordres permanents) ; `2026-11-20-internationalisation.md` (A12)

## 1. Décision

| N° | Choix | Statut |
|---|---|---|
| VE1 | Chaque équipier PNJ suit une **routine** : une journée type répétée, calée sur l'heure de bord. La routine est un ordre permanent ; la pièce et l'activité qu'elle donne se **déduisent** des données et de l'heure, **sans fait**. Seuls les écarts (ordre, relève anticipée, retour à la routine) écrivent des faits. | DÉCISION DE CONCEPTION |
| VE2 | **Veille tournante** : tous les PNJ de l'équipage tiennent la passerelle à tour de rôle, le joueur non. Durée d'une veille : 24 h ÷ nombre de veilleurs, plafonnée à 7 h. | CHOIX FICTIF, provisoire |
| VE3 | Journée type après la veille : repas 30 min, travail 8 h dans la zone du métier, repas 30 min, temps libre au carré (le reste), sommeil 8 h. | CHOIX FICTIF, provisoire |
| VE4 | Lieu de travail selon le **métier**, par une table de données ; pièce absente du plan : la passerelle. Le technicien énergie et support de vie partage son travail entre l'énergie et le support de vie. | CHOIX FICTIF, provisoire |
| VE5 | Le commandant donne quatre ordres à un équipier de sa pièce : aller travailler à un poste (2 h), prendre la veille (jusqu'à la fin de la veille en cours), pause (30 min au carré), me suivre (jusqu'à libération). L'ordre fini, l'équipier rend compte et reprend sa routine là où elle en est. Un équipier endormi ne reçoit pas d'ordre. | DÉCISION DE CONCEPTION ; durées CHOIX FICTIF, provisoire |
| VE6 | **Étiquette civile structurée** : salutation au premier contact du jour, puis signe de tête ; prénom entre pairs ; compte rendu à la relève ; ordre répété avant exécution ; compte rendu à la fin ; on ne parle pas à qui dort ou mange. Un équipier ne dit « rien à signaler » que si rien de signalable n'est arrivé pendant sa veille. | DÉCISION DE CONCEPTION, provisoire |
| VE7 | Le monde décide de la pièce, de l'activité, des ordres et des paroles (clés de phrases, jamais de texte) ; le client anime le chemin dans la pièce, les gestes et les bulles. | DÉCISION DE CONCEPTION |
| VE8 | Relève : l'entrant arrive à l'heure ; un entrant en retard (hors routine) est attendu au plus **1 h**, et l'attente est un fait destiné à la règle du moral, qui en tiendra compte une fois codée (réponse de JF du 2026-12-05 : « avec une incidence sur la bonne humeur du PNJ qui a dû attendre »). | DÉCISION DE CONCEPTION ; durée CHOIX FICTIF, provisoire |

## 2. Pourquoi une routine déduite

Le monde de départ compte environ 25 000 équipiers individualisés (`2026-12-03-lieux-et-classes-du-depart.md`). Un fait par changement d'activité en produirait environ 250 000 par jour de jeu, soit par heure réelle avec k = 24. La routine étant une fonction de l'heure, de l'équipage et des données, le rejeu la retrouve sans rien stocker ; « qui veillait à tel instant » reste calculable, comme l'exige `2026-11-20-facteurs-humains.md` (section 3). Quand la fatigue ou les incidents feront dévier la routine, chaque déviation deviendra un fait.

## 3. Valeurs corrigeables

Toutes les durées, la table des métiers, la journée type et la liste des événements à signaler sont des données du catalogue, marquées `provisoire` avec leur `remplace_par`, pour être corrigées après les tests des bêta-testeurs sans toucher au code (consigne de JF, `2026-12-04-presence-a-bord.md`, section 2). Sources : aucune à ce stade (réponse de JF du 2026-12-04 : choix fictif provisoire) ; la référence `quartsmaritimes` reste à trouver.

## 4. Conséquences

- Quatre spécifications : `specs/noyau/routine-de-l-equipage.md`, `specs/noyau/ordres-a-l-equipage.md`, `specs/noyau/paroles-de-l-equipage.md`, `specs/noyau/marche-de-l-equipage.md` (client).
- `specs/noyau/presence-a-bord.md` est modifiée : un équipier PNJ n'est plus sur la passerelle à l'état zéro, mais dans la pièce de sa routine.
- Hors de cette décision : fatigue appliquée aux horaires, gradient d'autorité, refus d'obéir, PNJ hors des vaisseaux (stations, colonies), passagers.
