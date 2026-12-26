# Composant du noyau : Quête du colis personnel

- Statut : validée par JF le 2026-12-18 (code subordonné à l’acceptation de la décision)
- Date : 2026-12-18
- Code : `crates/kernel/src/quest.rs`, harnais `crates/kernel/tests/quests.rs` (10 scénarios verts le 2026-12-18)
- Porte visée : dérogation de phase `docs/decisions/2026-12-18-petites-quetes-en-gabarits.md` (décision proposée). Aucun code avant l'acceptation de cette décision et la validation de cette spécification.
- Suppose : inventaire personnel (`inventaire-personnel-jalons-1-a-3.md`), cohortes (`cohortes.md`), contractualisation (`contractualisation.md`, pour la forme des échéances), Datapad (`datapad-et-notifications.md`), hall (`commandes-passants-et-boutiques-du-hall.md`).
- Source des règles : aucune source externe. Mini-scénario de conception ; toutes les valeurs sont des valeurs de catalogue (`docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`).

## 1. Objet

Première petite quête du jeu. Un habitant d'une station demande au joueur de porter un colis personnel à un habitant d'une autre station. À la remise, le destinataire donne au joueur un objet. La quête est décrite par un gabarit en données ; le noyau ne contient que le mécanisme générique d'un mini-scénario à étapes fixes.

Exemple : à l'accueil d'un habitat de Cérès, Ilse Varga attend avec une petite caisse. Le joueur lui parle : elle voudrait la faire porter à son frère Tomas, à la station de Vesta, sous 20 jours. Le joueur accepte ; la caisse passe dans son inventaire porté, mais elle appartient toujours à Ilse. À Vesta, le joueur trouve Tomas à l'accueil et lui remet la caisse ; Tomas lui donne une montre ancienne.

## 2. Périmètre

Dans le périmètre :

- le gabarit de quête en données de catalogue (étapes, clés de texte, types d'objets, délais) ;
- la matérialisation de deux habitants nommés, le demandeur et le destinataire ;
- la publication d'une demande, son acceptation, son refus, son expiration ;
- la remise du colis et la récompense en objet ;
- l'échec par délai dépassé ;
- les faits correspondants et leur lecture par le client (Datapad, indice visuel au hall).

Hors périmètre :

- la prise de la quête par un PNJ transporteur (prévue par la décision, voir § 7) ;
- les conséquences d'un échec : plainte, réputation, poursuite (voir § 7) ;
- le sort des habitants matérialisés après la quête (réabsorption) : décision ultérieure ;
- l'ouverture ou la falsification du colis ;
- le dialogue libre : la demande n'offre que Accepter ou Refuser.

## 3. Règles

### 3.1 Gabarit

QC-R1. Un gabarit de quête est une donnée de catalogue, transmise au noyau comme fait de définition. Il déclare :

- son identifiant ;
- ses étapes, dans l'ordre : `offered`, `accepted`, `delivered` ; les sorties `refused`, `expired`, `failed` ;
- pour chaque étape, une clé de texte traduite (aucune chaîne affichable dans le noyau) ;
- le type d'objet du colis et le ou les types d'objet de récompense, pris dans le catalogue des objets personnels ;
- le délai de livraison, la durée de validité d'une demande non prise et la période de déclenchement ;
- la contrainte sur les stations : demandeur et destinataire dans deux stations différentes.

QC-R2. Une étape n'est franchie que par une primitive : accepter (contracter), remettre (transférer une valeur). Le passage du temps (échéance, expiration) est déclenché par le monde. Aucune étape n'est une action scriptée.

QC-R1 bis (choix de JF du 2026-12-24). Quatre autres gabarits suivent les mêmes règles, avec ces seules différences :

- **objet demandé** : le demandeur cherche un objet courant et l'attend à sa station. Le joueur l'achète, le trouve ou donne le sien. Une demande prise n'est remplacée qu'au tirage suivant, pour qu'on ne puisse pas acheter et revendre sans fin dans le même hall ;
- **colis et réponse** : le destinataire du colis confie une réponse (étape `answered`), à rapporter au demandeur. La récompense n'est due qu'au retour ; le délai couvre les deux trajets ;
- **contrat de chasse** : aucun objet ; il faut repousser une bande près du lieu indiqué (`specs/noyau/interception.md`, section 3). Il se prend au guichet de police, ou auprès d'une personne du hall là où il n'y en a pas. La somme est due par l'État du lieu, et plus élevée : une tourelle est nécessaire. Une seule offre par lieu d'un État, renouvelée une fois par jour de jeu. Valeurs : CHOIX FICTIF ; sommes de 500 à 800 crédits validées par JF le 2026-12-24 ;
- **transport discret** : de la contrebande à livrer dans un État qui l'interdit, payée plusieurs frets ordinaires (`specs/noyau/contrebande-et-douane.md`).

Pour les autres gabarits, la récompense est un objet ou une petite somme, annoncée avec la demande et nettement inférieure à une commission. La somme est versée par le compte de la station du demandeur, les habitants n'ayant pas de compte. Un échec ne coûte que la quête.

### 3.2 Déclenchement et matérialisation

QC-R3. Chaque station éligible a toujours au moins une demande ouverte. À chaque période de déclenchement, et dès le premier tick du monde, le moteur tire à compteur (racine de hasard, station, période, type de tirage « quête ») le nombre de demandes ouvertes visé, entre 1 et le maximum du gabarit, et publie les demandes manquantes. La récompense de chaque demande (sa qualité pour le joueur) est tirée à part.

QC-R4. Quand une demande est publiée, le moteur matérialise deux habitants :

- le demandeur, tiré de la cohorte des habitants de la station ;
- le destinataire, tiré de la cohorte d'une autre station choisie par tirage à compteur parmi celles que le gabarit autorise.

Chacun reçoit un identifiant d'entité issu du compteur d'identifiants générés, un nom tiré des listes de noms de sa population, et une affiliation à sa station. La cohorte d'origine perd un habitant : l'effectif total est conservé.

QC-R5. Un habitant matérialisé persiste tant que la quête qui l'a fait naître est ouverte. Ce qu'il devient ensuite n'est pas réglé ici (§ 2).

### 3.3 Proposition au hall

QC-R6. Le demandeur se tient à l'accueil public de sa station tant que la demande est ouverte. Le serveur ne communique au client du joueur sa présence et l'existence de sa demande que si le personnage se trouve dans ce hall (A15).

QC-R7. Le client affiche un indice visuel sur le demandeur (choix d'affichage du client, hors noyau). La touche d'interaction ouvre le texte de la demande (clé de l'étape `offered`, paramétrée par le nom du destinataire, la station et le délai) et deux choix : Accepter, Refuser.

QC-R8. Refuser ne change rien au monde : la demande reste ouverte pour d'autres. Le refus n'émet aucun fait ; le client ne repropose pas la demande au même personnage pendant la visite (état local du client).

### 3.4 Acceptation

QC-R9. Accepter est une intention `quest.accept` du personnage, validée par le validateur d'intentions. Elle est refusée si :

- la demande n'est plus ouverte (déjà prise, expirée) ;
- le personnage n'est pas dans le hall du demandeur ;
- le demandeur n'est plus présent (mort ou parti) ;
- l'inventaire porté du personnage ne peut pas recevoir le colis (limite d'objets portés, `capacites-des-objets.md`, règle 6).

QC-R10. Acceptée, l'intention produit dans le même fait atomique :

- la création d'une instance d'objet personnel du type colis, propriétaire : le demandeur, localisation : portée par le personnage ;
- l'échéance de livraison : tick d'acceptation plus le délai du gabarit ;
- le passage de la demande à l'étape `accepted`.

Le colis n'est pas une cargaison : il ne passe ni par la soute ni par le marché.

### 3.5 Remise et récompense

QC-R11. Remettre est une intention `quest.deliver` du personnage, validée si :

- la quête est à l'étape `accepted` et l'échéance n'est pas dépassée ;
- le personnage est dans le port de la station du destinataire (dans l'une de ses pièces) et le destinataire y est présent ;
- le personnage porte le colis de la quête.

QC-R12. Validée, l'intention produit dans le même fait atomique :

- le transfert du colis : propriétaire et détenteur deviennent le destinataire ;
- la création d'une instance de l'objet de récompense, propriétaire et détenteur : le personnage ;
- le passage de la quête à l'étape `delivered`.

QC-R13. L'objet de récompense est désigné par le gabarit. Quand le gabarit en propose plusieurs, un tirage à compteur (quête, type de tirage « récompense ») choisit lequel. Le destinataire le possède dans le récit ; dans cette tranche, l'objet est créé à la remise (§ 7).

QC-R14. Si le destinataire est mort ou a quitté sa station, la remise est impossible et il n'y a pas de récompense. La quête reste à l'étape `accepted` jusqu'à son échéance.

### 3.6 Expiration et échec

QC-R15. Une demande non prise à la fin de sa durée de validité expire : le monde émet `quest.request.expired`. Le demandeur cesse de se tenir à l'accueil.

QC-R16. Une quête acceptée dont l'échéance est atteinte sans remise échoue : le monde émet `quest.request.failed`. Le colis reste la propriété du demandeur et reste porté par le personnage. Rien d'autre ne se produit (§ 7).

QC-R17. Après l'échec, remettre le colis au destinataire n'est plus une étape de la quête. Le personnage peut toujours le transférer comme tout objet personnel quand l'échange entre personnages existera ; cette tranche ne le permet pas.

### 3.7 Monde sans joueur

QC-R18. Le mécanisme ne dépend d'aucun joueur : les demandes naissent, expirent et matérialisent leurs habitants même si aucun joueur n'est connecté. La prise de la quête par un PNJ est hors de cette tranche (§ 7).

## 4. Faits proposés

Termes à ajouter au glossaire avant le code : quête (Quest), gabarit de quête (QuestTemplate), demande (QuestRequest), demandeur (Requester), destinataire (Recipient), colis (Parcel). Matérialisation (`Materialization`) existe déjà.

| Type | Émetteur | Rôle |
|---|---|---|
| `definition.quest_template` | importation des catalogues | Fait de définition d'un gabarit (QC-R1). |
| `npc.individual.materialized` | moteur du monde | Un habitant nommé est tiré d'une cohorte : id, nom, station, cohorte d'origine (QC-R4). |
| `quest.request.published` | moteur du monde | Demande ouverte : gabarit, demandeur, destinataire, station, fin de validité (QC-R3). |
| `quest.request.accepted` | validateur d'intentions | Acceptation par un personnage : instance du colis, échéance (QC-R10). |
| `quest.parcel.delivered` | validateur d'intentions | Remise : transfert du colis, instance de récompense (QC-R12). |
| `quest.reply.entrusted` | validateur d'intentions | Colis remis, réponse confiée au joueur à rapporter au demandeur (QC-R1 bis). |
| `quest.hunt.fulfilled` | validateur d'intentions | Bande du contrat repoussée au lieu indiqué ; la somme est due par l'État (QC-R1 bis). |
| `quest.request.expired` | moteur du monde | Demande non prise à la fin de sa validité (QC-R15). |
| `quest.request.failed` | moteur du monde | Échéance atteinte sans remise (QC-R16). |

Les schémas déclarent `x-emitters` et `x-kinds`. Le format des faits est versionné. Les faits portent des identifiants et des clés de texte, jamais de texte.

Lecture par le client :

- le Datapad liste la quête acceptée parmi les engagements du personnage (destinataire, station, échéance) et produit une notification à chaque fait `quest.*` qui concerne le personnage ;
- le hall affiche le demandeur et son indice visuel tant que la demande est ouverte ;
- hors comptoir et hors hall, le Datapad n'accepte aucune quête (règle R5 du Datapad).

## 5. Invariants

- QC-I1. Conservation des habitants : la somme des effectifs des cohortes et des habitants matérialisés ne change pas à la matérialisation.
- QC-I2. Un colis a toujours un seul propriétaire et une seule localisation.
- QC-I3. Une quête est à une seule étape à la fois ; les sorties `expired`, `failed`, `delivered` sont terminales.
- QC-I4. Une récompense est créée au plus une fois par quête, et seulement avec `quest.parcel.delivered`.
- QC-I5. Une station a au plus une demande ouverte par gabarit.
- QC-I6. Reproductibilité : même racine de hasard et mêmes faits d'entrée donnent les mêmes demandes, les mêmes habitants et les mêmes récompenses (un test par fonction de simulation).

## 6. Critères d'acceptation

Le `.feature` proposé est `specs/noyau/quete-du-colis-personnel.feature`. Après validation, il sera déplacé dans `crates/kernel/tests/features/`.

## 7. Simplifications provisoires

Chaque simplification est marquée `provisoire` dans les données, avec le phénomène qui la remplacera, et étiquetée `@simplification` dans le `.feature`.

| Simplification | Phénomène qui la remplacera |
|---|---|
| Une demande non prise expire. | Prise en charge par un PNJ transporteur, qui livre ou échoue selon les règles de déplacement. |
| L'échec n'a aucune conséquence. | Plainte du demandeur, réputation auprès de la station, poursuite si le colis est gardé. |
| L'objet de récompense est créé à la remise. | Objet tiré des possessions du destinataire. |
| Fréquence, délai, validité et liste des récompenses sont des CHOIX FICTIF de catalogue. | Fréquence tirée des besoins des habitants (liens familiaux, commerce privé). |
| Le refus ne laisse aucune trace dans le monde. | Mémoire du demandeur dans les relations entre personnages. |

Valeurs de catalogue proposées pour le premier gabarit, statut CHOIX FICTIF, provisoires :

| Valeur | Proposition |
|---|---|
| Période de déclenchement | 1 heure de jeu par station |
| Offres maximales par station | 3 |
| Validité d'une demande non prise | 5 jours |
| Délai de livraison | 20 jours |
| Récompenses possibles | une montre ancienne, une écharpe tissée, un carnet relié |
| Stations du destinataire | toute autre station de la tranche |

## 8. Choix validés par JF

Le 2026-12-18 :

- forme : mini-scénario, gabarits simples (étapes fixes, texte à chaque étape) ;
- premier gabarit : colis personnel ; première récompense non monétaire : un objet ;
- calendrier : dérogation de phase immédiate ;
- demandeur et destinataire : habitants matérialisés depuis les cohortes, persistants tant que la quête vit ;
- proposition : en parlant au demandeur dans le hall, avec Accepter ou Refuser ;
- récompense : remise par le destinataire à la remise du colis ; pas de récompense si le destinataire est mort ou parti ;
- échec : échec, rien d'autre (simplification provisoire).

- le colis est un objet personnel porté, pas une cargaison ;
- une demande non prise expire (simplification provisoire) ;
- les valeurs du § 7.
