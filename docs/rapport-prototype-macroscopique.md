# Prototype macroscopique : résultats expérimentaux

Paramètres expérimentaux, non valeurs définitives. Le prototype est indépendant du noyau Rust et ne simule aucun individu absent.

- Scénarios : 10
- Coût total : 10.283 s

| Scénario | événements | population finale | stock final moyen | mécontentement final moyen |
|---|---:|---:|---:|---:|
| baseline | 12 | 4869 | 57705 | 15 |

**baseline — opportunité :** livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.
| food_shortage | 23 | 4119 | 39981 | 8754 |

**food_shortage — opportunité :** livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.
| industrial_failure | 14 | 4781 | 49041 | 2449 |

**industrial_failure — opportunité :** livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, consolider la récupération avant une nouvelle perturbation.
| trade_embargo | 16 | 4852 | 58850 | 16 |

**trade_embargo — opportunité :** livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, consolider la récupération avant une nouvelle perturbation.
| crime_wave | 14 | 4860 | 58565 | 14 |

**crime_wave — opportunité :** livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.
| legitimacy_crisis | 13 | 4877 | 57190 | 15 |

**legitimacy_crisis — opportunité :** livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.
| crisis_spread | 26 | 4065 | 40580 | 51660 |

**crisis_spread — opportunité :** livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.
| player_economic_intervention | 22 | 4208 | 36072 | 6933 |

**player_economic_intervention — opportunité :** livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.
| player_security_intervention | 15 | 4860 | 58565 | 14 |

**player_security_intervention — opportunité :** livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.
| recovery | 22 | 4186 | 35564 | 15755 |

**recovery — opportunité :** livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.

## Trajectoires par scénario

Les valeurs ci-dessous sont les moyennes des implantations aux semaines 0, 52, 104 et 156. Les trajectoires complètes et les flux détaillés sont dans le rapport JSON.

### baseline

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4915 | 39151 | 54938 | 860591 | 59129 |
| 104 | 4866 | 50631 | 729 | 983531 | 967 |
| 156 | 4869 | 57705 | 15 | 998759 | 15 |

Événements : S17:food_shortage, S17:food_shortage, S25:social_recovery, S25:social_recovery, S26:food_shortage, S26:food_shortage, S26:food_shortage, S28:social_recovery, S28:social_recovery, S32:social_recovery, S32:food_shortage, S44:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.

### food_shortage

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4641 | 18201 | 103492 | 806506 | 98981 |
| 104 | 4252 | 24405 | 97674 | 876512 | 75867 |
| 156 | 4119 | 39981 | 8754 | 960224 | 10492 |

Événements : S12:industrial_availability_changed, S17:food_shortage, S17:food_shortage, S20:food_shortage, S25:food_shortage, S27:food_shortage, S28:social_recovery, S28:social_recovery, S28:social_recovery, S32:food_shortage, S32:food_shortage, S33:food_shortage, S36:food_shortage, S45:social_recovery, S45:social_recovery, S47:legitimacy_crisis, S50:social_recovery, S60:social_recovery, S87:food_shortage, S91:social_recovery, S98:food_shortage, S105:food_shortage, S111:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.

### industrial_failure

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4837 | 34562 | 57336 | 846186 | 63553 |
| 104 | 4777 | 43447 | 2143 | 976286 | 2772 |
| 156 | 4781 | 49041 | 2449 | 991554 | 2941 |

Événements : S10:industrial_failure, S17:food_shortage, S17:food_shortage, S23:social_recovery, S23:social_recovery, S25:food_shortage, S25:food_shortage, S25:food_shortage, S25:social_recovery, S25:social_recovery, S30:food_shortage, S33:social_recovery, S33:social_recovery, S46:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, réparer, remplacer ou protéger une capacité industrielle, consolider la récupération avant une nouvelle perturbation.

### trade_embargo

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4905 | 39286 | 58946 | 857138 | 62824 |
| 104 | 4849 | 51374 | 778 | 982825 | 1033 |
| 156 | 4852 | 58850 | 16 | 998704 | 16 |

Événements : S16:trade_embargo, S17:food_shortage, S17:food_shortage, S20:food_shortage, S20:food_shortage, S25:social_recovery, S25:social_recovery, S26:food_shortage, S26:food_shortage, S28:social_recovery, S32:social_recovery, S32:food_shortage, S42:food_shortage, S44:social_recovery, S44:social_recovery, S52:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, consolider la récupération avant une nouvelle perturbation.

### crime_wave

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4903 | 39946 | 45987 | 861640 | 53173 |
| 104 | 4858 | 51483 | 676 | 984241 | 894 |
| 156 | 4860 | 58565 | 14 | 998815 | 14 |

Événements : S12:crime_wave, S17:food_shortage, S17:food_shortage, S20:food_shortage, S20:food_shortage, S26:food_shortage, S26:food_shortage, S28:social_recovery, S28:social_recovery, S28:social_recovery, S28:social_recovery, S32:social_recovery, S39:social_recovery, S39:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.

### legitimacy_crisis

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4917 | 39130 | 41699 | 872830 | 47740 |
| 104 | 4874 | 50326 | 753 | 984740 | 993 |
| 156 | 4877 | 57190 | 15 | 998840 | 15 |

Événements : S12:legitimacy_crisis, S17:food_shortage, S17:food_shortage, S20:food_shortage, S20:food_shortage, S25:social_recovery, S25:social_recovery, S26:food_shortage, S26:food_shortage, S28:social_recovery, S32:social_recovery, S39:social_recovery, S39:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.

### crisis_spread

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4641 | 16724 | 122451 | 804158 | 98904 |
| 104 | 4248 | 24195 | 88342 | 891276 | 64794 |
| 156 | 4065 | 40580 | 51660 | 939612 | 31796 |

Événements : S8:industrial_availability_changed, S17:food_shortage, S20:trade_embargo, S24:food_shortage, S25:social_recovery, S25:social_recovery, S28:social_recovery, S28:social_recovery, S29:food_shortage, S29:food_shortage, S30:food_shortage, S33:food_shortage, S35:food_shortage, S35:food_shortage, S39:food_shortage, S42:food_shortage, S49:food_shortage, S50:social_recovery, S53:legitimacy_crisis, S57:social_recovery, S64:social_recovery, S89:food_shortage, S97:food_shortage, S98:food_shortage, S105:social_recovery, S151:food_shortage.
Opportunité : livrer une implantation avant l'épuisement du stock, négocier une restriction ou ouvrir une route commerciale, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.

### player_economic_intervention

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4641 | 18177 | 105022 | 807174 | 98931 |
| 104 | 4314 | 23154 | 100255 | 889223 | 74846 |
| 156 | 4208 | 36072 | 6933 | 967353 | 8188 |

Événements : S12:industrial_availability_changed, S17:food_shortage, S20:food_shortage, S27:food_shortage, S28:social_recovery, S28:social_recovery, S28:social_recovery, S28:social_recovery, S30:player_delivery, S30:food_shortage, S32:food_shortage, S36:food_shortage, S44:food_shortage, S45:social_recovery, S45:social_recovery, S47:legitimacy_crisis, S50:social_recovery, S96:food_shortage, S103:social_recovery, S107:social_recovery, S109:food_shortage, S120:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, soutenir, contester ou négocier avec le pouvoir, consolider la récupération avant une nouvelle perturbation.

### player_security_intervention

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4903 | 39944 | 51646 | 862987 | 53332 |
| 104 | 4858 | 51483 | 708 | 983973 | 938 |
| 156 | 4860 | 58565 | 14 | 998792 | 14 |

Événements : S12:crime_wave, S17:food_shortage, S17:food_shortage, S20:food_shortage, S20:food_shortage, S24:player_security_action, S26:food_shortage, S26:food_shortage, S26:food_shortage, S28:social_recovery, S28:social_recovery, S28:social_recovery, S28:social_recovery, S32:social_recovery, S39:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.

### recovery

| Semaine | Population | Stock | Mécontentement | Légitimité | Pression criminelle |
|---:|---:|---:|---:|---:|---:|
| 0 | 5500 | 44000 | 0 | 700000 | 0 |
| 52 | 4671 | 17716 | 96810 | 815136 | 88915 |
| 104 | 4349 | 21684 | 111587 | 904428 | 65259 |
| 156 | 4186 | 35564 | 15755 | 949315 | 17994 |

Événements : S12:industrial_availability_changed, S17:food_shortage, S20:food_shortage, S25:food_shortage, S27:food_shortage, S28:social_recovery, S28:social_recovery, S28:social_recovery, S30:food_shortage, S32:food_shortage, S32:food_shortage, S35:player_delivery, S39:social_recovery, S43:social_recovery, S46:food_shortage, S60:social_recovery, S68:food_shortage, S73:social_recovery, S93:food_shortage, S97:food_shortage, S104:food_shortage, S120:social_recovery.
Opportunité : livrer une implantation avant l'épuisement du stock, consolider la récupération avant une nouvelle perturbation.

