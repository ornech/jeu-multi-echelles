# Décision : statuts, propriété et conséquences des organisations

- **Date** : 2026-11-25
- **Statut** : proposée
- **Origine** : choix de JF, 2026-11-25 (série de questions fermées)
- **Modifie** : `2026-11-23-statuts-organisations.md` (voir `2026-11-25-type-de-commandement.md`), `2026-11-25-point-de-depart-capitaine.md` (voir `2026-11-25-depart-membre-organisation.md`), `2026-11-23-mecanisme-graines.md` (voir `2026-11-25-graines-plan-et-executants.md`)
- **Gel** : les deux décisions de 2026-11-23 sont gelées jusqu'à G1. Cette décision les rouvre à la demande expresse de JF (2026-11-25). JF consigne la dérogation dans `docs/feuille-de-route.md` s'il la confirme.
- **Raison du changement** : la portée « territoire » des statuts (contrôle d'un lieu, règlement édicté, applicable à des lieux) ne dit pas qui possède un lieu ni quelles règles s'y appliquent quand les lieux sont imbriqués. Le principe « le joueur peut tout faire, tout a une conséquence » demande que la violation d'une règle ait un effet dans le monde, jamais un blocage.

## Décision

### 1. Conditions de départ (B1)

Chaque organisation fournit, en données, une fiche de conditions de départ, choisie avant l'entrée en partie :

- type de vaisseau ;
- mode de détention : propriété, location, prêt, ou affectation (le capitaine est responsable du vaisseau sans en être propriétaire ; cas d'un modèle militaire) ;
- nombre de PNJ à bord ;
- type de revenu ;
- statuts de l'organisation connus du robot au départ.

### 2. Statuts applicables dans un lieu (B2)

- Un bien (lieu, vaisseau) appartient à un personnage ou à une organisation, jamais aux deux. Si une organisation le possède, elle est la propriétaire : son chef exerce les droits selon les statuts, et un changement de chef ne transfère pas le bien.
- Dans un lieu s'appliquent les statuts de l'organisation du propriétaire : celle-ci si c'est une organisation ; celle à laquelle il est affilié si c'est un personnage.
- Lieux imbriqués (CONTENIR_LIEU) : en cas de conflit, la règle du niveau supérieur l'emporte. Exemple : la boutique d'un PNJ affilié à X, dans une station de Y, suit les statuts de X ; ceux de Y priment en cas de conflit.
- Un vaisseau amarré est un lieu distinct, non contenu dans la station. Un conflit entre ses statuts et ceux de la station a des conséquences, sans arbitrage par le moteur. Exemple : un vaisseau reconnu pirate, en situation illégale à quai.
- Les statuts applicables ne sont stockés nulle part : ils se déduisent du propriétaire, de l'affiliation et de l'imbrication.
- Le lieu constitué par un vaisseau n'a pas de lien de possession propre : son propriétaire est celui du vaisseau (déduction).

### 3. Alerte du robot (B3)

- Le robot alerte son maître dès qu'il a connaissance d'un conflit entre une action et des statuts, si possible avant la validation de l'ordre.
- L'alerte n'a aucun effet dans le monde. Elle est distincte de la détection par l'organisation ou le groupe lésé, seule source de conséquences (« seulement sur ce qu'elle a détecté », `2026-11-23-statuts-organisations.md`).
- Au départ, le robot a une copie des statuts des organisations connues. Elle n'est mise à jour que par synchronisation à une interface reliée : elle peut donc être périmée, et le robot le signale.
- **Proposition de Claude, non validée par JF** : l'alerte est conservée dans la mémoire du robot (non effaçable, saisissable), pas dans le Logbook.

### 4. Règle de statuts (B4)

Une règle de statuts est une ligne d'un tableau, en données :

| Champ | Contenu |
| --- | --- |
| Assujettis | membres ou occupants d'un lieu possédé |
| Déclencheur | liste fermée, étendue juste à temps |
| Obligation ou interdit | avec paramètres |
| Lésé | groupe qui subit le manquement et peut le détecter |
| Sanction statutaire | échelon du barème, si le manquement est détecté |
| Graine | modèle planté chez le lésé, si le manquement est détecté |
| Source, statut | catégories de statut existantes |

- Le joueur peut tout faire : un manquement produit une conséquence, jamais un blocage.
- Sanction et graine sont des intentions des exécutants, composées de primitives. Le moteur n'applique aucun effet.
- Déclencheurs proposés, à valider par JF : valeur entrée, échéance, ressource vitale sous son seuil, fonction vacante, acte perçu.

### 5. Spectre social (B5)

- **Attitude d'une organisation envers une autre** : asymétrique ; échelle ordonnée : alliance, amitié, neutralité, méfiance, rivalité, hostilité, conflit ouvert (libellés à valider par JF). Elle n'évolue que par des faits, avec un régime temporel ; le conflit ouvert relève du régime d'amplification. Les règles de décision des PNJ la lisent (A13) ; ce n'est jamais un coefficient du moteur.
- **Conformité d'un individu dans sa propre organisation** : ses manquements détectés. Elle sert à la récidive et aux promotions.

### 6. Questions ouvertes (B6)

- **Q1.** Lieux sans statut : propriétaire non affilié, lieu sans propriétaire. Bloque la fiche du port libre de la horde.
- **Q2.** Limite du « niveau supérieur » : pour une station sur Phobos, remonte-t-on plus haut ?
- **Q3.** Liste fermée des déclencheurs et des actions.
- **Q4.** Libellés de l'échelle d'attitude.

## Conséquences

- MCD : vue 1 sans RÉGIR_ÉQUIPAGE ; vue 5 renommée « propriété des lieux » (POSSÉDER_LIEU_PAR_PERSONNAGE, POSSÉDER_LIEU_PAR_ORGANISATION ; CONTRÔLER_LIEU, ÉDICTER, RÈGLEMENT, S_APPLIQUER supprimés). Le MLD est régénéré.
- `specs/_gabarit-organisation.md` étendu ; fiches `specs/organisations/consortium-limtoc.md` et `specs/organisations/horde.md`.
- Impacts sur l'existant : voir le compte rendu de la tâche (tableau fichier, dépendance, action proposée) ; aucun fichier hors périmètre n'est modifié sans validation.
