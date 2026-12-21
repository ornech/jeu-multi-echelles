# Aperçu des cantines

Depuis la racine du dépôt :

```sh
godot --path client res://canteen_preview.tscn
```

L'aperçu montre les passants dans une cantine et sa galerie. **Disposition suivante**
compare trois aménagements ; **Petite / grande cantine** compare les deux tailles.
Les autres commandes permettent de mettre en pause, accélérer les repas,
interrompre par un tir et recommencer. Molette : zoom ; flèches : déplacement de la vue.

Les plateaux sont posés sur la table pendant les repas, les convives utilisent une
cuillère et rapportent leurs plats vides. Les mêmes modules et le même contrôleur
servent à la présentation des passants des ports.

Les dispositions sont dans `client/data/canteen_layouts.json` et les paramètres des
repas dans `client/data/canteen_activity.json`. L'activité reste locale, sans
consommation de stock ni sauvegarde d'un repas dans le monde. La consommation
des habitants relève de leur cohorte agrégée côté serveur ; les PNJ visibles
ne la comptent pas une seconde fois.

Vérification ciblée :

```sh
godot --headless --path client --script res://tests/passer_canteen.gd
```

La même suite est incluse dans la vérification habituelle du client.
La portée, les limites de persistance et la consolidation sont décrites dans
`specs/noyau/cantines-et-repas-des-passants.md`.
