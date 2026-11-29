# Décision : interface et visualisation

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par 2026-11-29-vue-de-dessus.md (§1)
- **Concerne** : `docs/experience-joueur.md` (questions 3.1 et 3.2) ; architecture (nouvelle exigence A15)

## 1. Point de vue : vue en coupe

- Avec une poussée continue, le « bas » est opposé à la direction de poussée : les ponts sont empilés le long de l'axe du vaisseau.
- Vue en coupe latérale : tout le vaisseau visible d'un coup d'œil, chaque pont comme un étage, avec pièces, panneaux et équipage.
- Zoom continu : vaisseau, station en coupe, carte du système (orbites, distances, délais de communication), carte stratégique.

## 2. Visible ne veut pas dire connu

- La structure du vaisseau est toujours visible : ponts, pièces, équipements, panneaux.
- Ce qui s'y affiche est ce que le bord sait : état perçu des composants, positions données par les capteurs internes (qui peuvent tomber en panne). Un compartiment caché n'apparaît pas pour qui ne le connaît pas.
- Langage visuel de l'incertitude : information à jour nette ; information ancienne estompée, avec l'heure de la dernière information ; estimation peu sûre hachurée.

## 3. Nouvelle exigence non négociable — A15 : le client ne reçoit que des croyances

Le serveur n'envoie au client que les croyances du personnage du joueur, jamais la vérité du moteur. Un client qui recevrait la vérité et se contenterait de la masquer permettrait de la lire dans sa mémoire (triche « à travers les murs »). Mise en œuvre : projections de croyances et zone d'intérêt (B3).

## 4. Tout objet visible est un objet du monde

- Chaque objet visible est une entité de la simulation, avec propriétés et actions possibles (primitives, A10).
- Aucun élément purement décoratif : peu d'objets, tous utiles.

## 5. Les panneaux sont l'interface

- Chaque poste a son panneau, objet du monde et interface à la fois : navigation, machines, communications, médical.
- Panneau d'alarmes selon la hiérarchie aéronautique (alarme, précaution, information), cohérent avec `2026-11-20-mel-et-depart.md`.
- Ergonomie : normes d'interfaces réelles (nasa-hidh).
- Calques superposés à la vue en coupe : énergie, chaleur, atmosphère, avaries, fatigue de l'équipage ; ils montrent des croyances, avec le même langage d'incertitude.

## 6. Texte

Journal de bord, comptes rendus, dialogues : le texte porte ce qui ne se dessine pas ; l'expérience principale est spatiale et visuelle.

## Points ouverts

Direction artistique ; 2D en couches ou 3D légère en caméra orthographique : comparer deux prototypes en phase 5.
