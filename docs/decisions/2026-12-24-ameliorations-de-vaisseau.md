# Décision : améliorations de vaisseau au chantier naval

- **Date** : 2026-12-24
- **Statut** : proposée
- **Concerne** : `2026-12-23-chantier-naval.md` ; `2026-12-23-conflit-spatial-et-petit-vaisseau.md` ; `specs/noyau/classes-et-prereglages.md` (le changement d'un système embarqué y était hors périmètre) ; `specs/noyau/interception.md`
- **Origine** : réponses de JF du 2026-12-24 aux questions fermées (domaines, lieu, pose, reprise) ; valeurs et conception de détail par Claude

## 1. Choix de JF
- Quatre domaines : moteur et réservoir, protection, tourelle, radar et antenne.
- Achat au comptoir du chantier naval des grandes stations.
- Pose par le chantier, avec un délai : le vaisseau reste à quai, le départ est refusé jusqu'à la fin des travaux.
- L'équipement remplacé est repris à la moitié de son prix neuf, comme un vaisseau.

## 2. Conception proposée par Claude
- **Pose** : une offre équipe d'un coup tous les emplacements compatibles du vaisseau ; le prix se compte par pièce.
- **Emplacements** : les trois classes reçoivent un emplacement de blindage ; le Nansen et le Polo, un emplacement de canon.
- **Effets** : les équipements portent des propriétés du catalogue, lues par le noyau sans nom d'équipement.
  - blindage : part des dégâts retirée, et part du risque de blessure retirée ;
  - canon : part ajoutée aux dégâts infligés ;
  - antenne : part des attaques évitées parce que vues à temps ;
  - propulseur de course : débit plus élevé, et part retirée au temps à tenir pour s'échapper.
- **Reprise** : refusée si la pièce remplacée vaut plus que l'achat.
- **Délai** : 120 minutes du monde pour toute pose.

Les valeurs sont dans `data/catalogue/offre_d_equipement.json` et `data/catalogue/equipements/`.

## 3. Conséquences
- Un vaisseau amélioré, repris par le chantier, est payé comme un vaisseau d'origine : ses améliorations sont perdues.
- Le stock du chantier est illimité (provisoire) : il viendra de la production des équipements.
