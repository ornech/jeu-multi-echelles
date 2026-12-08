# Prototype macroscopique : résultats expérimentaux

Paramètres expérimentaux, non valeurs définitives. Le prototype est indépendant du noyau Rust et ne simule aucun individu absent.

- Scénarios : 10
- Coût total : 0.253 s

| Scénario | événements | population finale | stock final moyen | mécontentement final moyen |
|---|---:|---:|---:|---:|
| baseline | 7 | 28533 | 304202 | 222 |

**baseline — opportunité :** observer les écarts de prix et préparer un premier contrat.
| food_shortage | 21 | 19800 | 742475 | 73 |

**food_shortage — opportunité :** ravitailler l'implantation avant l'épuisement du stock.
| industrial_failure | 13 | 21277 | 322847 | 5574 |

**industrial_failure — opportunité :** réparer, remplacer ou protéger l'installation.
| trade_embargo | 8 | 33341 | 66907 | 5 |

**trade_embargo — opportunité :** négocier une licence ou ouvrir une route de contournement.
| crime_wave | 8 | 28533 | 304202 | 222 |

**crime_wave — opportunité :** escorter un flux ou fournir une information aux intervenants.
| legitimacy_crisis | 8 | 28533 | 304202 | 222 |

**legitimacy_crisis — opportunité :** soutenir, contester ou négocier avec le pouvoir.
| crisis_spread | 22 | 20329 | 731029 | 55 |

**crisis_spread — opportunité :** empêcher la transmission de la crise à l'implantation voisine.
| player_economic_intervention | 18 | 20365 | 1258590 | 65 |

**player_economic_intervention — opportunité :** arbitrer entre coût du ravitaillement et récupération.
| player_security_intervention | 9 | 28533 | 304202 | 222 |

**player_security_intervention — opportunité :** déployer une capacité de sécurité avant la saturation.
| recovery | 22 | 20217 | 1259737 | 67 |

**recovery — opportunité :** choisir le moment et la destination d'un soutien de récupération.

## Trajectoires par scénario

Les valeurs ci-dessous sont les moyennes des implantations aux semaines 0, 52, 104 et 156. Les trajectoires complètes et les flux détaillés sont dans le rapport JSON.

### baseline

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 33368 | 107263 | 0 | 973603 | 25 |
| 104 | 24869 | 178776 | 16789 | 959517 | 17826 |
| 156 | 28533 | 304202 | 222 | 995116 | 294 |

Événements : S58:food_shortage, S61:social_recovery, S62:social_recovery, S63:social_recovery, S64:social_recovery, S65:social_recovery, S98:food_shortage.
Opportunité : observer les écarts de prix et préparer un premier contrat.

### food_shortage

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 21033 | 73313 | 67826 | 876996 | 48947 |
| 104 | 8622 | 695712 | 5141 | 951245 | 6786 |
| 156 | 19800 | 742475 | 73 | 995971 | 91 |

Événements : S12:industrial_availability_changed, S25:food_shortage, S31:social_recovery, S32:social_recovery, S32:food_shortage, S33:social_recovery, S34:social_recovery, S35:social_recovery, S35:social_recovery, S36:social_recovery, S36:social_recovery, S37:social_recovery, S37:social_recovery, S38:social_recovery, S38:social_recovery, S72:food_shortage, S76:food_shortage, S85:food_shortage, S87:food_shortage, S91:food_shortage, S94:food_shortage.
Opportunité : ravitailler l'implantation avant l'épuisement du stock.

### industrial_failure

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 28640 | 95508 | 53876 | 920875 | 22689 |
| 104 | 28464 | 68077 | 19803 | 975392 | 12786 |
| 156 | 21277 | 322847 | 5574 | 975018 | 6950 |

Événements : S10:industrial_failure, S37:food_shortage, S41:social_recovery, S42:social_recovery, S43:social_recovery, S44:social_recovery, S45:social_recovery, S46:social_recovery, S47:social_recovery, S99:food_shortage, S107:food_shortage, S125:food_shortage, S137:food_shortage.
Opportunité : réparer, remplacer ou protéger l'installation.

### trade_embargo

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 28640 | 181585 | 29285 | 931742 | 24559 |
| 104 | 30875 | 177077 | 384 | 991652 | 512 |
| 156 | 33341 | 66907 | 5 | 999362 | 7 |

Événements : S16:trade_embargo, S33:food_shortage, S36:social_recovery, S37:social_recovery, S38:social_recovery, S39:social_recovery, S40:social_recovery, S73:food_shortage.
Opportunité : négocier une licence ou ouvrir une route de contournement.

### crime_wave

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 33368 | 107263 | 0 | 973603 | 57 |
| 104 | 24869 | 178776 | 16789 | 959517 | 17826 |
| 156 | 28533 | 304202 | 222 | 995116 | 294 |

Événements : S12:crime_wave, S58:food_shortage, S61:social_recovery, S62:social_recovery, S63:social_recovery, S64:social_recovery, S65:social_recovery, S98:food_shortage.
Opportunité : escorter un flux ou fournir une information aux intervenants.

### legitimacy_crisis

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 33368 | 107263 | 0 | 966735 | 25 |
| 104 | 24869 | 178776 | 16789 | 959041 | 17826 |
| 156 | 28533 | 304202 | 222 | 995083 | 294 |

Événements : S12:legitimacy_crisis, S58:food_shortage, S61:social_recovery, S62:social_recovery, S63:social_recovery, S64:social_recovery, S65:social_recovery, S98:food_shortage.
Opportunité : soutenir, contester ou négocier avec le pouvoir.

### crisis_spread

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 16746 | 88841 | 209710 | 862058 | 77914 |
| 104 | 9339 | 721013 | 3780 | 958379 | 5005 |
| 156 | 20329 | 731029 | 55 | 996634 | 67 |

Événements : S8:industrial_availability_changed, S20:trade_embargo, S23:food_shortage, S29:social_recovery, S29:food_shortage, S30:social_recovery, S31:social_recovery, S32:social_recovery, S32:social_recovery, S33:social_recovery, S33:social_recovery, S34:social_recovery, S34:social_recovery, S35:social_recovery, S35:social_recovery, S36:social_recovery, S69:food_shortage, S73:food_shortage, S79:food_shortage, S84:food_shortage, S86:food_shortage, S89:food_shortage.
Opportunité : empêcher la transmission de la crise à l'implantation voisine.

### player_economic_intervention

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 21033 | 231127 | 57773 | 891566 | 42928 |
| 104 | 9500 | 1078944 | 4567 | 956503 | 6029 |
| 156 | 20365 | 1258590 | 65 | 996407 | 80 |

Événements : S12:industrial_availability_changed, S25:food_shortage, S30:player_supply_action, S30:social_recovery, S31:social_recovery, S32:social_recovery, S32:food_shortage, S33:social_recovery, S34:social_recovery, S35:social_recovery, S36:social_recovery, S37:social_recovery, S64:food_shortage, S68:food_shortage, S85:food_shortage, S87:food_shortage, S91:food_shortage, S94:food_shortage.
Opportunité : arbitrer entre coût du ravitaillement et récupération.

### player_security_intervention

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 33368 | 107263 | 0 | 973603 | 22 |
| 104 | 24869 | 178776 | 16789 | 959517 | 17826 |
| 156 | 28533 | 304202 | 222 | 995116 | 294 |

Événements : S12:crime_wave, S24:player_security_action, S58:food_shortage, S61:social_recovery, S62:social_recovery, S63:social_recovery, S64:social_recovery, S65:social_recovery, S98:food_shortage.
Opportunité : déployer une capacité de sécurité avant la saturation.

### recovery

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 30875 | 247000 | 0 | 700000 | 0 |
| 52 | 21033 | 202587 | 67826 | 876996 | 48947 |
| 104 | 9267 | 1067967 | 4699 | 954257 | 6205 |
| 156 | 20217 | 1259737 | 67 | 996235 | 83 |

Événements : S12:industrial_availability_changed, S25:food_shortage, S31:social_recovery, S32:social_recovery, S32:food_shortage, S33:social_recovery, S34:social_recovery, S35:player_supply_action, S35:social_recovery, S35:social_recovery, S36:social_recovery, S36:social_recovery, S37:social_recovery, S37:social_recovery, S38:social_recovery, S38:social_recovery, S65:food_shortage, S72:food_shortage, S85:food_shortage, S87:food_shortage, S91:food_shortage, S94:food_shortage.
Opportunité : choisir le moment et la destination d'un soutien de récupération.

