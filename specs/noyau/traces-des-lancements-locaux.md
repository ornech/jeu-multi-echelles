# Composant : traces des lancements locaux

- Statut : validée par JF le 2026-12-07
- Date : 2026-12-07
- Porte visée : diagnostic du serveur, du client Godot et de leurs tests locaux
- Origine : accord de JF du 2026-12-07 sur le niveau maximal en local, la confidentialité et la conservation bornée
- Suppose : `specs/noyau/connexion-locale.md`, `specs/noyau/client-connexion.md`
- Ne modifie ni les règles du monde, ni le FactLog, ni le Logbook.

## 1. Objet

Une exécution locale doit laisser des traces consultables après sa fermeture, y compris les
diagnostics Godot émis après « tests réussis ». La sortie du programme reste visible dans
le terminal. Les traces sont des données de diagnostic locales, jamais des faits du monde.
Elles ne doivent pas être prises pour la sortie protocolaire à une ligne de l'agent client.

## 2. Périmètre

Les commandes de lancement recommandées dans `README.md` passent par des commandes
explicites du dépôt, pour le serveur local, le client Godot et les suites Godot. Elles créent
`logs/` à la racine du dépôt, ignoré par Git, et un fichier par processus et lancement,
avec nom indiquant composant, date, heure et identifiant de processus. Une sortie déjà
produite par un ancien processus ne peut pas être récupérée. Les commandes directes
`target/debug/server run --local` et `godot --path client` ne peuvent pas hériter
automatiquement de la redirection et des options d'une autre commande : leur emploi
contourne la collecte, et cette limite doit figurer dans le mode d'emploi.

Pour ces lancements locaux, activer les catégories du serveur au niveau `debug` via
`--log` et les diagnostics du client Godot via `--verbose` et `POLO_TRACE=1`. Les tests
Godot sont lancés avec les mêmes diagnostics, sans transformer un avertissement de
fuite en succès silencieux. Le niveau d'un serveur déployé reste celui que décide son
exploitant ; l'activation locale ne change pas sa configuration.

## 3. Confidentialité et conservation

Ne jamais écrire de clé privée, de signature, de code de défi, de contenu sensible
de message, ni d'identifiant de session ou de compte réel, même en mode maximal.
Ne pas recopier systématiquement les trames réseau ni les arguments contenant des
secrets. Avant d'activer des traces existantes, vérifier leurs champs ; masquer les
valeurs sensibles à leur source, pas après leur écriture. Les fichiers sont réservés
à l'utilisateur local et exclus du dépôt.

La conservation est bornée : rotation des fichiers et limite de taille, y compris
pour un processus qui reste actif longtemps. Un nouveau lancement n'écrase pas les
traces d'un lancement précédent. Une suppression automatique n'affecte que les
anciens fichiers de diagnostic gérés dans `logs/`, jamais d'autres fichiers du projet.

## 4. Garanties à tester avant le code

- **TLG-T01** : deux lancements locaux successifs créent deux fichiers distincts et
  conservent leurs sorties terminal, standard et erreur, dans les traces.
- **TLG-T02** : le serveur local active toutes ses catégories de diagnostic, sans
  changer le niveau d'un lancement déployé.
- **TLG-T03** : la suite Godot conserve ses avertissements de fermeture après son
  indicateur de succès ; un échec de test conserve un statut non nul.
- **TLG-T04** : clés, codes, signatures, identifiants de session et contenus sensibles
  de test n'apparaissent dans aucune trace.
- **TLG-T05** : une exécution prolongée et des lancements répétés respectent les
  bornes de taille et de conservation sans supprimer d'autre fichier.
- **TLG-T06** : `logs/` n'est pas suivi par Git, et un même lancement du client
  n'altère pas la sortie protocolaire de l'agent client.

## 5. Plan de code proposé

1. Relever les points d'émission des diagnostics existants et les données qu'ils
   peuvent révéler ; écrire les tests de confidentialité et de conservation.
2. Ajouter la collecte locale et la rotation bornée ; rendre explicites les commandes
   de lancement dans `README.md`, sans modifier le format des messages réseau.
3. Vérifier les tests, les sorties réelles du serveur et du client, puis la suite
   `bash tools/verifier.sh`. Ne pas redémarrer un serveur en cours sans accord.
