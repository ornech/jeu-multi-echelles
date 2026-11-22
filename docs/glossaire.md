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
| instantané | `Snapshot` |
| en-tête de journal | `JournalHeader` |
| point de contrôle | `Checkpoint` |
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

## Simulation et connaissance

| Français | Anglais |
| --- | --- |
| régime temporel | `TemporalRegime` |
| dissipation / accumulation / amplification | `Decay` / `Accumulation` / `Amplification` |
| graine | `Seed` |
| tirage (hasard à compteur) | `Draw` |
| cohorte | `Cohort` |
| matérialisation (d'un individu) | `Materialization` |
| croyance | `Belief` |
| perception | `Perception` |
| assertion | `Assertion` |
| graphe d'assertions | `AssertionGraph` |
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
| joueur | `Player` |
| PNJ | `Npc` |
| équipage | `Crew` |
| robot assistant | `CompanionRobot` |
| journal de bord | `Logbook` |
| copie du journal (détenue par le robot) | `LogbookCopy` |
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
| système / composant | `VesselSystem` / `Component` |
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

## Compte et sécurité

| Français | Anglais |
| --- | --- |
| compte | `Account` |
| session | `Session` |
| clé d'appareil | `DeviceKey` |
| preuve de possession | `ProofOfPossession` |
| journal de sécurité | `SecurityLog` |
| passerelle de sessions | `SessionGateway` |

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
| réabsorption (dans une cohorte) | `Reabsorption` |

## Génération des lieux et client

| Français | Anglais |
| --- | --- |
| fiche de lieu | `PlaceProfile` |
| générateur de fiches de lieux | `PlaceGenerator` |
| matérialisation d'un lieu | `PlaceMaterialization` |
| contrainte de génération | `GenerationConstraint` |
| validateur de lieu | `PlaceValidator` |
| version du générateur | `GeneratorVersion` |
| générateur de décor | `SceneAssembler` |
| module (de lieu) | `PlaceModule` |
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
| liste des besoins (un besoin par ligne « En tant que…, je veux…, afin de… », avec identifiant ; `docs/decisions/2026-11-22-methode-juste-a-temps.md`) ; équivalent anglais validé par JF le 2026-11-22 | `backlog` |
| scénario (exemple exécutable de comportement attendu, écrit en Gherkin ; plan du scénario avec tableau d'exemples) ; équivalent anglais validé par JF le 2026-11-22 | `scenario` |
| Gherkin (format des fichiers `.feature`, première ligne `# language: fr`) | `Gherkin` |
| motif à reproduire (régularité observée dans un cas historique sourcé, que la règle doit reproduire ; validation, au sens de [@grimm2005pattern] ; au moins deux par règle) ; à ne pas confondre avec « motif nommé » | `pattern` |
| motif nommé (identifiant d'un registre qui qualifie une création, une destruction ou une disparition d'entité ; noyau, `specs/noyau/`) ; à ne pas confondre avec « motif à reproduire » | `reason` |
