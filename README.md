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
pas de niveau de traces : ne le redémarrer qu'après avoir préservé la partie.
Les commandes directes `target/debug/server run --local` et `godot --path client`
ne passent pas par la collecte.

Pour les tests Godot avec les mêmes traces :

```bash
python3 tools/local_logs.py test-client
python3 tools/local_logs.py test-map
```

Le niveau maximal ne signifie pas que des secrets doivent apparaître dans les
traces : ne pas ajouter de sortie brute de trames, de clés ou de codes aux
diagnostics. Les fichiers restent locaux et peuvent contenir des informations
sur l'environnement de la machine.
