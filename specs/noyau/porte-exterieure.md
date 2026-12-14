# Composant : porte extérieure du plan du pont

- Statut : validée sur délégation de JF le 2026-12-05 (question fermée du même jour : « porte extérieure dans le plan », plutôt qu'un simple dessin du client)
- Date : 2026-12-05
- Porte visée : G3 (étape « le monde vivant, vu par le joueur »)
- Modifie : `specs/noyau/classes-et-prereglages.md` (3.4 : champ `portes_exterieures` du plan ; 3.8 : le fait de la classe le porte ; 3.9 : nouveaux cas de `world.vessel_class_plan_invalid`), `specs/noyau/bord-du-vaisseau.md` (3.4 : dessin de la porte extérieure)
- Suppose : `specs/noyau/classes-et-prereglages.md` (plan du pont), `specs/noyau/presence-a-bord.md` (chemin d'un trajet), `specs/noyau/bord-du-vaisseau.md` (vue du bord)
- Source des règles : aucune ; DÉCISION DE CONCEPTION

## 1. Objet

Une pièce du plan peut avoir une **porte extérieure** : une ouverture dans la coque, par exemple la porte cargo de la soute, par où l'on chargera et déchargera à quai. Aujourd'hui une porte relie toujours deux pièces ; la porte extérieure relie une pièce à l'extérieur du vaisseau.

Exemple : la soute du Polo, `bay_1`, longe la coque à tribord. Sa fiche déclare une porte extérieure de 3 m sur cette cloison. Le joueur la voit dessinée, fermée, sur le mur de la soute ; il ne la franchit pas, et aucun équipier ne passe par elle.

Hors périmètre : ouvrir la porte, charger ou décharger par elle, la relier à un quai. Ces actions viendront avec leur propre spécification ; la porte n'est ici qu'une donnée du plan, transmise et dessinée.

## 2. Entrées et sorties

### 2.1 Fiche de classe

Le plan reçoit un champ facultatif `portes_exterieures` :

```json
"portes_exterieures": [
  { "piece": "bay_1", "rect": [13, 17, 3, 1] }
]
```

- `piece` nomme une pièce déclarée du plan.
- `rect` = `[x, y, largeur, hauteur]` en mètres entiers, dans le cadre, selon la convention des portes : le côté de l'ouverture est sur une cloison de la pièce, l'autre dimension vaut 1.
- La cloison qui porte l'ouverture est un bord de la pièce qu'aucune autre pièce ne touche sur la longueur de l'ouverture : la porte donne sur la coque.
- Un plan sans le champ n'a aucune porte extérieure. Une pièce peut en avoir plusieurs.

Dans le monde de référence, la table `porte_exterieure` (MCD `7-catalogue.mcd` : `PORTE_EXTÉRIEURE`, liée par `DONNER_SUR` à sa pièce) reçoit une ligne par porte extérieure.

### 2.2 Fait, vue et message

- Le fait `vessel.class.defined` porte, dans `plan`, `exterior_doors` : liste de `{ piece, rect }`, triée par pièce puis par rectangle ; le champ est omis quand la liste est vide, pour que les classes sans porte extérieure gardent leur fait à l'identique.
- Remplacé le 2026-12-13 (PS4, `docs/decisions/2026-12-13-plan-de-pont-source-unique-client.md`) : la vue `vessel` et le message `aboard` ne portent plus de `exterior_doors` ; le fait de classe le garde pour le noyau.

### 2.3 Refus

Au chargement, `world.vessel_class_plan_invalid`, au chemin `plan/portes_exterieures/<rang>` : pièce absente ; rectangle hors du cadre ; rectangle qui n'est pas sur un bord de la pièce ; ouverture qu'une autre pièce touche.

## 3. Règles

- **PE1.** Un trajet à bord ne passe jamais par une porte extérieure : le chemin de `presence-a-bord.md` (3.3) ne suit que les portes entre deux pièces.
- **PE2.** Le client dessine la porte extérieure dans une **ouverture découpée dans la cloison** de la pièce (jamais posée par-dessus un mur continu), d'une apparence distincte d'une porte intérieure. Fermée, elle arrête le personnage comme une cloison. Elle ne s'ouvre qu'à quai (accès à la station), quand le personnage est à portée ; ouverte, le personnage la franchit à pied vers la station. Hors quai, l'ouverture reste fermée et le personnage ne passe pas.
- **PE3.** Le client place les portes extérieures de la scène de la classe ; une classe sans scène n'en a aucune (PS6).

## 4. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| PE-T01 | 2.3 | Une fiche dont une porte extérieure nomme une pièce absente, sort du cadre, n'est pas sur un bord de sa pièce, ou donne sur une autre pièce est refusée avec `world.vessel_class_plan_invalid` et son chemin. | négatif |
| PE-T02 | 2.1, 2.2 | Le fait de la classe du Polo porte la porte cargo de sa fiche ; celui d'une classe sans porte extérieure n'a pas le champ. | exemple |
| PE-T03 | PE1 | Sur un plan de test où une porte extérieure semblerait raccourcir un trajet, le chemin et la durée sont ceux du plan sans elle. | métamorphique |
| PE-T04 | 2.2, PE3 | *(supprimé le 2026-12-13 : le serveur n'envoie plus aucune porte, la géométrie vit dans la scène du client — `docs/decisions/2026-12-13-plan-de-pont-source-unique-client.md`)* | — |
| PE-T05 | PE2 | Le client dessine une porte extérieure par porte de la scène de la classe, dans une ouverture de la cloison de sa pièce, et le personnage ne la franchit pas tant qu'elle est fermée. | exemple |

## 5. Choix techniques (tranchés par Claude, signalés)

- Un champ à part, plutôt qu'une porte `entre` une pièce et un nom réservé « extérieur » : les portes entre pièces gardent leur sens, et le chemin n'a rien à exclure.
- Champ omis quand il est vide : aucun fait existant ne change d'octets.

## 6. Sources

Composant sans source de règle : la porte cargo du Polo est un CHOIX FICTIF de sa fiche, provisoire comme le reste de son plan.
