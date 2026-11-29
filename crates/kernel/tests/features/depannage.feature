# language: fr
# Conventions : docs/decisions/2026-11-22-workflow-gherkin.md, section 9. Origine : specs/noyau/service-de-depannage.md,
# docs/decisions/2026-11-29-secours-payant.md et docs/decisions/2026-11-29-deroulement-du-secours.md (DÉCISION DE
# CONCEPTION). Corps, stations et modules : ceux de vol_et_carburant.feature. Prix et marge : ceux du monde de référence
# (CHOIX FICTIF). Les résultats attendus sont calculés hors du noyau. Carburant en kilogrammes, un tick par minute.
# Scénarios validés par Claude sur délégation de JF du 2026-11-29 ; la marque de validation de JF reste à poser.

Fonctionnalité: Dépannage
  Un dépanneur à sa base répond sans joueur aux appels de détresse, ramène le vaisseau et facture son propriétaire.

  Contexte:
    Étant donné ces propriétés de modules
      | propriété          | unité                  | agrégation | exigée |
      | mass               | unit.kilogram          | somme      | oui    |
      | thrust             | unit.newton            | somme      | non    |
      | exhaust_velocity   | unit.metre_per_second  | minimum    | non    |
      | fuel_capacity      | unit.kilogram          | somme      | non    |
      | container_slots    | unit.container         | somme      | non    |
      | container_capacity | unit.kilogram          | minimum    | non    |
    Et ces modules de vaisseau avec leurs valeurs
      | modèle          | mass  | thrust | exhaust_velocity | fuel_capacity | container_slots | container_capacity |
      | hull            | 15000 |        |                  |               |                 |                    |
      | fusion_reactor  | 15000 |        |                  |               |                 |                    |
      | thruster        | 4000  | 608220 | 1000000          |               |                 |                    |
      | radiator        | 8000  |        |                  |               |                 |                    |
      | hold            | 3500  |        |                  |               | 4               | 10000              |
      | generator       | 3000  |        |                  |               |                 |                    |
      | recycler        | 2000  |        |                  |               |                 |                    |
      | fuel_tank       | 2000  |        |                  | 24000         |                 |                    |
      | infirmary       | 1500  |        |                  |               |                 |                    |
      | airlock_control | 1000  |        |                  |               |                 |                    |
      | flight_computer | 500   |        |                  |               |                 |                    |
      | antenna         | 500   |        |                  |               |                 |                    |
    Et ces corps célestes
      | corps  | corps central | rayon d'orbite (m) | mouvement moyen (ndeg/jour) | phase initiale (ndeg) |
      | mars   |               |                    |                             |                       |
      | phobos | mars          | 9378562            | 1127970594380               | 42245105582           |
      | deimos | mars          | 23458413           | 285137431840                | 197050705314          |
    Et une station "B1" rattachée à "deimos"
    Et une station "P1" rattachée à "phobos"
    Et un vaisseau "Aube" amarré à "B1" avec ces modules
      | modèle          | quantité |
      | hull            | 1        |
      | fusion_reactor  | 1        |
      | thruster        | 2        |
      | radiator        | 1        |
      | hold            | 1        |
      | generator       | 1        |
      | recycler        | 1        |
      | fuel_tank       | 1        |
      | infirmary       | 1        |
      | airlock_control | 1        |
      | flight_computer | 1        |
      | antenna         | 1        |
    Et un vaisseau "Entraide" amarré à "B1" avec ces modules
      | modèle          | quantité |
      | hull            | 1        |
      | fusion_reactor  | 1        |
      | thruster        | 2        |
      | radiator        | 1        |
      | hold            | 1        |
      | generator       | 1        |
      | recycler        | 1        |
      | fuel_tank       | 1        |
      | infirmary       | 1        |
      | airlock_control | 1        |
      | flight_computer | 1        |
      | antenna         | 1        |
    Et la limite de vol de 9810 mm/s²
    Et ces natures de détresse
      | nature          | code | code de transpondeur |
      | fuel_exhaustion | 1    | 7700                 |
      | system_failure  | 2    | 7700                 |
      | boarding        | 4    | 7500                 |
    Et ces réponses aux natures de détresse
      | nature          | réponse    |
      | fuel_exhaustion | transfert  |
      | system_failure  | remorquage |

  Règle: À sec, un vaisseau reçoit de quoi arriver, rentre à la base et son propriétaire est facturé (DE-S1)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le réservoir de "Aube" rempli de 1000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Aube" ouverte avec 200000 crédits
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²

    @simplification
    Exemple: Le dépanneur part dès l'appel
      Quand le monde avance jusqu'au tick 29
      Alors la mission de dépannage de "Entraide" vers "Aube" commence au tick 29
      Et "Entraide" vole vers "Aube"

    @simplification
    Exemple: Arrivé à couple, il transfère de quoi arriver et chacun repart
      Quand le monde avance jusqu'au tick 114
      Alors "Aube" vole vers "B1"
      Et "Entraide" vole vers "B1"
      Et le réservoir de "Aube" contient 5667 kg, à 1 kg près
      Et le réservoir de "Entraide" contient 14251 kg, à 1 kg près

    @simplification
    Exemple: Au retour, l'appel est levé, la facture payée et le plein du dépanneur refait
      Quand le monde avance jusqu'au tick 253
      Alors "Aube" est à quai à "B1"
      Et "Entraide" est à quai à "B1"
      Et aucun appel n'est en cours
      Et le réservoir de "Aube" contient 516 kg, à 1 kg près
      Et le réservoir de "Entraide" contient 24000 kg
      Et la caisse de "propriétaire de Aube" contient 44270 crédits
      Et la caisse de "propriétaire de Entraide" contient 155730 crédits

  Règle: Le propriétaire qui ne peut pas payer doit le reste (DE-S1)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le réservoir de "Aube" rempli de 1000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Aube" ouverte avec 100000 crédits
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²

    @simplification
    Exemple: Le dépanneur vient quand même, et le montant manquant devient une dette
      Quand le monde avance jusqu'au tick 253
      Alors "Aube" est à quai à "B1"
      Et la caisse de "propriétaire de Aube" contient 0 crédits
      Et les dettes de "propriétaire de Aube" sont
        | créancier                  | montant |
        | propriétaire de Entraide   | 55730   |

  Règle: Après une autre panne, le vaisseau est remorqué jusqu'à la base (DE-S2)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le réservoir de "Aube" rempli de 24000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Aube" ouverte avec 200000 crédits
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Et le monde avancé jusqu'au tick 20
      Et l'appel de détresse "system_failure" de "Aube" déclaré

    @simplification
    Exemple: Arrivé à couple, le dépanneur remorque le vaisseau
      Quand le monde avance jusqu'au tick 58
      Alors "Entraide" vole vers "B1"
      Et "Aube" est remorqué par "Entraide"

    @simplification
    Exemple: À la base, l'appel est levé et seul le carburant du dépanneur est facturé
      Quand le monde avance jusqu'au tick 127
      Alors "Aube" est à quai à "B1"
      Et "Entraide" est à quai à "B1"
      Et aucun appel n'est en cours
      Et le réservoir de "Aube" contient 23507 kg, à 1 kg près
      Et le réservoir de "Entraide" contient 24000 kg
      Et la caisse de "propriétaire de Aube" contient 132400 crédits
      Et la caisse de "propriétaire de Entraide" contient 67600 crédits

  Règle: En vol, la propulsion du vaisseau est coupée au départ du dépanneur (DE-S3)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le réservoir de "Aube" rempli de 24000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Aube" ouverte avec 200000 crédits
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10

    @simplification
    Exemple: Le dépanneur coupe la propulsion et part
      Quand l'appel de détresse "system_failure" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 10
      Alors "Aube" est à la dérive
      Et "Entraide" vole vers "Aube"

    @simplification
    Exemple: Le vaisseau pris en vol est ramené à la base
      Étant donné l'appel de détresse "system_failure" de "Aube" déclaré
      Quand le monde avance jusqu'au tick 100
      Alors "Aube" est à quai à "B1"
      Et la caisse de "propriétaire de Entraide" contient 57500 crédits

  Règle: Les appels sont servis dans leur ordre par le dépanneur capable le plus proche ; sinon ils attendent (DE-S4)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné un vaisseau "Renfort" amarré à "P1" avec ces modules
        | modèle          | quantité |
        | hull            | 1        |
        | fusion_reactor  | 1        |
        | thruster        | 2        |
        | radiator        | 1        |
        | hold            | 1        |
        | generator       | 1        |
        | recycler        | 1        |
        | fuel_tank       | 1        |
        | infirmary       | 1        |
        | airlock_control | 1        |
        | flight_computer | 1        |
        | antenna         | 1        |
      Et un vaisseau "Brume" amarré à "B1" avec ces modules
        | modèle          | quantité |
        | hull            | 1        |
        | fusion_reactor  | 1        |
        | thruster        | 2        |
        | radiator        | 1        |
        | hold            | 1        |
        | generator       | 1        |
        | recycler        | 1        |
        | fuel_tank       | 1        |
        | infirmary       | 1        |
        | airlock_control | 1        |
        | flight_computer | 1        |
        | antenna         | 1        |
      Et le réservoir de "Aube" rempli de 24000 kg
      Et le réservoir de "Brume" rempli de 24000 kg
      Et le réservoir de "Renfort" rempli de 24000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Renfort" ouverte avec 0 crédits
      Et la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et la destination "P1" est programmée pour "Brume" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Et la propulsion de "Brume" coupée
      Et le monde avancé jusqu'au tick 20

    @simplification
    Exemple: Le dépanneur dont le rendez-vous finit le plus tôt part
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le service de dépannage de "Renfort" à "P1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Quand l'appel de détresse "system_failure" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 20
      Alors "Entraide" vole vers "Aube"
      Et "Renfort" est à quai à "P1"

    @simplification
    Exemple: Un dépanneur trop peu rempli laisse partir le plus lointain
      Étant donné le réservoir de "Entraide" rempli de 1000 kg
      Et le service de dépannage de "Renfort" à "P1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Quand l'appel de détresse "system_failure" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 20
      Alors "Renfort" vole vers "Aube"
      Et "Entraide" est à quai à "B1"

    @simplification
    Exemple: Sans dépanneur capable, l'appel attend
      Étant donné le réservoir de "Entraide" rempli de 1000 kg
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Quand l'appel de détresse "system_failure" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 100
      Alors "Entraide" est à quai à "B1"
      Et aucune mission de dépannage n'a commencé
      Et les appels en cours sont
        | vaisseau | nature         | code de transpondeur | depuis (ms) |
        | Aube     | system_failure | 7700                 | 1200000     |

    @simplification
    Exemple: Le second appel est servi quand le dépanneur est rentré
      Étant donné le réservoir de "Entraide" rempli de 24000 kg
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et l'appel de détresse "system_failure" de "Brume" déclaré
      Et le monde avancé jusqu'au tick 21
      Et l'appel de détresse "system_failure" de "Aube" déclaré
      Quand le monde avance jusqu'au tick 127
      Alors la mission de dépannage de "Entraide" vers "Aube" commence au tick 127
      Et "Brume" est à quai à "B1"
      Et "Entraide" vole vers "Aube"

  Règle: Ni un abordage, ni un vaisseau à quai, ni un dépanneur ne sont secourus (DE-S5)
    # Validée par JF le 2026-11-29

    Contexte:
      Étant donné un vaisseau "Renfort" amarré à "P1" avec ces modules
        | modèle          | quantité |
        | hull            | 1        |
        | fusion_reactor  | 1        |
        | thruster        | 2        |
        | radiator        | 1        |
        | hold            | 1        |
        | generator       | 1        |
        | recycler        | 1        |
        | fuel_tank       | 1        |
        | infirmary       | 1        |
        | airlock_control | 1        |
        | flight_computer | 1        |
        | antenna         | 1        |
      Et le réservoir de "Entraide" rempli de 24000 kg
      Et le réservoir de "Aube" rempli de 24000 kg
      Et le réservoir de "Renfort" rempli de 24000 kg
      Et la caisse du propriétaire "propriétaire de Entraide" ouverte avec 0 crédits
      Et la caisse du propriétaire "propriétaire de Renfort" ouverte avec 0 crédits
      Et le service de dépannage de "Entraide" à "B1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille
      Et le service de dépannage de "Renfort" à "P1" à 9810 mm/s², à 10 crédits par kilogramme avec une marge de 100 pour mille

    @simplification
    Exemple: Personne ne répond à un abordage
      Étant donné la destination "P1" est programmée pour "Aube" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Aube" coupée
      Quand l'appel de détresse "boarding" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 100
      Alors aucune mission de dépannage n'a commencé

    @simplification
    Exemple: Un vaisseau à quai ne reçoit aucune mission
      Quand l'appel de détresse "system_failure" de "Aube" est déclaré
      Et le monde avance jusqu'au tick 100
      Alors aucune mission de dépannage n'a commencé

    @simplification
    Exemple: Un dépanneur à la dérive n'est pas secouru
      Étant donné la destination "B1" est programmée pour "Renfort" à 9810 mm/s²
      Et le monde avancé jusqu'au tick 10
      Et la propulsion de "Renfort" coupée
      Quand l'appel de détresse "system_failure" de "Renfort" est déclaré
      Et le monde avance jusqu'au tick 100
      Alors aucune mission de dépannage n'a commencé
      Et "Entraide" est à quai à "B1"
