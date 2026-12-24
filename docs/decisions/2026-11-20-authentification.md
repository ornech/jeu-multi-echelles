# Décision : authentification et sessions

- **Date** : 2026-11-20
- **Statut** : acceptée (implémentation en phase 5), modifiée par `2026-12-24-cle-tiree-de-l-invitation.md` (point 1)
- **Concerne** : `2026-11-20-format-des-faits.md` (intentions) ; `2026-11-20-transmission-journal.md` ; `2026-11-20-liberte-d-action.md` (frontière de sécurité)

## Décision

1. **Clé d'appareil** : à l'installation, le client génère une paire de clés de signature. La clé privée ne quitte jamais l'appareil ; elle est stockée, quand la plateforme le permet, dans le coffre matériel du système (TPM, enclave sécurisée), non exportable. La clé publique est enregistrée auprès du compte.
2. **Connexion par défi-réponse** : le serveur envoie un défi aléatoire ; le client le signe ; le serveur vérifie avec la clé publique.
3. **Authentification du compte par WebAuthn** (clés d'accès, webauthn2021) : la première association d'un appareil à un compte exige cette authentification forte. Propriété recherchée : résistance à l'hameçonnage, une signature n'étant valable que pour le domaine légitime.
4. **Sessions liées à la clé** : chaque requête porte une preuve de possession de la clé privée, selon le principe de DPoP (rfc9449). Un jeton de session volé est inutilisable sans l'appareil.
5. **Transport** : TLS 1.3 (rfc8446). Aucune cryptographie développée par le projet.
6. **Plusieurs appareils et récupération** : un compte peut enregistrer plusieurs appareils. La récupération (codes de secours, second facteur, délai de sécurité avant qu'un nouvel appareil prenne la main) fait l'objet du même soin que la clé : c'est le maillon le plus exposé, notamment à l'ingénierie sociale.
7. **Rattachement compte–personnage** : le validateur vérifie, à chaque intention, que la session authentifiée contrôle le personnage concerné. La transmission du journal de bord se traduit par un changement de rattachement, exécuté uniquement à l'issue d'une intention validée.

## Limites assumées

- Un appareil compromis reste compromis : un logiciel malveillant peut utiliser la clé sans la copier.
- Le prêt ou la vente volontaire d'un compte relève des conditions d'utilisation, pas de la cryptographie.
- L'authentification protège l'identité, pas l'intégrité du jeu ; la triche est traitée par le serveur faisant autorité.

## Frontière de sécurité (complète `2026-11-20-liberte-d-action.md`)

La tromperie est permise dans le jeu, jamais sur les identifiants réels. Aucune mécanique du jeu ne demande ni n'incite à communiquer un identifiant, un code ou un moyen de paiement réel.

## Références

rfc8446 ; rfc9449 ; webauthn2021.
