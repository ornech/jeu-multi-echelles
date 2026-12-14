# Observatoire web de Sillage

- **Statut** : proposée
- **Date** : 2026-12-08
- **Périmètre** : observatoire web complet en interface, avec données
  disponibles au premier incrément et indisponibilités explicites
- **Dépendances** : `specs/noyau/projection-macroscopique.md`,
  `specs/noyau/outil-observation-courbes.md`,
  `specs/noyau/squelette-protocole.md`
- **Complète** : les projections et les vues devront être étendues par une
  spécification propre à chaque incrément

## 1. Objet

Fournir un observatoire web léger, lancé avec Python et Flask, qui consulte les
projections produites par les composants Rust et permet de tester une première
boucle économique sans Godot.

L'observatoire n'est ni un moteur, ni un serveur de jeu, ni une seconde
simulation. Python ne possède ni `LiveState`, ni `FactLog`, ni registre
économique, ni règle de calcul. Il met en forme les réponses du serveur Rust,
signale les champs absents et transmet les intentions du mode joueur.

Le premier incrément livre toutes les rubriques de navigation demandées, une
navigation utilisable et une boucle économique réelle. Les pages dont la
projection n'existe pas restent explicitement marquées indisponibles ; leur
projection et leur comportement sont reportés à des spécifications séparées.

## 2. Deux modes strictement séparés

### 2.1 Observateur privilégié

Le mode est un accès de développement local ou authentifié distinct du compte
joueur. Il reçoit la projection réelle autorisée par l'interface Rust dédiée à
l'observatoire, avec son tick atteint, son identifiant de lieu, ses valeurs de
marché et les éléments effectivement maintenus par le noyau.

Il peut consulter les événements du FactLog dans la forme prévue par cette
interface d'observation. Il ne peut pas écrire dans le monde, avancer le monde
par une voie différente du serveur, ni injecter un fait.

La distinction d'accès est vérifiée côté Rust. Un paramètre envoyé par Flask ne
peut jamais transformer une session joueur en observateur privilégié.

### 2.2 Joueur

Le mode joueur utilise les messages et les contrôles du protocole existant. Il
ne reçoit que les vues de son personnage et ne transmet que des intentions.
L'interface affiche les absences de données comme une absence de perception ;
elle ne les remplace pas par la valeur réelle retournée au mode observateur.

Le premier incrément expose la liste des intentions déjà acceptées par le
serveur et permet de soumettre l'intention économique couverte par une
spécification validée. Toute autre intention est indisponible, jamais simulée
par Python.

## 3. Architecture

Les composants sont séparés :

1. **serveur Rust** : autorité, avance du monde, projections et validation ;
2. **adaptateur Flask** : transport, sérialisation, sélection de page et
   traduction des valeurs reçues ;
3. **HTML/CSS/JavaScript** : affichage, filtres, navigation et graphiques ;
4. **données** : lues par Rust selon le chemin de chargement existant.

L'adaptateur Python ne lit pas directement `data/` pour fabriquer une vue et
ne charge pas de copie de l'état. Il utilise une interface Rust stable,
versionnée et structurée en JSON, ou le protocole WebSocket existant lorsque
celui-ci porte déjà la vue requise. Une projection manquante doit être ajoutée
au noyau et au serveur avant d'être consommée par Flask.

Les réponses comportent le tick atteint et un indicateur de provenance
`projection` ou `unavailable`. L'interface affiche le code de l'information
indisponible et son périmètre ; elle n'invente ni valeur, ni nom, ni relation.

## 4. Premier incrément livré

### 4.1 État général

La page d'accueil montre :

- tick atteint et région ;
- liste des stations réellement renvoyées ;
- nombre de lignes de marché ;
- liens vers les stations, marchandises, contrats et vaisseaux quand leurs
  identifiants sont fournis ;
- dernière actualisation et état de connexion ;
- blocs indisponibles pour les projections absentes.

Les rubriques globales suivantes ont chacune une route et un emplacement dans
la navigation, même lorsque leur projection est reportée : implantations,
économie, contrats, flottes et cargaisons, organisations, relations
diplomatiques, événements du FactLog, personnage et intentions.

### 4.2 Station

La page d'une station réutilise la projection macroscopique acceptée et montre,
sans recalcul autre que l'affichage :

- identité et rattachement politique s'ils sont présents ;
- effectifs agrégés ;
- organisations présentes si la projection les fournit ;
- stock, prix, production déclarée, consommation de référence et flux
  effectivement appliqués ;
- capacité lorsqu'elle est fournie ;
- moyens de livraison connus et contrats de livraison exposés par le serveur ;
- courbes historiques lorsque le FactLog ou une projection de séries les
  fournit.

Déficit, excédent, autonomie, tension, importation, exportation et évolution
ne sont affichés que s'ils sont fournis par Rust. Une absence n'est pas
transformée en zéro.

### 4.3 Navigation et comparaison

Les liens sont des identifiants reçus du serveur. Un filtre est local seulement
lorsqu'il ne change pas la donnée affichée. Une comparaison entre stations
demande une projection contenant les stations comparables ; elle ne fusionne
pas des réponses joueur et observateur.

Le premier incrément permet de comparer deux stations sur les séries de stock
et de prix disponibles. Les autres indicateurs sont annoncés indisponibles.

### 4.4 FactLog et personnage

Le mode observateur montre les événements réellement exposés par l'interface
d'observation, dans leur ordre et avec leur tick. Le mode joueur montre les
vues du personnage et les refus du protocole, jamais les faits internes.

La page personnage du mode joueur montre l'état perçu et le formulaire
d'intention. La page personnage du mode observateur est indisponible tant
qu'une projection dédiée n'est pas spécifiée.

## 5. Actualisation

La page est chargée par Flask puis actualisée périodiquement par JavaScript.
Chaque lecture demande une projection au serveur Rust ; Python ne conserve pas
un état économique entre deux lectures. Le tick de la réponse est affiché.

Une réponse échouée, périmée ou partielle devient un état d'erreur visible.
L'interface ne rejoue pas localement la dernière réponse pour masquer une
erreur.

## 6. Projections nécessaires

La projection macroscopique existante couvre déjà une implantation et doit
rester la source des stocks, prix, flux, effectifs et moyens de livraison.
Avant la livraison de chaque page, les projections suivantes doivent être
traitées séparément :

| Vue demandée | Situation au premier incrément |
|---|---|
| stations et marché | projection macroscopique existante, à étendre à la liste autorisée |
| contrats de livraison | interface serveur existante, à vérifier avec la projection de station |
| vaisseaux et cargaisons | vues serveur existantes, détail global à spécifier |
| organisations | données présentes seulement là où une projection les expose |
| relations diplomatiques | projection dédiée nécessaire |
| tensions | projection dédiée nécessaire ; aucun calcul Flask |
| historique des prix et stocks | série ou lecture historique Rust nécessaire |
| FactLog privilégié | interface d'observation dédiée nécessaire |
| personnage et intentions | protocole joueur existant ; nouvelles intentions à spécifier |

Cette table est un registre d'indisponibilités, pas une autorisation de les
implémenter implicitement.

## 7. Première boucle économique complète

La procédure de démonstration doit utiliser les données existantes du monde de
départ et le serveur Rust :

1. lancer le serveur sur le monde de départ ;
2. lancer Flask en mode observateur privilégié ;
3. relever le tick et une station source et une station destinataire ;
4. relever stock, prix, production, consommation et flux par la projection ;
5. soumettre, en mode joueur, l'intention couverte par le contrat de
   ravitaillement validé ;
6. laisser le serveur avancer jusqu'à l'échéance réelle ;
7. actualiser l'observatoire ;
8. vérifier dans Rust, puis dans l'interface, le stock et le prix après
   l'application du flux ;
9. vérifier que le mode joueur ne voit pas la vérité privilégiée hors de sa
   perception ;
10. vérifier par rejeu que les mêmes réponses produisent les mêmes courbes.

La commande de développement est :

```text
python3 -m observatory
```

Le module est lancé depuis un environnement virtuel Python local déclaré par
le livrable. Il ne doit pas démarrer une simulation parallèle ni fabriquer un
monde de démonstration.

## 8. Invariants et critères

- `OW-I1` Python n'écrit aucun fait et ne modifie aucun état Rust.
- `OW-I2` deux lectures du même tick et du même accès donnent la même réponse
  canonique.
- `OW-I3` le mode joueur ne reçoit aucune donnée réservée au mode observateur.
- `OW-I4` aucune valeur économique n'est calculée hors Rust.
- `OW-I5` toute donnée absente est signalée `Unavailable`.
- `OW-I6` aucun affichage n'utilise de donnée fictive.
- `OW-I7` l'actualisation affiche le tick de sa réponse.
- `OW-I8` une intention part par le protocole Rust et son refus est affiché
  sans transformation en succès.

| Identifiant | Vérification |
|---|---|
| `OW-T01` | l'accueil affiche le tick et les stations réellement fournis |
| `OW-T02` | stocks et prix égalent la projection Rust à un tick donné |
| `OW-T03` | deux lectures identiques donnent un JSON et un affichage identiques |
| `OW-T04` | un champ absent est annoncé indisponible et n'est pas affiché à zéro |
| `OW-T05` | un joueur ne reçoit pas une valeur réservée à l'observateur |
| `OW-T06` | une intention refusée ne produit aucune écriture Flask |
| `OW-T07` | la boucle de ravitaillement est vérifiée avant et après l'échéance |
| `OW-T08` | le rejeu Rust restitue les mêmes points historiques |

## 9. Questions de validation

Les réponses de cadrage du 2026-12-08 sont :

1. toutes les vues demandées disposent d'une rubrique ; les données
   indisponibles sont reportées et signalées ;
2. le mode observateur privilégié est local uniquement au premier incrément ;
3. les projections Rust manquantes sont spécifiées séparément avant leur
   implémentation ;
4. la commande est `python3 -m observatory` ;
5. la boucle utilise directement le monde initial réel ; Kourou ↔ Tycho sert
   de trajet de vérification lorsque les données et le contrat existants le
   permettent.
