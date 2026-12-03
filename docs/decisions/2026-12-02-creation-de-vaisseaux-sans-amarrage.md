# Décision proposée : création de vaisseaux sans amarrage

- **Date** : 2026-12-02
- **Statut** : acceptée par JF le 2026-12-02, modifiée par `2026-12-03-etat-zero-du-monde.md` et `2026-12-03-attente-et-docks.md`
- **Remplace, à l'acceptation** : `2026-11-22-faits-de-creation-complets.md`
- **Concerne** : `2026-11-22-le-vaisseau-cite-son-lieu.md`, `2026-11-22-version-installee-a-la-creation-du-robot.md`, `2026-11-20-identite-vaisseau.md`, `specs/noyau/mcd-tranche-verticale.md` (MCD-8)
- **Origine** : demandes et accords de JF du 2026-12-02

## 1. Raison du changement

La création actuelle d'un vaisseau impose un amarrage. Les vaisseaux du monde de départ doivent pouvoir être créés et équipés avant que leur position précise ou leur amarrage soient définis, sans inventer un quai.

## 2. Décision proposée

1. À la création du monde, un vaisseau peut être créé sans amarrage et sans trajectoire initiale, avec une localisation approximative provisoire. Cette localisation ne prétend pas déterminer sa position précise ni prouver qu'il est amarré ou en vol.
2. Une immatriculation unique est attribuée à chaque vaisseau du monde de départ et sert aussi de nom initial. Elle peut comporter un préfixe de l'État ou de l'organisation auquel le vaisseau appartient. Le préfixe ne crée pas à lui seul un rattachement.
3. La localisation approximative est une simplification provisoire, destinée à être remplacée par une position détaillée. Les valeurs d'identité et de localisation initiales sont des **CHOIX FICTIFS**, sans source.
4. Les autres dispositions de `2026-11-22-faits-de-creation-complets.md` sont conservées, avec les modifications déjà apportées par `2026-11-22-le-vaisseau-cite-son-lieu.md` et `2026-11-22-version-installee-a-la-creation-du-robot.md`. En particulier, le vaisseau continue de citer le lieu existant qu'il constitue ; ce lieu intérieur ne représente pas sa position extérieure.

## 3. Conséquences

- La spécification devra définir la représentation de la localisation approximative, ses contrôles, sa résolution et les opérations permises avant cette résolution. La modification de MCD-8 devra distinguer cet état provisoire des états d'amarrage et de vol.
- Les noms, immatriculations et identifiants sont portés par les faits ; les données et le chargeur doivent garantir l'unicité des immatriculations et des identifiants et la reproductibilité, sans coder de valeurs du monde dans le noyau.
- Les schémas, le chargeur, le noyau et leurs tests devront être adaptés à partir d'une spécification validée et de scénarios validés. Aucun changement de code ne découle directement de cette proposition.
- Les critères d'application, le format précis de l'immatriculation, les préfixes et la résolution de la localisation restent à spécifier. L'équipement de base des vaisseaux reste celui des classes et préréglages validés ; leur raccordement au noyau reste à réaliser.
