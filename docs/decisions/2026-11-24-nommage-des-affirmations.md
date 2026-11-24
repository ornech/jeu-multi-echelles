# Décision : nommage des types affirmables (préfixe `claim.` et fait comparé)

- **Date** : 2026-11-24
- **Statut** : proposée
- **Concerne** : `specs/noyau/catalogue-du-monde.md` ; `specs/noyau/mcd/7-catalogue.mcd` (vue 7, entité `TYPE_AFFIRMABLE`) ; `data/catalogue/type_affirmable.json` ; `docs/glossaire.md` ; `docs/architecture.md` (croyances, primitive Transmettre) ; `docs/feuille-de-route.md` (dégel du squelette)
- **Origine** : décision de JF du 2026-11-24 ; la rédaction est de Claude, à passer « acceptée » par JF seul.

## 1. Constat

Les types affirmables portent aujourd'hui le même nom que les faits du monde (`vessel.departure.occurred`). Le noyau ne les confond pas : une affirmation est un champ d'un fait `logbook.entry.recorded`, pas un fait du monde. Mais un lecteur du FactLog ou un agent peut prendre une affirmation (vraie ou fausse) pour un fait du monde.

## 2. Décision

1. **Préfixe `claim.`** pour tout type affirmable : `claim.vessel.departed`, `claim.vessel.arrived`. Le préfixe désigne la nature du contenu (une affirmation), pas le support. Le même type servira plus tard dans les rapports, les rumeurs et les messages (canaux de croyance de l'architecture, primitive Transmettre). Le support est désigné par le fait qui contient l'affirmation (`logbook.entry.recorded`).
2. **Fait comparé** : le catalogue porte, pour chaque type affirmable, le type de fait du monde auquel il est comparé (`claim.vessel.departed` → `vessel.departure.occurred`). C'est une donnée, contrôlée par le chargeur ; elle servira à confronter une affirmation à la vérité (glossaire : une affirmation est « comparable à la vérité »).
3. **Contrôles du chargeur de monde** : il refuse un type affirmable dont l'identifiant est aussi un type de fait du noyau, et un type affirmable dont le fait comparé n'existe pas. Chacun de ces deux cas a son test et sa mutation.

## 3. Calendrier et périmètre

- Le changement se fait **au dégel du squelette, après G1**. Le code du squelette reste gelé jusqu'alors : cette décision ne modifie que des documents.
- Il touche le catalogue (attribut ou association « fait comparé » dans la vue 7 du MCD ; JF a donné son accord explicite le 2026-11-24), les schémas, `locale/fr.po`, le monde de référence et les tests.
- Les `.feature` validés ne changent que par les noms de types, pas par leurs règles ; JF n'a donné son accord que pour ce renommage. Toute autre modification d'un `.feature` validé reste soumise à son accord explicite.

## 4. Choix de forme (Claude, à confirmer)

- Identifiants de code prévus : `compared_fact` (fait comparé) et `CLAIM_PREFIX` (préfixe `claim.`), inscrits au glossaire.
- Les verbes des types affirmables sont au participe passé (`departed`, `arrived`), ceux des faits du monde à la forme `occurred`.
