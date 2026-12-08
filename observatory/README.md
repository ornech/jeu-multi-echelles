# Observatoire web

L'observatoire est un adaptateur Flask. Il ne contient pas de simulation et ne
fabrique pas de données. Le serveur Rust fournit l'API JSON locale sur
`http://127.0.0.1:8787` par défaut. La variable
`SILLAGE_OBSERVATORY_API` permet de changer cette adresse.

```bash
python3 -m venv .venv-observatory
. .venv-observatory/bin/activate
python -m pip install -r requirements.txt
target/debug/server run --local
python3 -m observatory
```

Ouvrir <http://127.0.0.1:5000/>.

Sans API Rust configurée, chaque rubrique est signalée `indisponible`; aucune
donnée de démonstration n'est utilisée. Les routes attendues sont :

```text
GET  /world
GET  /stations
GET  /stations/<id>
GET  /contracts
GET  /fleets
GET  /organisations
GET  /diplomacy
GET  /factlog
GET  /character
GET  /intentions
POST /intentions
```
