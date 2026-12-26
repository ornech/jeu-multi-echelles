# Composant : comptoir commercial et terminal commercial (B1 + B2)

- Statut : validée par JF le 2026-12-10
- Date : 2026-12-10
- Code : non commencé
- Porte visée : phase 3 bis (Commerce), étape 3 de l'ordre A9 de `docs/decisions/2026-12-10-jalon-commerce.md`
- Origine : référentiel « Jalon Commerce » (B1, B2) ; réponses de JF du 2026-12-10 (comptoir = lieu contenu dans la station ; relevés de prix = faits d'observation ; panier validé en un lot)
- Suppose : `specs/noyau/contractualisation.md` (B3, offres fractionnées, caution, échéances), `specs/noyau/marche-de-station.md`, `specs/noyau/paroles-de-l-equipage.md`
- Source des règles : aucune ; statut DÉCISION DE CONCEPTION

## 1. Objet

Donner au commerce un lieu précis (le comptoir), un interlocuteur (le PNJ du comptoir) et un outil (le terminal commercial). Les offres ne se consultent et ne s'acceptent qu'au terminal d'un comptoir. Tout contrat nomme son comptoir destinataire.

## 2. Périmètre

Dans le périmètre : le comptoir comme lieu ; l'identification du comptoir sur offres et contrats ; l'intention de validation d'un panier ; les relevés de prix et leur restitution ; la vue du terminal ; la scène et le dialogue du comptoir (client).

Hors périmètre : la négociation (règle A10, bloc B3.3 ultérieur ; le champ « rémunération négociée » du panier est absent ici) ; la restitution et l'abandon (B6/B8 ; le dialogue n'en propose l'entrée qu'une fois ces blocs livrés) ; conteneurs et manutention (B4, B5).

## 3. Règles

### 3.1 Le comptoir (B1)

- R1. Un comptoir est un lieu d'archétype `comptoir` contenu (`contenir_lieu`) dans une station. Il est une donnée du monde de départ : chaque station qui publie des offres en a au moins un. Statut : CHOIX FICTIF.
- R2. Un comptoir est accessible en permanence : aucune règle d'horaire ni de fermeture.
- R3. Une offre porte le comptoir qui la publie ; un contrat porte le comptoir destinataire. La station se déduit du comptoir (lieu contenant) et n'est plus stockée seule.
- R4. Une offre dont la station n'a pas de comptoir est refusée au chargement du monde (erreur de validation des données).

### 3.2 Accès aux offres (B1.4, B2.2)

- R5. La vue des offres n'est produite que pour un personnage présent dans le comptoir. Hors comptoir (vaisseau, Datapad), la vue est vide et l'intention d'acceptation est refusée avec le motif `delivery_not_at_counter`.
- R6. Les offres affichées viennent exclusivement des offres de la simulation. Aucune offre n'est créée pour le terminal.
- R7. Pour chaque offre, la vue donne : donneur d'ordre, bien, quantité disponible (le reste), station et comptoir destinataires, rémunération (quantité × tarif de fret), distance, masse, volume, caution, échéance d'acceptation, échéance de livraison, pénalité de retard, et ce qui sera retenu à la livraison : commission du vendeur, frais du trajet, part de l'équipage (contractualisation, §3.3). Le terminal en déduit le gain net.

### 3.3 Relevés de prix (B2.3)

- R8. Quand le personnage ouvre le terminal d'un comptoir, le noyau enregistre, pour chaque bien de la station, un fait de relevé (`market.price.observed` : station, bien, prix, tick, observateur). Le fait vient d'une intention d'ouverture validée. Une station sans marché n'a aucun prix à relever : l'ouverture est refusée avec la raison `market_none_here`, et le terminal montre ses offres.
- R9. Le terminal montre : le prix local courant ; pour les autres stations, le dernier relevé connu du personnage avec son tick ; la série des relevés du personnage pour un couple station-bien (graphique côté client).
- R10. Un prix distant n'est jamais présenté comme actuel : la vue donne toujours le tick du relevé. Sans relevé, la station distante n'est pas listée.
- R11. La vue ne contient que les relevés du personnage (A15) ; jamais la ligne de marché réelle d'une autre station.

### 3.4 Photographie et panier (B2.4 à B2.6)

- R12. La vue porte le tick de sa photographie. Le panier est composé côté client : lignes (offre, quantité demandée).
- R13. Le panier est validé par une intention unique `delivery.basket.submit` portant les lignes et le vaisseau. Le noyau revérifie, au tick de validation, pour chaque ligne : offre encore ouverte, quantité ≤ reste, caution couverte, capacité cargo du vaisseau (marchandises embarquées et engagements déjà affectés compris).
- R14. Tout ou rien : si une ligne échoue, aucun contrat n'est créé ; la réponse est un panier révisé (par ligne : ok, quantité disponible réduite, ou indisponible, avec le motif) et demande une nouvelle confirmation. Le noyau n'accepte jamais une quantité différente de celle présentée sans cette confirmation.
- R15. Si toutes les lignes passent, chaque ligne devient un contrat indépendant (règles de B3) ; la validation est atomique.
- R16. Le panier affiche : biens, quantités, destinations, conteneurs nécessaires (pour chaque part, quantité ÷ capacité du conteneur standard, arrondie au supérieur ; valeur fournie par B4, absente tant que B4 n'existe pas), rémunération totale, cautions totales, incompatibilités (capacité, caution, offre périmée).

### 3.5 Terminal et scène (client)

- R17. Le terminal a sa propre identité graphique : cadre, typographie et palette propres, distincts du poste de pilotage. Il peut réutiliser les mécanismes techniques des MFD (cadre de page, boutons) sans en reprendre l'apparence.
- R18. La scène du comptoir (vue 2D `tools/deck`) contient : espace commercial, comptoir, PNJ derrière le comptoir, terminal fixe, mobilier, zone d'interaction. Elle respecte les assets et conventions déjà retenus.
- R19. Le dialogue avec le PNJ propose : consulter les offres, ouvrir le terminal, consulter les contrats concernés, quitter. Les entrées négociation et restitution/abandon sont ajoutées par leurs blocs. Aucun texte n'est écrit dans le noyau (A12) : les phrases viennent de `client/locale/fr.po`.
- Si le PNJ du comptoir meurt, le joueur ne peut plus ouvrir son dialogue ni y revenir depuis le terminal. Le terminal commercial fixe reste accessible et conserve ses fonctions ; quitter ce terminal ferme alors le comptoir. La mort du PNJ ne ferme pas le magasin.

## 4. Valeurs du monde

| Valeur | Statut | Source |
|---|---|---|
| Comptoirs du monde de départ (un par station) | CHOIX FICTIF | aucune |
| Archétype `comptoir` | CHOIX FICTIF | aucune |

## 5. Conséquences sur l'existant

- `contrat_de_livraison.json` et les offres : le champ `station_destination` devient `comptoir_destination` ; `station_offre` devient `comptoir_offre`. Les scénarios B3 qui nomment une station sont mis à jour (exception Commerce) et le compte rendu le signale.
- `specs/noyau/panneau-des-contrats-de-livraison.md` (autre session, non validée) : remplacée dans son rôle par le terminal ; le panneau est retiré du client.

## 6. Tests

Voir `crates/kernel/tests/features/comptoir_et_terminal_commercial.feature` ; tests techniques : CT-T01 reproductibilité de la validation du panier (même état, même résultat) ; CT-T02 conservation des quantités sur refus (aucun reste modifié) ; CT-T03 déterminisme des identifiants de faits de relevé ; CT-T04 schéma `market.price.observed` déclare `x-emitters` et `x-kinds`.
