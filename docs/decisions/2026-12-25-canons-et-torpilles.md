# Décision : canons à cadence croissante et torpilles

- **Date** : 2026-12-25
- **Statut** : proposée
- **Concerne** : complète `2026-12-24-ameliorations-de-vaisseau.md` ; `specs/noyau/interception.md`
- **Origine** : demande de JF du 2026-12-25 ; valeurs et mode de tir par Claude, à qui JF les a délégués

## 1. Choix de JF
- Trois canons de tourelle, de cadence croissante, parmi les améliorations de vaisseau.
- Des torpilles aux dégâts très importants : une arme de guerre, pas de défense. Achat à l'unité, montage impossible sur certaines classes.

## 2. Conception proposée par Claude
- **Canons** : même emplacement que le canon lourd, un seul modèle à la fois. Le canon lourd ajoute des dégâts, les trois autres de la cadence : +50 %, +100 %, +200 %.
- **Accrochage** (demande de JF du 2026-12-26) : plus la cadence est élevée, plus la tourelle accroche vite et vise juste. Le canon d'origine est le moins précis ; le canon lourd accroche comme lui.
- **Emplacements de torpille** : aucun sur le Slocum, deux sur le Nansen, quatre sur le Polo.
- **Achat** : une torpille par emplacement libre ; sans emplacement libre, l'achat est refusé.
- **Tir** : depuis la tourelle, contre l'agresseur accroché et à portée. La torpille est guidée tant que l'accrochage tient. Elle est lente et le délai entre deux tirs est long : l'agresseur peut encore frapper avant l'impact.
- **Consommation** : le noyau retire la torpille au tir, touché ou non.
- **Équipage géré par le jeu** : il n'en tire jamais, pour ne pas dépenser l'argent du joueur à sa place.

Les valeurs sont dans `data/catalogue/offre_d_equipement.json`, `data/catalogue/equipements/` et `client/data/combat.json`, provisoires.

## 3. Conséquences
- Une torpille ne sert que contre un agresseur : tirer sur un vaisseau quelconque attend les règles d'une attaque par le joueur.
- Aucun État ne contrôle ni n'interdit cette arme (provisoire) : ce contrôle viendra avec la douane et la contrebande.
