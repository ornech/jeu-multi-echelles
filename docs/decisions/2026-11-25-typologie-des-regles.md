# Décision : typologie des règles du moteur

- **Date** : 2026-11-25
- **Statut** : acceptée
- **Concerne** : `2026-11-22-constitution-et-frontiere-des-regles.md` ; `2026-11-20-delegation-ordres.md`
- **Origine** : réponses de JF du 2026-11-25 (situations de jeu concrètes)

## 1. Problème

Avant de fixer le format d'une règle et les contrôles d'admission du moteur, il faut savoir combien de types de règles existent et ce que chacun fait.

## 2. Décision

**T1.** Une règle a un seul type. Un phénomène qui mêle deux fonctions s'écrit en deux règles liées.

**T2.** Quatre types, classés par fonction dans le moteur :
- **dynamique** : évolution dans le temps (usure d'un réacteur) ;
- **conséquence** : faits vers faits, avec hasard à compteur seulement si la source l'exige (panne au seuil, sanction, baisse de loyauté, adhésion) ;
- **information** : ce que chaque observateur apprend, avec délai ou déformation éventuels (mesure d'un capteur défaillant) ;
- **décision d'acteur** : statuts, plans, succession, partage (choix du capitaine).

**T3.** Le moteur ne refuse une action que si elle est physiquement impossible. Cette faisabilité découle des propriétés calculées du catalogue ; ce n'est pas un type de règle. La loi sanctionne par des conséquences et de l'information, elle n'interdit pas.

**T4.** Les statuts d'une organisation sont des attentes et des paramètres, pas des pouvoirs. Ils ne dérogent jamais aux règles du monde. Un acte contraire aux statuts reste possible ; ses conséquences sont calculées.

**T5.** Le monde garde la vérité ; chaque observateur reçoit des faits qui peuvent être déformés.

**T6.** Les statuts en vigueur pour un acteur sont ceux de l'organisation à laquelle il adhère, à partir du fait d'adhésion ; l'historique des statuts est conservé.

## 3. Ce que cette décision ne dit pas

Le format d'une règle, ses contrôles d'admission, la manière dont deux règles liées se citent, le stockage des règles et la forme de la version d'un fait par observateur restent à spécifier.
