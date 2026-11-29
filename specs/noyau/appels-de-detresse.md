# Composant du noyau : appels de détresse

- Statut : validée par Claude sur délégation de JF du 2026-11-29, accord compris pour les scénarios de la section 7
- Date : 2026-11-29
- Code : fait le 2026-11-29 (DS-T01 à T10, scénarios de la section 7 réussis)
- Porte visée : aucune en propre ; premier des trois modules du secours (appels, rendez-vous, secours payant)
- Met en œuvre `docs/decisions/2026-11-29-appels-de-detresse.md` (acceptée)
- Suppose : `specs/noyau/vol-et-carburant.md`
- Source des règles : `aucune` ; statut DÉCISION DE CONCEPTION

## 1. Objet

Permettre à un vaisseau d'appeler à l'aide, quelle qu'en soit la raison : il émet une **nature de détresse** et le **code de transpondeur** qui lui correspond, jusqu'à la levée de l'appel. La panne sèche déclenche l'appel d'elle-même.

Exemple : la Navette tombe à sec en route. Au même instant du monde, elle émet « panne sèche », code 7700. Un autre vaisseau, touché par une fuite, émet le même code avec la nature « fuite de la coque ».

Le composant dit qui appelle, pourquoi et depuis quand. Il ne décide rien et ne déclenche aucune réaction.

Hors périmètre : rejoindre un vaisseau ; secours, prix et paiement ; qui reçoit l'appel, portée et délai ; pannes, fuites et abordages eux-mêmes ; niveaux d'urgence ; sanction d'un faux appel ; effet sur le service de ravitaillement ; carte, tableau de bord, journal de bord et client.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| le canal transporte des faits, jamais des coefficients | `CLAUDE.md` |
| noyau déterministe, sans flottant | `CLAUDE.md` ; `specs/noyau/outillage-du-depot.md` |
| aucune donnée du monde dans le code ; aucune chaîne affichable (A12) | décisions correspondantes |
| signaler est une primitive d'action | `docs/architecture.md`, section 9 |

## 3. Comportement

### 3.1 Données

Fichier `data/catalogue/nature_de_detresse.json`, une ligne par nature : identifiant, code (entier positif, unique, porté par les faits), désignation, code de transpondeur (entier positif), statut, source.

| Identifiant | Code | Transpondeur | Nature |
| --- | --- | --- | --- |
| `fuel_exhaustion` | 1 | 7700 | panne sèche |
| `system_failure` | 2 | 7700 | panne d'un système |
| `hull_leak` | 3 | 7700 | fuite de la coque |
| `boarding` | 4 | 7500 | abordage |
| `radio_failure` | 5 | 7600 | panne de communication |

Valeurs : DÉCISION DE CONCEPTION, source « aucune ».

Vue 16, « détresse », du modèle de données : entité NATURE_DE_DÉTRESSE, table `nature_de_detresse`. Schéma de table, SQL et contrôles du chargeur en sont déduits.

L'identifiant `fuel_exhaustion` est une convention entre les données et le code : la nature émise par le moteur à la panne sèche.

### 3.2 Faits

Genre `world`, émetteur : moteur du monde, version 1.

| Type | Champs | Origine |
| --- | --- | --- |
| `distress.nature.defined` (définition) | identifiant, code, désignation, code de transpondeur, motif de création | amorçage |
| `vessel.distress.declared` | vaisseau, code de la nature | source, ou moteur à la panne sèche |
| `vessel.distress.cancelled` | vaisseau | source |

Les faits « source » sont injectés par un scénario ou un test ; leur producteur en jeu (capitaine, système du vaisseau, règle) viendra avec les modules qui le demandent. Aucune règle n'émet ces faits.

### 3.3 Appel et levée

- Un vaisseau émet **au plus un appel**. Il le peut dans tout état : à quai, en vol, en approche, à la dérive.
- Déclarer une autre nature **remplace** l'appel ; son heure devient celle de la nouvelle déclaration. Redéclarer la même nature est refusé.
- L'appel dure jusqu'à sa **levée**. Ni l'arrivée ni l'amarrage ne le lèvent.
- Le moteur ne compare pas l'appel à l'état du vaisseau.
- Un appel ne change ni le vol, ni la position, ni le carburant, ni le service d'un porteur.

Heure d'un appel : tick du fait × durée du tick.

### 3.4 Panne sèche

Quand le moteur écrit `vessel.flight.exhausted`, si la nature `fuel_exhaustion` est définie et que le vaisseau n'émet aucun appel, il écrit aussitôt `vessel.distress.declared`, au même tick, avec la panne pour cause. Un appel déjà émis n'est pas remplacé.

### 3.5 Requête

**Appels en cours** : par identifiant de vaisseau croissant, le vaisseau, le code de la nature, le code de transpondeur et l'heure de l'appel. La requête n'écrit aucun fait. La position et la vitesse se demandent aux requêtes du vol.

### 3.6 Refus

Un fait refusé ne change ni l'état ni le FactLog.

| Code | Fait | Cas |
| --- | --- | --- |
| `unknown_reason` | définition | motif de création non défini |
| `distress_nature_exists` | définition | identifiant ou code déjà défini |
| `distress_bad_definition` | définition | code ou code de transpondeur nul ou négatif |
| `distress_unknown_vessel` | déclaration, levée | vaisseau non immatriculé |
| `distress_unknown_nature` | déclaration | code de nature non défini |
| `distress_already_declared` | déclaration | le vaisseau émet déjà cette nature |
| `distress_none` | levée | le vaisseau n'émet aucun appel |

## 4. Simplifications

| Identifiant | Simplification (provisoire) | Remplacée par |
| --- | --- | --- |
| `unanswered_call` | personne ne reçoit l'appel ni n'y répond ; il n'a aucun effet | rendez-vous, secours et réception par les réseaux |
| `single_distress` | une seule nature à la fois | les alarmes des systèmes du vaisseau |
| `declared_causes` | hors panne sèche, aucune cause n'est simulée | pannes, fuites, abordages et communications |

## 5. Invariants

- **DS-I1** Un vaisseau émet au plus un appel.
- **DS-I2** Les faits d'appel ne changent que les appels : sans eux, les autres faits sont les mêmes.
- **DS-I3** Mêmes faits, mêmes appels, au rejeu complet comme depuis un instantané.
- **DS-I4** Un monde sans nature de détresse ne reçoit aucun fait nouveau et garde les empreintes de référence.
- **DS-I5** Aucune nature ni aucun code de transpondeur n'est écrit dans le code, hors la convention de la section 3.1.

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| DS-T01 | 3.1 | Le monde de référence charge les cinq natures avec leurs codes. | acceptation |
| DS-T02 | 3.1 | Le chargeur refuse une nature sans statut, sans code de transpondeur, de code nul ou en double. | négatif |
| DS-T03 | 3.6 | Chaque code de refus est obtenu, l'état et le FactLog restant inchangés. | négatif |
| DS-T04 | DS-I1, 3.3, 3.5 | Sur des suites tirées au hasard de déclarations et de levées, les appels rendus sont ceux d'un modèle tenu par le test. | propriété |
| DS-T05 | 3.4 | La panne sèche émet l'appel au même tick avec sa cause ; elle ne remplace pas un appel et n'émet rien sans la nature. | exemple |
| DS-T06 | DS-I2 | Un même monde avec et sans appels donne les mêmes faits de vol et les mêmes positions. | métamorphique |
| DS-T07 | DS-I3 | Rejeu complet et rejeu depuis un instantané pris pendant des appels donnent les mêmes faits et appels. | métamorphique |
| DS-T08 | 3.2 | Une règle qui émet un fait d'appel est refusée. | négatif |
| DS-T09 | DS-I4 | Les empreintes de référence existantes sont inchangées. | porte |
| DS-T10 | DS-I5 | La garde des identifiants ne trouve dans le noyau, hors la convention, aucune nature. | négatif |

## 7. Scénarios d'acceptation

`crates/kernel/tests/features/appels_de_detresse.feature`.

| Id | Règle |
| --- | --- |
| DS-S1 | un appel porte la nature déclarée et le code de transpondeur de cette nature |
| DS-S2 | la panne sèche émet l'appel d'elle-même |
| DS-S3 | un appel dure jusqu'à sa levée et peut changer de nature |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| appel de détresse | `distress call` |
| nature de détresse | `distress nature` |
| code de transpondeur | `transponder code` |
| levée d'un appel | `cancellation` |

## 9. Sources

Aucune : DÉCISION DE CONCEPTION. Les codes reprennent l'usage aéronautique cité par JF ; aucune référence n'est ajoutée à la bibliographie.
