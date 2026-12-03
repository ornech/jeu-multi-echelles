# Décision : cohortes du monde de départ, une catégorie par organisation au pouvoir, conseils de la ceinture

- **Date** : 2026-12-03
- **Statut** : acceptée (JF, 2026-12-03 : « il faudra déployer les cohortes dès que possible », puis réponses à des questions fermées : « Une par État (Recommandé) », « Conseil par habitat (Recommandé) »)
- **Modifie** : `2026-12-03-astres-et-cohortes-de-la-genese.md` (point 4, cohortes différées) ; `specs/noyau/genese-du-monde-de-depart.md` (section 3 : organisations, effectifs agrégés)
- **Concerne** : `data/monde-depart/etats.toml`, `lieux.toml`, `peuplement.toml` ; `crates/starting_world`

## 1. Raison

Le premier palier de la genèse importait le monde sans ses habitants : les 275 000 habitants des établissements n'existaient pas dans le noyau. Une cohorte exige une catégorie de population appartenant à l'organisation au pouvoir dans son lieu ; 12 établissements de la ceinture (stations libres et habitats de Cérès, Vesta, Pallas et Hygie) n'avaient aucune organisation au pouvoir.

## 2. Décision

1. **Cohortes.** La genèse importe une cohorte par établissement, d'effectif égal à ses habitants (`lieux.toml`). Les membres d'équipage individualisés sont à bord des vaisseaux et comptés à part : aucun habitant n'est compté deux fois. Aucun enfant, aucune consommation au départ.
2. **Catégories.** Une catégorie de population par organisation au pouvoir (État ou conseil), ses paramètres repris de la catégorie des travailleurs du monde de référence. **CHOIX FICTIF**, provisoire : remplacée par des catégories sociales propres à chaque organisation, issues de la préhistoire.
3. **Conseils.** Un conseil par astre de la ceinture (Cérès, Vesta, Pallas, Hygie), organisation nommée de type `administration`, siège dans l'habitat de son astre, au pouvoir dans ses stations libres et son habitat. Noms descriptifs provisoires (« Conseil de Vesta »). Le total des organisations passe de 2 351 à 2 355 ; les 2 339 organisations engendrées sont inchangées.

Statut : **DÉCISION DE CONCEPTION** pour les points 1 et 3, **CHOIX FICTIF** pour le point 2.

## 3. Conséquences

- Le scénario GE-T03 (300 000 habitants comptés une seule fois) sort de `@wip`.
- Les catégories et les cohortes sont des objets de l'état zéro, importés sans fait, après les autorités des lieux.
