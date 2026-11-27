# Décision : les orbites des planètes et des satellites viennent de l'interface Horizons

- **Date** : 2026-11-26
- **Statut** : abandonnée
- **Origine** : choix de JF du 2026-11-26 (question fermée sur les planètes : « Interface Horizons ») ; détails rédigés par Claude
- **Modifie** : `2026-11-26-donnees-astronomiques-de-reference.md`, §3 (sources) et §4, deuxième point (simplification) ; règle son point ouvert sur les pages HTML (§5) pour les orbites. Le reste est inchangé.
- **Raison du changement** : obtenir les orbites par une interface automatique plutôt que par la saisie de pages HTML. La documentation consultée montre que Horizons fournit des éléments instantanés (osculateurs), et non des moyennes [@jplhorizons].

## Décision

### H1. Source des orbites (choix de JF)

Les éléments orbitaux des huit planètes, de la Lune, de Phobos et de Deimos viennent de Horizons [@jplhorizons]. Ceux des astéroïdes restent tirés de la base des petits corps [@jplsbdbqueryapi]. Les pages [@jplsatelements; @jplplanetapproxpos] ne servent plus de source d'orbite.

### H2. Éléments demandés (proposition de Claude)

1. Éléments osculateurs à une seule date : le jour de l'extraction, à 00:00 TDB.
2. Plan de référence écliptique. Sa correspondance avec l'écliptique J2000 des astéroïdes est vérifiée sur une première réponse réelle, avant tout code ; à défaut, la question revient à JF.
3. Centres : le Soleil pour les planètes, la Terre pour la Lune, Mars pour Phobos et Deimos.
4. La Terre est placée sur l'orbite du barycentre Terre–Lune.
5. Le contact transmis à JPL (§6 de la décision modifiée) l'est aussi à Horizons, service de JPL.

### H3. Constante ajoutée aux sources (proposition de Claude)

L'unité astronomique [@jplastropar] convertit en kilomètres les orbites des astéroïdes.

### H4. Simplifications provisoires (proposition de Claude)

| Identifiant | Simplification | Phénomène qui la remplacera |
| --- | --- | --- |
| `two_body_propagation` | à une autre date que son époque, la position vient d'une orbite à deux corps ; la fidélité diminue avec l'écart, vite pour la Lune ; vaut pour tous les corps | éphémérides précises |
| `earth_at_barycentre` | la Terre est placée au barycentre Terre–Lune | position de la Terre autour du barycentre |

## Avantages et coûts

| Avantage | Coût ou piège |
| --- | --- |
| aucune orbite saisie à la main | les tailles et les rotations restent hors de portée d'une lecture structurée [@jplhorizons] |
| mêmes champs d'orbite pour tous les corps ; plus de conversion depuis le plan de Laplace | positions fausses loin de la date d'extraction : une nouvelle extraction déplace l'époque |
| positions fidèles près de la date d'extraction | dépendance à un second service et à la forme de sa réponse en texte |

## Conséquences

- Aucun code ni aucune donnée n'est ajouté par cette décision.
- La spécification `specs/noyau/import-astronomique.md` suit cette décision.
