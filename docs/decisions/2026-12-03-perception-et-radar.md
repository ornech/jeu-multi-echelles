# Décision : temps arrêté avec le serveur, perception par écran de trafic, plot de radar, modèles 3D des classes

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03), modifiée par `2026-12-04-perception-par-la-capitainerie.md` (PR2) à son acceptation
- **Origine** : demande de JF du 2026-12-03 (radar MFD 2D du cockpit et modèles 3D par classe dans le client Godot) et réponses de JF aux questions fermées du même jour : les quatre questions des briques 1 et 2 de l'étape « le monde vivant, vu par le joueur » (`docs/feuille-de-route.md`) et le rendu de la vue rapprochée d'une classe
- **Concerne** : `docs/feuille-de-route.md` (étape « le monde vivant, vu par le joueur », briques 1, 2 et 5 ; ligne « Technologie du client ») ; `2026-11-29-vue-de-dessus.md` (VD2, limitée à l'intérieur d'un vaisseau, inchangée) ; `2026-11-26-client-godot.md`

## 1. Ordre

JF garde l'ordre de la feuille de route : le radar et les modèles ne se codent qu'à la brique 5, après la spécification et le code des briques 1 à 4. Aucune dérogation de phase.

## 2. Choix

| N° | Choix |
|---|---|
| PR1 | Brique 1 : pendant un arrêt du serveur, **le temps du monde s'arrête** ; au redémarrage, le monde reprend au tick où il s'était arrêté, sans rattrapage du temps écoulé. |
| PR2 | Brique 2 : un départ au dock est perçu par les personnages qui ont accès à un **écran ou un radar de trafic**, en plus de ceux qui sont au dock. |
| PR3 | Brique 2 : un vaisseau dont le **transpondeur** émet apparaît comme un plot avec sa **classe et son immatriculation** ; sans transpondeur, il apparaît comme **un plot seul**. |
| PR4 | Brique 2 : une observation est **envoyée sur le moment, non conservée** comme fait ; à la reconnexion, le joueur reçoit l'état présent. |
| PR5 | Vue rapprochée d'une classe de vaisseau : **modèle 3D chargé à l'exécution** par le client (un fichier par classe), dont la boîte englobante doit correspondre à ±5 % aux dimensions de la classe au catalogue ; en cas d'écart, le client signale l'erreur et affiche une boîte filaire aux dimensions de la classe. |

Statut des choix : DÉCISION DE CONCEPTION, non sourcée.

## 3. Conséquences

- PR1 : le sujet « Origine du temps du monde » se réduit à persister le dernier tick atteint ; le temps du monde se décale de l'heure réelle à chaque arrêt.
- PR2 : la spécification de la perception définit ce qui compte comme écran ou radar de trafic, et qui y a accès.
- PR3 : l'état « transpondeur éteint » d'un vaisseau est à définir (donnée ou action) ; la portée du radar est une valeur du monde, à fixer avec son statut.
- PR4 : une observation manquée est perdue, sauf si le Logbook du personnage la consigne (à décider avec le Logbook).
- PR5 : VD2 (aucune 3D à l'exécution) reste limitée à l'intérieur d'un vaisseau ; la ligne « Technologie du client » de la feuille de route admet la 3D pour la vue rapprochée d'une classe. Les modèles sont des assets CC0 avec provenance, comme pour VD4 ; aucun n'existe au 2026-12-03.
