# Lancement

## Serveur local
``` bash
cargo build -p server -p client
python3 tools/local_logs.py server
```
# Client
``` bash
python3 tools/local_logs.py client
```

Ces commandes conservent les diagnostics dans `logs/` (ignoré par Git, fichiers
privés, 10 Mio par fichier et au plus 20 fichiers par composant), tout en les
affichant dans le terminal. Elles activent `--log` pour le serveur local et
`--verbose` ainsi que `POLO_TRACE=1` pour Godot. Le serveur déjà lancé ne change
pas de niveau de traces : il faut le redémarrer pour appliquer un nouveau réglage.
Les commandes directes `target/debug/server run --local` et `godot --path client`
ne passent pas par la collecte.

## Reprise et retour à T0

`server run --local` reprend automatiquement la partie conservée dans
`~/.sillage/world`. Pour recommencer le monde à T0, arrêter le serveur avec
`Ctrl+C`, puis lancer :

```bash
target/debug/server reset --local
target/debug/server run --local
```

Le reset archive la partie précédente dans `~/.sillage/world/archives/`.
Avec un serveur non local, utiliser le même `--data` et, s'il est précisé,
le même `--state` pour `run` et `reset`. Le reset refuse de s'exécuter tant
que le serveur détient le verrou de la partie.

## Observatoire web

Dans un second terminal, après avoir lancé le serveur local :

```bash
. .venv-observatory/bin/activate
python3 -m observatory
```

Puis ouvrir <http://127.0.0.1:5000/>. Le serveur Rust local expose uniquement
la projection macroscopique de lecture sur `127.0.0.1:8787`; les rubriques dont
la projection n'est pas encore spécifiée restent indiquées comme indisponibles.

Pour les tests Godot avec les mêmes traces :

```bash
python3 tools/local_logs.py test-client
python3 tools/local_logs.py test-map
```

Le niveau maximal ne signifie pas que des secrets doivent apparaître dans les
traces : ne pas ajouter de sortie brute de trames, de clés ou de codes aux
diagnostics. Les fichiers restent locaux et peuvent contenir des informations
sur l'environnement de la machine.
## Vérification du dépôt

Le vérificateur conserve un mode complet, utilisé avant un commit :

```bash
bash tools/verifier.sh full
```

Pour le développement courant, deux modes évitent de relancer inutilement les
contrôles globaux :

```bash
bash tools/verifier.sh quick         # formatage, compilation et tests des crates modifiés
bash tools/verifier.sh intermediate  # lint/tests ciblés et contrôles associés aux fichiers modifiés
```

Le mode `quick` lance `cargo fmt`, `cargo check --workspace`, puis les tests
des crates Rust touchés et les tests Python de l’observatoire lorsqu’ils sont
concernés. Le mode `intermediate` ajoute Clippy, les tests d’outillage et les
contrôles documentaires ou de génération concernés. Les fichiers modifiés sont
détectés par `git status`; il est donc préférable de lancer ces commandes
depuis l’arbre de travail concerné.

Chaque mode affiche la durée de chaque contrôle et un récapitulatif trié du
plus coûteux au moins coûteux. Le mode `full` conserve toutes les gardes,
tests Rust debug/release, scénarios Cucumber, tests Godot, contrôles
documentaires, Mocodo et vérifications des fichiers générés.

Mesure locale du 9 décembre 2026, avec les compilations déjà en cache :

- ancien mode ciblé, qui lançait les intégrations : **1 581 s**, dont
  `client/end_to_end` ;
- nouveau mode `quick` : **19,2 s**, dont 15,2 s de tests unitaires Rust ;
- gain observé : environ **98,8 %** sur ce cas.

Cette mesure dépend des fichiers modifiés et du cache Cargo. Le mode complet
reste la référence avant commit ; les modes rapides ne remplacent pas ses
garanties.
