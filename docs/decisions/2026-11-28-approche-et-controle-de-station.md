# Décision : contrôle de station, approche et amarrage

- **Date** : 2026-11-28
- **Statut** : proposée
- **Concerne** : `2026-11-28-vol-carburant-et-panne.md` (suite du vol) ; futur contrôle des stations et des bases
- **Origine** : choix et textes de JF du 2026-11-28 ; mise en forme et section 4 de Claude

## 1. Choix de JF

| Point | Choix |
| --- | --- |
| docks | une station a plusieurs docks ; si aucun n'est libre, le contrôle demande une mise en orbite d'attente |
| amarrage | automatique |
| joueurs | machine à états (section 2) lors d'une approche avec contrôle |
| PNJ, joueur présent dans le secteur | les mêmes règles que les joueurs |
| PNJ, aucun joueur dans le secteur | approche la plus courte possible, voire dispensée des règles d'approche, en suivant la séquence de la section 2 |
| nom du contrôle | « <nom de la station> Control » (proposition de JF) ; la chaîne est composée par le client (A12) |

Début de la séquence énoncé par JF : contact et identification auprès du contrôle (nom, intention, cargaison, armement) ; autorisation ou refus, avec couloir et créneau ; attente si le créneau n'est pas libre.

## 2. Séquence (texte transmis par JF, reproduit tel quel)

### Séquence complète d'amarrage — tous cas

#### États de la machine

```
┌─────────────────────────────────────────────────────────────────────────┐
│  1. CONTACT                                                              │
│     ↓                                                                    │
│  2. IDENTIFICATION                                                       │
│     ↓                                                                    │
│  3. PRIORISATION (file d'attente)                                        │
│     ↓                            ↓                                       │
│  4. AUTORISATION              REFUS ──→ 10. ANNULED                     │
│     ↓                                                                    │
│  5. HOLDING (attente) ──────────────────────────────────────────┐       │
│     ↓ (slot libre)                  ↑ (redirection)            │       │
│  6. PHASING                        │                           │       │
│     ↓                              │                           │       │
│  7. RENDEZ-VOUS                    │                           │       │
│     ↓                              │                           │       │
│  8. ALIGNEMENT                     │                           │       │
│     ↓                              │                           │       │
│  9. APPROCHE FINALE                │                           │       │
│     ↓                              │                           │       │
│  10. CAPTURE                        │                           │       │
│     ↓                              │                           │       │
│  11. DOCKED                         │                           │       │
│     ↓                              │                           │       │
│  12. SEPARATION                     │                           │       │
│     ↓                              │                           │       │
│  13. DEPART ───────────────────────┴───────────────────────────┘       │
└─────────────────────────────────────────────────────────────────────────┘
```

---

#### 1. CONTACT

| Cas | Comportement |
|---|---|
| Vaisseau identifié (base de données) | → 2. IDENTIFICATION |
| Vaisseau inconnu | Demande de codes d'identification. Si refus → **REFUS** (10) |
| Vaisseau signalé hostile | → **REFUS** + alerte défense station |
| Canal saturé (trop de contacts simultanés) | → **HOLDING** (file d'attente de contact) |

#### 2. IDENTIFICATION

Le vaisseau déclare : nom, intention (commerciale, militaire, civile, urgence), cargaison, armement, équipage.

| Cas | Comportement |
|---|---|
| Intention valide + armement déclaré | → 3. PRIORISATION |
| Armement non déclaré (militaire) | → **REFUS** ou inspection (si station militaire alliée) |
| Cargaison interdite (sanctions) | → **REFUS** |
| Urgence médicale / détresse | → **PRIORITÉ MAX** (saute la file) |
| Intention incohérente (déclare « commerce » mais orbite de combat) | → **REFUS** + alerte |

#### 3. PRIORISATION (file d'attente)

Le contrôle gère une **file priorisée** (comme un ATC) :

| Classe | Priorité | Exemple |
|---|---|---|
| **URGENCE** | 0 (max) | Détresse, avarie, fuite de pressurisation |
| **MILITAIRE** | 1 | Convoi armé, patrouille |
| **COMMERCIALE** | 2 | Fret, passagers |
| **CIVILE** | 3 | Exploration, tourisme |
| **NON IDENTIFIÉE** | 4 (min) | Vaisseau inconnu accepté par défaut |

**Règles de la file :**
- Même priorité → **FIFO** (premier arrivé, premier servi)
- Un vaisseau en file peut **changer de slot** (redirection vers un autre dock)
- Un vaisseau en file peut **abandonner** (→ 10. ANNULED, Δv déjà consommé perdu)
- Un vaisseau en file peut être **promu** (urgence survenue)
- **Timeout** : si un vaisseau attend plus de X orbites sans fuel suffisant → le contrôle doit soit l'autoriser, soit le refuser formellement (sinon le PNJ annule sa mission)

| Cas | Comportement |
|---|---|
| Slot disponible pour la priorité du vaisseau | → 4. AUTORISATION |
| Aucun slot, mais un slot inférieur va se libérer | → 5. HOLDING (avec slot assigné) |
| Station saturée (0 slot) | → 5. HOLDING (orbite d'attente lointaine) |
| Station fermée (maintenance, urgence) | → **REFUS** (redirection vers station voisine ou retour) |
| Vaisseau annule | → 10. ANNULED |
| Menace détectée pendant l'attente | → **RÉVOCATION** (s'éloigner immédiatement) |

#### 4. AUTORISATION

Le contrôle transmet :
- Slot assigné (dock n°, couloir d'approche)
- Fenêtre de temps (le slot est réservé pour N minutes)
- Vitesse max d'approche
- Axe d'approche (prograde, rétrograde, ou latéral)

| Cas | Comportement |
|---|---|
| Autorisation standard | → 6. PHASING |
| Autorisation avec contrainte (ex. « approche latérale uniquement, débris en prograde ») | → 6. PHASING (contrainte ajoutée) |
| Fenêtre expirée avant d'arriver | → Retour 5. HOLDING (nouvelle autorisation) |
| Autre vaisseau a pris le slot (bug / erreur ATC) | → Retour 3. PRIORISATION (nouvelle file) |

#### 5. HOLDING (attente)

Le vaisseau maintient une **orbite d'attente** assignée :
- Distance : 50–500 km (selon la charge de la file)
- Plan : même que la station, phase opposée au dock assigné
- Le contrôle peut :
  - **Allonger** (changement de slot) → rester en HOLDING
  - **Rediriger** (autre dock) → HOLDING sur nouvelle orbite
  - **Révoquer** (menace) → s'éloigner (→ 10. ANNULED ou fuite)
  - **Autoriser** → 6. PHASING

| Cas | Comportement |
|---|---|
| Fuel suffisant pour l'attente | Rester en HOLDING |
| Fuel insuffisant pour l'attente complète | → **ALERTE** : le contrôle doit trancher (autoriser maintenant ou refuser). Si refus → le PNJ annule ou force (risque) |
| Oxygène / nourriture critique (PNJ avec équipage) | → **PRIORITÉ URGENCE** (saute la file) |
| Menace (pirate) détectée | → **RÉVOCATION** ou **COMBAT** (si le PNJ est armé et en mode combat) |
| Le PNJ change de destination (nouvelle mission) | → **ANNULED** (abandonner la file) |
| Collision imminente avec un autre vaisseau en HOLDING | → **ÉVITEMENT** (manœuvre d'urgence, le contrôle ajuste les orbites) |

#### 6. PHASING

Δv pour rejoindre l'orbite de la station (même altitude, même plan).

| Cas | Comportement |
|---|---|
| Δv disponible | → 7. RENDEZ-VOUS |
| Δv insuffisant | → Retour 5. HOLDING (attendre que l'orbite converge naturellement) ou **ANNULED** |
| Perturbation (solar storm, débris) pendant le tir | → Correction ou retour 5. HOLDING |
| Menace détectée pendant le phasing | → **RÉVOCATION** (s'éloigner) ou **COMBAT** |
| Le slot expire pendant le phasing | → Retour 5. HOLDING (nouvelle autorisation) |

#### 7. RENDEZ-VOUS (100 km → 100 m)

Suivi de la cible, réduction de distance.

| Cas | Comportement |
|---|---|
| Trajectoire nominale | → 8. ALIGNEMENT |
| Dérive hors couloir | → Correction. Si correction > fuel disponible → **ANNULED** |
| Cible bouge (station en manœuvre, autre vaisseau passe) | → Recalcul de trajectoire |
| Menace dans le couloir (pirate en embuscade) | → **RÉVOCATION** ou **COMBAT** |
| Collision imminente (autre vaisseau dans le couloir) | → **ÉVITEMENT** (le contrôle réorganise les couloirs) |
| Perte de communication avec le contrôle | → **ANNULED** (sécurité) ou continuer si autonomie (mode militaire) |

#### 8. ALIGNEMENT

Alignement des axes sur le dock (position + orientation).

| Cas | Comportement |
|---|---|
| Alignement nominal | → 9. APPROCHE FINALE |
| Angle > seuil (> 5°) | → Correction RCS. Si fuel RCS insuffisant → **ANNULED** |
| Dock occupé (bug ATC, autre vaisseau encore attaché) | → Retour 5. HOLDING |
| Dock endommagé (impact précédent) | → **REDIRECTION** vers autre dock (retour 4) |
| Vent / poussée de radiation (si applicable) | → Correction continue |

#### 9. APPROCHE FINALE (< 10 m, < 0.1 m/s)

| Cas | Comportement |
|---|---|
| Nominale | → 10. CAPTURE |
| Vitesse > seuil au contact | → **IMPACT** (dégâts) + refus de la station → retour 5. HOLDING (réparation) |
| Angle > seuil au contact | → Le dock se rétracte, vaisseau repoussé → retour 8. ALIGNEMENT |
| Fuel RCS épuisé | → **PANNE** : le vaisseau dérive. Le contrôle doit décider (récupération par bras robotique de la station ou abandon) |
| Menace tire pendant l'approche | → **COMBAT** ou **ÉVITEMENT** (perte d'alignement → retour 8) |

#### 10. CAPTURE

Automatique une fois dans la zone de capture (cones, bras, cône de guidage).

| Cas | Comportement |
|---|---|
| Capture nominale | → 11. DOCKED |
| Échec de capture (mécanique, capteur) | → Retour 9. APPROCHE FINALE (2e essai max, sinon ANNULED) |
| Impact (vitesse/angle trop haut) | → Dégâts + **ANNULED** (réparation obligatoire) |

#### 11. DOCKED

Le vaisseau est amarré.

| Cas | Comportement |
|---|---|
| Nominale | → 12. SEPARATION (quand le PNJ a fini) |
| Station en alarme (attaque) | → Le vaisseau est **verrouillé** (ne peut pas partir) jusqu'à fin d'alerte |
| Avarie du vaisseau pendant l'amarrage | → Réparation à la station (coût) |
| Le PNJ change de mission | → 12. SEPARATION (nouvelle destination) |

#### 12. SEPARATION

| Cas | Comportement |
|---|---|
| Nominale | → 13. DEPART |
| Échec de déverrouillage (mécanique) | → Le vaisseau reste attaché (bug / avarie) |
| Poussée de séparation trop forte | → Vaisseau s'éloigne trop vite → recalcul de trajectoire |
| Poussée insuffisante | → Le vaisseau reste collé → 2e essai |

#### 13. DEPART

Éloignement + retour en orbite de croisière.

| Cas | Comportement |
|---|---|
| Nominale | → Fin (nouvelle mission) |
| Menace au départ (pirate qui attendait) | → **COMBAT** ou **FUIE** |
| Δv insuffisant pour rejoindre l'orbite de croisière | → Retour en HOLDING (attendre convergence) |

---

#### Cas transversaux (peuvent survenir à n'importe quelle phase)

| Événement | Effet sur la machine |
|---|---|
| **Menace / pirate** | Révoque l'autorisation → le vaisseau doit s'éloigner ou combattre. Si combat → l'automatisation est désactivée, le PNJ passe en mode combat. Après combat → retour à la phase où il était (si fuel) ou HOLDING |
| **Avarie du vaisseau** | Priorité URGENCE (saute la file). Si avarie critique → le vaisseau ne peut pas compléter l'approche → abandon ou récupération |
| **Fermeture de la station** | Tous les vaisseaux en HOLDING sont notifiés → ANNULED ou redirection |
| **Collision imminente** (2 vaisseaux) | Le contrôle impose une manœuvre d'évitement à l'un des deux (priorité : le plus proche du dock a le droit de passage) |
| **Perte de communication** | Le vaisseau annule (sécurité) sauf mode militaire (autonomie) |
| **Timeout global** | Si un vaisseau est bloqué > X temps dans un état non terminal → le contrôle force une transition (ANNULED ou AUTORISATION) |
| **Changement de mission du PNJ** | Le vaisseau abandonne la file (→ ANNULED) et part vers la nouvelle destination |
| **Débris / champ d'astéroïdes** dans le couloir | Le contrôle ferme le couloir → tous les vaisseaux en approche sont mis en HOLDING |

---

#### Résumé : les 13 états + transitions

| État | Entrée | Sorties possibles |
|---|---|---|
| 1. CONTACT | Mission assignée | 2, 10 (refus) |
| 2. IDENTIFICATION | Contact réussi | 3, 10 (refus) |
| 3. PRIORISATION | ID validée | 4, 5, 10 (abandon) |
| 4. AUTORISATION | Slot assigné | 6, 5 (fenêtre expirée) |
| 5. HOLDING | Pas de slot / redirection | 4, 6, 10 (annulation, fuel), COMBAT |
| 6. PHASING | Autorisation | 7, 5 (échec), 10 (menace) |
| 7. RENDEZ-VOUS | Phasing OK | 8, 5 (dérive), 10 (menace) |
| 8. ALIGNEMENT | RV OK | 9, 8 (échec), 5 (dock occupé) |
| 9. APPROCHE FINALE | Alignement OK | 10, 8 (échec), COMBAT |
| 10. CAPTURE | Proximité OK | 11, 9 (échec), IMPACT |
| 11. DOCKED | Capture OK | 12, COMBAT (alarme) |
| 12. SEPARATION | Mission terminée | 13, 12 (échec) |
| 13. DEPART | Séparation OK | Fin, COMBAT |

Chaque transition a un **coût** (Δv, fuel, temps, oxygène) que le PNJ doit pouvoir payer, sinon il est forcé vers ANNULED.

## 3. Distances du contrôle d'une station ou d'une base (texte transmis par JF)

| Paramètre | Valeur |
|---|---|
| Secteur de contrôle ATC | **150 km** (compromis : assez grand pour la file d'attente, assez petit pour le pacing) |
| Orbite d'attente | 75–100 km de la station |
| Début du rendez-vous | 50 km |
| Approche finale | 2 km |
| Keep-out | 200 m |

## 4. Points à régler avant la spécification

| Point | Constat |
| --- | --- |
| numérotation | le numéro 10 désigne à la fois `CAPTURE` et `ANNULED` |
| distance d'attente | 50 km (exemple de l'énoncé), 75 à 100 km (section 3), 50 à 500 km (section 2) |
| rendez-vous | 100 km à 100 m (section 2) ; début à 50 km (section 3) |
| approche finale | moins de 10 m (section 2) ; 2 km (section 3) |
| orbite d'attente | autour de Phobos, une orbite à 75 km n'est pas tenable : sa gravité ne domine que sur environ 17 km (à vérifier) ; il faudrait une orbite voisine autour de Mars ou une position tenue |
| base au sol | un atterrissage n'est pas un amarrage |
| systèmes absents | combat et menaces, droit et sanctions, armement, équipage et vivres, carburant de manœuvre fine, dégâts et réparations, débris et tempêtes, communications |
| milieu | le vide n'a pas de vent |
| valeurs à fixer | nombre de docks par station, durée d'un créneau, attentes maximales, nombre d'essais |
| dispense des PNJ | à définir : les refus, priorités, docks occupés et coûts demeurent-ils sans joueur dans le secteur ? |
| bascule | à définir : que devient l'approche courte d'un PNJ quand un joueur entre dans le secteur |
| rythme du joueur | à k = 24, 2 km parcourus à 1 m/s durent environ 83 s réelles ; une bulle (temps ralenti) les porterait à environ 33 min |
| sources | à demander à JF règle par règle : « doit-il être sourcé ? » |

Aucun code n'est écrit par cette décision.
