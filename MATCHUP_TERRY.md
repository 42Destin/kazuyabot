# Kazuya contre Terry : les deux persos, le matchup, et où en est le bot

Sources : ultimateframedata.com (frames, avantage au bouclier), SmashWiki et le Terry Ultimate Catalog (faiblesses), les scripts du jeu
(table `movedb`), et les traces image
par image des sessions 241 (hors ligne, v366) et 242 (en ligne, 6 frames de délai, v367). Ce qui vient d'une mesure en
match est marqué « mesuré ». Ce qui n'est pas vérifié est marqué « à vérifier ».

## 1. Terry

### Ce qu'il a
| Coup | Sort frame | Au bouclier | Remarque |
|---|---|---|---|
| Jab 1 | 3 | -6 | annulable en spécial (+4) : ne pas chercher à punir, attendre le spécial |
| Jab 3 | 7 | -19 | |
| Ftilt | 8 | -8 / -7 | annulable en spécial (+11) |
| Utilt | 7 | -12 | annulable (+10) ; son confirm vers Power Geyser à 100 % (mesuré : utilt > Geyser 42 frames après) |
| Dtilt | 6 | -6 | annulable (+4) ; son poke principal |
| Dash attack | 10 | -18 / -15 | |
| Fsmash / Usmash / Dsmash | 18 / 10 / 8 | -20 / -20 / -23 | |
| Nair | 4 | -4 | annulable (+3) ; sa sortie de bouclier (frame 7) |
| Fair / Bair / Uair / Dair | 7 / 11 / 7 / 12 | -7 / -5 / -3 / -10 | dair annulable (+6) |
| Power Wave | 18 (21) | -22 de près | projectile au sol |
| Burn Knuckle | 15 à 21 selon la version | -26 à -34 | traverse ~55 unités ; 16 à 17 % en commande |
| Crack Shoot | 13, puis 21 | -12 | 2 coups, passe souvent derrière le bouclier |
| Rising Tackle | 10 | très punissable | invincible 5-16 en version chargée |
| Power Dunk | 6 et 9 (montée), 29 à 35 (descente) | -19 au sol ; en l'air à la bonne hauteur : à son avantage | invincible 6-12 en commande ; 20 à 24 frames à l'atterrissage ; ne pas bloquer |
| Power Geyser (dès 100 %) | 20 | -29 | armure 1-14 ; 26 % |
| Buster Wolf (dès 100 %) | 14 | -45 | armure 1-15 ; ne se déclenche PAS sur un bouclier |
| Grab | 6 | | |
| Attaque d'esquive sur place | 5 | -17 | intangible 1-3 ; 11 % |

Hors bouclier : nair frame 7, saut > Power Dunk 9, up B / up smash / fair / uair 10, grab 10.
Poids 108, chute 1.48. Recovery : Burn Knuckle (horizontal), Rising Tackle (vertical), Power Dunk, Crack Shoot ;
aucun ne s'accroche directement au rebord par en dessous.

### Ses faiblesses (sources en ligne, 29/11/2026)
SmashWiki (page Terry et page Rising Tackle), le « Terry Ultimate Catalog » écrit par des joueurs de Terry (sids), Game8.
| Faiblesse | Ce que disent les sources | Ce que Kazuya en fait | État du bot |
|---|---|---|---|
| Rising Tackle ne s'accroche pas au rebord en montant | prise du rebord possible seulement à partir de la frame 31 (fort), 34 (faible), 41 (commande) : il DOIT partir de très bas ; parti trop près du rebord, il dépasse et reste « vulnérable à une grosse punition au sommet » ; ses jambes dépassent au-dessus de la scène | se tenir hors de sa hitbox, puis punir le sommet / la chute spéciale (EWGF, fsmash à % de kill) ; quand il part de très bas : l'attendre au rebord | v372 : attend à 26 du bord et punit la suite ; pas de punition visée « au sommet » (à faire) |
| Aucun spécial ne s'accroche avant sa fin | Burn Knuckle, Crack Shoot, Power Dunk : il finit le coup avant de pouvoir prendre le rebord | Burn Knuckle / Crack Shoot de retour : bouclier puis punition (-26 à -34 / -12), ou le laisser finir dans le vide | fait (v372) sur scène ; hors scène : pas d'attaque dedans |
| Hors scène sans double saut ni side B | « peu de chances de survivre » ; vitesse en l'air parmi les pires (celle de King K. Rool), peu d'accélération | le toucher UNE fois hors scène après son double saut (nair, fair, Devil Blaster de loin) : il ne revient plus | Devil Blaster de loin : fait ; sortie hors scène : rare (prudence sur la recovery de Kazuya) |
| Désavantage / juggle | grand, chute plutôt lente, dérive lente : « ne couvre pas l'espace sous lui » ; son double saut « remet juste la situation » et lui coûte sa recovery ; airdodge trop haut = frame trap ; ses sorties : Crack Shoot / Power Dunk (lents à démarrer), nair frame 4 (ne couvre pas dessous), bair autocancel frames 1-10 | rester DESSOUS, ne pas sauter dans son nair : up smash / EWGF quand il redescend, punir l'atterrissage de son airdodge, de son Crack Shoot (gros lag) | « sous son atterrissage » : fait ; v376 : airdodge de retour puni |
| Lent au sol | course d'une Plante Piranha, marche dans les 10 pires, accélération lente : il ne peut pas « shimmy » | le whiff punish à l'EWGF marche : il ne ressort pas vite de la portée | placement « juste hors de sa portée » : fait |
| Peu de pokes | « pas beaucoup de bons pokes en dehors du dtilt » ; son neutral = faire venir l'adversaire et punir ; approches aériennes faibles | ne pas venir dans son dtilt / jab ; le faire venir (Devil Blaster), jouer en second | « je joue en SECOND » : fait |
| Au rebord | relevé simple : le plus facile à punir (« devant l'adversaire longtemps ») ; saut du rebord : le plus rapide, sans invincibilité ; lâcher + double saut : « se faire toucher = revenir sans saut », gros risque ; Buster Wolf du relevé : -45 au bouclier | ledge trap à distance : bouclier au relevé + Buster Wolf / jab, anti-air sur le saut, UN coup sur le lâcher + double saut le tue | ledge trap : fait en partie ; le lâcher + double saut n'est pas puni exprès (à faire) |
| Supers (dès 100 %) | « lag de fin considérable : très punissables bloqués ou dans le vide » ; Buster Wolf -45, Geyser -29 | toujours bloquer puis punir au maximum | fait (v371) |
| Hors bouclier | nair frame 7 le plus rapide, le reste frame 10 (up B commande : invincible dès la frame 5) ; il se retourne tout seul : le cross-up ne sert à rien | tout coup à -6 ou mieux, ou donné du bout, est sûr ; ne pas rester collé après un coup bloqué (up B invincible frame 5) | v375 : EWGF de près compté punissable |

### Ce qui a vraiment fait mal à Kazuya (mesuré, sessions 240 à 242)
| Coup | Dégâts encaissés | Touches |
|---|---|---|
| Burn Knuckle | 184 % | 10 |
| Crack Shoot (faible + fort) | 244 % | 30 |
| Dash attack | 113 % | 7 |
| Power Dunk (descente) | 108 % | 7 |
| Bair | 83 % | 5 |
| Lancers | 133 % | 18 |
| Attaque d'esquive | 68 % | 5 |
| Dsmash | 50 % | 3 |

Les trois premiers spéciaux de cette liste n'étaient PAS dans la table des coups du bot (voir l'audit, point 1).

## 2. Kazuya

| Option | Frames |
|---|---|
| Hors bouclier : grab / uair | 11 |
| Hors bouclier : up smash / up B | 12 |
| Hors bouclier : nair / fair | 15 |
| Lâcher le bouclier (11) puis EWGF (8) | 19 |
| Après un parry | libre ~15 frames après le parry (mesuré), lui encore dans son coup : EWGF dès qu'il lui reste 8 frames |
| Airdodge sur place | 47 frames, intangible 3 à 30 |
| Airdodge dirigé | 64 à 100 frames, intangible 3 à 21 : à éviter hors de la scène |
| Jumpsquat | 7 (3 pour tous les autres) |

Sûr sur le bouclier de Terry (sa sortie la plus rapide : nair frame 7) : les aerials espacées (nair -3/-4, fair -5/-6,
bair -4/-6, uair -3) et l'EWGF donné du BOUT de sa portée. De près, l'EWGF bloqué n'est pas sûr (mesuré 2 fois sur 2, trace
241 : Terry libre 5 frames avant Kazuya, son grab touche à 14 d'écart, Kazuya attrapé pendant la fin de l'EWGF). Tout le
reste est puni : jab -11, crouch jab -13 (grab de Terry mesuré 3 fois), WGF -13, sature -12, tilts -9 à -22, DGF -16,
smashs -13 à -22, side B -32 à -39, up B -38.

À égalité de frames, à bout portant (moins de 15), Kazuya perd l'échange : jab de Terry frame 3, coup bas 6, grab 6 ; Kazuya :
jab 6, crouch jab 6, grab 7, EWGF 8 + la commande. Mesuré : 10 engagements lancés sur un Terry libre à moins de 15 : 6
contrés, 1 dans le vide, 3 touchent.

## 3. Ce que Kazuya punit, et avec quoi

| Coup de Terry bloqué | Punition vraie |
|---|---|
| Burn Knuckle (-26 à -34) | lâcher le bouclier > EWGF > combo |
| Buster Wolf (-45, raté sur bouclier) | tout, y compris fsmash à % de kill |
| Power Geyser (-29) | EWGF > combo |
| Dsmash (-23), Fsmash (-20), Usmash (-20 / -18) | EWGF (19) ou up smash hors bouclier |
| Power Wave de près (-22) | EWGF |
| Power Dunk | NE PAS le bloquer : -19 dans sa version au sol, mais fait en l'air à la bonne hauteur (la descente touche le bouclier juste avant l'atterrissage) c'est Terry qui a l'avantage. Sortir de sa zone pendant la montée (27 frames), puis punir l'atterrissage (20 à 24 frames) ; ou EWGF dedans |
| Jab 3 (-19) | up smash hors bouclier, grab |
| Dash attack (-18 / -15) | up smash ou up B hors bouclier, grab |
| Attaque d'esquive (-17) | up smash hors bouclier, grab |
| Utilt (-12), Crack Shoot (-12) | grab ou uair hors bouclier (11), s'il n'annule pas en spécial |
| Jab 1, dtilt, ftilt, nair, uair, bair, fair, dair | RIEN au bouclier : garder le bouclier pour le spécial qui suit, ou parry > EWGF |

## 4. Le plan de jeu

**Neutral.** Terry gagne à la Power Wave et aux pokes annulables (dtilt, jab) ; Kazuya gagne dès qu'il touche (EWGF,
crouch jab, grab, DGF : combo jusqu'au kill). Donc : au sol, à mi-distance, peu de sauts (ce que fait un joueur pro) ; bouclier ou
marche contre la Power Wave, la plateforme pour sortir du spam. Rester HORS de la portée du dtilt et du jab tant qu'on
n'attaque pas : ils sortent en 3 à 6 frames, on ne les bloque pas à la réaction, encore moins en ligne. Les spéciaux, eux,
se voient venir : 13 à 21 frames de préparation. Bouclier, puis la punition du tableau.

**Collé à lui alors qu'il est libre** (après un atterrissage, une tech, un coup dans le vide, ou quand il vient) : aucun coup
de Kazuya ne sort avant son jab. Bouclier levé d'avance (préparé pendant la fin du lag quand il y en a un) : son jab / coup
bas tape dedans (parry à la réaction hors ligne, puis EWGF ; ses spéciaux annulés derrière sont tous punis), son grab
s'esquive à la réaction, s'il attend collé : grab hors bouclier, s'il attend plus loin : le bouclier tombe et Kazuya reprend
l'initiative. Kazuya n'attaque de près que quand Terry est dans un lag (punition), en hitstun (combo) ou en bouclier (grab).

**Avant 100 %.** Terry gagne Power Geyser et Buster Wolf à 100 %. Il faut le tuer avant, et dès qu'il y est : ne plus
prendre jab, dtilt, utilt ou nair de près (ce sont ses confirms), bloquer davantage (Buster Wolf ne se déclenche pas sur
un bouclier, Power Geyser est à -29).

**Avantage.** Les routes du bot (EWGF > nair > EWGF, confirm side B / DGF > sature > tsunami > EWGF > up smash, infini au
crouch jab, Ferps sur plateforme). L'airdodge de Terry devient intangible frame 3 : chaque suite doit toucher avant la fin
de son hitstun.

**Désavantage.** Terry juggle fort. Mixer l'atterrissage, ne pas airdodger près du sol (lag à l'atterrissage).

**Recovery de Kazuya.** Son point faible. Contre le Power Dunk hors scène (3 morts sur 3 en ligne) : airdodge sur place
calé sur la descente (elle part 27 frames après le début de la montée : on a le temps), et ne jamais faire le double saut
en montant dans la descente.

**Edgeguard sur Terry.** Ses retours sont linéaires. Dragon uppercut sur lui pendu au rebord ; ne pas attaquer de face
un Burn Knuckle ou un Rising Tackle (hitbox devant, invincibilité) : par dessous ou par derrière.

## 5. Audit du bot : ce qui manque pour jouer ce plan

| # | Point | Preuve | État |
|---|---|---|---|
| 1 | Burn Knuckle, Crack Shoot, Power Dunk du sol, Rising Tackle, attaque d'esquive, Power Geyser absents de la table des coups (enregistrés sous le nom du script, pas de l'animation) : le bot ne les voyait pas arriver | 213 % des 426 % encaissés en ligne | corrigé v369 |
| 2 | La préparation des spéciaux (13 à 21 frames) n'était pas vue : Kazuya fonçait dedans | Burn Knuckle : 20 frames de préparation, 6 touches à la frame 0 | corrigé v369 |
| 3 | Power Dunk hors scène : aucune esquive, double saut dans la descente | 3 morts sur 3 | corrigé v369 |
| 3b | Power Dunk sur la scène : le bot le bloquait (à son avantage selon la hauteur) ou tapait dans sa montée | règle du joueur ; aucun Power Dunk bloqué dans les traces pour chiffrer | v370 : il se place derrière le départ de la descente et punit l'atterrissage ; chaque Power Dunk bloqué est mesuré au journal |
| 4 | En ligne : compteur de frames remis à zéro à la 2e partie (le bot ne jouait plus) | session 242 | corrigé v368 |
| 5 | En ligne : commandes jugées ratées une frame avant de sortir | 26 faux échecs | corrigé v368 |
| 6 | En ligne : nair du combo qui dépasse / arrive après le hitstun | 3 gestes sur 4 dans le vide | corrigé v368, à vérifier en jeu |
| 7 | Parry : punition 11 à 22 frames trop tard | 8 parrys, session 241 | corrigé v367 |
| 8 | Up smash jamais essayé à % de kill pendant la paralysie de l'EWGF | up B à 135 %, Ferps à 120 % | corrigé v367 |
| 9 | Compte de vies d'avance jamais remis à zéro | down B suicide à égalité | corrigé v367 |
| 10 | Pokes rapides (jab, dtilt) pris au contact : « bouclier : son coup arrive » trop tard, surtout en ligne | 12 des 25 séquences encaissées en ligne (194 % sur 426) ; hors ligne, 6 engagements sur 10 contrés à moins de 15 d'un Terry libre | v371 : son tech sur place / ses rolls à côté de Kazuya punis à la fin de l'intangibilité ; plus de saut par-dessus la Power Wave. v373 : une défense choisie attend sa frame SUR PLACE ; dans le coin face à Terry invulnérable, plus de fuite vers lui. v374 : la place à tenir quand Terry est libre et collé : bouclier d'avance (plus de crouch jab / EWGF / feinte à bout portant), préparé pendant la fin d'un lag ; en ligne aussi quand il arrive en courant. À vérifier en jeu |
| 11 | Esquive sur place et roulade de défense | session 241 : sur 17 décidées, UNE seule est sortie ; 2 grabs sur 2 subis en tenant bouclier + bas 5 frames en garde | v373 : la réaction va jusqu'au bout et relâche. v374 : la vraie cause : le bot envoyait « bouclier + maintien » = le verrou de bouclier du jeu (deux boutons tenus : ni esquive ni roulade) ; avec une direction, le bouclier part maintenant seul |
| 12 | Punitions du tableau (section 3) pas toutes jouées | Burn Knuckle bloqué en ligne (+25 pour Kazuya) : bouclier gardé 8 frames « pour voir », puis grab hors de portée | v372 : la fin de 25 frames du Burn Knuckle est connue, la punition (EWGF) se prépare pendant le shieldstun, plus de bouclier gardé ni de grab quand Kazuya est repoussé. Les autres coups : à vérifier au journal |
| 13 | Dès 100 % de Terry : aucune règle « GO » (bloquer plus, ne plus prendre ses confirms) | aucune dans le code | v371 : Power Geyser et Buster Wolf reconnus, toujours bloqués puis punis. v374 : collé à lui quand il est libre, Kazuya bloque au lieu de taper (ses confirms jab / dtilt / utilt tapent le bouclier), à tous les % |
| 14 | Side B donné de trop près : sature hors de portée | 3 sur 11 | repli v367 ; avancer puis sature : démo à enregistrer |
| 15 | Ferps : nair visé | 2 nair de Ferps ratés en fin de partie (session 241) | v367, non vérifié en jeu |
| 16 | Recovery toujours par le bas | « il se fait read » | À FAIRE : retour haut quand Terry est hors scène |
| 17 | Grabs en ligne | 1 sur 4 : 1 hors de portée après un coup bloqué (corrigé v372), 1 sur un bouclier qu'il a quitté en sautant, 1 autre | La portée du grab n'est pas en cause (11 grabs sur place réussis entre 10 et 14 d'écart) |
| 18 | Edgeguard | 1 sur 5 en ligne : 3 tentatives dans le Rising Tackle (2 aerials dans le vide, Kazuya touché au bord) | v372 : plus d'attaque dans son spécial de retour actif, Kazuya se tient à 26 du bord puis punit la suite. Le reste : À FAIRE |
| 19 | Esquives sur place PARASITES en ligne | 3 en une partie, 2 punies (40 %) : bouclier relâché et stick vers le bas à la même frame, écran en retard de 6 frames | v374 : tant que le bouclier envoyé n'est pas à l'écran, le bot décide comme s'il était en bouclier ; aucun coup de stick à la frame du relâchement |
| 20 | Tech roulée | hors ligne : 6 demandées, 6 sorties SUR PLACE (le tech était abandonné dès que l'airdodge partait) ; en ligne : 1 sur 5 écrasée par le fastfall automatique (dtilt, 22 %) | v374 : direction tenue jusqu'au contact, le fastfall ne touche plus au stick d'un tech |
| 21 | EWGF bloqué de près | 2 sur 2 hors ligne : Terry libre 5 frames avant Kazuya, grab garanti à 14 d'écart (la fiche disait « +2 ») | v375 : de près, l'EWGF sur bouclier est compté punissable dans le modèle d'engagement (le grab / Gates of Hell passent devant quand il bloque) ; à vérifier en jeu |
| 22 | Grabs subis | 11 hors ligne (session 241) : 3 après un crouch jab bloqué, 2 après un EWGF bloqué, 2 en tenant le bouclier devant lui (esquive bloquée par le verrou), 3 pendant des feintes de crouch dash à 12, 1 pendant un shield drop | v374 pour le verrou, la garde à bout portant et l'esquive ; le reste avec le point 21 |
| 23 | Suites de l'EWGF | session 244 : 12 EWGF qui touchent, 2 suites réussies ; 3 sans AUCUNE suite (règle « il sort en airdodge : pas de nair »), 3 nairs ratés / sans spike (39, 83, 93 %), up smash de la macro jamais appuyé (plan jeté une frame après), bair du rebord sorti en fair | v376 : up smash de la macro réparé, demi-tour du bair par un dash (celui de la Ferps) ; v377 : la limite « plus de nair dès 80 % » de la v376 est retirée (voir 28), up smash seulement au % de kill ou en dernier recours |
| 24 | Attaque de relevé du rebord | 2 sur 2 lancées sur Terry libre à 6-7 du bord : bloquées, punies (un stock) | v376 : seulement dans son lag (20 f ou plus) à portée |
| 25 | Son airdodge de retour vers la scène | 2 sur 2 : fair lancé dans son intangibilité, dans le vide ; à 115 % Kazuya prend le combo | v376 : aucun coup dedans, placement à 13 de son atterrissage, punition du lag |
| 26 | Bouclier lâché pendant son lag court | dtilt bloqué (9 f de lag), bouclier lâché (11 f), jab pris | v376 : bouclier gardé tant que son lag est sous 17 f |
| 27 | Ses retours depuis très bas (y -68) à % de kill | 4 retours de 240 frames à 108-124 % : 1 seul puni (roll du rebord > up B, kill) ; pas de 2-frame, pas de sortie hors scène | pas traité : le 2-frame (dsmash / sature bas) et la sortie sur sa chute spéciale restent à faire |
| 28 | Nair de combo qui ne spike pas | 10 spikes sur 21 nairs qui touchent (traces 240 à 245) : spike seulement si Terry est à +10 ou moins au-dessus de Kazuya au contact ; le fastfall 3 f après le nair le faisait passer sous lui | v377 : nair appuyé selon sa hauteur réelle, fastfall avant ou après le coup ; 11.5 visé à l'horizontale. À vérifier en jeu (« nair de combo appuyé », « boucle fermée c/d ») |
| 29 | Down throw > EWGF à 0 % | crouch jab (raté) au lieu du nair | v377 : après un lancer, toujours ton geste nair « après grab » |
| 30 | Side B à bout portant | Kazuya traverse et finit à 33 : pas de sature | v377 : en ouverture à moins de 20, l'EWGF à la place |
| 31 | EWGF accroupi après un crouch dash | 5 ratés sur 17 (debout : 1 sur 12) | v377 : accroupi en bas-arrière pendant 20 frames après un crouch dash |
| 32 | Parry de son dtilt puis son jab encaissé | 58 % reçus sur 211 (session 247) : punition cherchée une frame trop tard, bouclier relevé puis relâché | v378 : punition à la première frame libre (jab 1-2), sinon bouclier tenu |
| 33 | Dash sous lui avant le nair (il part à la verticale) | 2 nairs de combo sur 5 dans le vide | v378 : marche sous 10.4, dash au dernier moment |
| 34 | « Bouclier : son coup arrive » décidé pendant un crouch dash / un dash | 44 % reçus : le bouclier n'en sort pas | à faire |
| 35 | Son dtilt / jab bloqué puis le coup suivant encaissé | 764 % reçus sur les séquences ouvertes par dtilt / jab (v359 à v377), 18 sur 43 pendant le relâchement du bouclier | v381 : bouclier tenu 16 frames après un dtilt / jab bloqué de près |
| 36 | DI / SDI de ses coups | une seule règle générale (SDI vers lui sur les petits coups, vers l'extérieur sur les gros) | v382 : table coup par coup (guide des joueurs de Terry) |
| 37 | Crack Shoot en ouverture | 231 % reçus sur 16 séquences ; 14 encaissés sur 31 dans les traces, Kazuya en déplacement ou en attente du bouclier | v383 : EWGF dès sa préparation (10 frames, lue dans le jeu), calé sur son arrivée |
| 38 | Combos à side B jamais finis au labo | nuit 249 (v379) : 0 entier sur environ 5 170 essais ; tsunami jamais réappuyé au labo, side B refusé à 1 frame près, EWGF hors de portée avec DI in | v384 : verrou de la macro au labo, marges serrées essayées au labo et gardées si elles passent, règle de portée de l'EWGF, cases mortes mises de côté ; à vérifier au prochain labo |
| 39 | 3e EWGF au lieu du side B après le 2e nair | session 250 f10824 : side B refusé pour 3 frames (2e nair touché à 20 de haut, Kazuya posé 13 frames après) | v385 : side B après le 2e nair jusqu'à 3 frames de retard, compté par marge et coupé s'il rate ; à vérifier en jeu |
| 40 | Morts par le bas après un airdodge hors scène | session 251 : 5 morts sur 8 (90, 91, 94, 71, 34 %) | v386 : airdodge refusé hors scène sous 15, recovery reprise dès qu'il peut agir ; à vérifier en jeu |
| 41 | Bouclier lâché au départ de son coup | session 251 : 187 % pendant le relâchement, 249 % ouverts au ftilt | v386 : bouclier tenu pendant l'attente, portée gardée 25 ; à vérifier en jeu |
