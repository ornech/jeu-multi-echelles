# Décision : internationalisation dès le départ (gettext)

- **Date** : 2026-11-20
- **Statut** : acceptée, modifiée par `2026-11-20-frontiere-client.md` (langue des msgid : anglais, voir 2026-11-20-langue-et-conventions.md), `2026-11-26-client-godot.md` (extraction des chaînes C#, sans objet)
- **Concerne** : `docs/architecture.md` (exigences de calcul) ; noyau ; client Godot

## Contexte

Le jeu doit être multilingue dès le départ. Ajouter la traduction après coup oblige à retrouver et réécrire toutes les chaînes affichées. Dans ce projet, le risque est plus élevé qu'ailleurs, car une grande partie du texte est produite par la simulation : rumeurs, comptes rendus d'équipage, nouvelles, dialogues.

## Décision

### Nouvelle exigence non négociable — A12 : internationalisation

1. **Le noyau et le serveur ne produisent jamais de texte affichable.** Ils produisent des faits et des messages sous forme d'identifiant de modèle + paramètres typés (identifiants d'entités, quantités, dates logiques). Le texte est composé par le client, dans la langue du joueur.
2. **Format : gettext.** Un modèle `messages.pot` et un fichier `.po` par langue, dans le dossier `locale/` du projet Godot. Godot charge les fichiers `.po` texte et `.mo` compilés depuis la version 4.0.
3. **Pluriels** : formes plurielles gettext, jamais de pluriel construit dans le code. Les règles diffèrent selon les langues : en français, 0 est au singulier, en anglais au pluriel.
4. **Contexte** : `msgctxt` pour distinguer deux sens d'une même chaîne (par exemple « charge » : cargaison ou attaque).
5. **Genre grammatical** : les noms d'entités affichés portent, dans les données de localisation, leur genre grammatical par langue, pour permettre les accords (« le capitaine », « la capitaine »).
6. **Formats régionaux** : nombres, monnaies et dates mis en forme selon la langue du joueur, jamais en dur.
7. **Interface** : prévoir l'allongement du texte selon les langues et des polices couvrant les écritures visées.
8. **Texte libre des joueurs** : l'arbitre traduit une intention, quelle que soit sa langue, en faits structurés, qui sont indépendants de la langue. Les échanges directs entre joueurs ne sont pas traduits.

### Points à décider

- **Langue de base des chaînes (`msgid`)** : l'anglais est la convention gettext et facilite le travail des traducteurs ; le français est la langue de l'auteur. Recommandation : l'anglais, avec le français comme première traduction.
- **Extraction des chaînes C#** : la génération automatique du modèle `.pot` par l'éditeur Godot couvre les scènes et le GDScript. Pour le code C#, prévoir une extraction séparée (outil à choisir, à vérifier).

## Conséquences

- Règle ajoutée pour l'agent : aucune chaîne affichable dans `src/`.
- L'intégration continue vérifiera la validité des fichiers `.po` (`msgfmt --check`) dès qu'ils existeront.
- Les tests du noyau comparent des identifiants et des paramètres, jamais du texte.

## Références

- Documentation Godot, *Localization using gettext (PO files)* : https://docs.godotengine.org/en/4.5/tutorials/i18n/localization_using_gettext.html
- GNU gettext, documentation officielle (formes plurielles, `msgctxt`).
