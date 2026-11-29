# Décision : MFD de base d'un vaisseau et écran DATA

- **Date** : 2026-11-29
- **Statut** : proposée
- **Concerne** : `2026-11-29-mfd-et-installations-de-bord.md` (IB1 ; questions ouvertes « liste » et « présence à bord ») ; `2026-11-29-prereglages-et-emplacements.md` (PR3)
- **Origine** : réponses de JF du 2026-11-29 à des questions fermées ; rédaction de Claude

## 1. Problème

Une classe de vaisseau donne des MFD de base, consultés à la passerelle, mais aucune liste n'est fixée. Rien ne dit non plus ce que la passerelle montre de la cargaison, ni comment les consulter tant qu'aucun lieu « passerelle » n'existe.

## 2. Choix de JF

| Repère | Choix |
| --- | --- |
| MB1 | La passerelle ne montre **aucune donnée de la soute**. |
| MB2 | La liste des MFD de base est écrite dans la **fiche de la classe**, et chacun est choisi parmi les systèmes du champ `systemes` de cette fiche. |
| MB3 | Cargo léger : **navigation**, **propulsion** et **capteurs et communications** (pages NAV, PROP et COMM de la maquette). |
| MB4 | Tout vaisseau a en plus un écran commun **DATA** (fiche du vaisseau), sans ligne dans `systemes` et sans cargaison. |
| MB5 | Tant qu'aucun lieu « passerelle » n'existe, tout personnage **à bord** consulte tous les MFD de base (simplification provisoire). |

Statut des choix et de la liste du cargo léger : DÉCISION DE CONCEPTION, non sourcée.

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| lien avec PR3 | inchangé : la présence d'un système ne donne pas d'écran ; seule la liste des MFD de base le fait |
| contrôle | un MFD de base qui vise un système absent de la classe est une donnée refusée |
| simplification MB5 | à remplacer par la présence à la passerelle, avec l'espace de vie du vaisseau |

## 4. Conséquences

- La page PROP affiche la masse totale du vaisseau : la masse de la cargaison s'en déduit. Ce point a été signalé à JF lors du choix MB1.
- La maquette jetable montre encore la cargaison (pages DATA et PROP).

## 5. Questions ouvertes

| Sujet | Question |
| --- | --- |
| soute | contenu de son MFD, consulté sur place |
| COMM | contenu de l'écran (spécification à voir plus tard, JF) |
| DATA | liste des données affichées : fixée par `2026-11-29-vue-du-vaisseau.md` (acceptée le 2026-11-29) |
| systèmes sans écran | énergie, chaleur, support vie, structure, sécurité : rien d'autre que les alarmes pour l'instant |
