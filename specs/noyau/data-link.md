# Composant : page DATA LINK des MFD

- Statut : même statut que `specs/noyau/mfd-pilote.md`, dont le texte est repris sans changement de fond le 2026-12-25 (plafond de 3 000 mots par spécification, `CLAUDE.md`)
- Date : 2026-12-25
- Porte visée : travaux du client sous dérogation (`docs/decisions/2026-11-26-client-godot.md`, C3)
- Origine : `specs/noyau/mfd-pilote.md`, 3.6
- Suppose : `specs/noyau/mfd-pilote.md`, `specs/noyau/service-de-depannage.md`
- Source des règles : aucune règle de jeu ni valeur du monde ajoutée

## 1. Objet

La page `DATA`, qui sert à la liaison de données entre vaisseaux et stations.

## 2. Comportement

Première version jouable (2026-12-24, `docs/decisions/2026-12-24-equipage-de-joueurs.md`) : `DATA` liste les vaisseaux de joueurs à portée, permet d'en rejoindre un à la dérive et de lui donner du carburant à couple. Le défi et le transpondeur ci-dessous restent à construire.

En vol, `DATA` montre aussi le ravitailleur disponible : heure d'arrivée, quantité et prix. Sur la sous-page RAVITAILLEMENT, la touche APPEL puis CONF l'appelle ; la page suit ensuite sa venue et le plein (`specs/noyau/service-de-depannage.md`, section 3.11).

`DATA` ne présente plus la fiche technique du vaisseau. Elle sert à la liaison de données :

- cibles limitées aux stations et vaisseaux détectés à portée ;
- demande de liaison vers une cible ;
- la cible génère le défi unique ;
- l'autorité fournit au joueur le code de réponse au défi ;
- saisie de ce code dans le scratchpad par le clavier réel ;
- envoi de la réponse et affichage des états `OFF`, `CONNECTING`, `CHALLENGE`, `AUTHENTICATED` ou `DENIED`.
- après un refus, l'état reste `DENIED` jusqu'à une nouvelle demande explicite de défi.

Le protocole de liaison, les faits produits et la validation serveur doivent être spécifiés avant leur implantation.
