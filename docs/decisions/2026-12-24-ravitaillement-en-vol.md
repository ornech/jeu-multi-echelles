# Décision : ravitaillement en vol par DATA LINK

- **Date** : 2026-12-24
- **Statut** : proposée
- **Concerne** : `2026-11-29-secours-payant.md` ; `2026-11-29-deroulement-du-secours.md` ; `specs/noyau/service-de-depannage.md`, section 3.11
- **Origine** : demande de JF du 2026-12-24 ; valeurs et conception de détail par Claude

## 1. Choix de JF
- Depuis le DATA LINK du vaisseau, le joueur demande du carburant en vol.
- Un ravitailleur part, se place à côté du vaisseau et fait le plein.
- Le joueur paie.

## 2. Conception proposée par Claude
- **Ravitailleur** : les vaisseaux du service de dépannage, qui répondent aussi aux appels de détresse. Huit au départ, répartis autour des corps centraux du jeu.
- **Prix** : seul le carburant livré est facturé, 0,1 crédit par kilogramme. Le trajet est à la charge du transporteur ; un appel de détresse, lui, paie toujours le trajet.
- **Durée** : 30 minutes du monde à couple.
- **Conséquence pour le pilote** : la demande coupe les moteurs, et le vaisseau dérive jusqu'à la fin du plein. Elle ne s'annule pas (simplification provisoire).

Les valeurs sont dans `data/monde-depart/ravitaillement.toml`.

## 3. Conséquences
- Un ravitailleur occupé par un vaisseau n'est plus disponible pour les autres.
- Aucun ravitailleur ne vient d'un autre corps central.
