# Décision : un seul personnage, contenu de la transmission du journal, mémoire du robot

- **Date** : 2026-11-22
- **Statut** : acceptée, modifiée par `2026-11-22-nouveau-depart-apres-fin-de-lignee.md` (proposée)
- **Remplace** : `2026-11-20-transmission-journal.md`
- **Concerne** : `2026-11-21-succession-et-captivite.md` (destinataire, déclencheurs, captivité) ; `2026-11-21-journal-original-copie-acces.md` (original, copie, accès) ; `2026-11-20-gouvernance-statuts.md` (autorité) ; `2026-11-20-reseaux-portee-limitee.md` (synchronisation)
- **Origine** : demande de JF du 2026-11-22 (retour sur la Phase 3) : reprendre les parties encore valables de `transmission-journal` dans une décision acceptée.

## Raison du changement

`transmission-journal` était remplacée en partie par `succession-et-captivite` : l'ancienne fiche mêlait des règles encore valables et des règles périmées. Cette fiche reprend, sans changement de fond, les parties valables ; `transmission-journal` passe à « remplacée par » sans réserve. Les parties périmées ne sont pas reprises.

## Décision (parties reprises)

1. **Un joueur contrôle un seul personnage**, jamais plusieurs.
2. **La transmission du journal de bord est le seul moyen de changer de personnage.** Les déclencheurs et le destinataire (équipage, désigné par les statuts) sont fixés par `succession-et-captivite` (points 1, 2, 5, 6).
3. Un personnage emprisonné peut continuer à être joué (procès, avocat, corruption, évasion).
4. **L'autorité du destinataire dépend des statuts** de l'organisation (`gouvernance-statuts`), jamais de la seule possession du journal.
5. **Ce qui est transmis et ce qui est perdu** :

| Élément | Sort |
| --- | --- |
| Journal de bord (savoir, mémoire du robot) | transmis |
| Crédits, vaisseau, biens | restent à l'ancien personnage ; souvent gelés ou saisis en cas de prison ; transmis seulement par un acte légal préalable (don, procuration) |
| Réputation | celle du destinataire |
| Loyauté de l'équipage | reste attachée à l'ancien capitaine ; le nouveau doit la gagner |
| Ennemis, dettes | restent attachés à l'ancien personnage ; être son proche ou détenir son journal peut suffire à les attirer |

6. **L'ancien personnage devient un PNJ**, avec sa mémoire et ses intérêts.
7. **Mémoire du robot.** Liée au journal de bord ; synchronisation par les réseaux à portée limitée. Robot détruit : sa mémoire est transférée sans frais dans un nouveau robot si son module de mémoire est intact (`succession-et-captivite`, point 11) ; ce qui n'était pas synchronisé est perdu si le module est détruit. Seules les données passent au nouveau robot ; modèle, mises à jour et modifications (y compris illégales) sont perdus avec la machine détruite. Prix d'un robot de base : contrainte d'équilibrage à régler plus tard ; il doit rester accessible depuis tout point de départ.

## Non repris (périmé, voir `succession-et-captivite`)

Destinataire famille ou associé ; acceptation du destinataire ; « saisir le journal donne accès à la mémoire du robot » (remplacé par l'interrogatoire, `journal-original-copie-acces`) ; canal « robot non saisi » (bloqué par la captivité, point 12).

## Points ouverts (à trancher par JF)

- **Désignation à l'avance (testament) et canal pour un transfert volontaire** : s'appliquent-ils à l'abandon, face aux statuts de l'équipage ? Aucune règle tant que JF n'a pas tranché.
- **Reprise de l'ancien personnage** : l'ancienne fiche exigeait une nouvelle transmission acceptée par l'ancien personnage ; non reprise comme règle, question ouverte.
- **Aucun successeur désigné** : mort ou abandon avec un équipage présent mais aucun successeur désigné par les statuts. Non couvert (`succession-et-captivite`, point 5, ne vise que l'équipage vide ; `gouvernance-statuts` ne fixe pas de défaut).

## Conséquences

- Les exemples exécutables sont dans `crates/kernel/tests/features/` : `succession.feature`, `personnage.feature`, `memoire_robot.feature` (projet non validé).
- Les décisions qui citent `transmission-journal` en « modifiée par » restent exactes historiquement ; leur renvoi éventuel vers cette fiche est proposé à JF dans le rapport de changement.
