# Composant : radar MFD du client Godot, alimenté par un agent permanent

- Statut : validée par JF le 2026-12-04
- Modifiée par : `specs/noyau/bord-du-vaisseau.md` (2026-12-04 : `client follow` remplace `client radar` et écrit aussi les lignes `aboard` ; le radar s'ouvre sur l'onglet Radar des écrans de la passerelle, non plus dans une liste ; l'agent de suivi tourne dès la connexion) ; `specs/noyau/vue-pilote.md` (2026-12-04 : l'agent écrit aussi les lignes `sky` et `pilot` ; le radar s'affiche sur le MFD du centre de la vue pilote) ; `specs/noyau/mfd-pilote.md` (2026-12-04 : le radar s'affiche sur la page RADAR d'un MFD ; une touche PORTÉE fait défiler les échelles, une touche ÉTIQ. cumule immatriculation, classe et vecteur ; les deux boutons d'échelle et le vecteur toujours affiché disparaissent)
- Code : fait le 2026-12-04 ; mesure en 3.5
- Date : 2026-12-04
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3), reprise du `/goal` de JF du 2026-12-03
- Décisions servies : `docs/decisions/2026-12-04-radar-mfd.md` (RM1 à RM4, proposée) ; `docs/decisions/2026-12-04-radar-de-bord.md` (RB6, RB7, proposée)
- Suppose : `specs/noyau/radar-de-bord.md` (validée, message `radar`), `specs/noyau/client-connexion.md` (agent de vues), `specs/noyau/client-panneaux.md` (registre et zone d'écran)
- Source des règles : aucune ; affichage seulement, aucune règle ni valeur du monde

## 1. Objet

Montrer au joueur, sur un écran radar 2D, les vaisseaux que perçoit son personnage. Exemple : le personnage est sur la passerelle d'un vaisseau parti de la Terre ; le joueur ouvre la vue radar, choisit l'échelle de 1 000 km ; il voit son vaisseau au centre, une dizaine de plots qui glissent sans à-coup, chacun avec un trait qui montre son déplacement, et les étiquettes « Polo · CM0012-03 » des 20 plus proches.

Hors périmètre : la vue rapprochée par modèle 3D (RM3, brique suivante) ; le radar dans la vue de l'intérieur du vaisseau (RM4) ; toute action depuis l'écran ; la relance automatique de l'agent.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| agent permanent, échelles et 20 étiquettes, panneau à part | `2026-12-04-radar-mfd.md`, RM1, RM2, RM4 |
| plots, vecteurs vitesse, étiquettes, interpolation sans saut de plus de 10 m, moins de 16 ms par image avec 20 voisins et plus | `/goal` de JF du 2026-12-03 (`docs/feuille-de-route.md`, brique 5) |
| le client n'affiche que ce que le serveur envoie (A15) ; aucune chaîne en dur (A12) | `docs/decisions/2026-11-20-frontiere-client.md`, `2026-11-20-internationalisation.md` |
| aucun nom de classe ni de genre dans le code ou les tests | consigne de JF (paramètres corrigeables) |

## 3. Comportement

### 3.1 Agent en mode suivi (RM1)

Une commande s'ajoute à l'agent du crate `client` :

```
client --key <clé> radar --server <hôte:port> --trust <certificat DER>
```

L'agent ouvre la session comme `view`, puis attend : à chaque message `radar` du serveur, il écrit **une ligne** sur sa sortie standard, le message tel que le serveur l'a donné, et la vide aussitôt. Il ne lit rien d'autre et n'envoie aucune requête. Fin :

| Cas | Ligne écrite | Code de sortie |
| --- | --- | --- |
| le serveur ferme la session | aucune | 0 |
| échec local (clé, certificat, connexion, message inattendu) | le refus local de `client-connexion.md`, 3.1 | non nul |

La session du crate `client` gagne `next_radar()`, qui attend le prochain message `radar`, en gardant le comportement actuel des réponses (une image reçue pendant l'attente d'une réponse est mise de côté).

### 3.2 Lecture par le client Godot

Choisir l'entrée `client.view.radar` (quatrième de la liste) lance l'agent en mode suivi par un tube (`OS.execute_with_pipe`), si aucun ne tourne. Un fil de lecture lit les lignes une à une et les remet au fil principal ; une ligne illisible ou d'un autre type est ignorée et comptée dans la sortie d'erreur. Quand l'agent se termine, le panneau affiche `client.radar.feed_ended` ; quitter la vue radar arrête l'agent. Sans paramètres de connexion, la zone affiche `client.feed_configure`, comme les autres vues.

### 3.3 Panneau radar (RM2, RM4)

La page RADAR dessine :

- au centre, le vaisseau du personnage ; des cercles au quart, à la moitié et à la totalité de l'échelle, avec leur valeur ;
- chaque plot à sa position relative (`dx_m` vers la droite, `dy_m` vers le haut) ; un plot hors échelle n'est pas dessiné, sauf un danger ou l'agresseur, marqué sur le bord du cercle dans sa direction ;
- des vaisseaux exactement au même endroit (transporteurs en attente devant une station) forment un seul contact, au nom de l'un d'eux suivi de leur nombre : « EI0764-01 +611 » ; les pirates restent à part ;
- pour chacun des 20 plus proches à l'échelle, une étiquette ; les stations en orbite, comme repères ;
- sur la sous-page CIBLES, la **liste** des contacts et leur distance, les plus dangereux d'abord, marqués « ! » ; à une échelle fixe, seulement ceux de l'échelle, les dangers et la cible ;
- dessous, la **cible**, en paramètres et valeurs : CIBLE, CLASSE, DIST, VIT, PASSE (passage au plus près), T, RENDEZ-VOUS et CARBURANT estimés, touche JOINDRE ; bord à bord ou pendant un cercle (`rendez-vous.md`, 3.4 ter) : CERCLE (rayon), TOUR, POUSSÉE, CONSO, AUTONOMIE, touches RAYON, TOUR, SENS et CERCLE. Le vaisseau rejoint ou entouré n'est ni trafic ni danger ;
- l'état : `client.radar.off` (vaisseau amarré) ou `client.radar.unavailable` (hors de la passerelle), sans plot.

Un clic sur un plot ou une ligne de la liste choisit la cible. L'échelle est **automatique** : elle montre l'agresseur ou le premier danger, la cible, sinon les trois contacts les plus proches. La touche PORTÉE passe aux échelles fixes, puis revient à l'automatique.

Les échelles, le nombre d'étiquettes et les seuils des alertes sont dans `client/data/radar.json` : réglages d'affichage, non des valeurs du monde.

### 3.4 Mouvement : vecteurs et interpolation

Les plots de deux images successives se reconnaissent par leur immatriculation.

- **Vecteur** : un trait du plot vers sa position plus le déplacement constaté entre les deux dernières images (déplacement relatif sur un tick). Un plot vu pour la première fois n'en a pas.
- **Interpolation** : l'affichage a une image de retard. À l'arrivée de l'image *n*, chaque plot part de sa position dans l'image *n − 1* et rejoint celle de l'image *n* en ligne droite, sur la durée mesurée entre les arrivées des images *n − 1* et *n* (à la première, la période d'une seconde). Ainsi, à l'arrivée d'une image, aucun plot ne saute : l'écart affiché est nul, sous les 10 m demandés. Un plot nouveau apparaît à sa position ; un plot disparu s'efface.

### 3.5 Alertes de proximité (choix de JF du 2026-12-25)

Le client prolonge la course de chaque plot connu d'après ses dernières images, poussée comprise, et calcule son passage au plus près. Une course est conflictuelle quand elle passe à moins de 50 km.

| Niveau | Condition | Écran | Son |
| --- | --- | --- | --- |
| 1, trafic | à moins de 1 000 km, course non conflictuelle | plot vert, « TRAFIC » | un tic à l'entrée |
| 2, attention | course conflictuelle, passage dans moins de 60 s | « ATTENTION », plot et trajectoire ambre | deux tons lents, répétés |
| 3, danger | course conflictuelle, à moins de 50 km ou passage dans moins de 10 s | « DANGER » rouge clignotant, voyant ALARME | trois appels, puis l'éclairage rouge jusqu'à la fin du danger |

- Les durées sont en secondes réelles.
- **Bande d'état** : chaque MFD en porte une, en haut, quelle que soit sa page. Elle ne montre qu'une chose, la plus pressante : combat, issue du combat, panne sèche, course conflictuelle, point de freinage, sommation d'une marine, système hors service, trafic, amende, radar passif, sinon « VEILLE ». Elle n'écrit **jamais de phrase** : des paramètres et leur valeur (« DANGER MEC-0147 · DIST 6 177 km · PASSE 0 km · T 4 s »).
- **Bande de la planche** : quand le pilote regarde dehors, la même bande est sur la planche basse.
- **Rien sur le pare-brise** : le HUD ne porte que des symboles, dont les repères colorés des vaisseaux. À la tourelle, sans MFD, les mêmes valeurs sont écrites en haut de la vue, sans fond.
- **Acquittement** : la touche K, un clic sur le voyant ou sur la bande coupe le son ; l'écran reste. Un autre danger, ou le même qui s'aggrave, le relance.
- Aucune alerte à quai, dans les 60 dernières secondes d'un vol ni à moins de 200 km d'une station, où toutes les courses convergent : la bande affiche « ZONE DE PORT ». Aucune non plus pour un contact à moins de 10 m/s, qui navigue de conserve, ni pour un vaisseau muet, dont la course n'est pas suivie.
- Les vaisseaux ne se heurtent pas encore : hors attaque, le niveau 3 avertit seulement.

### 3.6 Coût

Le calcul d'une image affichée (positions interpolées, plots à l'échelle, choix des 20 étiquettes) se fait en moins de 16 ms pour 1 500 plots, mesure rapportée par le test (RF-T08). Le dessin ne refait pas ce calcul.

Mesure du 2026-12-04 (RF-T08, Godot sans affichage) : 4,9 ms pour 1 500 plots à l'échelle.

## 4. Invariants

- **RF-I1.** Le panneau ne montre que les plots du dernier message `radar` reçu et de celui d'avant ; il n'en invente aucun.
- **RF-I2.** Aucun plot hors de l'échelle n'est dessiné ; au plus 20 étiquettes.
- **RF-I3.** À l'arrivée d'une image, aucun plot affiché ne change de position.
- **RF-I4.** Aucun texte en dur : tout passe par `client/locale/fr.po` ; aucun nom de classe dans le code ni les tests.
- **RF-I5.** L'agent en mode suivi n'écrit sur sa sortie standard que des lignes `radar` et `aboard` (modifié par `bord-du-vaisseau.md`), ou un refus local unique avant de se terminer.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| RF-T01 | 3.1, RF-I5 | Sur un serveur de bout en bout dont le test avance l'horloge deux fois, l'agent `radar` écrit exactement deux lignes `radar`, aux ticks 1 et 2, dans l'ordre. | exemple |
| RF-T02 | 3.1 | Avec une clé illisible, l'agent `radar` écrit le refus local `client.key.io` et sort avec un code non nul. | négatif |
| RF-T03 | 3.2 | Avec un faux agent qui écrit trois lignes (deux images, une ligne illisible) puis se termine, le panneau reçoit les deux images dans l'ordre, puis affiche `client.radar.feed_ended`. | exemple |
| RF-T04 | 3.3, RF-I2 | À l'échelle de 1 000 km, sur une image de 30 plots dont 25 à l'échelle, 25 sont dessinés et 20 étiquetés, les plus proches, avec le libellé traduit de la classe ; à l'échelle supérieure, les 30. | exemple |
| RF-T05 | 3.3 | Les états `off` et `unavailable` affichent leur texte et aucun plot. | négatif |
| RF-T06 | 3.4 | Le vecteur d'un plot vaut le déplacement entre deux images ; un plot nouveau n'en a pas. | exemple |
| RF-T07 | 3.4, RF-I3 | À l'arrivée d'une image, la position affichée de chaque plot ne change pas ; à mi-durée, elle est au milieu des deux images. | propriété |
| RF-T08 | 3.6 | Le calcul d'une image affichée de 1 500 plots prend moins de 16 ms (mesure rapportée). | propriété |
| RF-T09 | RF-I4 | Chaque identifiant de texte du panneau est traduit dans `client/locale/fr.po` ; le script du panneau ne contient aucun libellé de classe. | propriété |
| RF-T10 | 3.5 | Une course qui passe à moins de 50 km dans moins de 60 s est au niveau 2, à moins de 10 s au niveau 3 ; une course lointaine, lente ou qui s'éloigne n'alerte pas ; près d'une station, rien n'alerte. | exemple |
| RF-T11 | 3.5 | Acquittée, l'alarme se tait ; elle reprend si le danger s'aggrave ou si un autre survient. | exemple |
| RF-T12 | 3.3 | Un clic sur un plot ou dans la liste choisit la cible, l'échelle automatique la suit, et JOINDRE envoie l'ordre ; à une échelle fixe, un contact au-delà n'est ni listé ni choisi. | exemple |
| RF-T13 | 3.3 | Des vaisseaux au même endroit font un seul contact, au nom de la cible si elle en est, sur la page et sur le pare-brise ; les pirates et les échos sans nom restent à part. | exemple |

## 6. Cas limites

- Deux plots de même immatriculation dans une image : le premier sert au vecteur, les deux sont dessinés.
- Immatriculation vide (plot seul, PR3, pas encore produit) : dessiné, sans étiquette ni vecteur.
- Image reçue alors que la précédente n'a pas fini son interpolation : le départ est la position affichée à cet instant, ce qui garde RF-I3.

## 7. Choix techniques (tranchés par Claude, signalés)

- Préfixe RF (radar du client), RM étant pris par la décision.
- Fil de lecture plutôt que lecture non bloquante du tube : une ligne n'est jamais coupée.
- Une image de retard pour l'interpolation : aucun saut, au prix de 2,5 s de retard réel sur le monde.

## 8. Questions ouvertes

Aucune.

## 9. Sources

Composant d'affichage sans source de règle.
