# Décision : granularité et forme des faits (principe ; rien n'est codé)

- **Date** : 2026-11-25
- **Statut** : proposée
- **Concerne** : `docs/decisions/2026-11-20-format-des-faits.md` ; `docs/decisions/2026-11-24-support-du-journal-postgresql.md` (§7) ; `docs/architecture.md` (A15 : le client ne reçoit que les croyances du personnage) ; `CLAUDE.md` (« le canal transporte des faits », lois de conservation)
- **Origine** : demande de JF du 2026-11-25, après la mesure M12 réelle ; la rédaction est de Claude, à passer « acceptée » par JF seul.

## 1. Contexte

Le volume du FactLog dépend du nombre de faits, donc de ce qu'on décide d'enregistrer comme fait. M12 a mesuré le coût d'écriture d'un fait (monde jouet) ; elle ne dit rien de la quantité de faits que le jeu produira. Cette décision fixe le principe de granularité et la forme des événements collectifs, avant la première règle qui en aura besoin.

## 2. Principe de granularité

1. **Un fait n'existe que pour un événement qui compte** (qui change ce que quelqu'un peut savoir, décider ou vérifier).
2. Pour le reste : **échéances de réveil** (l'entité est réveillée à une date calculée) et **variables paresseuses** (la valeur est calculée à la lecture à partir du dernier fait et du temps écoulé), sans fait par tick.
3. **Masses de PNJ en groupes**, sur le modèle des « POP » de la série Victoria [@paradoxvictoriapops] ; les **joueurs et les PNJ nommés** restent individuels.

## 3. Événement collectif : un seul fait

Un événement collectif (paie, compensation d'un marché, cycle d'usine) est **un seul fait** portant le **vecteur de ses effets**, sans perte (aucun effet n'est omis ni arrondi hors des lois de conservation).

**Option proposée : arbre de hachage de Merkle** [@merkle1980protocols]. Deux formes restent à trancher plus tard, à la première règle collective :

- **a)** un arbre calqué sur l'organisation (service, équipe, individu) ;
- **b)** une liste plate triée par entité, avec un arbre binaire de Merkle et des sous-totaux calculés dans les vues.

Exigences de l'arbre, quelle que soit la forme :

- **ordre canonique** des enfants ;
- **empreintes de feuille et de nœud séparées** (préfixes d'octet `0x00` et `0x01`, comme dans [@rfc6962] ; remplacée par [@rfc9162]) ;
- **conservation vérifiée à chaque nœud** ;
- **preuve d'inclusion** pour la perception : un personnage peut recevoir la preuve de sa propre feuille sans recevoir les autres (A15).

**Rien n'est codé.** L'arbre est introduit avec la première règle collective, par une **nouvelle version du format** des faits.

## 4. Politique de volume

- **Aucune agrégation avec perte pour l'instant.**
- **Compression par bloc** (tick et région) : à mesurer (M13c, `specs/noyau/banc-g1-stockage-m13.md`).
- **Archivage à froid sans suppression.**

Une **agrégation avec perte** future passerait par `/changer-decision`, sous quatre conditions :

1. seulement **avant un instantané vérifié** ;
2. une **classe de conservation** par type de fait ;
3. le résumé **garde la preuve** (élagage de l'arbre, comme dans [@nakamoto2008bitcoin], §7 « Reclaiming Disk Space ») ;
4. **jamais un fait encore utile au jeu** (croyance, enquête, rumeur).

Les journaux infalsifiables et leurs preuves sont discutés dans [@crosby2009tamper].

## 5. Ordre de grandeur illustratif

**Illustratif, non sourcé.** Les paramètres de ce calcul ont été inventés par Claude ; ils n'ont aucun statut de valeur du monde et ne servent à aucune règle. Les chiffres ci-dessous sont repris du compte rendu du 2026-11-25 ; les paramètres sont consignés dans le script `tools/simulations/station_illustrative.py` (nécessite la bibliothèque Python zstandard ; relance : `python3 tools/simulations/station_illustrative.py --calibrated`). Le calcul est à refaire avec des données réelles (M13c) avant tout usage.

Station de 1 000 personnes, par jour réel :

| forme | volume |
|---|---|
| faits à plat | environ 75 Mo |
| en arbre | environ 19 Mo |
| en arbre, avec compression zstd par tick | environ 5,6 Mo |

Le volume est surtout porté par les **actions des joueurs** (1 000 faits sur 1 359 par jour du monde dans cet exemple), non par la vie autonome du monde.

## 6. Sources

[@paradoxvictoriapops], [@merkle1980protocols], [@nakamoto2008bitcoin], [@rfc6962], [@rfc9162], [@crosby2009tamper]. Toutes au statut `a-verifier` ; seul JF les passe « vérifiée ».

## 7. Conséquences

- Aucun code, aucun format n'est modifié par cette décision.
- Quand une première règle collective sera spécifiée, elle citera cette décision et proposera la forme a) ou b).
- Le glossaire n'est pas modifié : aucun terme nouveau n'entre dans le code.
