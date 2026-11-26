# Décision : frontière du client et choix du moteur

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-26-client-godot.md`
- **Modifie** : `2026-11-20-internationalisation.md` (emplacement des fichiers `.po`)
- **Concerne** : architecture (section 4) ; exigences A12, A15 ; `2026-11-20-interface-visualisation.md` ; `2026-11-20-generation-des-lieux.md`

## 1. Frontière entre client et serveur

- Le client ne reçoit que des projections de croyances et des fiches de lieux telles que le personnage les connaît (A15). Il n'envoie que des intentions.
- Les messages sont définis par des schémas JSON dans `schemas/`, indépendants de tout moteur. Aucun type propre à un moteur n'apparaît dans le protocole.
- Protocole propre, sur un transport utilisable aussi depuis un navigateur (WebSocket, par exemple), pour ne pas fermer l'option d'un client web.
- Le client n'exécute aucune règle. La liste des actions possibles sur un objet vient du serveur.

## 2. Décor assemblé à partir des données

- Le client est le générateur de décor : il assemble la scène à partir de la fiche reçue, avec des éléments modulaires par archétype.
- Les modules et les lieux faits main sont des données, indépendantes du moteur. Seule leur apparence (graphismes) appartient au client. Aucune scène de lieu n'est construite à la main dans le moteur, sauf pour la tranche verticale si le générateur n'est pas prêt.
- L'apparence peut évoluer d'une version du client à l'autre ; le lieu lui-même reste fixe (`2026-11-20-generation-des-lieux.md`, section 5).
- L'obscurité, les ombres et les effets d'incertitude sont de l'affichage. Ce que le personnage voit est décidé par le serveur.

## 3. Moteur : choix reporté à la phase 5

- **Candidats** : Godot 4 en version .NET ; client web (TypeScript, bibliothèque 2D ou 3D à choisir avec le prototype).
- **Écartés** :
  - Unreal : inadapté à une 2D en coupe, pas de C#, ressources binaires ; redevance au-delà d'un seuil de revenus (epic2026unreal).
  - Unity : dépendance commerciale sans avantage décisif pour ce projet (unity2026pricing).
  - Stride et Bevy : communautés réduites ou version antérieure à 1.0 ; risque trop élevé pour un projet piloté par une seule personne.
- **Critères** : 2D en couches ou 3D orthographique ; effets d'incertitude ; panneaux ; gettext ; lisibilité des fichiers pour l'agent IA ; volume de code à écrire ; licence ; accès par navigateur.
- **Accès par navigateur** : souhaitable, non obligatoire. À ce jour, Godot 4 n'exporte pas un projet C# vers le navigateur ; le travail est en cours, sans calendrier annoncé (godot2025webdotnet).
- **Prototypes en phase 5** : la même section de station, à partir de la même fiche, dans chaque candidat (et, pour Godot, en 2D et en 3D orthographique, comme prévu par `2026-11-20-interface-visualisation.md`).

## 4. Internationalisation

Le format gettext est inchangé (`2026-11-20-internationalisation.md`). Les fichiers `.po` sont placés dans le dossier `locale/` du client retenu, et non plus nécessairement d'un projet Godot.

## Points ouverts

- Transport et format de sérialisation des messages.
- Choix du moteur, après les prototypes de la phase 5.
