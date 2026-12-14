# Composant : liaison de données et transpondeur

- Statut : proposée, après validation de JF du 2026-12-07
- Porte visée : client Godot et protocole de commandes
- Suppose : `specs/noyau/mfd-pilote.md`, `specs/noyau/acces-aux-systemes-et-panneaux.md`
- Ne définit aucune valeur du monde ni aucun code d'autorisation réel

## 1. Objet

Le MFD `DATA` sert à établir une liaison avec une station ou un vaisseau détecté.
Le MFD `COMM` sert aux communications et au transpondeur.

Ces pages ne réutilisent pas l'authentification technique de la session client :
la liaison DATA est une interaction du monde, soumise aux règles du serveur.

## 2. DATA LINK

### 2.1 Cibles

La liste des cibles est limitée aux stations et vaisseaux détectés à portée par le
serveur. Le client ne permet pas de saisir un identifiant de cible arbitraire.

Une cible sélectionnée est affichée avec son nom et son état de liaison.

### 2.2 Séquence

1. Le commandant demande une liaison avec une cible détectée.
2. Le serveur vérifie le poste, le commandement et la portée.
3. La cible génère un défi à usage unique.
4. Le joueur saisit dans le scratchpad le code fourni par l'autorité.
5. Le commandant transmet la réponse.
6. La cible accepte ou refuse.

Les états affichés sont :

| État | Signification |
| --- | --- |
| `OFF` | aucune liaison demandée |
| `CONNECTING` | demande transmise, réponse attendue |
| `CHALLENGE` | défi reçu, réponse attendue |
| `AUTHENTICATED` | liaison acceptée |
| `DENIED` | réponse refusée ou demande rejetée |

Après un refus, l'état reste `DENIED`. Une nouvelle demande explicite est
nécessaire pour obtenir un nouveau défi.

### 2.3 Autorité

Seul le commandant peut demander un défi et transmettre une réponse.
Une réponse incorrecte produit un refus uniquement : aucune alerte, aucun
blocage temporaire et aucun autre effet de monde ne sont définis par ce composant.

Le format du code fourni par l'autorité est opaque au client. Le client le
transmet comme une valeur de scratchpad ; il ne le calcule pas et ne l'interprète
pas.

## 3. COMM et transpondeur

COMM couvre les communications vocales et textuelles, ainsi que le transpondeur.

Les états du transpondeur sont :

- `OFF` ;
- `STBY` ;
- `ON` ;
- `IDENT`.

Le code et l'état peuvent être demandés depuis COMM. Le serveur vérifie :

1. que le personnage est au poste ;
2. qu'il possède l'autorité de commandement ;
3. que la valeur demandée est conforme au contrat.

Le client n'applique jamais localement une modification acceptée : il affiche
l'état et le code reçus dans la projection serveur.

## 4. Contrat à implémenter

Le protocole doit fournir :

- une projection des cibles DATA détectées et de l'état de liaison ;
- une intention de demande de liaison ;
- une intention de réponse au défi ;
- une intention de changement d'état du transpondeur ;
- une intention de changement de code du transpondeur ;
- des résultats acceptés ou refusés traduisibles ;
- des tests serveur d'autorité, de poste, de portée, de cible inconnue et de
  réponse incorrecte.

Les noms définitifs des intentions, des faits et des champs sont à fixer dans
les schémas correspondants avant l'implantation.

## 5. Invariants

- Le client ne choisit jamais une cible absente de la détection serveur.
- Le client ne calcule jamais la réponse au défi.
- Une réponse incorrecte n'a aucun effet autre que le refus et l'état `DENIED`.
- Le serveur reste l'autorité pour la liaison et le transpondeur.
- Aucun code, identifiant de session ou identifiant de compte réel n'est affiché
  dans le MFD.

## 6. Questions ouvertes

- noms et versions des intentions ;
- forme des projections et des résultats ;
- définition exacte de « détecté à portée » ;
- source et stockage des codes fournis par les autorités ;
- contenu des communications vocales et textuelles.
