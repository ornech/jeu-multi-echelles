# Glossaire du domaine

Français (documents) → anglais (code). Règles : `docs/decisions/2026-11-20-glossaire.md`.
Un terme est ajouté ici avant d'être utilisé dans le code.

## Faits, temps, synchronisation

| Français | Anglais |
| --- | --- |
| fait | `Fact` |
| fait du monde / de perception / système / d'administration | `WorldFact` / `PerceptionFact` / `SystemFact` / `AdminFact` |
| fait de compensation | `CompensatingFact` |
| canal de faits | `FactChannel` |
| journal de faits | `FactLog` |
| état courant (tout ce que le noyau déduit des faits, tenu en mémoire, égal à leur rejeu) | `LiveState` |
| faits relus (compteur du support de test) | `reread_facts` |
| FactLog d'une région avec son état courant (seul chemin d'écriture du noyau) | `LiveLog` |
| instantané | `Snapshot` |
| état zéro (objets du monde de départ importés au tick 0 sans fait de création, `docs/decisions/2026-12-03-etat-zero-du-monde.md`) | `ZeroState` |
| import de l'état zéro (entrée des objets dans l'état courant, contrôlée d'un bloc) | `import_zero_state` |
| fait de l'état zéro (objet de l'état zéro sous la forme du fait qui l'aurait créé, au tick 0, jamais inscrit ; suivi par un rejeu avant le FactLog) | `of_zero_state` |
| monde de départ (monde développé depuis `data/monde-depart/`, celui que lance le serveur) | `starting world` |
| histoire du monde de départ (histoire calculée depuis l'état zéro, `specs/noyau/histoire-du-monde-de-depart.md`) | `starting history` |
| en-tête de journal | `JournalHeader` |
| point de contrôle | `Checkpoint` |
| chargement ancré (instantané authentifié par le point de contrôle et la suite) | `load_anchored` / `AnchoredLoad` |
| préfixe (faits antérieurs au point de contrôle) | `Prefix` |
| état de vérification du préfixe (engagé, non vérifié) | `PrefixStatus` |
| vérification du préfixe (de l'en-tête au `prev_hash` du point de contrôle) | `verify_prefix` |
| suite (faits postérieurs au point de contrôle) | `Suffix` |
| suppression des anciens faits (module) | `retention` |
| série (totaux entiers par clé et par période, qu'une règle déclare et que le noyau tient) | `Series` |
| déclaration de série d'une règle | `SeriesDeclaration` |
| identité d'une série (type de fait, clés, valeur, poids, période) | `SeriesId` |
| période d'une série | `period` |
| fenêtre (nombre de périodes passées qu'une règle lit) | `window` |
| périodes couvertes (périodes complètes de la fenêtre) | `covered periods` |
| comportement devant une série incomplète : attendre / partiel | `Incomplete::Wait` / `Incomplete::Partial` |
| montant / quantité / poids d'une série | `amount` / `quantity` / `weight` |
| passé détruit (faits d'une période réclamée que la durée de garde permettait de supprimer) | `destroyed past` / `SeriesPastDestroyed` |
| résumé d'une suppression (nombre de faits retirés et faits qu'aucune série ne garde) | `Deletion` |
| faits non gardés (faits d'un type, détruits sans qu'aucune série les garde) | `UnstoredFacts` |
| fait conservé (acte d'un personnage, ou fait d'une sorte conservée) | `kept fact` |
| fait ordinaire (tout autre fait, supprimable) | `ordinary fact` |
| sorte de faits conservée (type de fait, motif comptable facultatif) | `KeptSort` |
| durée de garde des faits ordinaires (temps du monde dans le noyau) | `retention duration` |
| empreinte de la mémoire (empreinte chaînée des faits conservés) | `memory fingerprint` |
| partie continue (du FactLog après suppression, chaînée jusqu'à la tête) | `continuous part` |
| instantané du noyau (état d'un noyau à un point de contrôle) | `KernelSnapshot` |
| instantané vérifié (condition de toute suppression) | `VerifiedSnapshot` |
| restauration (noyau repris depuis un instantané et le FactLog) | `restore` |
| tête attendue (empreinte de chaîne fournie par l'appelant) | `ExpectedHead` |
| empreinte (SHA-256 d'une sérialisation canonique) | `Digest` |
| émetteur | `Emitter` |
| intention (requête d'un acteur) | `Intent` |
| validateur d'intentions | `IntentValidator` |
| tick | `Tick` |
| temps du monde | `WorldTime` |
| région | `Region` |
| zone de réseau | `NetworkZone` |
| bulle (scène jouée à vitesse humaine) | `Bubble` |
| bulle tactique | `TacticalBubble` |
| lookahead | `Lookahead` |
| projection (vue de lecture) | `Projection` |
| observatoire web (interface de consultation et d'essai hors moteur) | `WebObservatory` |
| observateur privilégié (accès de développement à la projection réelle) | `PrivilegedObserver` |
| mode joueur (accès limité aux perceptions et aux intentions) | `PlayerMode` |
| indisponible (information non fournie par une projection) | `Unavailable` |
| boucle économique (avance, production, consommation, flux, prix et consultation) | `EconomicLoop` |
| magasin de projections du client | `WorldStore` |
| panneau de contrôle | `ControlPanel` |
| contrôle de panneau | `PanelControl` |
| réconciliation d'affichage | `DisplayReconciliation` |

## Simulation et connaissance

| Français | Anglais |
| --- | --- |
| régime temporel | `TemporalRegime` |
| dissipation / accumulation / amplification | `Decay` / `Accumulation` / `Amplification` |
| demi-vie (d'une dissipation) | `HalfLife` |
| ancrage (valeur et instant d'une dissipation, fixés par un fait) | `Anchor` |
| état de dissipation (ancrage et demi-vie) | `DecayState` |
| compteur d'évaluations (hors état et hors empreinte) | `EvaluationCounter` |
| refus de calcul de dissipation / d'accumulation | `DecayError` / `AccumulationError` |
| table des constantes `2^(−2^(−j))` de la dissipation (constantes mathématiques) | `DECAY_TABLE` |
| module maximal d'une valeur d'ancrage (`2^40`) | `DECAY_VALUE_MAX` |
| racine de hasard (valeur initiale du hasard à compteur ; ancien « graine ») | `RandomRoot` |
| graine (suite d'actions autonome suivant un plan d'étapes, `docs/decisions/2026-11-23-mecanisme-graines.md`) | identifiant à définir avant tout code |
| tirage (hasard à compteur) | `Draw` |
| cohorte | `Cohort` |
| matérialisation (d'un individu) | `Materialization` |
| habitant matérialisé (individu nommé tiré d'une cohorte) | `MaterializedResident` |
| quête (mini-scénario à étapes fixes, `specs/noyau/quete-du-colis-personnel.md`) | `Quest` |
| gabarit de quête (donnée de catalogue décrivant les étapes d'une quête) | `QuestTemplate` |
| étape de quête | `QuestStage` |
| demande de quête (quête publiée, pas encore prise) | `QuestRequest` |
| demandeur (habitant qui publie une demande de quête) | `QuestRequester` |
| destinataire (habitant à qui la quête fait remettre un objet) | `QuestRecipient` |
| colis (objet personnel confié pour une quête) | `Parcel` |
| récompense de quête | `QuestReward` |
| croyance | `Belief` |
| perception | `Perception` |
| assertion | `Assertion` |
| graphe d'assertions | `AssertionGraph` |
| graphe de pont (pièces d'un vaisseau, portes qui les joignent avec leur coût de traversée en millimètres, sans géométrie ; généré depuis la scène du client) ; équivalent anglais proposé, à valider par JF | `DeckGraph` |
| attribution | `Attribution` |
| provenance | `Provenance` |
| fraction de provenance | `ProvenanceShare` |
| montant par affaire | `AffairAmount` |
| compte de crédits | `CreditAccount` |
| obligation (créance et dette) | `Obligation` |
| unité indivisible | `IndivisibleUnit` |
| échelle d'affichage | `DisplayScale` |
| instrument d'audit | `AuditInstrument` |
| affaire | `Affair` |
| norme | `Norm` |
| réputation | `Reputation` |

## Actions et ordres

| Français | Anglais |
| --- | --- |
| primitive d'action | `ActionPrimitive` |
| signal | `Signal` |
| ordre | `Order` |
| ordre permanent | `StandingOrder` |
| intention du commandement | `CommanderIntent` |
| compte rendu | `Report` |
| compte rendu de compréhension | `ConfirmationBrief` |
| arbitre | `Arbiter` |

## Acteurs et organisations

| Français | Anglais |
| --- | --- |
| personnage | `Character` |
| compte d'un joueur (identifiant opaque, contrôle un personnage) | `account` |
| partie (fichier `partie.toml` du monde de départ : racine et comptes) | `game` |
| situation d'un compte (`a_quai` ou `en_attente` : vaisseau de son personnage amarré à l'établissement ou en attente près de lui) | `Situation` |
| joueur | `Player` |
| PNJ | `Npc` |
| équipage | `Crew` |
| commandant de vaisseau | `VesselCommander` |
| passager | `Passenger` |
| visiteur à bord | `VesselVisitor` |
| robot assistant | `CompanionRobot` |
| journal de bord | `Logbook` |
| copie du journal du robot (notion dérivée : entrées du journal servi jusqu'à la date de synchronisation ; pas une entité) | aucun type : se calcule depuis le journal servi |
| prise d'interface | `InterfacePort` |
| protocole commun aux robots | `RobotCommonProtocol` |
| fonction de protocole | `ProtocolFunction` |
| traits de rôle | `RoleTraits` |
| base « guide » | `GuideBase` |
| fiction documentée (règle provisoire) | `DocumentedFiction` |
| transmission du journal | `LogbookTransfer` |
| organisation | `Organization` |
| statuts | `Charter` |
| fiche d'organisation | `OrganizationProfile` |
| faction | `Faction` |
| juridiction | `Jurisdiction` |
| poste | `Post` |
| fonction (à bord) | `ShipFunction` |
| compétence | `Competence` |
| qualification | `Qualification` |
| offre (de recrutement) | `JobOffer` |
| grève | `Strike` |
| recel | `Fencing` |
| règle de jeu | `GameRule` |
| source (référence) | `SourceReference` |

## Vaisseau

| Français | Anglais |
| --- | --- |
| vaisseau | `Vessel` |
| catégorie de système (fonction du vaisseau : propulsion, énergie, capteurs…) | `SystemCategory` |
| système embarqué / composant (équipement fonctionnel interchangeable monté sur un vaisseau : réacteur, propulseur, radar, transpondeur ; ancien « module de vaisseau ») | `OnboardSystem` / `Component` |
| module (espace installé à bord : module médical, lieu de vie, cabine, soute ; ancienne « installation de bord ») | `Module` |
| avant-poste | `Outpost` |
| station | `Station` |
| signature | `Signature` |
| transpondeur | `Transponder` |
| pavillon | `Flag` |
| registre | `Registry` |
| identité permanente | `PermanentId` |
| liste minimale d'équipements | `MinimumEquipmentList` |
| alarme / précaution / information | `Warning` / `Caution` / `Advisory` |
| réparation de fortune | `TemporaryRepair` |
| compte rendu de départ | `DepartureReport` |
| interception (attaque d'un vaisseau par un vaisseau pirate) | `Interception` |
| agresseur (vaisseau qui intercepte) | `Attacker` |
| torpille (munition guidée, montée dans un emplacement et consommée au tir) | `Torpedo` |
| cadence du canon (part ajoutée au nombre de tirs par seconde) | `CannonRate` |
| issue d'une interception : repoussée / échappée / cédée / perdue | `Repelled` / `Escaped` / `Surrendered` / `Defeated` |

## Installations de bord

Statut : provisoire, introduits avec `docs/decisions/2026-11-29-mfd-et-installations-de-bord.md`.

| Français | Anglais |
| --- | --- |
| MFD (écran multifonction d'un système embarqué ou d'un module) | `Mfd` |
| MFD de base (MFD d'un système embarqué, consulté à la passerelle) | `BaseMfd` |
| écran (nom déclaré par un système embarqué ou un module ; le client associe la scène) | `Screen` |
| module (espace installé à bord, qui porte son propre MFD) | `Module` |
| emplacement de système embarqué (place comptée par une classe de vaisseau pour une sorte de système embarqué) | `SystemSlot` |
| place de module (place comptée par une classe de vaisseau, qui accepte tout module) | `ModuleSlot` |
| sorte de système embarqué (ce que compte un emplacement ; chaque sorte a sa catégorie) | `SystemSort` |
| préréglage de vaisseau (systèmes embarqués et modules d'une classe ; une classe en admet plusieurs) | `VesselPreset` |
| débit de carburant (g/s, somme des propulseurs ; la masse n'influe sur rien, décision du 2026-12-11) | `fuel_flow` |
| passerelle (poste de pilotage) | `Bridge` |
| intercom (interface de bord pour appeler et consulter certaines données, sous autorisation) | `Intercom` |
| fiche de catalogue (fichier qui décrit en entier un module, un système embarqué ou une classe de vaisseau ; `docs/decisions/2026-11-29-fiches-de-modules.md`) | `CatalogSheet` |

## Compte et sécurité

| Français | Anglais |
| --- | --- |
| compte | `Account` |
| session | `Session` |
| clé d'appareil | `DeviceKey` |
| preuve de possession | `ProofOfPossession` |
| journal de sécurité | `SecurityLog` |
| passerelle de sessions | `SessionGateway` |
| appareil (porteur d'une clé d'appareil enregistrée pour un compte) | `Device` |
| défi (valeur à usage unique envoyée par le serveur à la connexion) | `Challenge` |
| compteur de session (entier strictement croissant signé dans chaque message) | `SessionCounter` |
| forme canonique (sérialisation normalisée du message, objet de la signature) | `CanonicalForm` |
| requête (lecture sans effet sur le monde ; n'émet aucun fait) | `Query` |
| vue (projection destinée au client, schéma de `schemas/views/`) | `View` |
| panneau (élément d'affichage du client, chargé selon le nom de la vue qu'il montre ; `specs/noyau/client-panneaux.md`) ; équivalent anglais validé par JF le 2026-11-27 | `ViewPanel` |
| zone d'écran (reçoit une vue et charge son panneau) ; équivalent anglais validé par JF le 2026-11-27 avec la spécification | `PanelHost` |
| registre des panneaux (associe un nom de vue à la scène de son panneau) ; équivalent anglais validé par JF le 2026-11-27 avec la spécification | `PanelRegistry` |
| agent de vues (processus Rust lancé par le client Godot : détient la clé, ouvre la session et écrit la réponse du serveur en une ligne JSON ; `specs/noyau/client-connexion.md`) | `ViewAgent` |
| vue « où suis-je » (lieu et nom propre du lieu) | `PositionView` |
| vue du vaisseau (écran du vaisseau : la fiche — classe, propriétés déclarées et calculées, systèmes embarqués par catégorie, modules —, les écrans consultables et le plan du pont de la classe, places de module remplies ; `specs/noyau/vue-du-vaisseau.md`) | `VesselView` |
| vue de dessus (point de vue actuel de l'intérieur d'un vaisseau, selon le prototype Godot ; `docs/decisions/2026-12-02-prototype-visuel-godot.md`) | `TopDownView` |
| vue en trois quarts (ancien point de vue de l'intérieur d'un vaisseau : on voit le dessus et la face avant des cloisons et du mobilier ; remplacé par la vue de dessus, `docs/decisions/2026-11-30-vue-trois-quarts-du-vaisseau.md`, modifiée) | `ThreeQuarterView` |
| sprite pré-rendu (image d'un modèle 3D rendue hors du jeu, retouchée, posée en 2D ; aucun moteur 3D à l'exécution ; même décision) | `PreRenderedSprite` |
| plan du pont (donnée de la fiche de classe : cadre, pièces, portes ; la vue le transmet, le client le dessine ; `specs/noyau/classes-et-prereglages.md`, section 3.4) | `DeckLayout` |
| porte extérieure (ouverture d'une pièce du plan du pont dans la coque, vers l'extérieur du vaisseau, par exemple la porte cargo d'une soute ; aucune marche à bord n'y passe ; `specs/noyau/porte-exterieure.md`) | `ExteriorDoor` |
| tuile de pont (pièce réutilisable d'un plan du pont : genre, empreinte et portes ; `specs/noyau/tuiles-du-pont.md`) | `DeckTile` |
| aménagement de classe (plan, meubles, matériaux, lumières et images de l'intérieur d'une classe de vaisseau, édité dans Godot ; le plan est jugé par le chargeur et écrit dans la fiche, le reste est affichage seulement ; `specs/noyau/amenagement-des-classes.md`) ; pièce d'aménagement ; porte d'aménagement ; meuble d'aménagement | `ClassInterior` ; `InteriorPiece` ; `InteriorDoor` ; `InteriorProp` |
| assembleur de pont (outil hors noyau qui compose le plan d'un pont avec des tuiles et l'écrit dans la fiche de classe ; `specs/noyau/tuiles-du-pont.md`) | `DeckAssembler` |
| nom propre d'un lieu (donnée du monde, non traduite) | `name` (fait `place.creation.completed`) |
| entité nommée dans une vue (identifiant et nom propre, donnée du monde non traduite) | `NamedEntity` |
| paramètre d'affirmation dans une vue (entité nommée ou texte) | `ParamView` |
| refus : une entité citée par une entrée n'a pas de nom | `QueryRefusal::EntityUnnamed` (`entity.unnamed`) |
| journal détenu par un personnage (défaut de l'écriture et de la lecture) | `logbook_held_by` |
| refus du chargeur : personnage sans nom | `Cause::CharacterWithoutName` |
| refus du chargeur : contrainte d'une table violée (`specs/noyau/controles-des-donnees-du-monde.md`) | `Cause::ConstraintViolation` |
| signalement (donnée non chargée : fiche ou information qui ne devient aucun fait ; ne refuse rien) | `Notice`, `notices` (crate `world`) |
| clé d'appareil du client (fichier en mode 0600) | `KeyError`, `generate`, `load` (crate `client`) |
| identifiant d'intention tiré par le client (128 bits) | `new_intent_id` |
| catalogue de traduction (lit `locale/fr.po` ; partagé par le client et l'outil d'observation) | `Catalog` (crate `po_catalog`) |
| texte affiché par le client, avec la liste des identifiants sans traduction | `Rendered` |
| session ouverte par le client (TLS 1.3 épinglé, WebSocket, `hello`, `auth.response`) | `Session` (crate `client`) |
| erreur de session du client (connexion, refus avant ouverture, réponse inattendue) | `ClientError` (crate `client`) |
| paramètre de ligne de commande `nom=valeur` (chiffres seuls = entité, sinon texte) | `parse_param` (crate `client`) |
| enveloppe de transport (message du protocole qui porte une intention ou une requête, la session, le compteur et la preuve) | `Frame` |
| attribution du contrôle (compte → personnage, chargée à la genèse) | `character.control.assigned` (type de fait proposé) |
| lecture du journal par un personnage qui n'en détient pas les droits, y compris si le journal n'existe pas (proposé) | `logbook.reader_not_rights_holder` (motif de refus de requête) |
| personnage inexistant (proposé) | `character.unknown` (motif de refus de requête) |
| motifs d'authentification et de protocole (proposés) | `auth.unknown_device`, `auth.bad_challenge`, `auth.bad_proof`, `auth.offer_mismatch` (offre répétée dans la preuve différente de celle du `hello`), `auth.replayed_counter`, `auth.no_character`, `protocol.unsupported_version`, `protocol.unsupported_format`, `protocol.malformed`, `protocol.intent_id_reused` (identifiant d'intention déjà vu avec un autre contenu), `auth.unknown_account` (compte absent du monde, au démarrage du serveur) |

## Établissements

| Français | Anglais |
| --- | --- |
| établissement | `Settlement` |
| colonie | `Colony` |
| quartier | `District` |
| section (de station) | `StationSection` |
| lieu | `Place` |
| archétype de lieu | `PlaceArchetype` |
| fiche d'établissement | `SettlementProfile` |
| fiche de quartier | `DistrictProfile` |
| droit écrit / droit appliqué | `WrittenLaw` / `EnforcedLaw` |
| capacité de répression | `EnforcementCapacity` |
| point chaud | `Hotspot` |
| contrebande | `Smuggling` |
| support vie | `LifeSupport` |
| quai d'amarrage | `DockingBerth` |
| sas | `Airlock` |
| passerelle d'accès (couloir entre le sas du vaisseau et le quai, qui se rétracte dans le quai) | `Gangway` |
| réabsorption (dans une cohorte) | `Reabsorption` |

## Économie

| Français | Anglais |
| --- | --- |
| entreprise agricole | `AgriculturalEnterprise` |
| réserve minimale | `MinimumReserve` |
| cycle de production | `ProductionCycle` |
| rémunération fixe d'un contrat de transport | `FixedTransportPayment` |

## Génération des lieux et client

| Français | Anglais |
| --- | --- |
| cantine | `canteen` |
| achat d'un objet en boutique | `ShopItemOrder` |
| offre d'objet (type d'objet vendu par une boutique, à un prix) | `ItemOffer` |
| nombre maximal d'objets portés ou rangés | `ItemLimits` |
| objet trouvable (objet laissé dans une salle de port au départ du monde) | `FoundItem` |
| plateau repas (présentation locale du repas commandé) | `meal tray` |
| commande de plateau repas | `CanteenMealOrder` |
| soins payants à la clinique | `ClinicCareOrder` |
| Datapad (appareil personnel du personnage, client) | `Datapad` |
| fiche de lieu | `PlaceProfile` |
| générateur de fiches de lieux | `PlaceGenerator` |
| matérialisation d'un lieu | `PlaceMaterialization` |
| contrainte de génération | `GenerationConstraint` |
| validateur de lieu | `PlaceValidator` |
| version du générateur | `GeneratorVersion` |
| générateur de décor | `SceneAssembler` |
| module (de lieu) | `PlaceModule` |
| fiche de module (générée depuis sa scène) | `ModuleSheet` |
| raccord (point d'un module où un autre se branche) | `Connector` |
| recette du port | `PortRecipe` |
| aile (les postes de quai d'une même galerie) | `Wing` |
| aire de pose | `LandingPad` |
| manchon d'accès | `AccessSleeve` |
| allée marchande (galerie de commerces partant du hall) | `Concourse` |
| guichet (accès aux services de l'organisation qui contrôle le lieu) | `ControlCounter` |
| socle (commerces et services présents dans toute base) | `CoreServices` |
| tirage de boutiques (commerces propres à une base) | `DrawnServices` |
| moyeu (partie immobile et sans pesanteur d'une station, qui tient les quais) | `Hub` |
| chantier naval (salle des quais d'un grand port où un vendeur cède des vaisseaux) | `Shipyard` |
| offre de vaisseau (préréglage vendu par un chantier, à un prix) | `VesselOffer` |
| offre d'équipement (système embarqué posé par un chantier, à un prix par pièce) | `EquipmentOffer` |
| pose (travaux du chantier sur un vaisseau, qui reste à quai) | `fitting` |
| reprise (vaisseau ou équipement cédé au chantier en paiement partiel d'un neuf) | `trade_in` |
| anneau (partie tournante d'une station, dessinée déroulée) | `Ring` |
| ascenseur (passage entre l'anneau et le moyeu) | `Lift` |
| repère | `Landmark` |
| signature d'établissement | `SettlementStyle` |
| trace | `Trace` |
| étendue des sorties d'un générateur | `ExpressiveRange` |

## Pilotage du projet et structure du dépôt

| Français | Anglais |
| --- | --- |
| porte (critère de passage en fin de phase, G0 à G5 ; `docs/feuille-de-route.md`) | `gate` |
| jalon (les cas d'usage C1 à C11 sont les « jalons fonctionnels », `docs/feuille-de-route.md` ; autre sens éventuel : à préciser par JF) | `milestone` |
| phase (étape majeure numérotée de 0 à 6, terminée par une porte ; `docs/feuille-de-route.md`) | `phase` |
| réserve à la validation (point d'une spécification validée qui reste à lever ou à vérifier ; section « Réserves à la validation ») | `validation_reserve` |
| noyau | `kernel` (nom du crate, `specs/noyau/structure-du-depot.md`) |
| temps du monde (module) | `world_time` |
| hasard à compteur (module) | `counter_random` |
| journal de faits et instantanés (module) | `journal` |
| conservation (lois de conservation ; module) | `conservation` |
| port (interface vers l'extérieur, trait défini par le noyau ; module) | `ports` |
| étape (ligne du tableau « De la décision au code » de la feuille de route ; à ne pas confondre avec phase) ; équivalent anglais validé par JF le 2026-11-21 | `step` |
| arc (lien orienté entre deux étapes du graphe de la Vue d'ensemble : plein pour une citation, en pointillés pour l'ordre prévu) ; équivalent anglais validé par JF le 2026-11-21 | `edge` |
| citation (présence du chemin du fichier d'une étape dans le texte du fichier d'une autre ; ce n'est pas une dépendance prouvée) ; équivalent anglais validé par JF le 2026-11-21 | `citation` |
| graphe (ensemble des étapes et des arcs de la Vue d'ensemble) ; équivalent anglais proposé, à valider par JF | `graph` |
| nœud (une étape dans le graphe) ; équivalent anglais proposé, à valider par JF | `node` |
| détail (d'une étape) (bloc de la Vue d'ensemble listant l'état, le fichier et les réserves ouvertes d'une étape) ; équivalent anglais proposé, à valider par JF | `detail` |
| mise en évidence (des arcs d'une étape à l'activation de son nœud) ; équivalent anglais proposé, à valider par JF | `highlight` |
| outil d'observation (outil de développement qui montre la vérité du monde ; ce n'est pas un client ; `specs/noyau/outil-observation.md`) ; équivalent anglais validé par JF le 2026-11-26 avec la spécification | `observer` |
| liste d'intentions (entrée de l'outil d'observation : intentions datées d'un tick, chacune avec son personnage) ; équivalent anglais validé par JF le 2026-11-26 avec la spécification | `intent_list` |
| chronologie (suite, dans l'ordre de traitement, des intentions acceptées et refusées) ; équivalent anglais validé par JF le 2026-11-26 avec la spécification | `timeline` |
| intention de la liste (tick, personnage, identifiant, entrée à ajouter) (proposé) | `ListedIntent` (crate `observer`) |
| refus d'une liste d'intentions en entier (proposé) | `ListError` (crate `observer`) |
| page produite par l'outil d'observation, avec les identifiants sans traduction (proposé) | `Page`, `observe` (crate `observer`) |
| raison pour laquelle aucune page n'a été écrite (proposé) | `RunError` (crate `observer`) |
| courbe (évolution du prix et du stock d'une ligne de marché au fil du temps du monde ; `specs/noyau/outil-observation-courbes.md`) ; équivalent anglais validé par JF le 2026-11-27 avec la spécification | `curve` |
| durée observée (temps du monde jusqu'auquel l'outil d'observation fait avancer le monde) ; équivalent anglais validé par JF le 2026-11-27 avec la spécification | `horizon` |
| faits du temps qui passe (faits postérieurs à la genèse qu'aucune intention n'a produits) (proposé) | `elapsed` (crate `observer`) |
| liste des besoins (un besoin par ligne « En tant que…, je veux…, afin de… », avec identifiant ; `docs/decisions/2026-11-22-methode-juste-a-temps.md`) ; équivalent anglais validé par JF le 2026-11-22 | `backlog` |
| scénario (exemple exécutable de comportement attendu, écrit en Gherkin ; plan du scénario avec tableau d'exemples) ; équivalent anglais validé par JF le 2026-11-22 | `scenario` |
| Gherkin (format des fichiers `.feature`, première ligne `# language: fr`) | `Gherkin` |
| motif à reproduire (régularité observée dans un cas historique sourcé, que la règle doit reproduire ; validation, au sens de [@grimm2005pattern] ; au moins deux par cas historique, toutes règles confondues) ; à ne pas confondre avec « motif nommé » | `pattern` |
| motif nommé (identifiant d'un registre qui qualifie une création, une destruction ou une disparition d'entité ; noyau, `specs/noyau/`) ; à ne pas confondre avec « motif à reproduire » | `reason` |
| motif admis en genèse (motif nommé que son fait de définition marque comme pouvant accompagner un fait de création soumis par `from_genesis` ; liste dans les données du catalogue, jamais dans le code) | `genesis_admitted` |

## Faits et motifs du journal de bord (provisoire)

Statut : les `.feature` de `crates/kernel/tests/features/` (journal_de_bord, succession, personnage, memoire_robot) sont en relecture, non validés. Les noms ci-dessous sont provisoires jusqu'au codage de la règle qui les porte.

**Convention de nommage** (statut : acceptée par JF le 2026-11-22) : en anglais ; type de fait `domaine.objet.verbe_au_passé` ; motif de rejet `domaine.cause`, la cause décrivant ce qui est refusé, sans le mot « refused ». Une consultation (lecture du journal, de la copie) est une requête, pas un fait : elle n'a pas de type de fait.

| Français | Anglais | Nature |
| --- | --- | --- |
| entrée consignée | `logbook.entry.recorded` | type de fait |
| annotation ajoutée | `logbook.entry.annotated` | type de fait |
| droits sur le journal transmis | `logbook.rights.transferred` | type de fait |
| fin de la lignée d'un joueur (plus de personnage jouable ; pas la fin du monde) | `player.lineage.ended` | type de fait |
| mémoire du robot transférée | `robot.memory.transferred` | type de fait |
| mort d'un personnage | `character.death.occurred` | type de fait |
| décollage d'un vaisseau (fait du monde, émis par le moteur du monde) | `vessel.departure.occurred` | type de fait |
| robot détruit | `robot.body.destroyed` | type de fait |
| module de mémoire installé dans un robot | `robot.memory_module.installed` | type de fait |
| changement de personnage contrôlé (voir C11, E6) | `player.control.reassigned` | type de fait ; anciennement `control.reassigned` |
| entrée non modifiable | `logbook.entry_immutable` | motif de rejet |
| original inaccessible | `logbook.original_unreachable` | motif de rejet |
| type affirmé non affirmable dans la catégorie (proposé) | `logbook.claim_not_claimable` | motif de rejet |
| auteur autre que le détenteur des droits (proposé) | `logbook.author_not_rights_holder` | motif de rejet |
| affirmation mal formée : paramètres non conformes au schéma du type affirmé (proposé) | `logbook.claim_malformed` | motif de rejet |
| ajout d'une entrée au journal (proposé) | `logbook.entry.add` | type d'intention |
| personnage de l'intention différent de celui lié à la session (proposé) | `intent.character_session_mismatch` | motif de rejet |
| catégorie d'entrée absente du registre (proposé) | `logbook.unknown_category` | motif de rejet |
| écriture refusée par le journal des faits, par exemple tick en arrière (proposé) | `log.write_refused` | motif de rejet |
| robot absent d'auprès du capitaine | `robot.not_with_captain` | motif de rejet |
| copie inviolable | `logbook.copy_tamper_proof` | motif de rejet |
| second personnage pour un joueur | `player.second_character` | motif de rejet |
| destinataire hors de l'équipage | `logbook.recipient_not_in_crew` | motif de rejet |
| autorité non conférée | `organization.authority_not_conferred` | motif de rejet |

### Termes du code pour l'ajout d'une entrée au journal de bord

Statut : provisoire, introduits avec la première règle codée de `journal_de_bord.feature`.

| Français | Anglais |
| --- | --- |
| identifiant d'entité (entier non signé de 64 bits, `specs/noyau/entites.md` EN-E01) | `EntityId` |
| entité (identifiant et composants, sans référence à d'autres entités) | `Entity` |
| entité active (entité à traiter à un tick, en G1 : échéance de réveil) | `ActiveEntity` |
| pierre tombale (identifiant, tick de disparition, motif d'une entité disparue) | `Tombstone` |
| bloc d'identifiants (plage d'identifiants attribuée à une région par un fait journalisé) | `IdBlock` |
| état des entités d'un monde (compteur global de blocs, entités de chaque région), reconstruit par rejeu des faits | `EntityState` |
| refus d'une opération sur les entités (région inconnue, allocation, cycle de vie) | `EntityError` |
| entrée du journal de bord | `LogbookEntry` |
| contenu d'une entrée (forme robot ou forme personnage, jamais les deux ni aucune ; énumération, sur le modèle de `Owner`) | `EntryContent` |
| identifiant de message (clé d'internationalisation, A12) | `MessageId` |
| auteur d'une entrée (identité : identifiant d'entité du robot ou du personnage) | `author` |
| motif de rejet (identifiant d'un refus d'intention ; distinct du « motif nommé » du registre) | `RejectionReason` |
| numéro d'ordre (d'un fait dans son tick) | `sequence` |

## Rattachements de la tranche verticale (provisoire)

Statut : issus de `docs/decisions/2026-11-22-rattachements-tranche-verticale.md` (proposée, non acceptée). Provisoires jusqu'à son acceptation par JF.

| Français | Anglais |
| --- | --- |
| joueur (compte, hors du monde ; contrôle un seul personnage à la fois) | `Player` (même terme que `Account`, voir « Compte et sécurité ») |
| détenteur des droits (personnage qui détient les droits sur le journal) | `rights_holder` |
| emplacement de l'original (vaisseau où se trouve l'original du journal) | `original_location` |
| fidélité (du robot, au détenteur des droits ; déduite, sans fait propre) | `loyalty` |
| lieu mobile (vaisseau considéré comme lieu) | `MobilePlace` |
| pièce déclarative (manifeste, données de vol ajoutés par le robot pour les autorités) | `DeclaredDocument` |
| droits sur le journal accordés | `logbook.rights.granted` (type de fait ; abandonné pour la création : porté par `logbook.creation.completed`) |
| original du journal placé dans un vaisseau | `logbook.original.placed` (type de fait ; abandonné pour la création : porté par `logbook.creation.completed`) |
| robot lié au journal qu'il sert, à sa mise en service (la fidélité du robot se déduit des droits sur ce journal ; aucun fait de fidélité) | `robot.logbook.linked` (type de fait ; à la création, porté par `robot.creation.completed`) |
| personnage entré / sorti d'un lieu | `character.place.entered` / `character.place.left` (types de fait) |
| immatriculation d'un vaisseau, qui cite le lieu qu'il constitue et crée ses systèmes et composants ; la v2 crée aussi son équipage et cite un quai ou un repère approximatif | `vessel.registration.completed` (type de fait) |
| repère de localisation approximative d'un vaisseau | `approximate_place` |
| identifiant de l'équipage créé avec le vaisseau | `crew` |
| membres de l'équipage créé avec le vaisseau | `crew_members` |

## Termes du MCD de la tranche verticale (provisoire)

Statut : issus des vues `specs/noyau/mcd/*.mcd`, validées par JF le 2026-11-22. Noms anglais proposés, provisoires jusqu'à leur emploi dans le code. « Système / composant » et « alarme » figurent déjà dans la section « Vaisseau » (`VesselSystem` / `Component`, `Warning` / `Caution` / `Advisory`) : ils ne sont pas répétés.

| Français | Anglais |
| --- | --- |
| allégeance (lien d'un équipage ou d'un personnage envers une organisation) | `Allegiance` |
| règlement (règle édictée par une organisation, applicable à des lieux) | `Regulation` |
| contrôle d'un lieu (organisation qui contrôle un lieu) | `PlaceControl` |
| lieu englobant (lieu qui en contient un autre ; ses règlements s'appliquent au lieu contenu) | `EnclosingPlace` |
| segment de trajectoire (paramètres d'un tronçon de vol ; sans lieux de départ ni d'arrivée) | `TrajectorySegment` |
| en vol (vaisseau non amarré, maintenu par le moteur à partir des faits de mouvement) | `InFlight` |
| interface (point d'accès fixé à un lieu ou à un robot ; distincte de la prise d'interface physique du robot, `InterfacePort`) | `Interface` |
| liaison (lien entre deux interfaces) | `Link` |
| classe de vaisseau (`docs/decisions/2026-11-29-classe-de-vaisseau.md`) | `VesselClass` |
| catégorie d'entrée (catégorie d'une entrée du journal) | `EntryCategory` |
| plan de vol (pièce du journal annonçant la destination) | `FlightPlan` |
| affirmation (entrée structurée d'un personnage : type de fait affirmé et paramètres, comparable à la vérité) | `Assertion` |
| nouveau départ (le compte recommence avec un nouveau personnage après une fin de lignée) | `FreshStart` |
| fait de création (fait `world` qui crée une entité et porte tous ses liens obligatoires) | `CreationFact` |
| lien obligatoire (association de cardinalité (1,1) du MCD, posée par le fait de création) | `MandatoryLink` |
| motif de création (identifiant d'un registre en données, par exemple « monde de référence » ; jamais un texte) | `CreationReason` |
| lieu créé, avec son lieu englobant éventuel | `place.creation.completed` (type de fait) |
| personnage créé dans un lieu | `character.creation.completed` (type de fait) |
| journal créé, avec son détenteur des droits et le vaisseau de son original | `logbook.creation.completed` (type de fait) |
| robot créé, avec le journal servi, son lieu et sa prise d'interface | `robot.creation.completed` (type de fait) |
| propriétaire d'un vaisseau (un personnage ou une organisation, exactement l'un des deux) | `Owner` |
| type d'interface (registre en données : vaisseau, porte, borne ; `2026-11-21-acces-interfaces-topologie.md`) | `InterfaceType` |
| catégorie de système (les dix catégories de `2026-11-20-systemes-vaisseau.md`, section 1) | `SystemCategory` |
| recette de classe de vaisseau (registre en données : catégories de systèmes, composants et état initial de chacun ; fiction provisoire R5) | `VesselRecipe` |
| système d'un vaisseau, tel que porté par le fait d'immatriculation (identifiant, catégorie, composants) | `SystemSpec` |
| composant d'un système, tel que porté par le fait d'immatriculation (identifiant, état) | `ComponentSpec` |
| genre d'entité connu du validateur de création (lieu, personnage, vaisseau, système, composant, journal, robot, prise d'interface) | `EntityKind` |
| robot qui sert le journal dont l'original est dans un vaisseau (requête dérivée des faits de création, sans état parallèle) | `serving_robot` |
| détenteur des droits auquel un robot est fidèle (requête dérivée : robot → journal servi → `rights_holder` ; sans fait propre) | `loyal_to` |
| rejet d'un fait de création (lien obligatoire vers une entité inexistante ou de mauvais genre, identifiant déjà pris, registre, recette, unicité) | `CreationError` |
| journal d'un vaisseau (journal dont l'original est placé dans ce vaisseau ; requête dérivée du fait de création du journal, sans état parallèle) | `logbook_of_vessel` |
| forme robot d'une entrée (identifiant de message et paramètres ; jamais de texte) | `EntryContent::Robot` (champs `message_id` et `params` de `logbook.entry.recorded`) |
| forme personnage d'une entrée (affirmation : type de fait affirmé et paramètres) ; exclusive de la forme robot | `EntryContent::Character` (champ `claim` de `logbook.entry.recorded`) |
| affirmation d'une entrée (type de fait affirmé et paramètres) | `Claim` |
| valeur d'un paramètre d'affirmation (identifiant d'entité ou texte, selon le schéma du type affirmé) | `ClaimValue` |
| paramètres d'une affirmation, par nom | `ClaimParams` |
| nature d'un paramètre affirmable (identifiant d'entité d'un genre donné, ou texte) | `ParamKind` |
| présence (se trouver dans un lieu, qui peut être un vaisseau en vol ou à quai ; SE_TROUVER, vue 3 du MCD) | `location_of` |
| type affirmable (type de fait qu'un personnage peut affirmer dans une catégorie d'entrée ; liste en données) | `claimable` |
| registre des catégories d'entrée (registre en données : identifiant de catégorie et types affirmables ; provisoire) | `ENTRY_CATEGORIES` |
| intention soumise au noyau (identifiant, personnage, personnage de la session fourni par le serveur, corps) | `Intent` |
| corps d'une intention, par type d'intention (`logbook.entry.add` : journal, catégorie, affirmation) | `IntentBody` |
| rejet d'une intention, avec son motif `domaine.cause` (méthode `reason()`) | `IntentRejection` |
| soumission d'une intention au validateur ; produit un fait ou un rejet | `submit_intent` |
| paramètres exacts de chaque type affirmable (registre en données ; provisoire) | `CLAIM_PARAMS` |
| producteur d'un fait : identifiant de l'intention, ou clé et version de la règle ; distinct de la causalité, qui désigne un fait | `produced_by` |
| rejet d'une entrée du journal (auteur inconnu ou de mauvais genre, forme interdite, catégorie inconnue, type non affirmable, journal inconnu) | `EntryError` |

## Catalogue du monde

| Français | Anglais |
| --- | --- |
| catalogue (ensemble des définitions du monde : classes, modules, catégories) | `catalog` |
| fait de définition (inscrit une définition du catalogue dans le journal) | `definition fact` |
| classe de vaisseau | `vessel class` |
| système embarqué (partagé entre classes de vaisseau ; catégorie, état initial) | `onboard system` |
| module (espace installé à bord, partagé entre classes de vaisseau) | `module` |
| système prévu (ligne de la définition d'une classe ou d'un préréglage : catégorie, systèmes embarqués et quantité) | `planned system` |
| modèle de robot | `robot model` |
| version de modèle de robot (porte le protocole de consignation) | `robot model version` |
| fait comparé (type de fait du monde auquel un type affirmable est confronté ; donnée du catalogue, contrôlée par le chargeur ; prévu, après G1) | `compared_fact` |
| préfixe claim. (préfixe de tout type affirmable : il désigne la nature du contenu, non le support ; prévu, après G1) | `CLAIM_PREFIX` |
| version installée (version d'un robot ; installer une mise à jour est un acte daté) | `installed version` |
| règle de consignation (d'une version de modèle de robot) | `logging rule` |
| type d'interface | `interface type` |
| motif de création | `creation reason` |
| motif d'amorçage (seul motif sans définition préalable ; exception logique au principe « aucune donnée dans le code ») | `bootstrap` |
| amorçage (entrée des faits de définition et de création dans un journal vide, par le chargeur) | `genesis` |

| chargeur (lit les fichiers de données, les vérifie, les traduit en faits et les soumet au noyau ; crate `world`) | `loader` |
| sources de données (contenu des fichiers lu en mémoire, avant vérification) | `Sources` |
| emplacement des fichiers (schémas de table, catalogue, monde de référence) | `Layout` |
| erreur de chargement (cause sans texte, fichier, ligne, colonne) | `LoadError` |

| astéroïde (corps minier du catalogue ; classe spectrale et réserve finie en grammes) | `asteroid` |
| modèle de foreuse (rendement, fiabilité, réparation, pièces par réparation) | `drill model` |
| modèle de mine (foreuse emportée, capacité du stock en jours de production) | `mine model` |
| source de pièces (provisoire ; lots de pièces disponibles) | `parts source` |
| spécification de mine (valeurs entières lues du catalogue pour une mine) | `MineSpec` |
| état de mine (réserve, stock, expédié, pièces, état de la foreuse) | `MineState` |

## Chargeur de règles

Statut : provisoire, introduits avec `specs/noyau/chargeur-de-regles.md`. Distinct du chargeur des données du monde (`loader`).

| Français | Anglais |
| --- | --- |
| chargeur de règles (lit un fichier de règle et vérifie sa forme ; hors du noyau, qui porte la définition et l'évaluateur) | `rule_loader` |
| fichier de règle (un fichier TOML de `regles/` par règle) | `rule file` |
| définition de règle (contenu du fait `rule.defined` produit à partir d'un fichier) | `RuleDefinition` |
| type de règle (dynamique, conséquence, information, décision d'acteur) | `RuleType` |
| paramètre de règle (valeur entière nommée, avec unité et statut) | `Parameter` |
| étape de calcul (nom produit et son expression, évaluée dans l'ordre) | `Step` |
| expression (arbre syntaxique d'une expression infixe) | `Expr` |
| entrées d'évaluation (propriétés lues et tables du monde) | `Inputs` |
| refus de chargement (code d'erreur et nom en cause) | `LoadError` |
| erreur d'évaluation (règle, version, étape ou émission, cause) | `EvalError` |
| type de fait cité avec sa version | `TypeRef` |
| émission déclarée par une règle (type, champs, condition) | `Emission` |
| condition d'une émission | `Condition` |
| résultat d'une évaluation (valeurs des étapes et faits rendus) | `Evaluation` |
| fait rendu par une évaluation (type et valeurs des champs) | `ProducedFact` |
| lieu d'une erreur d'évaluation (étape ou émission) | `EvalSite` |
| cause d'une erreur d'évaluation | `EvalCause` |
| refus d'un texte d'expression | `ExprError` |

## Règle des droits de douane (`import_duty`)

Statut : provisoire, introduits avec `regles/import_duty.toml` (`specs/regles/droits-de-douane-et-contournement.md`).

| Français | Anglais |
| --- | --- |
| droits de douane à l'importation (clé de la règle) | `import_duty` |
| taux de droit lu dans le tarif en vigueur | `tariff_rate` |
| unité de masse du tarif | `tariff_unit` |
| échelle des proportions en pour mille | `per_mille` |
| part contournée du flux | `evasion_share` |
| masse contournée | `evaded_mass` |
| masse déclarée | `declared_mass` |
| droit dû | `duty_due` |

## Règle des licences (`licence_decision`)

Statut : provisoire, introduits avec `regles/licence_decision.toml` (`specs/regles/licences-et-derogations.md`).

| Français | Anglais |
| --- | --- |
| décision d'une autorité sur une demande de licence (clé de la règle) | `licence_decision` |
| statut de l'autorité (table : autorité, demandeur, produit, origine → décision) | `licence_statute` |
| classe du demandeur | `requester_class` |
| état de la demande (1 accordée, 0 refusée) | `request_state` |

## Application des règles

Statut : provisoire, introduits avec `specs/noyau/application-des-regles.md`.

| Français | Anglais |
| --- | --- |
| type de fait déclencheur d'une règle | `trigger` |
| fait qu'une règle produit, tel que son fichier le déclare | `emissions` |
| champs d'un fait émis | `fields` |
| conditions d'une émission (si, sauf si) | `when`, `unless` |
| définition d'un type de fait (fait chargé avant les règles) | `fact_type.defined` |
| variables du monde qu'un type de fait apporte | `x-variables` |
| masse d'un flux arrivé | `flow_mass` |
| classe de produit d'un flux arrivé | `flow_product_class` |
| classe d'origine d'un flux arrivé | `flow_origin_class` |
| juridiction d'arrivée d'un flux | `flow_jurisdiction` |
| tarif en vigueur (table : juridiction, produit, origine → taux) | `tariff_table` |
| autorité saisie d'une demande de licence | `request_authority` |
| classe de produit d'une demande de licence | `request_product_class` |
| classe d'origine d'une demande de licence | `request_origin_class` |
| déclaration du statut d'une autorité sur les licences (fait source) | `licence.statute.declared` |
| définition d'un type de fait, telle que le noyau la reçoit | `FactTypeDefinition` |
| acteur autorisé à émettre un fait (émetteur d'un type) | `Emitter` |
| nature d'un champ d'un type de fait (entier ou autre) | `FieldKind` |
| liaison d'une variable apportée par un type de fait : champ de la valeur, champs des clés | `VariableBinding` |
| fait d'un type défini par une donnée, aux champs entiers | `DeclaredFact` |
| définition d'une règle enregistrée au FactLog | `rule.defined` |
| contrôles d'un lot de définitions avant tout enregistrement | admission |
| refus d'un lot de définitions, avec sa cause et les noms en cause | `AdmissionError`, `AdmissionCause` |
| avertissement d'admission, qui ne refuse pas | `AdmissionNotice` |
| règles, types de faits et valeurs de table tirés des faits enregistrés | `Rulebook` |
| faits qu'une règle produit pour un fait déclencheur (clé, version, faits) | `RuleProduction` |
| lecture d'un schéma de type de fait par le chargeur de règles | `load_fact_type` |
| enregistrement d'un lot de types de faits et de règles | `record_rules` |
| injection d'un fait source ou déclencheur par les tests | `inject_source_fact`, `Injection` |
| producteur d'un fait : intention ou version de règle | `Producer` |
| règle qui a produit un fait (clé et version) | `produced_by_rule` |
| arrivée d'un flux de marchandises à une frontière (masse, produit, origine, juridiction) | `goods.flow.arrived` (`mass`, `product`, `origin`, `jurisdiction`) |
| décret d'un taux de tarif (juridiction, produit, origine, taux) | `tariff.decreed` (`rate`) |
| liquidation d'un droit de douane (droit dû, masse déclarée) | `duty.assessed` (`duty_due`, `declared_mass`) |
| contournement d'une part d'un flux | `goods.flow.evaded` (`evaded_mass`) |
| demande de licence (autorité, classe du demandeur, produit, origine) | `licence.requested` (`authority`, `requester_class`, `product`, `origin`) |
| décision d'une autorité sur une licence (1 accordée, 0 refusée) | `decision` |
| licence accordée, licence refusée | `licence.granted`, `licence.denied` |

## Entités : allocation et faits d'entité

Statut : provisoire, introduits avec l'étape 13 (`specs/noyau/entites.md`).

| Français | Anglais |
| --- | --- |
| allocateur global de blocs (compteur global, attribue les blocs aux régions) | `BlockAllocator` |
| allocateur d'une région (alloue dans les blocs de la région, sans réutilisation) | `RegionAllocator` |
| refus d'allocation (plage, bloc ou compteur global épuisé) | `AllocError` |
| fait de création d'une entité | `entity.created` |
| fait de disparition d'une entité | `entity.destroyed` |
| fait d'attribution d'un bloc d'identifiants à une région | `region.id_block_assigned` |
| entités d'une région (vivantes, pierres tombales, allocateur) | `RegionEntities` |
| identifiant de motif (motif nommé d'un registre, entier ; jamais un texte) | `ReasonId` |
| refus de cycle de vie (région pleine, entité non vivante, quantités détenues) | `LifecycleError` |
| table d'un composant (état des entités, ordonnée par identifiant) | `ComponentTable` |
| échéance de réveil (tick local à partir duquel une entité est active) | `deadline`, `schedule`, `active_at` |

## Données astronomiques de la carte

Statut : provisoire, introduits avec `specs/noyau/import-astronomique.md`. Outil de développement, hors du noyau.

| Français | Anglais |
| --- | --- |
| corps céleste (étoile, planète, satellite ou astéroïde de la carte ; dans le noyau, corps central ou corps en orbite) | `body` |
| éléments orbitaux (forme, orientation et position sur une orbite elliptique, mouvement moyen) | `orbital elements` |
| époque (date à laquelle les éléments orbitaux sont donnés) | `epoch` |
| export de la carte (fichier JSON lu par la carte) | `map export` |
| fichier d'entrée de l'import (fichiers, constantes, simplifications, corps) | `entry file` |
| trajectoire binaire SPICE (fichier `.bsp`) et l'un de ses segments | `SPK`, `segment` |
| fichier texte d'affectations SPICE (`.tpc`) | `text kernel` |
| géocroiseur (astéroïde dont l'orbite approche celle de la Terre) | `near-Earth asteroid` |
| troyen de Jupiter (astéroïde qui partage l'orbite de Jupiter) | `Jupiter trojan` |
| objet transneptunien (corps au-delà de Neptune) | `trans-Neptunian object` |
| comète (petit corps que la base classe comme tel) | `comet` |
| groupe de satellites (lunes lues dans un même fichier, autour d'une planète) | `satellite group` |
| désignation provisoire (nom d'attente d'une lune, tel que « S/2011 J 4 ») | `provisional designation` |
| catégorie de composition (ce qui domine la surface et les couches externes d'un corps) | `composition category` |

## Positions orbitales

Statut : provisoire, introduits avec `specs/noyau/positions-orbitales.md` (validée par JF le 2026-11-28).

| Français | Anglais |
| --- | --- |
| corps central (sans orbite, centre des orbites de ses lunes) | `central body` |
| orbite circulaire (rayon, mouvement moyen, phase initiale) | `circular orbit` |
| rattachement d'un lieu à un corps | `place attachment` |
| point du plan commun (position d'un corps à un instant) | `orbital point` |
| estimation de trajet (durée, heure d'arrivée, bascule, longueur à vol d'oiseau) | `travel estimate` |
| vitesse d'un lieu (vitesse de son corps dans le plan commun) | `place velocity` |
| bascule (instant d'un vol où la poussée change de direction) | `switch instant` |
| trajectoire (positions et vitesses d'un vol, avant et après la bascule) | `trajectory` |

## Vaisseaux en mouvement

Statut : provisoire, introduits avec `specs/noyau/carte-vaisseaux-en-mouvement.md` (validée par JF le 2026-11-28).

| Français | Anglais |
| --- | --- |
| progression d'un vol (heures, points et mouvement d'un vaisseau en vol à une heure) | `flight progress` |
| trajet dessiné (ligne brisée qui joint les points d'un vol) | `flight track` |
| étape d'escale (départ, arrivée, amarrage, déchargement, chargement, plein, panne) | `call step` |
| suivi (caméra qui garde un vaisseau au centre) | `follow` |

## Affichage de la carte

Statut : provisoire, introduits avec `specs/noyau/carte-affichage.md`. Outil de développement, hors du noyau.

| Français | Anglais |
| --- | --- |
| marqueur (signe de taille constante à l'écran : rond pour un corps, carré pour une station, triangle pour un vaisseau) | `marker` |
| export du monde (fichier des stations et des vaisseaux lu par la carte) | `world export` |
| lecture, pause (écoulement du temps affiché) | `playing`, `paused` |
| vitesse de visionnage (secondes affichées par seconde réelle) | `playback speed` |
| temps écoulé (depuis le temps du monde 0) | `elapsed time` |
| barre d'échelle (longueur ronde dessinée en bas de la vue) | `scale bar` |
| approche automatique (distance de caméra réglée au clic) | `framing` |
| taille réelle, disque (corps dessiné à son diamètre apparent) | `true size`, `disc` |
| corps centré (corps au centre de la vue ; dans cette version, le corps sélectionné) | `centred body` |
| corps mesuré (second corps d'une mesure de distance) | `measured body` |
| écart à l'époque (jours, signés, entre la date affichée et l'époque d'un corps) | `epoch offset` |
| réglages d'affichage (tailles, couleurs, caméra : données du projet de la carte) | `display settings` |
| paramètre gravitationnel (km³/s²) | `GM` |
| palier de détail (diamètre minimal des corps affichés, selon la distance de la caméra) | `detail tier` |
| corps retenu (corps dont la carte calcule la position pour l'image) | `kept body` |
| plafond de corps retenus (nombre maximal de corps retenus) | `kept body budget` |
| taille estimée (taille tirée de l'éclat et d'un albédo tiré, provisoire) | `estimated size` |
| petit corps (astéroïde, géocroiseur, comète, troyen de Jupiter ou objet transneptunien) | `small body` |
| lune de taille connue (satellite dont l'export donne une taille) | `sized satellite` |
| grande lune (satellite d'un rayon moyen d'au moins 200 km, réglage d'affichage) | `major satellite` |
| lune repère (satellite qui règle la distance d'approche de son corps central) | `reference satellite` |
| plafond de travail (nombre maximal de segments d'orbite d'une image à l'ouverture) | `orbit segment budget` |
| flèche tolérée (écart maximal, en pixels, entre un segment et la courbe qu'il remplace) | `orbit sag` |

## Marché de station

Statut : provisoire, introduits avec `specs/noyau/marche-de-station.md`.

| Français | Anglais |
| --- | --- |
| marché d'une station | `Market` |
| ligne de marché (un bien dans une station : stock, prix, production, période) | `MarketLine` |
| bien (classe de marchandise comptée en stock) | `Good` |
| stock | `Stock` |
| prix affiché (prix en vigueur d'une ligne de marché) | `Price` |
| échéance de marché (instant du monde où une ligne avance d'une période) | `period due` |
| période de marché | `period` |
| production (quantité créée à chaque échéance) | `production` |
| demande (quantité voulue à une échéance) | `demand` |
| consommation (quantité retirée du stock à une échéance) | `consumption` |
| demande non servie | `unmet demand` |
| consommation de référence (quantité demandée au prix de référence) | `reference demand` |
| prix de référence | `reference price` |
| sensibilité de la consommation (recul de la demande quand le prix monte) | `demand sensitivity` |
| sensibilité du prix (vitesse à laquelle le prix d'un bien réagit au stock) | `price sensitivity` |
| couverture de stock (nombre de périodes de demande que la réserve voulue doit couvrir) | `coverage` |
| réserve voulue | `desired stock` |
| motif comptable (motif nommé d'une création ou d'une destruction de quantités, défini en données) | `ledger reason` |
| sens d'un motif comptable (création ou destruction de quantités ; un fait ne cite qu'un motif du bon sens) | `LedgerDirection` |
| règle active (règle désignée en données, par sa clé et sa version, pour entrer au lancement) | `active rule` |
| ligne de départ (ligne de marché de l'état initial, déclarée à l'amorçage) | `starting line` |

## Cargaison

Statut : provisoire, introduits avec `specs/noyau/cargaison.md` (validée par JF le 2026-11-28).

| Français | Anglais |
| --- | --- |
| propriétés des modules et caissons d'une région (état tenu par le composant) | `Cargo` |
| conteneur (anciennement caisson ; contenant au format standard, en un seul lieu, `specs/noyau/conteneurs.md`) | `CargoContainer` |
| format standard de conteneur | `ContainerFormat` |
| ligne de conteneur (bien, quantité, part de contrat éventuelle) | `ContainerLine` |
| lieu d'un conteneur (stockage, zone de dépôt, soute) | `ContainerPlace` |
| zone de dépôt (lieu du tarmac où la logistique dépose les conteneurs) | `DropZone` |
| aire de chargement (au pied de la rampe : places des conteneurs, aire de livraison et sol où marcher ; client) | `LoadingGround` |
| cavalier-porteur (véhicule automatique du quai qui pose et reprend les conteneurs ; client) | `StraddleCarrier` |
| exosquelette (équipement de manutention embarqué ; un seul usage à la fois) | `Exoskeleton` |
| rampe (accès de la soute ; fermée, en ouverture, ouverte, en fermeture) | `Ramp` |
| emplacement de soute (place numérotée d'un conteneur dans une soute) | `HoldSlot` |
| verrouillage (arrimage d'un conteneur à son emplacement) | `lock` |
| pose en soute (le conteneur passe de la zone de dépôt à un emplacement ; à ne pas confondre avec `cargo.container.loaded`, marchandise chargée dans un conteneur à la station) | `cargo.container.placed` / `cargo.container.removed` |
| tâche de manutention (chargement ou déchargement d'un conteneur par un acteur avec un exosquelette) | `HandlingTask` |
| décollage non arrimé (départ avec des conteneurs déverrouillés) | `unsecured departure` |
| préparation (travail de la logistique avant la zone de dépôt) | `Preparation` |
| transporteur (personnage qui a accepté la part) | `carrier` |
| remettre à disposition (intention) | `restage` |
| contenu d'un caisson (bien et quantité) | `CargoContent` |
| soute (module qui porte des caissons) | `CargoHold` |
| réservoir de carburant | `FuelTank` |
| vitesse d'éjection (vitesse à laquelle la matière sort des tuyères) | `exhaust velocity` |
| poussée | `thrust` |
| propriété déclarée (valeur qu'un module de vaisseau donne à une propriété) | `DeclaredProperty` |
| agrégation (façon de déduire la propriété d'un ensemble de celles de ses parties) | `Aggregation` |

## Crédits et achats

Statut : provisoire, introduits avec `specs/noyau/credits-et-achats.md` (validée par JF le 2026-11-28). La caisse d'une station est un compte de crédits (`CreditAccount`).

| Français | Anglais |
| --- | --- |
| unités, caisses et soldes d'une région (état tenu par le composant) | `Credit` |
| caisse (compte de crédits d'une station) | `credit account` |
| solde d'une caisse, en millièmes de crédit | `balance` |
| solde initial (crédits créés à l'ouverture d'une caisse) | `initial balance` |
| unité du grand livre (unité comptée, avec ses décimales affichées) | `ledger unit` |
| achat (contenu d'un caisson payé à la station vendeuse par la station acheteuse) | `Purchase` |
| acheteuse, vendeuse | `buyer`, `seller` |
| propriétaire d'un contenu (station au stock de laquelle ce contenu peut revenir) | `owner` |
| quantité payable (ce que le solde de l'acheteuse permet de payer au prix affiché) | `affordable quantity` |

## Contrats de livraison et stations provisoires

Statut : provisoire, introduits avec `specs/noyau/contrats-de-livraison-et-stations-provisoires.md` (validée par JF le 2026-12-07).

| Français | Anglais |
| --- | --- |
| contrat de livraison (engagement de transporter un caisson vers une station destinataire contre un paiement fixe) | `DeliveryContract` |
| manifeste (déclaration du contrat, du destinataire, du bien et de la quantité d'un caisson) | `Manifest` |
| tolérance de quantité (écart entier maximal autorisé entre quantité réelle et quantité déclarée pour un bien) | `QuantityTolerance` |
| contrôle documentaire (comparaison du contrat et du manifeste par la police) | `DocumentCheck` |
| inspection physique (vérification de la cargaison réelle par la police) | `PhysicalInspection` |
| irrégularité documentaire (écart constaté dans les papiers) | `DocumentIrregularity` |
| non-conformité physique (écart constaté dans le bien ou la quantité au-delà de la tolérance) | `PhysicalNonCompliance` |
| plan provisoire de station (plan utilisé par une station dépourvue de plan déclaré) | `ProvisionalStationPlan` |
| boutique logistique (lieu donnant accès aux contrats locaux) | `DeliveryShop` |
| compte personnel (compte de crédits attaché à un personnage) | `PersonalCreditAccount` |
| offre fractionnable, part (contrat enfant acceptant une quantité de l'offre), reste (quantité non encore acceptée) | `offer`, `Part`, `remainder` |
| conditions de livraison (quantité minimale, délai, taux et période de pénalité, nombre maximal de périodes de retard) | `Terms` |
| caution (somme bloquée sur le compte du payeur à l'acceptation d'une part) ; taux de caution d'une organisation | `deposit` ; `deposit rate` |
| solde disponible (solde du compte diminué des cautions bloquées) | `available balance` |
| échéance, retard, défaut, pénalité de retard, règlement d'une part | `due_at`, `late`, `defaulted`, `penalty`, `settled` |
| offre entièrement attribuée | `Allotted` |
| réception (constat automatique de la quantité déchargée à la station destinataire) ; quantité reçue ; livraison partielle définitive | `receipt` ; `received` ; `close_partial` |

## Vol et carburant

Statut : provisoire, introduits avec `specs/noyau/vol-et-carburant.md` (validée par JF le 2026-11-28).

| Français | Anglais |
| --- | --- |
| vol (état tenu par le composant : réservoirs et vols d'une région) | `Flight` |
| état d'un vaisseau (à quai, en vol, en approche, à la dérive) | `VesselState` |
| destination programmée (station que le système du vaisseau doit rejoindre) | `programmed destination` |
| départ, arrivée | `departure`, `arrival` |
| trajet en cours (ce que le départ a fixé : durée, masse, carburant) | `Trip` |
| route d'un vaisseau qui a quitté son quai (en vol, en approche ou à la dérive) | `Course` |
| combustion (consommation de carburant d'un vol à accélération constante) | `Burn` |
| en approche | `approaching` |
| amarrage | `docking` |
| commande des gaz (action maintenue qui demande l'application de la poussée programmée) | `throttle command` |
| mode de pilotage (AUTO : le noyau suit un plan ; MANUEL : le pilote fixe la poussée, `specs/noyau/pilotage-auto-manuel.md`) | `piloting mode` |
| consigne de poussée (dix-millièmes de l'accélération maximale, 0 à 10 000) | `thrust setpoint` |
| morceau de poussée (partie d'un vol entre deux changements de poussée, à accélération constante) | `thrust segment` |
| top de freinage (dernier instant où la poussée maximale vers l'arrière arrête encore le vaisseau à destination) | `braking point` |
| freinage de secours (le noyau arrête au dernier moment utile, devant un astre, un vaisseau qu'aucun plan ne conduit) | `ground avoidance` |
| remorqueur d'office (remorqueur qui retient devant un astre un vaisseau incapable de freiner, facturé comme un dépannage) | `assisted` |
| sortie du hangar (séquence visuelle entre le quai et le vol dégagé) | `hangar egress` |
| phase visuelle du vol (état d'affichage d'une étape du trajet) | `flight display phase` |
| panne sèche | `fuel exhaustion` |
| à la dérive | `adrift`, `Drift` |
| plein (ajout de carburant à un réservoir) | `refuel` |
| plein initial (carburant d'un réservoir au départ du monde) | `tank filling` |
| limite de vol (accélération maximale d'un vaisseau) | `flight limit` |
| plafond d'accélération (accélération maximale d'un vaisseau : le plus bas de la limite de vol et de l'accélération maximale déclarée par ses modules) | `acceleration cap` |
| convention de vol (identifiants du catalogue que lit le vol : unité, motifs, propriétés) | `flight convention`, `FlightConvention` |
| convention de crédit, de cargaison, de population (identifiants du catalogue que lit chacun de ces composants) | `credit convention`, `cargo convention`, `population convention` ; `CreditConvention`, `CargoConvention` |
| profil de trajet (part du plafond d'accélération proposée au départ : économe, standard, pressé ; `specs/noyau/profils-de-trajet.md`) | `trip profile` |
| Δv (changement de vitesse encore possible avec le carburant à bord : carburant × plafond / débit) | `delta-v`, `delta_v` |
| marge de retour (le même trajet, refait avec le carburant restant à l'arrivée, ne tombe pas en panne sèche) | `return margin`, `back` |

## Saut

Statut : provisoire, introduits avec `specs/noyau/saut-et-emergence.md` (proposée).

| Français | Anglais |
| --- | --- |
| saut (déplacement hors de l'espace ordinaire entre deux lieux) | `jump` |
| en saut (vaisseau en transit, sans position définie) | `jumping`, `Course::Jumping` |
| émergence (sortie du saut à la limite de la zone de contrôle de la destination) | `emergence`, `emerged` |
| mise en orbite (glissement de l'émergence au cercle suivi autour d'un astre sans station ; `specs/noyau/mise-en-orbite.md`) | `insertion` |
| orbite d'un vaisseau (cercle qu'il suit autour d'un astre, dans le sens des astres ou rétrograde) | `ring`, `Course::Orbiting`, `retrograde` |
| dégagement (courte poussée qui éloigne le vaisseau du lieu de départ jusqu'à la distance de saut) | `clearance` |
| réserve de saut (énergie de l'hyperdrive, exprimée en distance de saut, rechargée par le réacteur) | `jump reserve` |
| surcharge de saut (facteur choisi par le joueur : le saut dure d'autant moins et consomme d'autant plus de réserve) | `jump overdrive` |
| manette de saut (commande du poste de pilotage qui déclenche le saut vers la destination du vaisseau) | `jump lever` |
| ligne dégagée (ni astre ni station entre le vaisseau et sa destination) | `clear line` |
| obstacle (astre ou station qui barre la ligne) | `obstacle` |
| indicateur de route (page NAV : vaisseau au centre, ligne vers la destination, flèche de vitesse) | `route indicator` |
| écart de route (angle signé entre la ligne de visée de la destination et la vitesse relative) | `route error` |
| prochain point (page NAV : prochain événement du trajet, avec distance, temps et vitesse visée) | `next point` |
| étapes du trajet (page PROG : événements du trajet avec heure et état passé, en cours ou à venir) | `trip stages` |
| liste avant départ (page PROG : vérifications cochées automatiquement, qui avertissent sans bloquer) | `pre-departure checklist` |
| bilan de carburant (page PROG : carburant prévu par l'ordre de vol comparé au carburant réel) | `fuel balance` |

## Appels de détresse

Statut : provisoire, introduits avec `specs/noyau/appels-de-detresse.md`.

| Français | Anglais |
| --- | --- |
| détresse (état tenu par le composant : natures et appels d'une région) | `Distress` |
| appel de détresse (nature émise par un vaisseau, jusqu'à sa levée) | `distress call` |
| nature de détresse (raison d'un appel, définie en données) | `distress nature` |
| code de transpondeur (nombre que le transpondeur affiche pour une nature) | `transponder code` |
| levée d'un appel | `cancellation` |

## Rendez-vous

Statut : provisoire, introduits avec `specs/noyau/rendez-vous.md`.

| Français | Anglais |
| --- | --- |
| coupure de propulsion (arrêt de la poussée d'un vaisseau en vol, qui se met à dériver) | `engine cut` |
| rendez-vous (vol vers un vaisseau à la dérive, qui s'achève à sa position et à sa vitesse) | `rendezvous` |
| à couple (état d'un vaisseau qui accompagne la cible qu'il a rejointe) | `alongside` |
| cible (vaisseau qu'un rendez-vous vise) | `target` |
| trajectoire circulaire propulsée, cercle (boucle tenue par les moteurs autour du vaisseau rejoint, là où la gravité est trop faible ; `specs/noyau/rendez-vous.md`, 3.4 ter) | `circling`, `circle` |
| tour (durée d'un cercle complet) | `lap` |

## Reprise de vol et remorquage

Statut : provisoire, introduits avec `specs/noyau/reprise-et-remorquage.md`.

| Français | Anglais |
| --- | --- |
| reprise de vol (départ d'un vaisseau à la dérive ou à couple vers une station) | `resumption` |
| transfert de carburant (d'un vaisseau à couple vers sa cible) | `fuel transfer` |
| remorquage (vol d'un vaisseau qui en entraîne un autre) | `tow` |
| remorqueur | `tug` |
| remorqué (état d'un vaisseau entraîné par un remorqueur) | `towed` |

## Factures et dettes

Statut : provisoire, introduits avec `specs/noyau/comptes-des-proprietaires.md`.

| Français | Anglais |
| --- | --- |
| propriétaire (d'un vaisseau ou d'une caisse : personnage ou organisation) | `owner` |
| facture (somme réclamée par un détenteur de caisse à un autre) | `bill` |
| dette (ce qui reste dû d'une facture ; obligation vue du débiteur) | `debt` |
| débiteur | `debtor` |
| créancier | `creditor` |

## Population

Statut : provisoire, introduits avec `specs/noyau/cohortes.md`.

| Français | Anglais |
| --- | --- |
| population d'une région (état tenu par le composant : organisations, catégories, cohortes) | `Population` |
| organisation au pouvoir (organisation qui exerce le pouvoir sur un lieu, distincte de son propriétaire) | `PlaceAuthority` |
| catégorie de population (catégorie sociale définie par une organisation) | `PopulationCategory` |
| effectif (nombre entier d'habitants d'une cohorte) | `headcount` |
| consommation par habitant (quantité d'un bien pour 1 000 habitants et par période) | `PerCapitaConsumption` |
| cohorte consommatrice (cohorte dont la catégorie déclare une consommation du bien) | `consuming cohort` |
| mouvement de population (déplacement, entrée ou sortie d'habitants) | `PopulationMovement` |
| privation (part non servie du besoin d'une cohorte, en pour mille) | `privation` |
| poids de privation (importance d'un bien dans la privation d'une catégorie) | `privation weight` |
| rang de service (ordre dans lequel les catégories sont servies, le plus petit d'abord) | `service rank` |
| troubles (mécontentement d'une cohorte, en pour mille) | `unrest` |
| seuil de troubles (grief à partir duquel les troubles commencent) | `unrest threshold` |
| seuil de départ, ou seuil de cohésion (grief à partir duquel des membres veulent partir) | `departure threshold` |
| rythme de départ (part maximale qui veut partir en une période) | `departure rate` |
| contagion (poids des départs récents dans le grief) | `contagion` |
| part partie (part de la cohorte partie à la période précédente, en pour mille) | `share left` |
| candidats au départ (membres qui veulent partir à une évaluation) | `departure candidates` |

## États, marines et attitudes

Statut : provisoire, introduits avec `specs/noyau/etats-marines-et-attitudes-de-depart.md`.

| Français | Anglais |
| --- | --- |
| État (organisation qui exerce l'autorité sur un territoire et ses habitants) | `State` |
| marine (organisation armée d'un État, avec ses vaisseaux) | `Navy` |
| métier (activité attribuée à un personnage dans les données de départ) | `Profession` |
| siège (établissement où une organisation a son siège ; relation `SIÉGER` du MCD) | `Seat` |
| port d'attache (établissement où les vaisseaux d'une organisation sans siège au sol sont à quai ou en attente ; relation `ATTACHER_AU_PORT` du MCD) | `HomePort` |
| immatriculation (identité permanente d'un vaisseau, par exemple `CM0012-03`) | `Registration` |
| plafond (nombre maximal de vaisseaux de certaines classes par État, marine comprise) | `Cap` |
| affiliation initiale (lien initial d'un personnage à une organisation et à son métier) | `InitialAffiliation` |
| attitude (position d'une organisation envers une autre, asymétrique, échelle de l'alliance au conflit ouvert) | `Attitude` |
| conflit ouvert (dernier échelon de l'attitude, déclaré par un fait d'état) | `open conflict` |
| manifestation relationnelle (fait daté décrivant une coopération, concurrence, négociation, restriction, escalade ou désescalade entre organisations) | `RelationManifestation` |
| situation exploitable (vue déterministe d'un état réel proposant des actions primitives sans garantir leur réussite) | `ActionableSituation` |
| fait de modification (fait daté qui corrige une valeur du monde, avec auteur et motif) | `amendment fact` |
| règle d'engagement (ligne d'une organisation : cible, condition, posture, seuil de gravité) | `EngagementRule` |
| posture (réaction prévue par une règle d'engagement : ignorer, surveiller, intercepter, contrôler, sommer, riposter, ouvrir le feu) | `posture` |
| signalement d'une touche de projectile (intention provisoire portant le numéro d'équipier visible, vérifiée par le serveur) | `character.projectile.hit.report` |
| touche de projectile enregistrée (fait du monde portant tireur, cible, vaisseau et lieu ; trajectoire encore non vérifiée par le serveur) | `character.projectile.hit` |

## Démographie

Statut : provisoire, introduits avec `specs/regles/demographie.md`.

| Français | Anglais |
| --- | --- |
| démographie (données d'une catégorie sur les naissances, la croissance et la mort de ses habitants) | `Demography` |
| adultes (habitants comptés par l'effectif d'une cohorte) | `adults` |
| enfants (second effectif d'une cohorte, qui consomme une part et ne se déplace pas seul) | `children` |
| taux de naissance (naissances pour 1000 adultes et par an) | `birth rate` |
| taux de mort (morts pour 1000 habitants et par an) | `death rate` |
| années d'enfance (durée moyenne avant l'âge adulte) | `childhood years` |
| consommation d'un enfant (part de la consommation d'un adulte, en pour mille) | `child consumption` |
| passage à l'âge adulte (enfants qui deviennent des adultes) | `coming of age` |
| surmortalité (morts ajoutées au taux de mort, nulle à ce stade) | `excess mortality` |
| seuil de crise des naissances (privation au-delà de laquelle les naissances baissent) | `birth crisis threshold` |
| naissances à rattraper (naissances manquées en crise qui peuvent encore avoir lieu) | `birth debt` |
| part rattrapable (part des naissances manquées qui s'ajoute aux naissances à rattraper) | `recoverable share` |
| rythme de rattrapage (part des naissances à rattraper rendue par période sans crise) | `catch-up rate` |
| état gardé d'une période à l'autre (naissances à rattraper et restes de calcul) | `Carried` |
| flux d'une période (naissances, morts et passages d'une évaluation) | `Outcome` |

## Préhistoire

Statut : provisoire, introduits avec `specs/noyau/prehistoire-histoire-et-carte.md` et `specs/noyau/carte-tableau-de-bord.md`.

| Français | Anglais |
| --- | --- |
| préhistoire (temps du monde calculé sans joueur à partir du temps 0 ; aussi la commande qui l'écrit) | `prehistory` |
| histoire (fichier des faits et des valeurs des stations et des vaisseaux d'une préhistoire) | `history` |
| fil des faits (liste des faits montrée par la carte) | `fact feed` |
| station concernée (station qu'un fait nomme, ou celle de sa cohorte ou de sa cause) | `concerned station` |
| relecture (état du noyau reconstruit en suivant les faits un à un, pour un lecteur) | `replay` |
| tableau de bord (panneau de la carte qui montre une station ou un vaisseau à la date affichée) | `dashboard` |
| tuile (cadre titré du tableau de bord) | `tile` |
| mesure (valeur d'une tuile, avec son écart sur sept jours et sa courbe) | `measure` |

## Textures de la carte

Statut : provisoire, introduits avec `specs/noyau/carte-textures.md`.

| Français | Anglais |
| --- | --- |
| orientation d'un corps (direction de son pôle nord et de son méridien d'origine à une date) | `orientation` |
| méridien d'origine (demi-cercle d'un corps à partir duquel les longitudes se comptent) | `prime meridian` |
| surface (ce que le disque d'un corps montre) | `surface` |
| texture (image d'une surface en projection équirectangulaire) | `texture` |
| carte réelle (texture issue de mesures, créditée) | `real map` |
| surface générique (texture inventée par un outil, annoncée comme telle) | `generic surface` |

## Ravitaillement

Statut : provisoire, introduits avec `specs/noyau/service-de-ravitaillement.md` (validée par JF le 2026-11-28).

| Français | Anglais |
| --- | --- |
| service de ravitaillement (un porteur et les deux lieux qu'il dessert) | `supply service` |
| état tenu par le composant (les services d'une région) | `Supply` |
| porteur (cargo d'un service) | `carrier` |
| réserve normale (réserve voulue à la consommation de référence) | `normal reserve` |
| manque (ce qu'il faut au lieu pour sa réserve normale, contenus en caissons déduits) | `shortage` |
| surplus (stock au-delà de la réserve normale) | `surplus` |
| quantité chargeable (ce qu'un lieu peut prendre à l'autre, tous biens réunis) | `loadable quantity` |
| décision d'un porteur libre (charger, aller à vide ou attendre) | `call` |
| aller à vide (partir chercher une marchandise sans rien porter) | `relocate` |
| durée par caisson (temps du monde pour charger ou décharger un caisson) | `handling time` |

## Dépannage

Statut : provisoire, introduits avec `specs/noyau/service-de-depannage.md`.

| Français | Anglais |
| --- | --- |
| service de dépannage (un dépanneur et sa base) | `rescue service` |
| état tenu par le composant (les dépanneurs d'une région) | `Rescue` |
| dépanneur (vaisseau d'un service de dépannage) | `rescuer` |
| base (lieu d'où part et où revient un dépanneur) | `base` |
| mission de dépannage | `rescue mission` |
| réponse (ce qu'un dépanneur fait pour une nature de détresse) | `response` |
| vaisseau secouru | `target` |

## Avance du monde

Statut : provisoire, introduits avec `specs/noyau/avance-du-monde.md`.

| Français | Anglais |
| --- | --- |
| tâche d'avance (tâche du serveur qui fait avancer le monde au rythme de l'horloge, sans intention) | `advance task` |
| pas de la tâche d'avance (une lecture de l'horloge suivie d'une avance d'au plus une tranche) | `advance step` |
| tranche de rattrapage (nombre maximal de ticks de région avancés sans rendre le verrou du monde) | `catch-up slice` |
| dernier tick atteint (tick jusqu'auquel le monde a été avancé) | `reached tick` |

## Présence à bord

Statut : provisoire, introduits avec `specs/noyau/presence-a-bord.md`.

| Français | Anglais |
| --- | --- |
| présence à bord (pièce du vaisseau où se tient un personnage) | `presence` |
| pièce (pièce du plan du pont d'une classe) | `room` |
| genre de départ (genre de la pièce où se tient l'équipage à l'état zéro ; provisoire) | `starting genre` |
| marche à bord (déplacement d'une pièce à une autre, par les portes, animé par le client seul ; le monde change la pièce au tick de la décision) | `walk` |
| genre réservé à l'équipage | `crew-only genre` |

## Radar de bord

Statut : provisoire, introduits avec `specs/noyau/radar-de-bord.md`.

| Français | Anglais |
| --- | --- |
| radar de bord (radar d'un vaisseau, vu depuis la pièce de consultation) | `onboard radar` |
| image du radar (plots perçus à un tick, envoyés et non conservés) | `radar image` |
| plot (vaisseau perçu : position relative, et classe et immatriculation si son transpondeur émet) | `blip` |
| genre de consultation (genre de la pièce d'où se voit le radar) | `viewing genre` |
| portée du radar (donnée du monde, provisoire) | `radar range` |

## Ordre de départ

| Terme | Code |
| --- | --- |
| ordre de départ (intention du personnage au poste : partir vers une station à dock, `specs/noyau/ordre-de-depart.md`) | `DepartureOrder` |
| refus d'un ordre de départ | `DepartureRefusal` |
| poste d'attente du vaisseau (station où il est à quai ou en attente, envoyée au pilote) | `berth` |
| hors de portée (station autour d'un autre corps central : trajet non calculé) | `OutOfReach` |
| inversion des réacteurs (à la bascule, la poussée change de sens sans que le vaisseau se retourne, `2026-12-04-inversion-des-reacteurs.md`) | `reversal` |

## Vie de l'équipage

Statut : provisoire, introduits avec `specs/noyau/routine-de-l-equipage.md`, `specs/noyau/ordres-a-l-equipage.md`, `specs/noyau/paroles-de-l-equipage.md` et `specs/noyau/marche-de-l-equipage.md`.

| Français | Anglais |
| --- | --- |
| routine (journée type d'un équipier PNJ, ordre permanent déduit sans fait) | `routine` |
| journée type (suite des segments d'une journée, en données) | `day plan` |
| segment (part de la journée type : activité, durée, lieu) | `day segment` |
| activité (veille, repas, travail, temps libre, sommeil) | `activity` |
| veille (tenue de la passerelle par un veilleur) | `watch` |
| veilleur (équipier qui tient la passerelle à son tour) | `watchkeeper` |
| relève (passage de la veille d'un veilleur à l'autre) | `handover` |
| heure de bord (heure qui cale la routine d'un vaisseau) | `ship time` |
| lieu de travail (pièces du métier, en données) | `workplace` |
| pause hors de la pièce (courte absence tirée pendant un segment de routine, 3.7) | `crew break` |
| ordre à un équipier (travailler à un poste, prendre la veille, pause, me suivre) | `crew order` |
| retour à la routine (équipier qui rejoint la pièce de sa routine après un ordre) | `rejoining` |
| numéro d'équipier (rang dans l'équipage trié par identifiant ; sans identifiant d'entité) | `crew handle` |
| parole (clé de phrase dite par un personnage, traduite par le client) | `utterance` |
| paroles (ce que disent les équipiers, déduit sans fait) | `speech` |
| occasion de parole (rencontre, relève, ordre : elle désigne la clé) | `occasion` |
| variante (une des formulations d'une clé de parole, tirée au hasard à compteur) | `variant` |
| mémoire des rencontres (qui a salué qui, tenue par le serveur, ni fait ni état du monde) | `speech memory` |
| événement à signaler (type de fait que le veilleur rapporte à la relève) | `reportable fact` |
| activité muette (pendant laquelle on ne parle pas à l'équipier, ex. sommeil) | `mute activity` |
| étiquette (règles de qui parle à qui, quand, et comment il l'adresse) | `etiquette` |
| place (mobilier où se tient une personne dans la vue du bord, selon son activité) | `spot` |

## Positions des établissements

| Terme | Code |
| --- | --- |
| système d'un astre (astre placé sous la racine, origine du repère : la Terre pour la Lune) | `system` |
| ancrage d'un lieu (au centre de son astre, tournant avec lui, ou aligné sur son corps central) | `PlaceAnchor` |
| au centre / tournant avec l'astre / aligné (point de Lagrange) | `Centre` / `Rotation` / `Alignment` |
| rotation propre d'un astre | `Rotation` |
| cercle parcouru (orbite ou lieu qui tourne) | `Circle` |
| trace d'un lieu (cercles du lieu jusqu'à son système) | `Track` |


Le **terminal d’information** du port présente au voyageur le plan, sa position, les services et les mouvements de vaisseaux connus (`PortInformation` côté client). Il conserve le même nom dans les différentes stations.

Le **menottage** (`cuffed`) immobilise et désarme le personnage interpellé ; les agents restent auprès de lui. La suite de l’arrestation reste hors de ce premier incrément.

**Caution policière (premier incrément)** : paiement fixé à 30 000 crédits par JF pour libérer au poste un personnage menotté. Transfert de son compte personnel au compte du port ; aucun remboursement prévu dans cet incrément. Choix fictif provisoire.

Le **boîtier de porte** (`door control`) commande une porte depuis un de ses côtés. Sa destruction impose l’état **à réparer** (`needs repair`). Le **Service de maintenance** (`maintenance`) de la faction du lieu dépêche un technicien visible en jaune ; ses interventions et blessures sont conservées dans les faits de la porte.

Le **contact de mêlée** (`contact`) est un coup de poing réellement porté à courte portée. Cinq contacts reçus provoquent un **KO** (`knockout`) non létal de cinq minutes réelles. La **dégradation** (`damage`) d'un meuble ou terminal le rend **cassé** (`broken`) après un tir ou cinq coups de poing.

Un **objet réparable** (`repairable object`) est un meuble dont la scène autorise l'intervention automatique du Service de maintenance après sa dégradation. Son état visible passe de **cassé** à **en service**, puis revient à son état fonctionnel après la remise en service acceptée par le serveur.

| affectation de commission au comptoir vendeur | `CommissionAssignment` |
| faim (du personnage joué) | `Hunger` |
| fatigue (du personnage joué) | `Tiredness` |
| hors de combat (à 0 point de vie) | `Down` |
| se relever (après avoir été hors de combat) | `Recover` |
| prime (versée pour un agresseur repoussé) | `Bounty` |
| contrat de chasse (un État paie qui met une bande en fuite près d'un de ses lieux) | `Hunt` |
| trésor (compte de départ d'un État) | `Treasury` |
| blessure (reçue à bord pendant une attaque) | `Wound` |
| suites d'une attaque (prime, blessés, cargaison perdue) | `Aftermath` |
| réputation (d'un transporteur auprès des clients) | `Reputation` |
| douane (d'un État : contrôle ce qui entre chez lui) | `Customs` |
| bien interdit (qu'un État refuse de laisser entrer) | `prohibited` |
| inspection (des soutes par la douane) | `Inspection` |
| saisie (de la marchandise de contrebande) | `Seized` |
| transport discret (contrebande confiée par un habitant) | `Smuggled` |
| contrat réservé (à des transporteurs mieux connus) | `Reserved` |
| membre d'équipage invité (joueur dans l'équipage d'un autre) | `Guest` |
| utilisateur (joueur inscrit sur un serveur) | `User` |
| invitation (à entrer dans l'équipage d'un joueur) | `Invitation` |
| invitation de serveur (adresse et certificat, à donner à un joueur) | `server invitation` |
| signal (ce qu'un client dit aux joueurs proches, relayé sans être enregistré) | `Signal` |
| signature d'un vaisseau (part de lui-même qu'il montre à ceux qui le cherchent, en pour cent) | `signature` |
| radar passif (radar qui écoute sans émettre et ne voit que les transpondeurs allumés) | `passive radar` |
| sommation (ordre d'une marine à un vaisseau muet de rallumer son transpondeur) | `Summons` |
| amende (somme due par celui qui commande un vaisseau resté muet) | `fine` |
