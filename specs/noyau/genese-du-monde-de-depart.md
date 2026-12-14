# Composant : genèse du monde de départ (état zéro)

- Statut : validée par JF le 2026-12-03 (« je valide la spécification de la genèse »)
- Date : 2026-12-03
- Porte visée : G3
- Origine : `docs/decisions/2026-12-03-etat-zero-du-monde.md` (acceptée, points 7 et 8 confirmés par JF le 2026-12-03) ; `docs/decisions/2026-12-03-attente-et-docks.md` (acceptée) ; plan de remise en cohérence de `docs/feuille-de-route.md` (section « Écart à la méthode constaté le 2026-12-03 »)
- Remplace : `specs/noyau/chargeur-du-monde-de-depart.md`
- Modifiée par : `docs/decisions/2026-12-03-cohortes-du-depart.md` (conseils de la ceinture, catégories et cohortes du départ)
- Suppose : `specs/noyau/etats-marines-et-attitudes-de-depart.md` (validée), `specs/noyau/classes-du-monde-de-depart.md`, `specs/noyau/pnj-du-monde-de-depart.md`, `specs/noyau/controles-des-donnees-du-monde.md` (validée), `specs/noyau/journal-et-instantanes.md` (validé), `specs/noyau/hasard-a-compteur.md` (validé)

## 1. Objet

Faire exister le monde de départ (300 000 habitants, 2 355 organisations, leurs vaisseaux et leurs équipages) dans le noyau au tick 0, sans fait de création, puis le laisser évoluer par des faits. Le monde de départ remplace progressivement le monde de référence.

Hors périmètre : la préhistoire par graines (elle vient quand la genèse fonctionne, point 6 de la décision) ; le passage d'un effectif agrégé à un personnage individualisé en cours de partie ; le stockage durable de l'état zéro hors des fichiers de départ ; les comportements des organisations (attitudes et règles d'engagement sont posées, pas encore appliquées).

## 2. Chaîne d'import

```
data/catalogue/            ──► faits de définition (inchangé) ─────────────┐
data/monde-depart/*.toml   ──► starting_world : développement des TOML     │
                               en lignes des tables de schemas/tables/     │
                           ──► world : contrôles des tables (QD) ──► état zéro ──► noyau
                                                                            │
                                                     region.checkpointed ◄──┘ (empreinte)
```

1. **Catalogue.** `world` lit `data/catalogue/` et produit les faits de définition, inscrits au tick 0 comme aujourd'hui (décision, point 7).
2. **Développement.** `starting_world` lit les six fichiers de `data/monde-depart/` et les développe en **lignes des tables existantes** : `lieu`, `organisation`, `vaisseau`, `cohorte`, `personnage`, `etre_envers`, `regle_d_engagement`, et les tables de rattachement que ces lignes exigent. Les 2 339 organisations engendrées le sont par le hasard à compteur (racine, type, rang, tirage), comme aujourd'hui. Son format de faits propre (`place.creation`, `organization.creation`…) disparaît.
3. **Contrôle.** `world` contrôle ces lignes avec les contrôles des données du monde (`controles-des-donnees-du-monde.md` : types, clés, références, unités, statuts) et les contrôles propres au départ (section 5).
4. **Import.** `world` remet au noyau l'état zéro : la liste des objets, sans fait. Le noyau les fait entrer dans l'état courant (`LiveState`) d'un bloc (`import_zero_state`), après ses propres contrôles structurels (identifiants uniques, références existantes, catalogue défini).
5. **Point de contrôle.** Le noyau inscrit aussitôt un fait `region.checkpointed` au tick 0, qui porte l'empreinte de l'état (catalogue et objets). Le FactLog contient alors les faits de définition puis ce point de contrôle ; tout fait ultérieur s'enchaîne après lui.

Le noyau ne lit aucun fichier. `starting_world` ne dépend pas du noyau.

## 3. Ce que contient l'état zéro, premier palier

| Objet | Source | Nombre attendu | Remarque |
| --- | --- | --- | --- |
| Lieux | `lieux.toml`, à corriger | capitales, stations et relais validés le 2026-12-02, 12 établissements secondaires, 4 habitats de la ceinture | 329 docks après réduction de Kourou à 20 et Lagrange à 15 pour réserver les emprises ; habitats : `2026-12-14-docks-des-habitats-et-des-mines.md`, proposée |
| États | `etats.toml` | 8 | organisation de type `etat`, siège dans un lieu |
| Marines | `etats.toml` | 4 | organisation de type `marine`, rattachée à son État |
| Conseils | `etats.toml` | 4 | organisation de type `administration`, au pouvoir dans les établissements de la ceinture sans État (`2026-12-03-cohortes-du-depart.md`) |
| Organisations engendrées | `peuplement.toml` | 2 339 | type, famille, siège, effectif |
| Vaisseaux | `peuplement.toml`, `etats.toml` | somme des `vaisseaux_total` et `marine_vaisseaux` | classe, préréglage, propriétaire, immatriculation, à quai ou en attente |
| Personnages | membres des équipages | 25 000, chaque vaisseau entre le minimum et le maximum de sa classe, six pour un équipage indépendant | nom, métier, organisation, à bord de son vaisseau |
| Effectifs agrégés | le reste | 300 000 moins les personnages | une cohorte par établissement, dans la catégorie de l'organisation au pouvoir, sans double compte (`2026-12-03-cohortes-du-depart.md`) |
| Attitudes | `attitudes.toml` | ~15 | table `etre_envers` |
| Règles d'engagement | `familles.toml`, `attitudes.toml` | une série par organisation | table `regle_d_engagement` ; posées, non appliquées |

**Vaisseaux.** Chaque vaisseau reçoit :
- une **classe** et son **préréglage** du catalogue, par le tirage selon la masse de coque validé le 2026-12-02 (`classes-du-monde-de-depart.md`), au hasard à compteur, avec les paramètres de `2026-12-03-lieux-et-classes-du-depart.md` (rang, Copernic à 2 400 t, plafond Copernic et Terechkova) ;
- ses systèmes et modules, ceux du préréglage, et son réservoir plein (`2026-12-03-lieux-et-classes-du-depart.md`, point 12) ;
- une **immatriculation unique** servant de nom initial, préfixée par l'organisation propriétaire (décision du 2026-12-02, point 2) ;
- une **position** : à quai sur un dock libre de l'établissement de son propriétaire, dans la limite des 117 docks occupés au départ, ou **en attente près de cet établissement** ; une classe non amarrable est toujours en attente (`2026-12-03-attente-et-docks.md`). Son lieu intérieur reste distinct.

**Personnages.** Un personnage est tiré parmi les membres de l'organisation propriétaire du vaisseau ; son métier vient du profil de l'organisation (contrôlé par le chargeur) ; son nom combine un prénom et un nom des listes de `noms-pnj.toml`, tirés par le hasard à compteur ; les homonymes sont permis ; les identifiants sont distincts. Le personnage est retiré de l'effectif agrégé de son lieu (validé le 2026-12-02).

**Journal de bord du personnage joué.** Le personnage que contrôle un compte détient les droits d'un Logbook dont l'exemplaire original est posé sur son propre vaisseau ; aucun robot n'est créé. Un vaisseau n'ayant qu'un Logbook, si deux comptes contrôlent des membres du même vaisseau, seul le premier en détient un. Les autres personnages n'en ont pas. Les identifiants des Logbooks sont attribués en dernier, pour ne déplacer aucun autre identifiant. Choix de conception décidé par JF le 2026-12-12 : sans lui, la lecture du Logbook par le joueur est refusée (`logbook.reader_not_rights_holder`).

**Effectifs agrégés.** Par lieu : habitants du lieu moins les personnages qui y sont ; les personnages étant à bord des vaisseaux, c'est l'effectif de l'établissement. Leur somme plus le nombre de personnages vaut 300 000. Chaque organisation au pouvoir a une catégorie de population, aux paramètres provisoires de `etats.toml` (`2026-12-03-cohortes-du-depart.md`).

## 4. Rejeu, redémarrage et audit

- **Redémarrage.** Le serveur réimporte l'état zéro depuis les fichiers et la même racine de hasard : il obtient le même état, donc la même empreinte au point de contrôle du tick 0, puis rejoue le FactLog conservé après ce point.
- **Rejeu.** Il part de l'état zéro (instantané du tick 0) et applique les faits postérieurs au point de contrôle. Le FactLog seul ne suffit plus (décision, point 8).
- **Audit.** Réimporter l'état zéro et comparer l'empreinte à celle du fait `region.checkpointed` du tick 0 : une différence est un refus explicite (fichiers changés depuis la genèse, ou racine différente), jamais un monde chargé en silence.
- Aucun format de stockage de l'état zéro n'est fixé ici : les fichiers de départ et la racine suffisent à le reconstruire, l'empreinte prouve qu'il est le même.

## 5. Contrôles et refus

Un refus porte un motif stable et nomme la donnée fautive ; aucun monde partiellement importé n'est présenté comme valide.

Contrôles conservés du chargeur actuel : total des habitants, total des organisations, profils de métiers, listes de noms (aucun chiffre), lieu de siège, organisation nommée inconnue, effectifs civils négatifs, équipage indépendant sans vaisseau.

Contrôles ajoutés :
- classe et préréglage existants au catalogue pour chaque type qui a des vaisseaux ;
- effectif de l'organisation suffisant pour armer tous ses vaisseaux à l'effectif minimal de leur classe ;
- immatriculations uniques ;
- au plus un vaisseau par dock, nombre de docks de chaque établissement respecté, 117 vaisseaux à quai, aucune classe non amarrable à quai ;
- attitudes et règles d'engagement entre organisations existantes, niveaux de l'échelle connus.

## 6. Monde de référence

Le chemin actuel du monde de référence (tables → faits de création → `Kernel::from_genesis`) reste **inchangé** : ses tests restent valables. Le serveur démarre sur le monde de départ dès le premier palier (Q4). La migration des tests vers le monde de départ, et des stations du monde de référence (relais, colonie, marché, ravitaillement, dépannage) vers celui-ci, fait l'objet d'une spécification ultérieure.

## 7. Garanties à traduire en tests et scénarios

| Repère | Garantie |
| --- | --- |
| GE-T01 | Les mêmes fichiers et la même racine donnent le même état zéro, donc la même empreinte au point de contrôle du tick 0. |
| GE-T02 | Le FactLog après la genèse contient les faits de définition du catalogue puis un seul `region.checkpointed`, et aucun fait de création d'objet du monde de départ. |
| GE-T03 | L'état zéro contient 8 États, 4 marines, 2 339 organisations engendrées, les vaisseaux annoncés et 300 000 habitants (personnages et effectifs agrégés), sans double compte. |
| GE-T04 | Chaque vaisseau a une classe et un préréglage du catalogue, une immatriculation unique et son réservoir plein ; 117 sont à quai, au plus un par dock, les autres en attente près de l'établissement de leur propriétaire. |
| GE-T05 | Chaque vaisseau a un équipage entre le minimum et le maximum de sa classe, 25 000 au total ; un équipage indépendant a six membres ; chaque personnage a un métier du profil de son organisation, un nom sans chiffre, et est à bord de son vaisseau. |
| GE-T06 | Un contrôle violé (section 5) refuse tout l'import avec son motif ; le noyau reste vide. |
| GE-T07 | Après la genèse, un fait ordinaire (par exemple un départ de vaisseau) s'applique à un objet de l'état zéro comme à un objet créé par un fait. |
| GE-T08 | L'audit réimporte l'état zéro et retrouve l'empreinte ; des fichiers modifiés donnent un refus explicite. |
| GE-T09 | `starting_world` ne produit que des lignes de tables ; tout fait que `world` remet au noyau a son schéma dans `schemas/facts/` (garde du 2026-12-03). |
| GE-T10 | Chaque personnage contrôlé par un compte détient un Logbook dont l'original est sur son vaisseau ; aucun autre personnage n'en détient ; sans robot, le Logbook se lit par son titulaire. |

Les scénarios, validés par JF le 2026-12-03, sont dans `crates/kernel/tests/features/genese_du_monde.feature` ; ils remplacent `monde_de_depart.feature` (non validé) et `affectation_initiale_pnj.feature` (validé par JF le 2026-12-02, retiré avec son accord le 2026-12-03). `creation_sans_amarrage.feature` est retiré avec l'accord de JF (`2026-12-03-attente-et-docks.md`). Le noyau seul ne développe pas le monde de départ : ces scénarios sont exécutés par le harnais du paquet `world` (`cargo test -p world --test acceptance`, mêmes conventions pour `@wip`), et le harnais du noyau les écarte.

## 8. Questions à JF

Toutes les questions sont tranchées : `2026-12-03-attente-et-docks.md`, `2026-12-03-lieux-et-classes-du-depart.md` (dont Q6 et Q7) et la réponse Q4 (serveur sur le monde de départ dès le premier palier). Reste la validation de la présente spécification par JF.
