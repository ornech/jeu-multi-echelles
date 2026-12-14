# Passation du générateur de lieux (2026-12-14)

De Claude à Codex, à la demande de JF. Sujet : les plans des stations et des bases. Le commerce et le reste du travail en cours ne sont pas couverts par cette note.

## Ce qui existe

| Élément | Emplacement |
| --- | --- |
| Spécification (validée par JF) | `specs/noyau/plans-des-lieux.md` ; la section 3.3 « Dégagement des postes d'accostage » n'a pas été relue |
| Générateur et tests | `crates/places` |
| Scènes des modules (avec meubles) | `client/lieux/` |
| Fiches des modules, recette du port, identités d'affichage | `data/lieux/` |
| Dérogation de phase de l'outil | `docs/decisions/2026-12-14-derogation-outil-plans-des-lieux.md` |

Commandes, depuis la racine du dépôt :

```
cargo run -q -p places -- sheets
cargo run -q -p places -- draw 1 /tmp/ports.html
cargo run -q -p places -- layout 1 /tmp/ports.json
cargo test -p places
```

`sheets` est à relancer après toute retouche d'une scène de module. `draw` produit la page à juger à l'œil, `layout` les mêmes ports en données.

## Ce que le générateur couvre, et ne couvre pas

- 46 des 50 établissements de `data/monde-depart/lieux.toml` : 18 bases au sol et 28 établissements en orbite à anneau et moyeu. Les 4 habitats sans quai (Cérès, Vesta, Pallas, Hygie) sont hors périmètre.
- Le **quartier du port seulement** : ni logements, ni industrie, ni fermes, ni usines.
- **Aucune mine** : les mines ne sont pas des lieux dans les données. Seules les équipes minières existent, comme organisations (`data/monde-depart/peuplement.toml`).
- **Rien n'est dans le jeu.** La station où l'on accoste reste l'ancienne station dessinée à la main.

## Ce qui a été retiré

La vue de visite séparée (`client/visit/`, son test, sa porte dans le vestibule de la station, ses traductions) est retirée à la demande de JF (commit `a937400`). Le code reste lisible dans l'historique, par exemple `git show a937400^:client/visit/port_visit.gd`. Ont disparu avec elle le dessin des meubles des modules et les plans « vous êtes ici », que JF avait demandés.

## Besoin suivant exprimé par JF

Citation du 2026-12-14 : « si le joueur est en train de marcher dans son vaisseau, je veux voir la station défiler à l'extérieur jusqu'à son dock, puis la passerelle se déployer jusqu'au sas, ce qui déverrouille le sas du vaisseau. Seulement après, le joueur a accès à ce nouveau lieu. »

La station générée doit donc apparaître dans le même monde que le vaisseau, à la place des anciennes pièces, et non dans une vue à part. Aucun texte ne l'autorise aujourd'hui : la dérogation de l'outil exclut tout raccordement au client et au serveur, et celle de la visite (`2026-12-14-derogation-visite-d-un-port.md`) ne vise pas cette séquence. Il faut une spécification validée par JF, et une dérogation, avant de coder.

## Points ouverts

- La pesanteur d'un anneau est à trancher avant l'entrée dans le jeu (section 7 de la spécification).
- Les meubles des scènes de modules ne sont plus ni dessinés ni testés.
- La section 6 de la spécification liste ce qui reste dû avant qu'un lieu généré entre dans le jeu.

## État du dépôt

- Le travail de Claude est commité, rien n'est poussé.
- Les modifications non commitées et les fichiers non suivis de l'arbre de travail sont laissés tels quels.
- `HEAD` seul ne se charge pas dans Godot : il précharge des fichiers encore non suivis (`client/deck/mfd_view.gd`, `client/panels/delivery_contracts_panel.gd` et `.tscn`, `client/pilot/mfd/prog_page.gd`, `client/pilot/throttle_control.gd`, `client/scripts/amounts.gd`, `client/scripts/world_store.gd`). Références introduites par `402598d` et `50b05c8` ; à commiter avec le travail en cours.
