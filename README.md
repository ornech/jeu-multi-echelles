**1. Créer et démarrer le cluster 19**

```bash
sudo pg_createcluster 19 main --port=5433
sudo pg_ctlcluster 19 main start
pg_lsclusters
```

`pg_lsclusters` doit afficher deux lignes : `17 main 5432 online` et `19 main 5433 online` (répertoire `/var/lib/postgresql/19/main`).

**2. Créer le compte et la base (le mot de passe est demandé deux fois)**

```bash
sudo -u postgres createuser --port=5433 --pwprompt g1_bench
sudo -u postgres createdb --port=5433 --owner g1_bench g1_bench
```

Le compte `g1_bench` n'est pas superutilisateur (c'est le comportement par défaut de `createuser` sans option).

**3. Écrire le fichier de configuration (port 5433)**

```bash
mkdir -p ~/.config/jdme
read -s -p "Mot de passe g1_bench : " G1_PW; echo
printf '{"host":"127.0.0.1","port":5433,"dbname":"g1_bench","user":"g1_bench","password":"%s"}\n' "$G1_PW" > ~/.config/jdme/g1-storage.json
chmod 600 ~/.config/jdme/g1-storage.json
unset G1_PW
```

Utilisez le même mot de passe qu'à l'étape 2.

**4. Vérifier la version, puis relancer l'essai court**

```bash
cargo run --release -p g1_storage -- --profile tests/g1-storage/stockage-p1.json --short-trial 2000
grep -E "server_version|facts_written" target/g1-storage-report.md
```

`server_version` doit commencer par `19.0`.

**5. Après les mesures, arrêter la 19 (le 17 n'est pas touché)**

```bash
sudo pg_ctlcluster 19 main stop
```

Pour qu'elle ne démarre plus au boot, ajoutez :

```bash
sudo sed -i 's/^auto/manual/' /etc/postgresql/19/main/start.conf
```
