# Passation technique : boucle économique (2026-12-09)

Document de reprise, destiné à l'agent suivant. Il évite de recommencer les investigations. Supprimer ce fichier une fois tous les points traités.

## 1. État du dépôt

- Dernier commit de cette série : `e1cacf9`, qui propose le paradigme macroscopique et ajoute `crates/server/tests/economic_loop.rs`. Le commit de passation vient ensuite.
- **Rien n'est poussé.** `main` est très en avance sur `origin` et contient le travail des autres agents. Ne pas pousser sans l'accord de JF.
- L'arbre de travail mélange plusieurs agents : environ 170 fichiers modifiés, dont l'observatoire (autre agent), le client Godot (autre session) et la cartographie T0 (agent opencode).
- **Instantané de sécurité :** la branche `wip/passation-2026-12-09` contient un commit de tout l'arbre suivi au moment de la passation, toutes modifications confondues. L'arbre et l'index n'ont pas été touchés. Les fichiers non suivis n'y figurent pas : `.agents/`, `.venv-observatory/`, `client/**/*.uid`, panneaux de contrats du client.
  - Restaurer un fichier : `git checkout wip/passation-2026-12-09 -- <chemin>`.
- **Index partiellement rempli** par un autre agent (observatoire, schémas, cartographie). Ne pas faire `git commit` sans chemins : utiliser `git commit -- <chemins>`.

## 2. Corrections faites, non commitées, à préserver

Ces corrections sont dans l'arbre de travail et dans la branche de sécurité.

| Fichier | Modification à préserver |
|---|---|
| `crates/kernel/src/kernel.rs` (`generate_autonomous_contracts`) | Le plafond d'un contrat est `spare.min(carrier_capacity)`. `carrier_capacity` est la plus grande caisse portée par un vaisseau du monde, où qu'il soit. Le motif 6 (« pas de transporteur ») est supprimé. Les candidats à l'attribution restent les vaisseaux à quai à la station d'offre. Le motif 4 (la destination ne peut pas payer) est conservé. |
| `crates/kernel/src/kernel.rs` | À l'arrivée d'un vaisseau autonome, le contrat est achevé (chaîne publication → acceptation → transport → livraison). |
| `crates/kernel/src/delivery.rs` | `needed_quantity` = max(0, demande de référence × max(couverture, 1) − (stock + production)). `draft_from_market_line` applique le plafond. |
| Instantanés et FactLog (noyau et `crates/server/src/connection.rs`) | Corrige l'erreur `MissingField` du marché à la reprise et un double comptage. |
| Codes de motif de report et schéma `delivery.contract.publication.deferred` | Codes : 1 pas de station d'offre, 2 période, 3 pas d'excédent ou indisponible, 4 la destination ne peut pas payer, 5 débordement ou erreur. Le schéma exige un entier ≥ 1. |
| Tests du monde et du noyau | Mis à jour selon la règle des caisses et la suppression de la valeur fixe de 10 000. |

`crates/server/src/connection.rs`, `world_port.rs` et `world/src/facts.rs` sont aussi indexés par l'agent de l'observatoire. Comparer `git diff` et `git diff --cached` avant de commiter, pour ne pas mêler les deux travaux.

## 3. Causes identifiées des anomalies observées (observatoire, J+72)

| Symptôme | Cause |
|---|---|
| Aucun contrat après la première vague | Le marché ne publie qu'à chaque échéance de `duree_de_periode`, soit 604 800 000 ms (hebdomadaire). |
| Reports massifs (311 sur 345 au premier jour) | Seules Kourou et Tycho ont une caisse (`data/monde-depart/ravitaillement.toml`, `[[caisse]]`). Les autres stations reçoivent le motif 4. |
| Contrats sans preneur | Un seul transporteur, un Polo à 2 caisses ; un contrat engage un vaisseau entier. |
| Stocks à zéro | Conséquence des trois causes précédentes. La pénurie est voulue (décision du paradigme) : ne pas la masquer. |
| `observatory.api_unavailable` | Périmètre de l'agent de l'observatoire. |

## 4. Défaut de déterminisme AV-T01 (priorité 1)

Symptôme : `crates/server/tests/advance.rs`, `av_t01`. Avancer le monde en un seul saut ne produit pas les mêmes faits qu'en plusieurs sauts de même durée totale. Par contre, `economic_loop.rs` (deux avances identiques, reprise depuis un instantané) passe.

Pistes, de la plus probable à la moins probable. Aucune n'est vérifiée.

1. **Échéances de marché multiples dans un même saut.** `market.period.due` avance `next_deadline_ms` d'une seule période. Si un saut traverse plusieurs échéances, l'ordre ou le nombre des échéances, et donc de `generate_autonomous_contracts`, peut changer.
   - Vérifier que la boucle de saut traite chaque tick, ou chaque échéance, comme le pas à pas.
2. **Génération déclenchée « après la dernière échéance de la station au tick ».** Si le découpage du saut change le tick d'évaluation, l'état (stocks, crédit) vu par la génération change.
3. **Achèvement à l'arrivée d'un vaisseau autonome.** Ce code est récent. Vérifier qu'il est déclenché par le tick d'arrivée et non par la fin du saut.
4. **`industry.rs`.** Il n'a ni test de reproductibilité ni spécification. Vérifier son pas de temps sur un saut long.
5. **Itération sur une table de hachage.** Chercher `HashMap` dans les chemins de simulation : l'ordre d'itération doit être déterministe (`BTreeMap`).

Méthode conseillée : comparer les deux suites de faits et repérer le premier fait qui diverge. Son type désigne la piste.

## 5. Restauration des instantanés

- `Kernel::restore` (`crates/kernel/src/kernel.rs`, vers la ligne 672) réinitialise `propulsion: BTreeMap::new()`. L'état de propulsion est perdu à la reprise d'un instantané. À corriger : l'inclure dans l'instantané ou le reconstruire.
- Les tables de propulsion manquent dans le MLD, ce qui fait échouer `build_table_schemas --check`. C'est le travail d'un autre agent : le coordonner, ne pas le dupliquer.
- Déjà corrigé (voir §2) : `MissingField` du marché à la reprise et double comptage. La garantie est donnée par `economic_loop.rs` (reprise à 24 h, comparaison jusqu'à 48 h).

## 6. Décisions validées par JF

- `docs/decisions/2026-12-09-paradigme-macroscopique.md` : **acceptée** le 2026-12-09.
- Décision du 2026-12-08 (acceptée) : la publication d'un contrat ne dépend pas d'un transporteur disponible. L'absence de transporteur donne un report d'attribution. JF : « Le marché existe parce que des marchandises existent. »
- Un contrat demande ce qu'un seul transporteur peut prendre, dans la limite de l'excédent de la station d'offre, pour ne pas bloquer tout un stock.
- Caisse de chaque station : **200 000 crédits par habitant**, CHOIX FICTIF, provisoire. **Pas encore fait dans les données.**
- Pas de règle de recettes des stations pour l'instant. La pérennité d'une station reste une question ouverte, à ne pas trancher sans JF.
- Ne pas supprimer artificiellement les pénuries. Ne pas créer de second moteur ni de stockage parallèle.

## 7. Ordre de résolution conseillé

1. AV-T01 (déterminisme), voir §4.
2. Caisses de toutes les stations à 200 000 crédits par habitant, dans `data/monde-depart/ravitaillement.toml`, avec statut et champ `provisoire`. L'en-tête du fichier mentionne des stations d'environ 50 000 habitants : le mettre à jour.
3. Tri des autres tests en échec, sans savoir s'ils viennent de ce travail ou d'un autre agent :
   - `client/end_to_end` : `ContractNotAccepted` à la remise des documents de livraison ;
   - `observer/prehistory` `ph_t13` : libellés manquants pour les nouveaux types de faits de livraison et certains biens ;
   - `server/pilot` `vp_t05` : l'image envoyée au pilote montre désormais les caisses du vaisseau ;
   - `world/colony_at_start` `cn_t04` : attendu 1, obtenu 4 ;
   - `world/economic_cartography` : 10 contrats au lieu de 13. Test de l'agent opencode, ne pas le modifier seul.
4. Scénarios validés en conflit : **arbitrage de JF obligatoire**, ne pas modifier les `.feature` :
   - `comptes_du_monde_de_depart.feature:19` : état « à quai » ;
   - `genese_du_monde.feature:85` : 117 au lieu de 118 ;
   - `ravitaillement_du_monde_de_depart.feature:21` : 3 lignes au lieu de 13.
5. `Kernel::restore` et la propulsion (§5).
6. Points ouverts à soumettre à JF :
   - « déchargé puis achevé » (décision du 2026-12-08, §3) alors que le code transfère à l'achèvement ;
   - un contrat limité à une caisse ;
   - première acceptation environ 57 h après la publication ;
   - le Polo n'a que 2 caisses et `data/astronomy/monde-depart/caisson.json` est périmé ;
   - codes de motif à documenter dans une spécification ;
   - causes symboliques des faits plutôt qu'identifiants de faits ;
   - `industry.rs` sans spécification ;
   - statut de la décision « guerre » incohérent selon les documents ;
   - `classes-et-prereglages.md:157` ne correspond pas à `sheets.rs`.
7. Commit propre, vérifié dans un arbre de travail isolé (`git worktree add`), puis `bash tools/verifier.sh` dans cet arbre.

## 8. Commandes de tests ciblés

```
cd /data/projets/jeu-multi-echelles
cargo test -p server --test advance av_t01
cargo test -p server --test economic_loop
cargo test -p server --test pilot vp_t05
cargo test -p kernel autonomous_publication_does_not_wait_for_a_transport_candidate
cargo test -p kernel --test supply
cargo test -p world --test colony_at_start cn_t04
cargo test -p world --test economic_cartography
cargo test -p world --test acceptance
cargo test -p observer --test prehistory ph_t13
cargo test -p client --test end_to_end
python3 tools/check_docs.py
```

Un autre agent a modifié `tools/verifier.sh` pendant une exécution. Si besoin, lancer une copie figée : `cp tools/verifier.sh /tmp/verifier.sh && bash /tmp/verifier.sh`.
