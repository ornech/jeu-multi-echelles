# Conséquences locales d'une blessure par tir — premier jalon

## Portée

Une blessure est un fait du monde. Son observation et la réaction qu'elle suscite dépendent du lieu et des acteurs présents. Les trois lieux dans `data/incident_places.json` sont des **fixtures d'essai** : ils ne prétendent pas ajouter des quartiers à la carte jouable. Leurs organisations et acteurs portent des identifiants fictifs de test.

Le noyau offre `assess_injury` pour calculer une réaction possible à partir de la surveillance du lieu, de sa réponse locale et d'une observation. Le client ne décide ni de la culpabilité ni de la sanction. Cette fonction ne crée encore aucun fait, n'envoie aucun PNJ et ne modifie aucune relation : le tir et la blessure ne sont pas encore raccordés au serveur.

## Contrat provisoire

1. Une caméra inactive ne voit rien. Une caméra active peut voir la blessure ; son signal peut déclencher une alarme si le lieu est configuré pour cela.
2. Une caméra ou un témoin qui voit la blessure peut avertir l'acteur de réponse propre à l'organisation du lieu. Cet acteur peut être une patrouille, un service de sécurité, un proche ou personne. L'auteur n'a pas besoin d'être identifié pour qu'une intervention commence.
3. Le public du lieu ne reçoit une information **attribuée** à l'auteur que si l'observation l'identifie. Ce public est local ; aucun score global de popularité ne découle du seul fait de blesser.
4. Les identifiants d'acteurs et de publics viennent des données. Le moteur n'associe pas « blessure » à « police » ni « pirate » à une réponse codée en dur.

## Attitude envers une faction reconnue

Le monde de départ possède sept niveaux d'attitude **orientés** entre organisations, de l'alliance au conflit ouvert (`data/monde-depart/attitudes.toml`). L'attitude du groupe du PNJ envers la faction **qu'il croit reconnaître** chez le personnage est une entrée de sa décision ; l'allégeance vraie du personnage ne lui est pas révélée automatiquement. Un uniforme, un insigne, le pavillon d'un vaisseau ou un témoignage pourront constituer des indices différents, dont la fiabilité reste à spécifier.

La première rencontre distingue trois connaissances :

1. **Affiliation supposée** : l'uniforme ou l'insigne visible peut faire croire au PNJ que le personnage sert une faction, même s'ils ne se sont jamais vus. Le signe révèle une appartenance affichée, qui peut être fausse, ancienne ou empruntée.
2. **Identité personnelle** : reconnaître une faction ne donne pas le nom du personnage. Un visage déjà connu, une présentation, un document contrôlé ou un témoignage peuvent apporter cette information séparément.
3. **Confirmation** : un contrôle peut recouper plusieurs indices. Sa conclusion reste une croyance du PNJ et peut être erronée.

Le PNJ applique la règle d'engagement à l'affiliation qu'il croit reconnaître, avec la confiance et les indices dont il dispose. Sans indice visible ni information antérieure, il ne déduit aucune faction de la vérité conservée par le moteur. Changer de tenue peut donc modifier la première impression ; cela n'efface ni les souvenirs du PNJ ni les autres indices.

### Tenues du commandant — choix de JF du 2026-12-14

- À son entrée dans le monde, le personnage joueur qui commande un vaisseau porte l'uniforme de son organisation d'affiliation. L'uniforme rend **cette affiliation affichée** reconnaissable par un PNJ qui le voit ; il ne lui révèle pas automatiquement le nom du commandant.
- Le commandant peut quitter son uniforme et porter une tenue civile. Sans autre indice ni souvenir, un PNJ rencontré pour la première fois ne déduit alors pas sa faction. La tenue civile sert notamment à se déplacer dans un lieu hostile.
- Il peut porter l'uniforme d'une autre faction après l'avoir dérobé à un PNJ qu'il a tué. La mort et la prise de l'uniforme sont deux faits distincts ; les témoins éventuels peuvent connaître l'un, l'autre ou les deux. L'uniforme volé affiche la faction de son ancien porteur et ne change pas l'affiliation réelle du commandant.
- Retirer ou changer d'uniforme ne supprime pas une identification personnelle déjà acquise, un témoignage, une caméra ou un soupçon lié au meurtre. Le PNJ confronte les signes visibles à ce qu'il croit déjà savoir.

### Signes visibles de l'uniforme

Le prototype Godot dessine chaque uniforme à partir de `client/data/uniforms.json` : couleur principale de la tenue, couleur secondaire des épaules, et emblème géométrique sur la poitrine. Les États de départ et leurs marines ont des entrées propres ; les autres organisations héritent d'un modèle par famille. Ces couleurs et symboles sont des **choix fictifs provisoires**, sans prétention héraldique. La tenue civile n'a pas d'emblème. Un uniforme volé conserve l'apparence de sa faction d'origine.

Le prototype local utilise V pour changer entre uniforme et civil, H près d'un corps pour prendre son uniforme, et retire un point de vie par impact au PNJ touché (trois points par défaut dans la vue locale). Les tests Godot couvrent ces transitions, un PNJ doté de quatre points de vie et les modèles visuels. Le serveur transmet au personnage sa propre organisation et son type pour choisir son uniforme de départ. **Les changements de tenue et le dépouillement restent dans le client, de même que les points de vie et la mort des équipiers** ; le vendeur du comptoir constitue l'exception décrite ci-dessous. Les PNJ ne décident pas encore selon l'uniforme observé. Les scénarios du premier contact avec un PNJ d'une autre faction et de la reconnaissance par un témoin attendent ce raccordement au serveur.

Quand ses points de vie sont épuisés, le PNJ ne se relève plus : son corps utilise le même dessin vectoriel que le personnage debout (tenue, casque, emblème et couleurs), avec les membres relâchés et la lampe éteinte. Il disparaît après deux minutes de temps de jeu. Le cercle bleu clignotant déjà utilisé pour les objets interactifs entoure le corps tant que son uniforme est récupérable. Prendre l'uniforme fait disparaître ce repère et l'invite associée, mais conserve le corps jusqu'à la fin des deux minutes. À la disparition du corps, cet uniforme n'est plus récupérable ; le PNJ ne réapparaît pas pour autant.

Le vendeur associé au comptoir possède ses propres points de vie, trois dans ce prototype. Le comptoir sert à identifier ce vendeur ; les tirs ne blessent pas le meuble et le terminal reste utilisable. Chaque touche acceptée est un fait du monde qui réduit les points de vie du vendeur. À zéro, tous les clients voient le vendeur mort, y compris après déconnexion et reconnexion. Le serveur conserve aussi le tick du décès : une reconnexion après les deux minutes de temps de jeu ne fait pas réapparaître le corps. Le serveur refuse une touche sur un vendeur déjà mort ou sur le vendeur d'une autre station ; le rapport de touche du client reste provisoire tant que la trajectoire n'est pas calculée côté serveur. Le dialogue avec le vendeur mort est indisponible, sans bloquer le terminal.

| Attitude | Disposition possible lors d'une rencontre, avant autre incident |
| --- | --- |
| Alliance, amitié, neutralité | Accueil favorable ou ordinaire selon les règles du lieu. |
| Méfiance | Réserve, surveillance ou contrôle. |
| Rivalité | Froideur, surveillance renforcée ou interception selon la règle d'engagement. |
| Hostilité | Sommation et comportement agressif ; une attaque exige encore une condition de la règle d'engagement, par exemple un refus de contrôle ou une attaque reçue. |
| Conflit ouvert | Une attaque à la reconnaissance devient possible si une règle d'engagement de cette organisation l'autorise dans ce lieu et si l'exécutant a les moyens d'agir. |

Ces dispositions sont des **effets à produire**, pas des attaques déjà codées. Les règles d'engagement existantes sont des données de `data/monde-depart/familles.toml` ; elles permettent déjà l'ouverture du feu à partir de l'hostilité sous condition, ainsi que la riposte à un tir reçu. Les rivalités de départ ne suffisent donc pas, seules, à faire tirer un PNJ.

Le composant de relations garde les niveaux 0 à 6, mais ses manifestations ordinaires s'arrêtent à 5 (hostilité). Le passage en conflit ouvert requiert le fait d'état daté prévu dans `specs/noyau/etats-marines-et-attitudes-de-depart.md` ; il ne doit pas résulter d'un simple cumul de rivalités. Aucun conflit ouvert n'est déclaré au départ.

Les fixtures montrent un quai contrôlé par une autorité (patrouille, caméra sans alarme automatique), une coursive pirate (réaction des proches, aucune police) et un secteur très surveillé (alarme et sécurité du secteur). Le test rejoue la même observation dans ces trois lieux et vérifie les résultats distincts.

## Suite de l'intégration

1. Faire enregistrer par le serveur le tir, la blessure, le lieu et l'instant, avec une identité de tireur connue du moteur mais pas automatiquement des acteurs.
2. Produire des observations depuis les témoins et caméras effectivement présents, avec une identification éventuelle. Une caméra ne doit pas recevoir la vérité du moteur par défaut.
3. Faire agir l'acteur mobilisé selon ses moyens et ses priorités, puis diffuser ses informations aux publics atteints.
4. Faire évoluer les relations et attitudes de chaque public informé ; ne pas créer de jauge mondiale de réputation.

Cette suite devra utiliser les lieux détaillés à la demande conformément à `docs/decisions/2026-11-20-generation-des-lieux.md` et les organisations selon `docs/decisions/2026-11-23-statuts-organisations.md`.
