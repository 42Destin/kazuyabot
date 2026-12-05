# Journal de développement de kazuyabot

Une section par version : ce qui a été demandé, ce qui a été mesuré dans les journaux et les traces, ce qui a changé.
Les versions récentes sont à la fin du fichier ; le début garde les notes des premières versions.


## v96 : le nair de combo, c'est le POING (la bonne hitbox, au bon moment)

« C'est pas juste toucher mais toucher la bonne hitbox au bon moment. » Après un EWGF, sur la
scène, le seul nair qui plaque l'adversaire pour l'EWGF / le DGF suivant est le poing : le spike
(11 %, 300°, rayon 2.8 autour de 9.25 devant / 6 en haut), sur ses 2 premières frames actives
(frames 8-9). Le bras ou le nair tardif (frames 10-16, 65°) l'envoie loin, sans suite.
- Avant : le spike valait +4, mais un nair « bras » ou tardif passait aussi. Maintenant, après un
  EWGF sur la scène, seul le contact au poing compte ; sinon le planificateur prend une autre
  suite (EWGF > usmash, footstool, crouch jab...).
- La recherche ne gardait que le PREMIER contact de chaque saut (le contact au poing ne servait
  que de branche) : quand le premier est refusé, le contact au poing du même saut est pris.
- Simulation (Mario) : le poing arrive à tous les % de la fenêtre du site (14-48 %) sans DI ou
  avec la DI vers l'extérieur ; avec la DI vers Kazuya (par-dessus lui), non : autre suite.

## v95 : la vraie portée du nair

Relevé dans les 68 fichiers de labo (positions frame par frame) et tous les journaux :
- aerials qui ont **touché** : 24 sur 26 avec l'adversaire à **13 unités ou moins** devant Kazuya
  (centre à centre) ;
- nairs de combo **dans le vide** : 37 sur 46 visaient à **16 unités ou plus**.
La boîte du nair (3 à 14 devant, plus la moitié de sa hurtbox) le faisait toucher jusqu'à ~18. Les
deux corrections apprises ne le rattrapaient pas (`air_gap` mesure l'écart de position au contact,
pas la portée : parti de 5, il était descendu à 0.9). Maintenant : au-delà de 13.5 unités (un peu
plus sur les gros persos), le nair ne compte plus comme un contact ; le planificateur choisit un
saut qui le rapproche (dash avant le saut, saut retardé) ou une autre suite. Les fenêtres EWGF >
nair > DGF de kazuyamishima sont toujours retrouvées dans la simulation.

## v94 : la Ferps tech marche, la plateforme ne la gâche plus ; edgeguard ; crouch jab = kill

Match 74 (CPU, Pokémon Stadium 2), trace image par image :
- **Ferps tech** : 3 sur 3 réussies (double saut, nair qui le touche, posé sur la plateforme).
  Puis la suite demandait « accroupi » : bas d'un coup (0 -> -127) = **passage à travers la
  plateforme** (statut 0x74), retombé au sol. Sur une plateforme, le stick descend maintenant de
  20 par frame et s'arrête à -84 (il s'accroupit, sans traverser). À vérifier en jeu.
- **« Il reste planté »** : accroupi au bord, jusqu'à 98 frames, pendant que l'adversaire revenait
  (encore son saut) ou était au rebord. Maintenant il bouge au bord (sans crouch dash vers le
  vide), et il sort l'edgeguarder dès qu'il n'a plus son saut (avant : seulement s'il avait aussi
  grillé up B / airdodge).
- **L'infini en neutral** : un crouch jab qui touche à un % où l'infini marche vaut maintenant
  un kill (110) dans le choix des engagements, au lieu de ses dégâts.
- Suivi de DI : 4 suites perdues sur sa dérive dans ce match (« il a dérivé ») ; trop peu de
  combos pour juger, rien changé.

## v93 : fastfall, EWGF, et le crouch jab dos à lui (match 73, contre toi, Petit champ de bataille)

- **Fastfall** : il n'était prévu que dans le plan d'une aerial, et ce plan est coupé dès qu'elle
  touche (la suite est recalculée) : il ne fastfallait presque jamais. Maintenant, en l'air, en
  descente, au-dessus de la scène, sans plan en cours : bas tapé 2 frames (pas tenu : il
  traverserait une plateforme). Jamais hors de la scène (recovery).
- **EWGF** : préférence 1.15 -> 1.35, +4 en engagement (intangible jusqu'à sa hitbox, il sort de
  son bouclier, il mène à tout), et après un CDC à portée l'EWGF part 3 fois sur 4 (avant : un peu
  plus d'une sur deux). Match 73 : 19 grabs, 14 EWGF ; 5 grabs en engagement, aucun EWGF.
- **Crouch jab dos à lui** : accroupi, Kazuya ne se retourne pas. Le planificateur le croyait, et
  les crouch jabs (l'entrée de l'infini) étaient annulés au moment de partir. Plus de coup accroupi
  tant qu'il lui tourne le dos.

## v92 : l'infini sur une plateforme

Après une Ferps tech, Kazuya et lui sont sur la plateforme : le bot reprend ses décisions normales
(punition du tech / roll / relevé à la fin de son intangibilité, sinon crouch jab et l'infini). La
sortie de l'infini (« plus de place derrière lui ») se comptait sur les bords de la SCÈNE : sur une
plateforme, il l'aurait poussé dans le vide sans le voir. Elle se compte maintenant sur les bords
de la plateforme où il est.

## v91 : l'infini dès 10 %, et la route vers lui

Labo 72 : l'infini prouvé mesuré à tous les % : **0-9 % : 0/7 ; 10, 20, 30, 40 % : 3/3 chacun ; 50 % :
7/7 ; 90 % : 5/5 ; 130 % : 6/6**. Le banc est passé tout seul aux COMBOS.
- **Le ToD au sol devient** : crouch jab, crouch jab (12 %), crouch jab (18 %), puis l'infini
  jusqu'au % du kill. Le nair reste pour ce qui est en l'air (après un EWGF, un lancer) et pour la
  Ferps tech (double saut + nair + fastfall sur une plateforme, déjà utilisée en match : tech chase,
  adversaire qui campe sur sa plateforme).
- Le planificateur compte l'infini comme presque sûr (0.95 par maillon) dès que son % est dans la
  zone prouvée (avant : la réussite mesurée en match seulement, 1 sur 2 : il le valait à peine).
- En match, le % du banc (avant le premier crouch jab) est comparé à son % moins le crouch jab
  qui vient de toucher (6 %) : pas de CDC lancé entre 6 et 15 % sur la foi de l'essai à 10 %.

## v90 : l'infini trouvé (labo 71), gardé, et joué en match

Le banc l'a trouvé : **9 CDC true d'affilée** (10 crouch jabs), réglage : crouch dash à la fin du
crouch jab, 1 frame au neutre, bas-arrière (-30,-90), 6 frames accroupi, puis crouch jab ; 1 crouch
jab par CDC. Par % du CPU (ce réglage) : **0 % : 0/7 ; 50 % : 7/7 ; 90 % : 5/5 ; 130 % : 6/6**. À bas
%, le hitstun du crouch jab est trop court de ~2 frames.
- **Gardé** : le réglage prouvé est mis à part (`found`). Le match joue toujours celui-là, même
  quand le banc en essaie d'autres (avant : le match prenait le réglage en cours d'essai).
- **Joué en match comme au banc** : le planificateur n'y croit pas (dans sa simulation, le crouch
  jab arrive après la fin du hitstun) ; le match joue donc la séquence du banc telle quelle, aux %
  où elle a marché (pas sous 50 % tant que 10-40 % ne sont pas mesurés). En dessous : le ToD normal.
- **Le banc finit tout seul** : il mesure l'infini prouvé à 10, 20, 30 et 40 % (3 essais chacun),
  puis il passe tout seul en mode COMBOS (toutes les routes à plusieurs %).

## v90 : le même bot avec 1 frame de délai et avec 6 (en ligne, delay mod)

Journaux : 1 frame de délai des inputs dans presque toutes les sessions, 6 dans la session 67 et
5 dans la 69. Coups prévus qui ont touché : 23/70 (session 66, 1 frame), 14/28 (70, 1 frame),
**0/40 (67, 6 frames)**, 2/24 (69, 5 frames).
- **Prévisions** : elles comptaient au plus 5 frames de délai (1 + 4). Maintenant jusqu'à 9 : avec
  6 frames mesurées, Kazuya et l'adversaire sont prévus là où ils seront quand l'input est lu.
- **Plans annulés en boucle** : « grab demande Kazuya en marche, il est : backdash ». Le bot
  décidait sur l'état qu'il voyait, mais le backdash du neutral, déjà envoyé, n'était pas encore
  lu (6 frames) : annulé, nouvelle décision sur le même état faux, annulé... Maintenant, après une
  telle annulation avec 3 frames de délai ou plus : stick au neutre le temps du délai (bouclier sur
  réaction permis), puis décision sur l'état réel. Avec 1 frame de délai : rien ne change.
- Tests : les annulations de crouch dash (accroupi, dash, backdash, wavedash) sont vérifiées
  jusqu'à 6 frames de délai. À 6 frames, un neutre perdu ne se rattrape plus avant la fin du
  crouch dash (deux allers-retours de délai) : comme pour un joueur en ligne.

## v89 : ce que le labo de la v88 a montré (session 70, Pyra)

- **Annulation du CDC** : avec le stick tout droit en bas (angles 0 à 2), jamais accroupi (crouch
  dash jusqu'au bout, puis WGF). Avec le bas-ARRIÈRE (-30,-90), accroupi dès la frame 1 du crouch
  dash, 2 fois sur 2. La recherche ne garde plus que les angles vers l'arrière.
- **Crouch jab après l'accroupi** : A après 4 frames accroupi -> dtilt (il faut 6 frames accroupi,
  ultimateframedata). La recherche commence à 6 frames accroupi au moins.
- **Le timing est très juste** : à 8 %, il sort du hitstun ~2 frames avant que ce crouch jab
  touche. Le hitstun du crouch jab grandit avec ses % : le banc essaie maintenant l'infini à 0, 50,
  90 et 130 % (en tournant) pour trouver à partir de quel % il est true.
- **EWGF > nair qui rate, puis un jab 1-2 (flash punch)** : l'EWGF le fait monter ~1.36 fois plus
  haut que le modèle (9 mesures, tous persos). La correction apprise y arrivait (x1.33 après 21
  mesures) mais repartait de 1 à chaque nouvel adversaire : les premiers nairs visaient 4 à 6
  unités trop bas. Elle part maintenant de x1.33. Le jab 1-2 n'était pas une suite du nair : le
  nair avait raté, le CPU faisait un airdodge, et le jab punissait son atterrissage (dans le vide :
  il était intangible).

## v88 : l'infini au crouch jab pouvait-il seulement marcher ? Non : corrigé

Ce que montrent les traces du labo (sessions 64-65, les 52 essais de l'infini) :
- **Jamais accroupi après le CDC.** Le stick restait en bas pendant tout le crouch dash, sans
  passer par le neutre. Or le crouch dash ne s'annule qu'avec le stick remis au neutre
  (ultimateframedata : « cancel Crouch Dash on Frame 2 by resetting the stick to neutral »). Il
  ne s'annulait donc jamais, et le A du crouch jab sortait un WGF. Aucun réglage du banc ne
  pouvait marcher : la recherche ne mettait jamais la frame au neutre.
- **Le crouch dash part à la fin du crouch jab (frame 27)**, jamais dans sa fenêtre de
  répétition, quel que soit le moment où le 3-2-3 est envoyé (il est bufferisé). La simulation
  le faisait partir jusqu'à 11 frames plus tôt : elle trouvait l'infini, le jeu jamais.

Corrigé :
- Le 3-2-3 finit sur la première frame libre du crouch jab ; toujours au moins une frame au
  neutre avant l'angle d'accroupi (1 ou 2, cherché au banc).
- La recherche de l'infini repart de zéro (les anciens réglages ne valent rien). Elle ne
  cherche plus la frame du crouch dash (inutile) : frames accroupi (départ : 6), angle, frames
  au neutre, 1 ou 2 crouch jabs.
- **À faire** : labo en mode INFINI (bouclier + croix droite, puis bouclier + croix haut). Le
  journal dira enfin combien de frames accroupi il faut avant le crouch jab. Si c'est 6 pleines,
  le crouch jab arrive ~2 frames après la fin de son hitstun à bas % : l'infini ne marcherait
  alors qu'à plus haut %, ou pas du tout.

## v87 : CDC spammés en ligne

- Les CDC du neutral étaient pilotés en boucle fermée : le bot attendait de VOIR chaque étape
  (crouch dash parti, accroupi sorti) avant d'envoyer la suivante. Hors ligne (1-2 frames de
  délai) ça ne coûte rien ; en ligne (4-6 frames), chaque CDC perdait le délai entier.
- Maintenant, avec un délai mesuré de 3 frames ou plus, les CDC accroupis s'enchaînent : la
  commande du suivant part pendant l'annulation, puis neutre et direction partent d'avance sur
  la prévision (le jeu vérifie chaque étape ; prévision fausse : la boucle fermée reprend).
- Jusqu'à 8 d'affilée, seulement s'il est libre, au sol et à plus de 26 unités (sinon : punir,
  CDC > EWGF, corps à corps). Faux jeu à 4-6 frames de délai : 23 CDC en 4 s avant, ~30 après
  (40 hors ligne).

## v86 : CDC moins espacés

- En neutral, quand un crouch dash cancel ne peut pas partir à cette frame (fin de backdash,
  commande pas prête), le bot réessaie 2 frames plus tard au lieu d'attendre accroupi 6 à 12
  frames. En ligne et hors ligne, c'est la même version et le même fichier appris.

## v85 : EWGF vers une plateforme, Ferps tech, corps à corps

- **EWGF qui l'envoie sur une plateforme** : pendant la paralysie, le bot regarde si sa
  trajectoire se pose sur une plateforme. Si oui, la suite doit passer contre une DI large
  (±0.6 : un bon joueur change sa DI au dernier moment). Si rien n'est true contre toutes,
  c'est un **50/50** : suivre la DI qu'il tient (nair) ou **Ferps tech** sur la plateforme pour
  le tech chase. Sans DI tenue : Ferps tech.
- **Ferps tech** : le double saut est maintenant retardé comme prévu par le modèle (avant il
  partait tout de suite, sommet au ras de la plateforme), avec une marge de 4 unités ; stick au
  neutre pendant le jumpsquat.
- **Corps à corps** : collé à lui, le bot joue toutes les ~8 frames (jab, crouch jab, EWGF,
  dftilt, grab, Gates, dtilt, utilt) avec un seuil plus bas, au lieu d'attendre 14-36 frames.

## v84 : plus de reflect

- Le Left Splits Kick en réflecteur est coupé (config::REFLECT_ON). Contre un projectile : crouch
  dash dessous, saut par-dessus, ou bouclier.
- Ce que montre le labo (session 63) : le nair après l'EWGF touche maintenant presque à chaque
  fois. L'EWGF suivant n'est pas true à bas % : le spike du nair ne laisse que 14-15 frames de
  hitstun vers 25 %. Il le devient plus haut, d'où les ToD qui commencent par des crouch jabs
  (pour monter les % avant l'EWGF).

## v83 : crouch jab > EWGF de retour

- La correction de trajectoire de la v80 était la même pour tous les coups. Apprise sur les vols
  après l'EWGF (au labo, DI du modpack vers l'extérieur), elle faisait croire l'adversaire bien
  plus loin après un simple crouch jab : l'EWGF ne semblait plus l'atteindre. Elle est
  maintenant apprise et appliquée coup par coup, seulement sur de vrais déplacements, et limitée
  à ±25-35 %.
- En match, après un crouch jab qui touche, la boucle de l'infini (crouch jab, crouch jab, CDC...)
  passait avant tout le reste. Elle n'est plus tentée tant que l'infini n'a pas été trouvé au
  labo : la recherche normale choisit ce qui est vraiment true (crouch jab > EWGF...).

## v82 : l'EWGF (ou le DGF) après le nair

- La suite au sol après une aerial de combo (EWGF, DGF, crouch jab... ce qui est true à ce %) est
  préparée JUSTE AVANT que Kazuya se pose, sur sa position d'atterrissage, landing lag compris,
  et bufferisée pendant la fin de la chute. Avant, elle n'était décidée qu'une fois au sol : les
  frames de décision perdues faisaient rater l'EWGF.
- À très bas % (sous ~15-25 % selon le perso, kazuyamishima), le nair qui le plaque ne laisse
  pas assez de hitstun : il n'y a pas de suite true, et le bot n'en force pas.

## v81 : tous les nairs de combo en saut complet

- La règle du nair (saut complet, nair en descendant nettement après le sommet, puis fastfall)
  vaut maintenant pour TOUT nair de combo sur la scène, pas seulement après l'EWGF : après un
  crouch jab, un dthrow, un jab, etc. Seules exceptions : les Mizushi loops (DGF / side B > nair
  tardif, une autre technique), et le nair qui spike au rebord ou hors de la scène.

## v80 : savoir où est l'adversaire

- **Vol mesuré en continu** : à chaque fois qu'il vole en hitstun, la position prévue 8 frames
  plus tard est comparée à la vraie. L'écart corrige toutes les prévisions de vol suivantes
  (combos, recalages en vol, footstool) : horizontalement, et à la montée. Sa DI habituelle et les
  erreurs du modèle sur ce perso y sont prises en compte. La correction repart de zéro à chaque
  nouvel adversaire et s'ajuste en quelques combos.
- Avec la v79 (portée des aerials mesurée, recalage en vol), le bot se fie maintenant à ce qu'il
  voit plutôt qu'au seul calcul fait pendant la paralysie.

## v79 : pourquoi le nair ratait (journaux 59 à 61)

- Sur une vingtaine de nairs ratés après l'EWGF, l'erreur était toujours la même au moment du
  contact : Kazuya 3,5 unités moins loin que prévu, le CPU 4,3 unités plus loin. Le plan visait
  le CPU à 15 unités devant (le bout du nair) ; en vrai il était à 20-22 : dans le vide.
- **Correction mesurée** : à chaque aerial, l'écart horizontal réel - prévu est mesuré, et la
  portée visée des aerials en est réduite (départ : 5 unités, d'après ces sessions ; sauvegardé
  et réappris en continu). Le nair est donc visé plus près, là où il touche vraiment.
- **Bug de la v69 corrigé** : une fois en l'air, la correction du nair sur la vraie trajectoire
  était bloquée par la règle « saut complet seulement ». Le plan fait pendant la paralysie
  partait sans se recaler. Maintenant il se recale en vol (timing et sens de la dérive), donc il
  suit aussi la DI du modpack.

## v78 : nair après l'EWGF, encore

- **Nair jamais en montée** : il est visé au moins 2 frames après le sommet du saut. Une ou deux
  frames d'écart entre le calcul et le jeu ne le font plus partir en montée.
- **Dash option select** (dragdown) : s'il tient sa DI vers l'extérieur pendant la paralysie,
  Kazuya dash vers lui dès qu'il est libre. Le saut se choisit ensuite sur sa vraie trajectoire
  (la « ligne bleue ») : dash de 0 à 12 frames puis saut complet, avec ou sans fastfall.
- **Suivre la DI** : en vol, il change de sens si sa vraie trajectoire le demande (depuis la
  v71).

## v77 : punir les relevés, et l'up B en réserve

- **Ledge trap / whiff punish** : avant, la punition d'un relevé (neutre, roll, attaque), d'une
  tech ou d'un roll attendait la fin de son intangibilité. Il ne restait que quelques frames,
  donc rien ne partait. Maintenant le bot apprend, animation par animation, à quelle frame
  l'intangibilité finit, et la punition part assez tôt pour toucher pile à ce moment.
- **Recovery** : avant, dès qu'il était dehors il faisait up B. Maintenant le double saut passe
  d'abord (il revient souvent avec), et Devil Wings reste en réserve pour quand il n'a plus de
  double saut.

## v76 : le nair d'abord, et le combo continue jusqu'au bout

- Le labo commence par EWGF > nair, puis EWGF > nair > EWGF, à 0, 20, 40 et 60 %.
- Chaque nair raté est analysé : où était le CPU au contact prévu (devant, au-dessus, s'il
  montait ou retombait). Le moment où le bot repart après la paralysie de l'EWGF est décalé
  d'une frame dans le bon sens. Ce réglage sert aussi en match.
- Après les coups de la route, le combo continue comme en match (même recherche, footstool
  s'il n'y a rien de mieux), jusqu'au kill ou jusqu'à ce que plus rien ne soit true. Avant, il
  s'arrêtait après le dernier coup de la route (crouch jab > EWGF, puis rien).

## v75 : chaque perso finit

- Une route qui ne passe pas sur ce perso à ce % ne bloque plus tout. Après 3 tours de
  10 essais sans un seul réussi, elle est notée « ne combote pas sur lui à ce % ». Après
  5 tours sans être constante, elle est notée « pas constante ». Dans les deux cas elle est
  finie pour ce perso, et le signal « tout est fini, change de perso » finit par arriver.
- Les persos déjà labés sont mémorisés (sauvegardé) : maîtrisés, impossibles ou pas
  constants, perso par perso.

## v74 : un perso après l'autre

- **Mémoire par perso** : chaque route maîtrisée au labo est notée pour le perso du CPU
  (sauvegardé). La fois suivante sur ce perso, elle n'est plus refaite.
- **Tout maîtrisé** : quand il ne reste plus rien à maîtriser sur ce perso, le bot s'accroupit et
  se relève en boucle, sur place. C'est le signal pour changer le perso du CPU. Le bot ne peut
  pas le changer lui-même (il faut passer par la sélection des persos).
- **Nouveau perso** : il ne part pas de zéro. Ce qu'un perso proche (poids, gravité, vitesse de
  chute) a maîtrisé passe en premier, et 2 réussis de suite suffisent pour le confirmer au lieu
  de 3. Le tableau par % des autres persos sert d'avis, pondéré par leur ressemblance, tant
  qu'il n'est pas mesuré sur celui-ci.

## v73 : le footstool quand rien de mieux ne suit

- **Quand** : en combo, si aucune suite true ne tue et que rien ne vaut mieux que le tech chase
  d'un footstool (sa valeur monte à haut % et sur les persos qui ne peuvent pas tech après un
  footstool), pour tous les persos.
- **Le geste** : saut (sur place, retardé ou après un dash), double saut si son saut complet ne
  suffit pas (il monte à ~18), puis le saut repressé quand ses pieds arrivent sur sa tête.
- **Ensuite** : pendant qu'il tombe, Kazuya se place près de là où il va se poser ; sa tech,
  son roll ou son relevé se punissent comme toute fin de lag.
- **Il apprend la hauteur** : chaque footstool est vérifié (réussi si l'adversaire passe en
  « footstool subi »). L'écart pieds / tête des réussis règle la hauteur visée (sauvegardée).
- **Au labo des combos** : EWGF > footstool à 60, 100 et 130 %.

## v72 : les 0 à la mort à plusieurs %

- Le labo des combos essaie les routes qui tuent au bout depuis 0, 20 et 40 % : le ToD au
  crouch jab (crouch jab x2 > EWGF > nair > EWGF > nair > DGF > EWGF > usmash), le ToD standard
  (EWGF > nair x2 > EWGF > usmash) et le ToD au dthrow.

## v71 : jusqu'au kill, et le nair qui suit la DI

- **Routes jusqu'au kill** ajoutées au labo des combos, aux % où elles tuent :
  - EWGF > usmash (80, 100, 120 %), EWGF > saut > up B (80, 100, 120 %) ;
  - crouch jab > EWGF > usmash, crouch jab x2 > EWGF > usmash, dthrow > EWGF > usmash ;
  - EWGF > nair > EWGF > usmash (40, 60, 80 %), DGF > fsmash (60, 80, 100 %) ;
  - plus le ToD complet. Le tableau par % dit au match quoi faire à quel %.
- **Suivre la DI** : en vol, si sa vraie trajectoire demande de dériver (ou de dasher) dans
  l'autre sens, le bot change de sens au lieu de garder celui prévu pendant la paralysie.
- **Le nair « en landing »** : saut complet, il redescend, nair juste avant de se poser, puis
  fastfall. Il est préféré, parce que le landing lag court laisse l'EWGF suivant partir tout de
  suite. Après un nair qui spike, il n'y a parfois rien de true : le labo le mesure à chaque %
  et le match ne force plus de suite là où elle rate.

## v70 : les combos tout de suite

- Bug de la v69 : les missions « portée réelle » partaient d'une distance de 0. Le bot
  cherchait à se coller au CPU, n'y arrivait jamais et remettait le terrain en boucle. Elles
  partent maintenant de la portée simulée.
- Mode COMBOS : les routes de combo d'abord ; la FAF du dthrow et les portées à la fin.

## v69 : le labo travaille tous les combos (l'infini reste dispo pour la nuit)

- **Deux modes de labo.** Labo allumé (bouclier + croix droite), bouclier + croix haut fait
  passer de COMBOS (par défaut) à INFINI, et inversement. Le journal écrit le mode choisi.
  Hors labo, croix haut reste « nouvel adversaire ».
- **Mode COMBOS** : la FAF du dthrow et les portées réelles, puis chaque route essayée EN VRAI
  sur le CPU, à plusieurs % :
  - crouch jab > EWGF, crouch jab > crouch jab > EWGF, jab 1-2 > EWGF, dftilt > EWGF,
    utilt > EWGF, grab > dthrow > EWGF ;
  - EWGF > nair, EWGF > nair > EWGF, EWGF > crouch jab > crouch jab > EWGF (electric loop),
    EWGF > nair > DGF, EWGF > usmash ;
  - nair > EWGF, DGF > nair (Mizushi), DGF > EWGF, side B > nair, WGF > EWGF ;
  - EWGF > nair > EWGF > nair > EWGF, et le ToD crouch jab x2 > EWGF > nair > EWGF > nair >
    DGF > EWGF > usmash.
- **Le % du CPU est réglé par le banc** à chaque essai (positions remises, CPU mis au %
  voulu). Plus besoin de le tuer pour faire redescendre ses %.
- **Chaque essai** : le coup de départ, puis chaque suite choisie par le même planificateur
  qu'en match, au moment où le match la choisirait (paralysie de l'EWGF, ou son hitstun),
  en voyant le coup d'après. Un lien est vrai si la suite le touche encore en hitstun.
  MAÎTRISÉ = 3 vrais combos de suite à ce %. Sinon il réessaie au tour suivant ; les routes
  maîtrisées sont revérifiées tous les 3 tours.
- **Tableau par %** (sauvegardé) : chaque enchaînement, par tranche de 20 % et par perso. En
  match, un enchaînement qui a raté 3 fois à ce % sans jamais passer n'est plus tenté à ce %
  (« dthrow > EWGF ne marche pas à tous les % »).
- **EWGF > nair** (dragdown, et ce que tu disais) : sur la scène, toujours sur un SAUT COMPLET
  (sur place, retardé, ou après un dash pour suivre sa DI), le nair qui le prend au sommet ou
  en DESCENDANT, puis fastfall pour se poser vite et refaire l'EWGF. Short hop, double saut
  et nair en montée sont interdits après un EWGF (session 51 : c'est ce qu'il faisait). Le
  poing qui le plaque (spike) vaut plus.
- Plus de façons de sauter pour ce nair : saut complet retardé (sur place, 3 à 12 frames) et
  dash de 3 à 12 frames avant.

## v68 : l'infini avec la méthode de Vied Viper

- **La méthode** : crouch jab, CDC bufferisé pendant le coup (le crouch dash part à la 1re frame
  libre), UNE seule frame de crouch dash, annulé tout de suite dans un angle précis du stick,
  accroupi 7 frames pile, crouch jab. Il y a deux frames parfaites : l'annulation et le crouch
  jab.
- **Ce que cherche le banc**, en partant de cette méthode (crouch dash +7, accroupi 7, bas
  doux, 1 frame de crouch dash, 1 crouch jab) :
  - la frame du crouch dash bufferisé (0 à 11) ;
  - les frames accroupi (0 à 11) ;
  - l'angle du stick, tenu pendant l'annulation, l'accroupi et le crouch jab (8 angles : bas
    plus ou moins fort, un peu ou franchement en arrière, un peu en avant) ;
  - l'annulation : 1, 2 ou 3 frames de crouch dash, avec ou sans une frame au neutre ;
  - 1 ou 2 crouch jabs avant chaque CDC (« parfois c'est deux ») : toujours 1, toujours 2, en
    alternance, ou 2 si le CPU est encore près (le crouch dash d'une frame avance peu).
- **Objectif compté en CDC true d'affilée** (le crouch jab après le CDC touche le CPU encore
  paralysé) : 2, puis un de plus à chaque fois que c'est réussi 3 fois de suite, jusqu'à 8.
- La recherche de la v67 repart de zéro (nouvelle méthode) ; elle reste sauvegardée ensuite.
- En match, le CDC > crouch jab utilise le réglage trouvé.

## v67 : crash du labo corrigé, recherche de l'infini à fond

- **Crash** (session 53, `bench.rs:299 index out of bounds`) : le banc avait TROUVÉ le CDC
  true (crouch dash +7, accroupi 7, bas 2 : 3 fois de suite « 3 coups en combo »). Le tour
  suivant n'avait plus aucune mission (l'infini réussi était retiré) et le jeu plantait. Il n'y
  a plus jamais de liste vide : l'infini repart et va plus loin.
- **Objectif** : 5 coups true (2 CDC de suite), puis 2 coups de plus à chaque fois que c'est
  réussi 3 fois de suite, jusqu'à 15. Ensuite il continue pour le rendre constant.
- **4e réglage** : les frames de crouch dash en plus avant l'annulation (0 à 6), pour avancer
  entre les paires et rattraper le CPU repoussé. C'est le « dash entre les séries de deux ».
- **Recherche autour du record** : il part du meilleur réglage vu et essaie d'abord les
  réglages à une frame près, puis à deux, etc. Les 2520 réglages y passent, puis il recommence
  (jamais d'abandon). Il écarte d'un coup ce qui ne dépend que d'un réglage (crouch dash qui
  ne part pas à cette frame, down smash avec ce bas).
- **Sauvegarde** : où il en est (record, réglage du record, réglages déjà faits, objectif) est
  sauvegardé. Après un crash ou le lendemain, il reprend là où il s'était arrêté.
- Un raté en match ne change plus le réglage trouvé au banc.
- Ce qui vient des recherches (dragdown, ultimateframedata, SmashWiki) : crouch jab frame 7,
  FAF 26, répétable aux frames 16 à 26, recul de Kazuya après 3 coups d'affilée ; il faut être
  accroupi au moins 6 frames pour le sortir ; recul (knockback) FIXE, donc la paralysie est la
  même à tous les % (32 frames lues dans la trace 53). Le crouch dash : annulable au neutre dès
  sa frame 2.

## v66 : le labo cherche l'infini jusqu'à le trouver

- Le banc de l'infini (2 crouch jabs > CDC > 2 crouch jabs…) ne conclut plus jamais « ça ne
  passe pas » : plus de « PAS PU », « PAS TROUVÉ » ni « PAS UN VRAI COMBO ».
- Il parcourt tous les réglages, un par un, en boucle : la frame où le crouch dash part dans
  le 2e crouch jab (0 à 11), le nombre de frames accroupi avant le crouch jab suivant (0 à 8),
  et la force du bas (3 niveaux, plus doux si un down smash sort). Un réglage qui bat le record
  de coups enchaînés est rejoué une fois avant de passer au suivant.
- Il s'arrête seulement quand la paire + le crouch jab après le CDC enchaînent EN VRAI
  (paralysie) 3 fois de suite : « TROUVÉ : crouch dash +X f, accroupi Y f, bas Z ». Ce réglage
  est gardé et utilisé en match.
- Chaque essai est écrit dans le journal du labo avec le réglage et le record.
- Si le 1er crouch jab rate, il se rapproche et recommence, sans compter ça comme un échec.

## v65 : le labo ne fait que l'infini, depuis un bord

- Le banc d'essai ne travaille plus que l'infini (l'EWGF et le CDC sont maîtrisés et gardés).
  Les autres missions faisaient jouer le bot « en vrai » pour faire baisser les % du CPU (« il
  est à 58 % : trop haut pour l'EWGF > crouch jab ; le bot le tue d'abord ») : il sortait le CPU
  de la scène et le labo ne reprenait pas.
- Chaque essai part d'un bord : Kazuya à 8 unités du bord, le CPU 11 devant lui côté centre,
  les dégâts des deux remis à 0 (toute la scène pour le pousser). Bloqué 4 s : remise en place.

## v64 : l'infini par paires de crouch jabs

Au labo, l'infini faisait UN crouch jab entre deux CDC (pas un vrai combo d'après ton labo).
Maintenant : deux crouch jabs (le 2e en répétant A dès la frame 16 du premier), crouch dash
cancel depuis le 2e, puis deux crouch jabs, etc. Le réglage (frame du crouch dash, frames
accroupi, force du bas) est cherché sur cette forme. Une fois trouvé au banc (3 vrais combos de
suite), le bot joue l'infini par paires en match aussi (le CDC ne part plus du 1er crouch jab).

## v63 : l'infini en premier au labo

Ordre du banc d'essai : EWGF debout, CDC (wavedash), puis l'INFINI (crouch jab > crouch dash
cancel > crouch jab, jusqu'à 3 vrais combos de suite), puis EWGF > crouch jab, EWGF > nair, et
seulement ensuite dthrow > EWGF (il ne combote pas à tous les %). Pour l'infini, le CPU est
placé avec 40 unités de scène devant lui (il est poussé à chaque crouch jab).

## v62 : le banc d'essai remet les positions lui-même

Au labo (training, contre un CPU, labo allumé), quand le banc ne peut pas préparer un essai
pendant 4 s, ou que le CPU est collé à un bord, il remet lui-même les deux combattants au centre
(Kazuya 12 unités à gauche, le CPU 12 à droite, face à face, au repos), comme « réinitialiser les
positions » du training. Jamais hors du labo, jamais contre un joueur.

## v61 : banc d'essai bloqué au rebord (session 47)

Labo : EWGF debout maîtrisé (5 sur 5), wavedash trouvé (« neutre puis avant » à la frame 5,
4 sur 4), puis la mission dthrow > EWGF bloquée : le CPU avait été poussé au rebord par les
essais, et le bot voulait se placer entre lui et le bord pour lancer vers le centre (pas la
place : 15 s à marcher contre lui). Il se place maintenant du côté du centre quand il n'y a pas
la place derrière lui.

## v60 : EWGF à A simultané, Gates of Hell, risque / récompense

- **EWGF** : les 3 ratés des parties v57-v58 venaient tous de la forme « A quand le crouch dash
  est vu » (le A arrive une frame après le départ du crouch dash : WGF). Le bot reprend les
  inputs où A part sur la MÊME frame que le bas-avant qui finit le 623 ; la forme conditionnée
  ne passe plus devant. Accroupi, nouvel input avant, bas, bas-avant + A (l'ancien partait du
  bas et le jeu ne lisait parfois « rien » : 53 %).
- **Gates of Hell** : jamais utilisée (seulement au rebord quand elle tuait). Maintenant sur un
  bouclier tenu (prise de commande frame 7, 23 % + le lancer) et dans les engagements, quand elle
  rapporte plus que le grab ; en Rage, le grab reste (Rage Drive).
- **Risque / récompense** : un coup sur un bouclier DÉJÀ tenu compte comme bloqué (avant : 7-9 %
  de bouclier supposés : ftilt sur bouclier à 144 %, uairs sur son bouclier en plateforme). Le
  coût d'un coup raté grandit avec son lag (dash attack, smash) et avec les % de Kazuya (à 120 %,
  sa punition peut tuer) ; le coût sur bouclier avec ce que son OOS peut faire.
- **Plus rapide que son coup** : le choix regarde aussi la suite (EWGF > combo plutôt que flash
  punch > rien).

## v59 : partie v58 (session 45, contre Banjo CPU, Kalos) et tes remarques

- **EWGF > usmash** : usmash « sur place » à 19 unités de lui (session 45), dans le vide. Une
  suite au sol sur un adversaire en l'air (pas juste au-dessus du sol) vaut moins quand Kazuya
  n'est pas sous lui : l'approche qui suit sa DI (marche, dash) l'emporte.
- **Rage Drive** : en Rage, la Rage Drive aussi quand elle passe tout près du kill (marge sans DI
  de -20 ou mieux) ou qu'il est à 100 % ou plus, au lieu d'un lancer pour garder la Rage.
- **Tombstone** à travers ses coups au sol, surtout son attaque de relevé au ledge trap :
  invincible frames 5 à 14, quand ses frames actives tombent dedans (coup connu des scripts).
- **CDC > crouch jab** : collé et à bas %, le crouch jab fait partie des choix après un CDC
  (l'entrée de l'infini) ; l'infini (CJ > CJ > CDC > CJ) était déjà là mais ne démarrait jamais.
- **SDI** : vers l'extérieur du combo, sauf dos au vide (moins de 20 unités du bord) : vers le
  centre et le haut.

Déjà là : les fiches kazuyamishima.com (89 persos : fenêtres de % d'EWGF > nair > DGF, suites
qui marchent ou pas sur chaque perso). Pas fait : le footstool après l'EWGF à haute rage.

## v58 : partie v57 (session 44, contre Daisy CPU, Kalos) et tes remarques

La v57 marche : atterrissages de 4-5 frames (au lieu de 43), 3 kills pour 1 mort.
- **Le nair des combos** : nouvelle approche « saut complet, fastfall dès le sommet, nair en
  descendant » (avec ou sans dash avant). En combo, un nair qui touche en descendant (le poing
  qui le plaque, puis DGF / EWGF au sol) vaut plus, un nair en montée vaut moins.
- **CDC > EWGF** : accroupi au sortir d'un crouch dash annulé (ou en crouch dash), à portée
  d'un adversaire au sol : l'EWGF (ou le WGF) part, une fois sur deux à peu près, sans attendre
  le rythme des engagements. Engagements plus fréquents en général.
- **Moins de « t-bag »** : moins d'accroupis entre deux crouch dashs, plus de CDC debout et en
  dash.
- **Ledge trap** : la distance au rebord change toutes les 0.5 à 1 s (16 à 28), plus près s'il
  reste pendu ; la punition des relevés, rolls et sauts ne change pas.
- **Ferps tech** : aussi quand il retombe sur une plateforme avec du lag (pas seulement à
  terre). La hauteur de chaque plateforme est vérifiée par la trajectoire (une plateforme trop
  haute pour le double saut annulé n'est pas tentée).
- **Plus de flash vert ni de fenêtre** quand le bot joue ou change de mode
  (config::COLOR_FEEDBACK et POPUP_ON_TOGGLE à false ; le journal note toujours tout).

## v57 : partie v56 (session 42, contre Ryu CPU, Battlefield)

- **« Giga passif » : la vraie cause.** Après chaque atterrissage normal (chute, saut, sortie
  d'une plateforme), Kazuya attendait la fin de l'animation : 43 frames, alors que le jeu le
  laisse agir après quelques frames (il ne le dit pas par le même drapeau). 38 atterrissages,
  1040 frames, 17 secondes de la partie planté au sol. Il agit maintenant dès que le jeu le
  permet. Ça touchait tout : neutral, désavantage (il ne pouvait ni bouger ni se défendre en se
  posant), plateformes.
- **Punition des airdodges** : le plan était relancé puis annulé toutes les 2 frames (13 fois
  de suite, Kazuya en dash retourné) : sa revérification oubliait que l'adversaire reste coincé
  à l'atterrissage. Corrigé.
- **« Reflects » sans raison** : ce n'était pas des reflects. Le dash attack pendant le dash
  d'un wavedash (deux coups de stick avant récents) sort le left splits kick (66A). Le dash
  attack n'est plus choisi dans ce cas (grab ou autre coup à la place).
- **EWGF > up B raté** : B pressé à la dernière frame du jumpsquat : le jeu fait l'up B au sol.
  B attend maintenant d'être en l'air (2 frames après le jumpsquat).
- **SDI** : seulement sur les coups multiples avant ; maintenant à chaque coup reçu (stick qui
  part du neutre vers l'extérieur une frame sur deux pendant le hitlag), la DI sur les dernières
  frames.
- **Projectiles** : crouch dash sous un projectile dès 6 unités de haut (au lieu de 8).

Pas encore corrigé : les suites après l'EWGF (le planificateur a choisi jab, jab 1-2, bair, up
B ; le nair une seule fois), le Ferps tech hors des plateformes, la dérive en désavantage (à
revoir maintenant que les atterrissages ne le bloquent plus).

## v56 : partie v55 (session 40, contre King K. Rool CPU, Final Destination)

Relu frame par frame :
- **Le nair après l'EWGF** (3 fois sur 3) : saut complet, puis le recalage au décollage le
  changeait en double saut. Or le double saut de Kazuya plane 9 frames avant de monter (le modèle
  appris disait 5.8 : les doubles sauts faits en tombant montent déjà un peu pendant le vol plané
  et étaient comptés « montés dès la frame 1 »). Résultat : « il a dérivé : plus de contact »,
  puis un nair rattrapé au hasard. Maintenant le recalage garde le saut en cours, le vol plané est
  mesuré correctement (8 frames au moins), et le nair ne passe plus par un double saut inutile.
- **Combo coupé par la recovery** : à 2 unités derrière le bord, 14 à 50 de haut, Devil Wings
  en réserve, lui en hitstun à côté : le bot passait en « recovery » et rentrait sans rien faire
  (20 frames). La suite du combo passe d'abord quand c'est sans danger.
- **Hitstun sans suite = il reculait** : après un uair à 32 %, 23 frames de hitstun, le bot
  faisait des feintes de crouch dash et marchait en arrière. Il le suit maintenant au sol, à
  distance d'EWGF de l'endroit où il retombe.
- **Airdodge jamais puni** : son airdodge était pris pour un coup (« il descend sur nous avec un
  coup » : bouclier), puis esquive sur place pendant ses 16 frames d'atterrissage. Maintenant
  pas de bouclier : le coup qui touche pendant l'atterrissage (EWGF, dash attack, dftilt, DU...),
  ou il va se placer à son point d'atterrissage.
- **Lag de l'adversaire compté en frames d'animation** : une animation jouée accélérée
  (atterrissage : 2.3 frames d'animation par frame) donnait 35 frames de lag au lieu de 16 : les
  punitions étaient calculées sur un lag faux. Il est maintenant en vraies frames de jeu.
- **6 esquives sur place** : stick bas envoyé en bouclier (le « accroupi » de la v55). Bloqué.
- **2 roulades** : bouclier pressé pendant un dash. Bloqué.
- **Punitions qui laissent Kazuya en retard** (uftilt complet à 19 % : il repart 6 frames avant
  Kazuya) : elles valent moins dans le choix du coup.

Pas encore corrigé : le ledge trap, les suites sur dthrow, le choix du coup qui tue.

## v55 : partie v54 (session 39, contre Olimar, Final Destination)

CDC : dash 135/136, backdash 21/22, accroupi 20/20, relance 103/103. Mais :
- **Roulades (8 sur 8 au même endroit)** : bouclier pressé dans les 4 frames qui suivent le coup
  de stick du dash d'un CDC : le jeu compte ce coup de stick, roulade. Le bouclier attend
  maintenant la fin de cette fenêtre.
- **Statique** : la v54 ne marchait plus, mais quand Kazuya était dans un état d'où le crouch
  dash ne part pas (freinage de course, fin de demi-tour), il restait au neutre : 40 frames
  planté au bord pendant qu'Olimar revenait. Maintenant bas (accroupi), puis crouch dash. Et plus
  de course : bas, il s'arrête et repart en crouch dash.
- **Sauts et airdodges sans raison** : sauts par-dessus les Pikmin (lents, en cloche) puis
  airdodge en l'air. Saut seulement par-dessus un projectile rapide et tendu ; plus d'airdodge
  contre un projectile pendant un plan (son saut, son aerial).

Pas corrigé dans cette version (il faut plus de travail et de parties pour le vérifier) : les
suites sur airdodge (dthrow > lecture de l'airdodge > CDC > DGF), le ledge trap, le choix du
coup qui tue, les punitions sur l'atterrissage d'un airdodge.

## v54 : les combos aériens (nair) et les déplacements, d'après la partie v53

Partie relue (session 38, v53 contre Cloud, trace frame par frame) : 3 kills, 1 mort. CDC en
boucle fermée : dash 54/54, backdash 14/15, accroupi 11/11, relance du wavedash 41/41,
direction lue à la bonne frame 74 fois sur 79. Mais EWGF > nair : 2 touches sur 5, et
« positions au contact » : lui à côté de 3.8 unités en hauteur en moyenne.

Ce que la trace montre (ce n'était PAS la prévision de son vol : rejouée, elle colle au jeu à
moins d'une unité) :

1. **Les sauts complets sortaient en short hop.** Le bouton de saut était tenu les 7 frames du
   jumpsquat, puis relâché : le jeu décide à la frame du décollage, il faisait un short hop
   (sommet 12 au lieu de 18). Toutes les aerials « saut complet » visaient 6 unités trop haut.
   Maintenant tenu jusqu'au décollage compris, l'aerial part la frame d'après.
2. **Le double saut ne sortait pas.** Le plan recalé pressait le double saut alors que le saut
   était encore tenu : pas de nouvel appui, pas de double saut, le nair sortait du premier saut
   16 unités sous lui. Le bouton est maintenant relâché une frame avant.
3. **Double saut + nair tout de suite = petite montée.** Le jeu coupe alors la montée du double
   saut (mesuré en jeu par le bot : +20 au lieu de +59), le plan comptait le double saut entier :
   nair visé 10 à 15 unités trop haut. Nouvelle approche « double saut + aerial (DJC) » avec la
   montée mesurée ; le double saut « complet » n'accepte plus d'aerial pendant son délai.
4. **Bair au décollage = saut à reculons.** Stick C sur le côté pressé à la frame du décollage :
   le jeu en fait la direction du saut (parti à 0.47 dans le mauvais sens). Fair et bair partent
   maintenant une frame après, en l'air.
5. **« Dash puis saut complet » sans dash** : le jeu ne dashe pas si le saut part la même frame
   (prévu 22 unités plus loin). Supprimé ; et après un vrai dash, l'élan mesuré (0.115 de perte
   par frame de jumpsquat, 0.73 au décollage : avant, 5 à 8 unités trop loin).

Déplacements (« il bouge trop pas en CDC ») — sur la partie : marche arrière 270 frames,
roulades 238 frames, marche avant, dash dance :
- **Roulades** : il quittait le bouclier stick sur le côté (= roulade). Le stick reste au
  neutre tant que le jeu montre le bouclier.
- **Marche arrière** : remplacée par crouch dash puis backdash, ou accroupi s'il est collé.
- **Petits pas** : toujours un CDC accroupi, plus jamais de marche ; plus de dash dance ni de
  marche dans le neutral dès que les CDC marchent. Marche seulement près d'un bord.
- Un CDC ne part plus sans la place d'un crouch dash entier devant (s'il ratait, il glisserait).

Pas encore corrigé : quelques annulations « debout » essayées par le planificateur à la sortie
d'un crouch dash (jamais marché) ; les annulations sur plateforme ; rien de la v54 n'a tourné
en match.

## v53 : CDC frame perfect

Demande : « fais en sorte qu'il fasse tout frame perfect ».

La v52 attendait de **voir** chaque étape (le crouch dash, puis le drapeau neutre) avant
d'envoyer la suivante. C'est sûr, mais chaque attente coûte le délai des inputs (3 frames en
jeu) : la direction arrivait 2 à 3 frames après la frame voulue.

Maintenant chaque input part **en avance du délai mesuré**, pour être lu pile à sa frame :
- le neutre part pour être lu juste avant la frame de la direction ;
- la direction part pour être lue à la frame voulue (dash 5, backdash 3, accroupi 4), sans
  attendre de voir le drapeau neutre ; puis le bot vérifie : drapeau absent quand la direction
  a été lue = le neutre n'a pas été lu -> neutre renvoyé, et cette fois la direction attend le
  drapeau (un input perdu ne fait toujours pas rater) ;
- le bot apprend, par contexte (debout, marche, accroupi), au bout de combien de frames le
  crouch dash s'affiche après sa commande ; quand c'est 4 fois de suite pareil (et que Kazuya
  est libre), le neutre part **avant** que le crouch dash s'affiche ; prévision fausse :
  rattrapée par la vérification ;
- seule limite gardée exprès : une direction (avant, arrière) ne part jamais avant d'avoir VU
  le crouch dash partir, sinon un crouch dash qui ne part pas donnerait un dash ou un backdash
  parasite. Avec 3 frames de délai, le backdash peut donc sortir 1 frame après sa frame idéale.
- wavedash : la relance rapide (bas dès le dash, ta façon) n'est plus comptée comme un raté du
  wavedash quand le jeu la refuse : après 3 refus, la façon prouvée seulement (sauvegardé).

Journal : « direction lue à la frame voulue N fois, en retard N fois (N frames) » dans le bilan.

Tests (190) : faux jeu au frame près avec délai des inputs de 1 à 4 frames : la direction est
lue à la première frame possible dès le 1er essai, jamais avant la frame voulue ; avec une
commande bufferisée de 2 frames, le bot apprend le retard et rattrape les frames perdues.
Comme toujours : ce faux jeu n'est pas le vrai, la v53 n'a pas tourné en match.

## v52 : les CDC en boucle fermée

Demande : « perfectionne tout pour pas avoir une seule erreur et surtout les CDC ».

**Ce que disent tes journaux** (164 annulations tracées frame par frame, v37 à v50) : quand le
jeu lit vraiment « neutre puis avant » pendant le crouch dash, le dash sort 50 fois sur 50 ;
« neutre puis arrière » : backdash 48 sur 52 (les 4 autres : demi-tours, l'adversaire était
passé derrière) ; « neutre 2 f puis bas-arrière » : accroupi 37 sur 41. La technique était
bonne. Les ratés venaient de l'horloge : le bot envoyait l'annulation à une frame comptée
d'avance, alors que le crouch dash part 1 à 3 frames plus tard que prévu quand la commande est
bufferisée ; ou le plan était coupé entre le neutre et la direction ; ou la relance du
wavedash rendait la main trop tard et le crouch dash suivant glissait en entier (19 frames).
L'arrêt debout (« haut ») n'a jamais marché : 0 sur 13.

**Maintenant chaque étape attend ce que le jeu montre** (nouveau module `cdloop`) :
1. la commande part ; tant que le jeu n'affiche pas le crouch dash : bas-avant tenu, jamais
   l'annulation (pas de crouch dash au bout du délai des inputs + 3 frames : abandon, sans
   input parasite) ;
2. crouch dash affiché : neutre envoyé à temps (délai des inputs compté) ;
3. le jeu pose son drapeau NEUTRE (« le stick est revenu au neutre ») : la direction ; pas
   posé : neutre encore, un input perdu ne fait plus rater ;
4. statut changé : réussi ou raté, compté sur ce qui est vraiment sorti ; pas changé : la
   direction tenue le temps du délai, puis un nouveau coup de stick ;
5. backdash : seulement si l'adversaire est bien devant Kazuya (sinon « arrière » est un
   demi-tour : le bot envoie avant, il s'éloigne quand même) ; plus de « crouch dash puis
   backdash » collé à lui (moins de 8 unités) ;
6. wavedash : dash affiché -> bas, bas-avant (ta façon du labo : avant lu une frame) ; pas
   reparti : la façon prouvée (avant tenu, bas, bas-avant) dans la foulée, et la rapide est
   abandonnée si elle rate (3 ratés) ; crouch dash affiché -> annulé dès qu'il peut, à
   n'importe quelle frame (avant : seulement aux frames 1-2, d'où les crouch dashs perdus) ;
7. un crouch dash « nu » en neutral est annulé (backdash ou accroupi) au lieu de glisser
   16 unités vers lui ; le dernier crouch dash d'une approche s'arrête sur la cible.

Plus d'arrêt debout en match, plus d'essais d'annulations au hasard pendant son respawn.

**Journal** : chaque CDC raté dit pourquoi (« le jeu n'a jamais lu le neutre », « demi-tour »,
« un autre statut est sorti »...) avec le stick lu par le jeu ; le bilan : `CDC en boucle
fermée : dash 41/41, backdash 12/12, accroupi 30/30, relance 25/25 (rapide …)`.

**Tests** : 188, dont un faux jeu au frame près (crouch dash parti 0 à 2 frames en retard,
premier neutre perdu, délai des inputs de 3 frames) : les 3 annulations sortent à chaque fois,
la direction ne part jamais avant le neutre. Ça ne prouve pas que le vrai jeu se comporte
exactement comme ce faux jeu : la v52 n'a pas tourné en match.

## v51 : où il est, où est l'adversaire, où est le sol

Demande : « il fait toujours n'importe quoi, j'ai l'impression que c'est la reconnaissance de
où il est, de où l'adversaire est et du terrain […] est-ce que les logs disent vraiment ce qui
s'est passé en game ? »

**Réponse à la question** : non, pas jusque-là. Le journal disait ce que le bot *croyait* et
*décidait*, pas où étaient vraiment les deux combattants à chaque frame ; seuls tes
enregistrements du labo étaient frame par frame. La v51 ajoute une boîte noire (voir « Ce que
disent les journaux maintenant ») et fait écrire au bot, pour chaque coup, où il se voyait et
où il était vraiment.

**Ton impression était juste.** Partie v50 relue (session 36, contre Lucas sur Hollow Bastion) :
3 kills pour 1 mort, mais **15 coups prévus sur 66 ont touché, 33 dans le vide, 13 annulés**.
Presque tous les ratés viennent d'une erreur sur sa propre position, sur son propre état, ou
sur le sol. J'ai recalé le modèle sur tes enregistrements du labo (session 33, frame par frame).

**Rien de la v51 n'a tourné en jeu** : je ne peux pas compiler pour la Switch, seulement faire
passer les tests sur PC (185, dont ceux qui rejouent les mesures du labo). Ce qui suit est ce
que le code fait, pas un résultat constaté en match.

### 1. Le sol

- **Plateformes vues trop haut.** Hollow Bastion : plateforme lue à 26.1 dans les lignes de
  collision, les combattants s'y tiennent à 25.2. Kazuya debout dessus était « en l'air » pour
  le planificateur, qui le faisait tomber à travers dès qu'il marchait (journal : grab « en
  marchant, contact dans 36 f », fair « dash puis saut » sur un adversaire 25 unités plus bas).
  Maintenant : tolérance élargie, écart appris par stage, et surtout **un combattant que le jeu
  dit au sol est toujours sur un sol** (la plateforme connue prend sa hauteur réelle, ou une
  plateforme provisoire est posée sous lui).
- **Lecture de stage fausse acceptée.** Kalos lu « sol de -188 à -62 » avec 6 plateformes (des
  collisions de ses transformations, inactives) : le bot se croyait hors de la scène au centre.
  Une lecture dont le sol ne passe pas par le centre, ou qui s'écarte de plus de 8 unités des
  rebords connus, est refusée (le journal le dit) ; les rebords connus restent, les plateformes
  s'apprennent en voyant les combattants dessus.
- Une lecture ratée était refaite **à chaque frame** (~800 rayons) : toutes les 30 frames.

### 2. Où est Kazuya

| Ce que le bot croyait | Ce que le jeu fait (labo) | Effet en jeu |
|---|---|---|
| Marche à 0.66 par frame dès la 1re frame | 0.05, 0.11, 0.17 … 0.35 au bout de 11 frames (stick à moitié) | tous les coups « en marchant » arrivaient trop court |
| Saut complet = parabole | hauteur par frame 3, 6, 8, 10, 11, 12, 13, 14, 15, 16, 17, 17, 17, 18 | en plein saut, le plan recalculé prévoyait un sommet à 40 : nair pressé 20 unités trop bas (EWGF > nair raté 4 fois sur 4) |
| Short hop : sommet à 11.2 | 12.1 (2, 3, 4, 6, 7, 8, 9, 9, 10, 11, 11, 12 …) | aerials en short hop visées 1 unité trop bas |
| Dérive en l'air : +0.05 par frame | +0.04 (262 frames sur 262) | jusqu'à 2 unités trop loin |
| Stick tenu pendant le jumpsquat sans effet | il fixe l'élan du saut : 0.89 par frame tout de suite | il sautait 2 fois plus loin que prévu ; le stick reste maintenant au neutre jusqu'au décollage |
| Une aerial ne change pas sa hauteur | lancée pendant l'animation du saut, sa position monte d'un coup (+4 à la 15e frame, 2 fois sur 2) | aerials après un saut visées ~4 unités trop bas ; mesuré en jeu à chaque aerial et corrigé par tranche de frames |
| Il continue de marcher pendant une commande | la marche s'arrête quand le stick part faire le bas-avant | 2 unités de marche fantôme par EWGF « en marchant » |
| Accroupi, il marche tout de suite | il se relève d'abord (jusqu'à 6 frames) | idem |

Tout vient de tes enregistrements du labo (session 33), rejoués dans les tests. Le sursaut de
l'aerial n'y est net qu'à la 15e frame en l'air : les autres tranches partent de valeurs
prudentes, que le bot remplace dès 2 aerials mesurées en jeu (journal : « aerial lancée à la
frame N en l'air du saut : la position de Kazuya monte de … »).

### 3. Dans quel état il est quand l'input part

Le même input donne un autre coup si Kazuya n'est pas dans l'état prévu. Journal v50 : btilt
« en marche » parti accroupi puis en backdash → left splits kick (2 fois) ; dash attack sans
dash → fsmash (2 sur 3) ; « dash puis saut » depuis le bouclier → saut sur place ; EWGF « en
marche » pendant un jumpsquat ; dragon uppercut « en crouch dash » prévu après la fin du crouch
dash → tombstone.

- **Contrôle d'état** : à la frame où l'input qui engage part, le bot lit l'état réel. Pas le
  bon : aucun bouton, plan abandonné, nouvelle décision à la frame suivante (journal : « plan
  annulé avant son input : … demande Kazuya debout, il est : … »).
- Ce contrôle et le planificateur doivent dire la même chose : un test passe en revue 20 états
  × tous les coups et refuse toute contradiction. Il en a trouvé (spéciaux et grab en dash
  refusés à la frame même de la décision : le bot serait resté sans rien faire pendant un
  dash) ; corrigées. Garde-fou en plus : au 3e plan de suite annulé en moins d'une demi-seconde,
  le plan passe quand même, et le journal le dit.
- Un coup « en crouch dash » doit partir pendant le crouch dash, sinon il n'est pas proposé.
- En bouclier, plus de « dash puis saut » ; la marche et le dash ne partent qu'après le shield drop.
- Pendant le freinage d'une course, plus de dash attack ni de dash grab (d'après ce que je
  sais du jeu, A y donne un jab ou un tilt : pas mesuré dans tes enregistrements).

### 4. Les inputs qui sortaient un autre coup

- **Usmash** : sur tous les journaux, 56 usmash prévus, 0 qui touche, que des fsmash. Le smash
  partait avec le stick à moitié : le jeu lisait un fsmash. Maintenant stick à fond dans le sens
  du smash, et un smash du mauvais sens compte comme raté (avant : « smash au sol 29/40 »
  comptait n'importe quel smash).
- **Dash attack** : stick tapé à fond puis A dans la fenêtre du smash = fsmash. Maintenant 2
  frames à fond, puis stick à moitié, puis A.
- **EWGF** : la variante « à la frame où le jeu montre le crouch dash » (v50) marchait en jeu
  mais était abandonnée après une réussite (erreur de score) : gardée tant qu'elle n'a pas raté.

### 5. Où est l'adversaire

- **Il s'est baissé** : l'EWGF (qui tape à partir de 6 de haut) passait au-dessus de l'usmash de
  Lucas, 2 fois. Un coup haut qui sort, à portée, sur un adversaire au sol presque immobile, et
  qui ne touche pas : le bot retient cet état comme « bas » et n'y tente plus de coup haut.
- **Lectures** (« il reste là jusqu'au contact ») : après un plan recalé, l'hypothèse tombait à
  17, 16… frames pendant que le contact restait à 17 : annulé à la frame suivante alors qu'il
  n'avait pas bougé. L'hypothèse vaut maintenant jusqu'au contact ; s'il s'éloigne 3 fois de
  suite, le bot arrête de le suivre.

### 6. Avant le « GO » et sur l'écran des résultats

12 crouch dashes envoyés pendant le décompte (comptés comme 12 inputs ratés), un uair prévu sur
l'écran des résultats. Maintenant le bot attend le « GO », n'envoie rien sur l'écran des
résultats **et ne remplace plus ta manette** pendant ce temps. Si le jeu dit « pas en cours »
plus de 15 secondes, cette lecture est ignorée (le bot ne peut pas rester bloqué).

### Ce que disent les journaux maintenant

- **Chaque plan** : `plan -> nair … | lui 42% x12 y25 <statut> | moi 30% x-3 y0 <statut> |
  prévu au contact : moi x.. y.., lui x.. y..`.
- **Chaque coup dans le vide** : où était Kazuya, si le coup prévu est vraiment sorti, et
  `au contact, prévu : … ; réel : … -> écart Kazuya dx / dy, lui dx / dy`.
- **Bilan** : `positions au contact, prévu contre réel sur N coups sortis : Kazuya à côté de
  x / y en moyenne, plus de 4 unités n fois ; lui …`. C'est la mesure directe de ta question :
  si le bot se trompe sur sa position ou sur celle de l'adversaire, ce chiffre le dit.
- **Boîte noire** : `ultimate/kazuyabot/trace/t<session>_<n>.txt`, une ligne par frame où le
  bot pilote : position, vitesse, statut des deux, si le planificateur les voit sur un sol, le
  plan en cours, l'input envoyé ; les lignes du journal y sont recopiées à leur place (`# …`).
  Les 15 à 20 dernières minutes de la session et la session d'avant sont gardées (~8 Mo).

### Ce qui n'est PAS corrigé

- Le bouclier ne sort pas pendant un dash (13 « bouclier sans effet » dans les journaux) : le
  bot le demande encore ; seule la statistique est corrigée.
- Les spéciaux où l'adversaire plane sont prévus avec la gravité.
- EWGF au rebord > dragon uppercut : raté une fois de 38 unités, cause non trouvée (il faut la
  trace).
- Le sursaut de l'aerial avant la 9e frame du saut, et le saut complet sans aerial après la
  14e frame, ne sont pas mesurés.
- Le temps de recherche sur Switch (jusqu'à ~12 ms sur une décision) n'a pas bougé.
- Les appels au jeu ajoutés (« GO » passé, écran des résultats) existent dans les bindings de
  référence mais n'ont pas été compilés pour la Switch par moi.

## v50 : l'EWGF en boucle fermée, et un neutral qui va au bout de ses engagements

Demande : « frame perfect, qu'il ne loupe jamais ses inputs, un neutral très bon ». Je suis
reparti des journaux réels (sessions 26 et 27) pour voir où les inputs et le neutral ratent
vraiment, au lieu de deviner.

### 1. Neutral : la moitié des engagements étaient annulés une frame après leur départ

Journaux : « plan -> dash attack : j'engage… » puis, **à la frame suivante**, « plan annulé : il
a bougé : plus de contact », alors que l'adversaire n'avait pas bougé. 12 engagements sur 39
(session 27), 37 sur 76 (session 26). Cause : le coup était choisi en supposant l'adversaire
encore là 20 frames, mais lancé avec 10 ; la revérification de la frame suivante ne trouvait
donc plus de contact pour tout coup plus lent que ~10 frames (dash attack 17, uftilt 18,
ftilt 14, grab en dash 11). Chaque annulation coûtait en plus une pause avant le prochain
engagement : c'est pour ça qu'il mettait des centaines de frames à finir un adversaire immobile.

Corrigé : une seule valeur (`ENGAGE_STUCK`) aux deux endroits. Test : 44 engagements sur un
adversaire immobile à 8 distances, 0 annulé à la frame suivante (20 sur 45 avec l'ancien code,
le même défaut que dans tes journaux).

### 2. EWGF : le bouton part quand le jeu MONTRE le crouch dash

Avant, les inputs partaient à l'aveugle (bas-avant, bas, bas-avant, bas-avant + A). Les 5 EWGF
ratés de tes journaux (hors bufferisés) ont la même forme : le crouch dash n'était pas là où
l'input le supposait, et le A est tombé à côté :
- « sorti WGF », lancé alors qu'il n'était pas vraiment en marche (accroupi, autre état ; 2 fois) :
  le crouch dash est parti plus tôt que supposé, le A est arrivé après la fenêtre de l'electric
  -> c'est le cas que **la porte vise** (A avancé à la frame où le crouch dash apparaît) ;
- « sorti dbtilt » (1 fois) : pas de crouch dash du tout, le A a sorti un autre coup ->
  **la porte n'envoie plus de bouton** ;
- « sorti WGF », lancé pendant un crouch dash qui devait être annulé (2 fois) : l'annulation
  n'a pas pris, l'ancien crouch dash courait encore -> **pas corrigé** : la porte laisse sortir
  le WGF (il touche quand même), l'electric est impossible à cet instant.

Maintenant (`play::gate_623`), pour l'EWGF depuis debout, la marche ou accroupi :
- le crouch dash apparaît **plus tôt** que prévu : bas-avant + A tout de suite (EWGF au lieu de WGF) ;
- il apparaît à la frame prévue : rien ne change ;
- il n'est **pas encore là** : bas-avant tenu **sans bouton**, jusqu'à 2 frames, et le A part à la
  frame où il apparaît ;
- il n'apparaît jamais : **aucun bouton** (plus de coup parasite), plan abandonné, raté compté.

C'est exactement ton EWGF du labo (crouch dash lu, puis 3 + A à la frame suivante). Ça repose
sur le délai des inputs mesuré en jeu (1 frame dans tous tes journaux) : tant qu'il n'est pas
mesuré, ou s'il vaut 2 frames et plus, la porte reste coupée et l'input part comme avant.

L'input « A une frame après le bas-avant » (le seul qui laisse voir le crouch dash avant le
bouton) devient donc le premier choix depuis debout aussi ; il était déjà celui de la marche
(15 sur 17 en jeu, à l'aveugle). S'il rate deux fois (ses deux formes), le bot revient tout seul
à l'input prouvé à l'aveugle (20 sur 22). Coût : depuis debout, l'EWGF sort 1 frame plus tard
qu'avec « bas-avant + A en même temps ».

Pas de porte pour : l'EWGF depuis un crouch dash (déjà direct), l'EWGF bufferisé pendant un lag
(25 sur 25 hors jab), les autres commandes (dragon uppercut 16 sur 16, crouch dash 147 sur 151).

Le rapport de fin de minute compte : « EWGF bouton sur crouch dash vu : à la frame prévue N,
avancé N, retardé N, abandonné sans bouton N ».

### Ce qui n'est PAS garanti

- Rien de la v44 à la v50 n'a tourné en jeu avec des journaux que j'ai pu lire (la Switch n'était
  pas branchée). Le faux jeu des tests reproduit les ratés des journaux, pas le vrai jeu.
- « Ne rate jamais » n'existe pas : la porte supprime les ratés dus au crouch dash décalé ou
  absent (tous ceux vus dans les journaux), pas un coup reçu pendant l'input ni une commande
  que le jeu lit autrement.
- Le crouch jab après un crouch dash cancel (l'infini) reste l'input le moins sûr : jamais
  réussi en jeu par le bot.

## v49 : les 0TD et l'infini au crouch jab

Toujours rien de joué en jeu pour cette version (Switch pas branchée) : les routes viennent de
dragdown et de kazuyamishima, et le modèle a été recalé sur trois choses mesurables : les hitstun
lus dans tes journaux, ton labo de la session 25, et les fenêtres de % de kazuyamishima perso par
perso. En cherchant pourquoi le bot ne sortait jamais un vrai 0TD, quatre erreurs de fond :

**1. Le nair des combos n'existait pas pour le bot.**

- Une soustraction débordait : tout nair qui touchait à sa PREMIÈRE frame active était compté
  comme un nair tardif (6 %, petit coup à 65°), jamais comme le coup propre ni comme le spike.
  (Même erreur sur le Devil Wings : compté à 10 % au lieu de 18 % à sa première frame.)
- La recherche ne gardait que le premier contact de chaque saut : le nair en montée, par-dessous,
  qui l'envoie en l'air loin de Kazuya : jamais de suite. Dans ton journal de la session 27,
  les nairs de combo sont de ce type (saut sous lui, lui à +25 / +40), et pas un seul Demon God
  Fist n'a été tenté.
- Le nair des ToD est le SPIKE (le poing, frames 8-9, sur un adversaire en l'air) donné quand
  Kazuya est à sa hauteur et retombe avec lui (« dash, full hop, nair, fastfall ») : il le plaque
  au sol devant Kazuya, coincé en hitstun, et le DGF (il s'effondre) ou l'EWGF (paralysie
  complète) le reprend AU SOL. C'est maintenant une branche de la recherche, avec le nair tardif.
- Le Demon God Fist est bufferisé pendant le lag d'atterrissage (bouton 2 frames après la
  première frame libre au lieu de 7).

**2. Le knockback était trop fort.** Le x1.2 du 1 contre 1 comptait dans le terme « dégâts du
coup » de la formule ; il ne compte que dans le % infligé. Vérifié trois fois : hitstun lu en jeu
(left splits kick à 93 % : 65 frames dans le jeu, 65 maintenant, 69 avant ; btilt à 78 % : 53 / 53 /
57) ; fiche de kazuyamishima (voir plus bas) ; kills simulés trop tôt. Conséquence : les kills
arrivent ~10 % plus tard qu'avant dans les calculs du bot (usmash sans DI sur Mario : 117 % ;
SmashWiki dit « vers 110 % »).

**3. Contre la fiche de kazuyamishima (EWGF > nair > suite, 15 persos)** : le % (avant l'EWGF)
jusqu'où le nair laisse une suite est celui où le spike met en tumble (tech possible). Le modèle
tombe à 3-5 % de la fiche sur les 15 persos (Mario : 46 % contre 48-50 ; Donkey Kong 58 / 62 ;
Pichu 32 / 36 ; Bowser 62 / 65...), et trouve EWGF > nair > DGF sur les 15. Avant : sur aucun.

**4. L'infini au crouch jab.**

- De nouveau actif, mais il ne compte qu'autant qu'il MARCHE EN JEU : tant que le banc d'essai ne
  l'a pas sorti, le bot garde ses routes classiques ; après 3 vrais combos de suite au banc, il
  devient la route principale jusqu'au % où EWGF > usmash tue ; s'il rate en match, il redescend.
- Pourquoi il a toujours raté (session 22, le seul essai réel) : après le crouch dash cancel, le
  jeu a sorti un DOWN SMASH à la place du crouch jab (le stick repasse par le neutre pour
  annuler, et « bas d'un coup + A » est lu comme un smash). Le bot essaie maintenant un bas moins
  profond (comme une manette « box », la seule où dragdown juge l'infini réaliste), et s'adapte à
  ce qui sort (down smash : plus doux ; down tilt : plus franc, une frame accroupi de plus).
- Mission « infini crouch jab > CDC > crouch jab » de retour au banc d'essai.
- Au rebord il en sort (il ne le pousse plus dehors sans rien derrière).
- Ton labo le confirme pour la partie simple : crouch jab > crouch jab > crouch jab en répétant
  (23 frames entre deux coups, 34 de hitstun) : ça, c'est sûr.

**Ce que ça donne dans la simulation** (test `v49_zero_to_death_lines_in_the_simulation`) :

- avec l'infini prouvé : EWGF à 0 % > crouch jab > crouch jabs (répétition et CDC) jusqu'à ~93 % >
  EWGF > usmash : Mario tué à 111 % sur une seule touche ;
- sans l'infini : EWGF à 20 % > nair (spike) > utilt > EWGF > bair : 97 %, pas encore le kill :
  la prochaine touche tue. (Le ToD de dragdown, CJab > CJab > EWGF > NAir > EWGF > NAir > DGF >
  EWGF > USmash, finit par un usmash vers 106 % : il ne tue que si l'adversaire DI mal.)

**À faire en premier** : le banc d'essai en labo (il doit trouver l'infini et réapprendre les
enchaînements), puis un match, et le journal. Sans le banc, le bot ne tentera l'infini qu'à
l'approche du % du kill.

**Pas vérifié en jeu** : tout. Le plus incertain : (1) le crouch jab après le crouch dash cancel
(le bas doux est une hypothèse, le banc tranchera) ; (2) le DGF après le spike (le modèle le
trouve 10 à 13 % plus tard que la fiche : il lui manque ~4 frames quelque part) ; (3) les % de kill
(7 % plus tard que SmashWiki pour l'usmash : le bot est prudent).

Sources : [dragdown, Kazuya, Combos](https://dragdown.wiki/wiki/SSBU/Kazuya/Combos),
[dragdown, Kazuya](https://dragdown.wiki/wiki/SSBU/Kazuya),
[SmashWiki, Kazuya, nair](https://www.ssbwiki.com/Kazuya_(SSBU)/Neutral_aerial),
[SmashWiki, Kazuya](https://www.ssbwiki.com/Kazuya_(SSBU)), kazuyamishima.com (fiches déjà dans `matchups/`).

## v48 : tout repris sur les enregistrements du jeu (vol après un coup, inputs, wavedash)

Rien de nouveau n'a pu être joué pour cette version (la Switch n'était pas branchée) : tout a été
repris sur ce qui a déjà été enregistré EN JEU : le labo de la session 25 (tes inputs et le vol de
Terry, frame par frame) et les journaux des sessions 22 à 27 (37 éjections tracées, comptes
d'inputs). Trois vraies erreurs trouvées et corrigées.

**1. Le vol de l'adversaire après un coup était faux (c'est ça, « les combos c'est toujours pas ça »).**

- Sur le vol d'EWGF relevé frame par frame au labo, le bot voyait Terry monter à +31 ; il monte à
  +37. Sur 12 éjections enregistrées (EWGF, lancers, fsmash, Heaven's Door, nair, sur Pit sombre,
  Terry et Robin), l'ancien calcul s'écartait de **12.9 unités** en moyenne (jusqu'à 23) ; le
  nouveau de **1.4** (test `recorded_launches_match`). D'où les nairs / bairs / uairs dans le vide
  10 à 20 unités à côté après un EWGF ou un lancer.
- Ce qui était faux : (a) pendant l'accélération du jeu (« balloon knockback »), l'éjection
  s'éteint et la chute grandit 1.28 fois plus vite que le déplacement n'avance ; (b) un lancement
  vertical (70°-110°) utilise une gravité selon le poids (SmashWiki) ; (c) la force de
  l'accélération était calculée sur le mauvais hitstun.
- **Accélération comptée deux fois** : la vitesse lue dans le jeu est déjà accélérée, et le bot
  la multipliait encore. À la libération d'un EWGF il voyait l'adversaire partir à +50, +84,
  +113 au lieu de +20, +26, +30 : « plan annulé : il a dérivé », et le combo n'était recalculé
  que ~13 frames plus tard. Maintenant, depuis n'importe quelle frame du vol lu en jeu, la suite
  prévue colle à 1.4 unité près (test `the_flight_read_in_game_is_followed_frame_by_frame`).
- **Le compteur de hitstun était mal lu** : le jeu le montre déjà entamé, et il descend plus
  vite pendant l'accélération. Après un EWGF il affiche 56 mais l'adversaire est libre 42 frames
  après son départ. Le bot croyait donc (1) que tous les coups étaient « surestimés » de 6 à 8 %
  et réduisait leur knockback d'autant (l'EWGF partait 6 % trop lentement dans ses calculs),
  (2) que l'adversaire restait bloqué jusqu'à 14 frames de trop. Corrigé des deux côtés.
- **Adversaire qui tombe ou qui saute** (sans avoir été touché) : sa chute était prise pour une
  éjection, prévu jusqu'à 10 unités trop bas ; maintenant chute libre exacte.
- **Kills** : calculés sur le vol réel. Avant ils arrivaient 3 à 7 % trop tôt dans la simulation
  (le bot tentait des kills qui ne tuaient pas).
- Conséquences : calibrations de hitstun, enchaînements « abandonnés » et décalage de paralysie
  appris avant la v48 venaient de ce vol faux : ils repartent de zéro (le banc les réapprend).
  Avec le vol réel, l'electric loop (EWGF > crouch jab) passe à bas %, et le nair à la retombée
  prend le relais dès que le crouch jab n'atteint plus.

**2. Les inputs : retour à ceux qui sortent en jeu.**

- La v46 avait remplacé le bas-avant du bot (pleine diagonale) par le tien (53, -114), jamais
  joué en jeu par le bot, et remis les comptes à zéro. Or ton journal de la session 27 montre
  que la pleine diagonale SORT : EWGF 20/22, crouch dash 147/151, dragon uppercut 16/16. La v48
  revient à cette diagonale et reprend tes comptes vérifiés en jeu (`kazuya_inputs_v36.toml`,
  toujours sur ta carte). Ton bas-avant reste, en dernière variante de chaque commande.
- Ta macro d'EWGF en marche (7 frames) ne passe plus devant les variantes rapides (3 frames) :
  une macro n'est essayée en premier que si elle est aussi rapide (à 2 frames près).

**3. Wavedash en boucle, avec tes inputs.**

- Ton cycle du labo (12 à 14 frames, ~19 unités, presque la vitesse du dash, haut du corps
  intangible à chaque départ) : crouch dash, neutre puis avant (dash), crouch dash relancé depuis
  le dash, et ainsi de suite tant qu'il reste de la distance.
- La relance depuis le dash ne part plus en aveugle : elle est envoyée quand le dash est là,
  de deux façons apprises en jeu : la tienne (stick laissé vers l'avant, C-stick bas 3 frames,
  avant : 9 fois sur 9 dans tes mains au labo) puis « bas, bas-avant ». Chaque relance est
  vérifiée (« wavedash : crouch dash relancé depuis le dash … : parti / RATÉ ») ; un raté et il
  passe à l'autre ; si aucune ne marche, il revient aux crouch dashs complets rechaînés.

**À faire en premier** : une session de labo avec le banc d'essai (il réapprend les
calibrations et les enchaînements avec le vol corrigé), puis un match, et le journal.

**Pas vérifié en jeu** (seulement contre les enregistrements) : tout ce qui précède. Le vol est
calé sur 3 persos de poids et de chute proches (Pit sombre, Terry, Robin) : sur un perso très
léger ou très lourd, le journal (« trace éjection ») dira s'il colle. La relance du wavedash au
C-stick rejoue ce que le jeu a lu sur ta manette, mais c'est le bot qui la place : à confirmer.

## v47 : les MACROS (tes inputs exacts, rejoués par le bot)

- **Enregistrement** : labo allumé (bouclier + croix droite), bot coupé (bouclier + croix bas),
  tu joues Kazuya. Chaque EWGF, WGF, spinning demon ou crouch dash que tu sors depuis debout, en
  marche ou accroupi devient la macro de ce coup depuis cet état : tes inputs exacts (boutons tels
  que le jeu les lit, stick, C-stick), frame par frame, jusqu'à la frame qui lance le coup. C'est
  la dernière réussie qui compte : fais-les propres et rapides. Le journal du labo l'écrit
  (« TA MACRO EWGF (en marche) enregistrée : 6 2 2 2 2 3 3A »). Sauvegarde :
  `learned/kazuya_macros.toml`.
- **Rejeu** : le bot rejoue ta macro telle quelle (retournée s'il regarde à gauche), en premier
  devant ses propres variantes ; chaque essai est vérifié en jeu (« TA MACRO … : sortie / RATÉE ») ;
  si elle rate plus souvent qu'une autre variante, il reprend la meilleure.
- **Déjà dedans** : ton EWGF depuis la marche du labo de la session 25 (6, 2 x4, 3, 3 + A).
- Tout passe par la manette : marche en ligne comme hors ligne.
- Limite : une macro n'est sûre que depuis l'état où tu l'as faite (une macro « debout »
  lancée accroupi ne donne pas forcément le même coup) ; c'est pour ça qu'il y en a une par état.

## v46 : tout passe par la manette (compatible en ligne), avec tes propres inputs

- **Plus de demande de statut directe** (le rattrapage de la v45 est coupé) : en ligne, les deux
  consoles ne s'échangent que les inputs de manette ; un statut changé sur une seule console
  désynchronise la partie. Le bot ne fait plus que ce qu'un joueur peut faire avec sa manette.
- **Ton bas-avant** : lu au labo sur tes EWGF et tes crouch dashs réussis, (53, -114), surtout
  vers le bas. L'ancien (90, -90) était parfois lu comme un dash (« crouch dash RATÉ : sorti
  dash, le jeu a lu rien »), et depuis la marche il ne mettait pas toujours Kazuya accroupi.
  Les variantes d'input repartent de zéro avec ce stick (nouveau fichier kazuya_inputs_v46).
- **Plus d'EWGF bufferisé pendant un jab** : le A y lance le jab suivant ou le 10-hit combo
  (6 ratés « sorti jab / flash punch » dans tes journaux).

## v45 : les inputs ratés sont rattrapés, comme le fait le Training Modpack pour le CPU

Le Training Modpack (open source) fait agir le CPU sans « taper » d'inputs : il donne au jeu la
commande, ou lui demande directement le statut du coup (`StatusModule::change_status_request_from_script`),
seulement quand le jeu permet ce coup à ce moment-là. Le bot fait pareil, en filet de sécurité :

- il garde ses vrais inputs (ils marchent 90 à 97 % du temps et donnent le bon timing) ;
- si le coup prévu (EWGF, WGF, dragon uppercut, spinning demon, crouch dash) n'est pas sorti une
  frame après le moment prévu, il le demande directement au jeu, seulement depuis un état où le
  vrai input l'aurait sorti (debout, marche, accroupi, dash, crouch dash, atterrissage libre ;
  jamais touché, en l'air ou en bouclier). L'EWGF passe par le crouch dash, comme dans le jeu ;
  un WGF sorti à la place d'un EWGF est corrigé tout de suite ;
- une annulation de crouch dash qui n'a pas pris (« il glisse ») est demandée de la même façon ;
- coût : 1 à 2 frames de retard sur ces rares ratés, au lieu d'un mauvais coup ;
- le labo garde les VRAIS inputs pendant ses essais d'inputs (EWGF, CDC, dthrow > EWGF) : un
  input raté y reste compté raté ; le journal compte les rattrapages (« inputs rattrapés »).

Hors ligne seulement : en ligne, un changement de statut que l'autre console ne fait pas
désynchronise la partie, et un mod en ligne peut mener à un ban.

## v44 : CDC enchaînés, electric loop, combos qui attendent la vraie DI (journal session_27)

- **CDC enchaînés sans pause.** Le crouch dash rend le haut du corps intangible frames 1-12 et
  tout le corps frames 2-4 (dragdown, ultimateframedata). En v43 il n'y en avait qu'un peu moins
  d'un par seconde. Maintenant la boucle de base est : crouch dash, annulé accroupi, crouch dash
  tout de suite (depuis l'accroupi il repart aussitôt) ; collé à lui, crouch dash puis backdash ;
  de loin, crouch dash puis dash (wavedash). Plus d'attente entre deux CDC, et le rechaînage des
  crouch dashs entiers retente une frame plus tôt tous les 6 réussis (il restait bloqué à la
  frame 19 depuis un vieux refus).
- **Electric loop à bas %** (dragdown : EWGF > CJ > CJ > EWGF, si l'EWGF touche un adversaire
  au sol) : le crouch jab le prend quand il retombe, encore en hitstun, juste au-dessus du sol.
  Avant, le crouch jab après l'EWGF n'était permis que sur un adversaire déjà posé : jamais.
  À bas % il passe avant le nair ; le nair (ToD) reprend ensuite.
- **L'infini au crouch jab est en pause** : son bonus faisait passer le crouch jab avant tout
  jusqu'à 80 %.
- **Suites de l'EWGF** : pendant la paralysie, sa DI n'est pas encore connue (un CPU ne tient pas
  de stick). Le journal v43 montrait des dsmash / bair / nair prévus « DI +0.0 » puis annulés « il
  a dérivé » presque à chaque fois. Maintenant la suite n'est choisie pendant la paralysie que si
  elle touche contre toutes ses DI (ou s'il tient son stick) ; sinon elle est choisie à sa
  libération, sur sa vraie trajectoire.
- **Routes** : nair > nair seulement hors de la scène (sur la scène, le nair au double saut
  arrivait après son hitstun : airdodge à chaque fois) ; bair / dsmash après l'EWGF au rebord
  seulement pour tuer (ou à haut %).
- **Banc** : nouvel exercice **EWGF > crouch jab** (electric loop) avant l'EWGF > nair ; au-dessus
  de 30 % le bot remet le CPU à 0 % (il le tue) avant de reprendre.

## v43 : lancers selon l'endroit, vrai labo, CDC partout (journal session_25)

- **Lancers** : plus de bthrow systématique. Chaque lancer est jugé sur l'endroit où il envoie
  l'adversaire (contre sa meilleure DI) : hors de la scène = gros bonus (il doit revenir), sinon
  plus près du bord que Kazuya. Face au bord proche : **fthrow** ; dos au bord : **bthrow** ; à
  bas % sur un perso où ça combo : **dthrow > EWGF** ; un lancer qui tue passe toujours avant.
  Le journal montre la valeur de position de chaque lancer (« position : fthrow +17 … »).
- **Le banc labe pour de vrai** : plus de coups au hasard. Les missions : EWGF debout, ton CDC,
  dthrow > EWGF à la frame près, **EWGF > nair** (nouveau), les portées réelles, puis 90 s de
  combos sur le CPU. L'EWGF > nair passe par le même planificateur que les matchs (dash ou pas,
  saut complet, nair, fastfall après le contact quand Kazuya redescend) ; à chaque raté il regarde où était
  l'adversaire au moment prévu (trop haut / trop bas, en montée ou en descente) et corrige d'une
  frame le moment où il repart de la paralysie, jusqu'à 3 vrais combos de suite. Au-dessus de
  ~50 % (plus de nair possible), il tue d'abord le CPU en jeu normal pour le remettre à 0 %.
- **Au sol, il ne bouge plus qu'au crouch dash** (le haut du corps est intangible pendant tout le
  glissement) : approche en wavedash dès 14 unités (crouch dash, annulé en dash, crouch dash…),
  crouch dashs rechaînés, petits pas en CDC ; recul en crouch dash annulé en backdash quand
  l'annulation est prouvée. Plus de course ni de marche (sauf tout près d'un bord). En neutral,
  les CDC dominent ; la marche, l'accroupi sur place et le dash dance deviennent rares.
- **EWGF > bair au bord à haut %** : demi-tour sur place (retardé si besoin) puis saut complet,
  ou RAR (dash, demi-tour, saut). Bug corrigé : la simulation envoyait le bair DEVANT Kazuya (il
  éjecte vers l'arrière) : des « kills » au bair qui renvoyaient en fait l'adversaire vers la scène.
- **EWGF > fsmash** seulement sur une DI vers l'extérieur. La DI est lue directement dans le jeu
  (le stick qu'il tient pendant la paralysie : ce que montre la petite ligne) et la suite est
  choisie pour toucher contre cette DI et ses voisines.
- **Distances** : l'élan au sol est compté (fin de backdash, de marche : traction 0.115). Avant,
  un grab « en marchant » était prévu pendant un backdash qui le faisait encore reculer (raté de
  16 unités). Et le grab « en dash » sans vrai dash (v42) reste corrigé.

## v42 : ton CDC, et la fin des faux combos en boucle (journal session_25)

- **Faux combos après l'EWGF, en boucle** (dthrow > EWGF > dragon uppercut dans le vide, EWGF >
  fsmash dans le vide à 15 %) : pendant la paralysie de l'EWGF, le jeu montre 0 frame de
  hitstun ; le bot croyait le combo fini, oubliait l'EWGF et choisissait la suite comme un
  premier coup (sans les routes des joueurs), et n'apprenait jamais qu'elle ratait. Corrigé :
  l'EWGF reste dans le combo, les routes s'appliquent (EWGF > nair à bas %), et chaque suite
  ratée en vrai est comptée.
- **Le CDC = le tien** : crouch dash, neutre, avant -> dash, puis nouveau crouch dash. Ta façon
  (neutre 4 frames puis avant, à la frame 7 du crouch dash, lue au labo) est une méthode du bot
  et le banc l'essaie en premier ; en match ce CDC passe devant les autres déplacements.
- **Le banc en boucle** : le 1er tour teste tout ; ensuite chaque tour ne refait que ce qui n'est
  pas encore réussi, puis **90 s de vrai jeu sur le CPU** (entraînement aux combos : les suites
  qui marchent en vrai sont apprises, les fausses abandonnées). Tous les 4 tours, l'EWGF et le
  CDC sont revérifiés.

## v41 : le banc tourne EN BOUCLE, sur tous les coups

- Un seul CDC (l'accroupi), plus d'infini pour l'instant.
- Après l'EWGF, le CDC, le dthrow > EWGF et les portées : **chaque coup de Kazuya**, debout et
  accroupi (WGF, dragon uppercut, spinning demon, crouch jab, DGF, tombstone, crouch spin kick,
  tous les tilts diagonaux, btilt, utilt, ftilt, dtilt, LSK), jusqu'à 4 bons d'affilée ; il
  change de variante d'input tout seul tant que ça rate.
- Quand le tour est fini, il **recommence** (sans fin) : tu peux le laisser tourner toute la
  soirée, chaque tour revérifie tout et sauvegarde. Kazuya passe au vert à la fin du 1er tour.

## v40 : le banc d'essai cherche JUSQU'À CE QUE ÇA MARCHE

Labo allumé (bouclier + croix droite) et bot aux commandes, en training contre un CPU immobile :
le bot ne fait plus une liste de tests fixe, il **cherche, essai après essai, jusqu'à trouver**,
puis passe à la mission suivante :

1. **EWGF debout** : jusqu'à 5 d'affilée (il change de variante d'input tout seul s'il rate) ;
2. **crouch dash cancel** accroupi, en dash (wavedash), en backdash, debout : toutes les
   méthodes (neutre 1/2/3 frames puis la direction) à chaque frame, jusqu'à 4 d'affilée ;
3. **dthrow > EWGF à la frame près** : la frame du A est cherchée jusqu'à ce que l'EWGF sorte
   sur la première frame libre après le lancer (et il note si ça touche en vrai combo) ;
4. **l'infini** crouch jab > crouch dash > CDC > crouch jab : frame du crouch dash dans le
   crouch jab, puis frames accroupi avant le crouch jab suivant, jusqu'à un vrai combo 3 fois ;
5. **les portées réelles** de l'EWGF, du crouch jab et du grab sur ce CPU (distance où ça touche,
   distance où ça rate) : la simulation est corrigée dans les unités du jeu.

Chaque essai passe par **le même code que les matchs** (variantes d'input, annulations, inputs du
planificateur, FAF des lancers), et tout ce qui est trouvé est **sauvegardé tout de suite** dans
les tables des matchs : ce qui marche au banc est exactement ce que le bot joue ensuite. À la fin,
Kazuya devient vert et une fenêtre donne le bilan (contre un CPU).

**Ce que tu fais toi passe en premier** : labo allumé et toi aux commandes, tes CDC réussis et
ton dthrow > EWGF qui touche sont reconnus (« TON CDC … », « TON dthrow > EWGF A TOUCHÉ … » dans
le journal) ; quand le bot prend la main ensuite, il essaie d'abord exactement ton timing.

## v39 : le LABO (bouclier + croix droite), et ce qui change

**But : ne plus deviner les inputs.** Le labo enregistre chaque frame de Kazuya sur la SD,
dans `sd:/ultimate/kazuyabot/labo/labo_<session>_<morceau>.txt` (morceaux de 70 Ko).

- **Toi aux commandes** (bot coupé) : ta vraie manette (stick brut, boutons), ce que le jeu en
  lit, le statut de Kazuya et la frame de son animation, les drapeaux du crouch dash (compte à
  rebours d'annulation, « neutre vu »), les commandes reconnues par le jeu (623A, 623STRICT...),
  l'adversaire (statut, hitstun, %). Lignes « ## » : chaque changement de statut avec les
  entrées qui l'ont produit, chaque coup qui touche, la première frame libre après un lancer.
  → Fais tes **CDC**, ton **dthrow > EWGF**, l'**infini au crouch jab**, des EWGF : la version
  suivante reprend exactement tes inputs.
- **Bot aux commandes** : au lieu de combattre, il fait sa **batterie de tests** (107 tests,
  ~3 minutes) contre le CPU : EWGF (7 séquences), crouch dash cancel (chaque direction après
  0/1/2 frames neutres, avec ou sans bas-avant tenu, et le bouclier), crouch jab répété à chaque
  frame de la fenêtre, crouch jab > crouch dash > CDC > crouch jab à plusieurs frames, grab >
  dthrow > EWGF avec le A à chaque frame autour de la fin du lancer. S'il se fait toucher ou
  sort de la scène, il se défend normalement puis reprend.
- En training seulement, CPU immobile, loin des bords. Kazuya devient **jaune** quand le labo
  s'allume. Re-bouclier + croix droite pour l'arrêter (le fichier est fermé).
- **Le mode auto passe sur croix gauche seule** (croix droite = labo).

Le reste :
- **Projectiles** : bouclier même quand le jeu ne montre pas la hitbox du projectile (v38 :
  les thunder jolts de Pikachu n'étaient presque jamais vus comme une menace), levé 4 frames
  avant au lieu de 2, et AVANT tout le reste (même au milieu d'un crouch dash ou d'une feinte) ;
  airdodge en l'air au-dessus de la scène. Chaque coup reçu d'un projectile est expliqué dans le
  journal (« touché par son PROJECTILE … décision : … »).
- **Plus de choix qui dépendent de sa DI** : un coup ne compte comme kill que s'il tue quelle
  que soit sa DI (fini « KILL s'il DI mal », les lancers et up B « probables »).
- **Enchaînements réels** : chaque suite de combo est jugée sur ce qui se passe vraiment (coup
  bien sorti qui touche, ou dans le vide / sur son bouclier), par adversaire. Un enchaînement que
  la simulation croit bon mais qui rate en vrai est abandonné (4 essais sous 30 %). Dans le
  journal : « enchaînement réel … ».
- **dthrow > EWGF** : quand kazuyamishima dit qu'il marche sur ce perso, le bot le fait à bas %
  (la simulation le ratait de quelques unités : il ne le tentait jamais) : EWGF bufferisé, A sur
  la première frame libre ; l'enchaînement réel tranche ensuite.
- **CDC constants** : en match, seulement les annulations PROUVÉES (60 % de réussite au moins),
  toujours la même méthode, plus d'exploration (v38 : « neutre puis haut », jamais marché, tenté
  sans arrêt : il glissait).

## v38 : ce qui change (la simulation calée sur le jeu)

- **Simulation calée sur les mesures du jeu** :
  - l'accélération d'éjection d'Ultimate (lue dans le jeu : x2.83 au départ pour 48 frames de
    hitstun, x0.913 par frame) : la trajectoire simulée de l'EWGF colle à celle mesurée à 1 unité
    près (avant : l'adversaire montait à +34 au lieu de +21 et retombait bien trop tard) ;
  - le hitstun réel de chaque coup, appris en jeu (hitstun lu quand il repart / prévu), avec
    pour départ les mesures de tes journaux : le modèle surestimait de 3 à 21 frames (jab +9,
    nair +12 à +21, dragon uppercut +14), d'où les faux combos ; après correction, 13 mesures
    sur 14 à 2 frames près (test `calibration_vs_game_logs`) ;
  - après une aerial qui se pose, la suite part du sol (avant : impossible d'enchaîner un coup
    au sol après un nair dans la simulation) ; fastfall juste après l'aerial ;
  - un spike sur un adversaire au-dessus de la scène ne tue pas (il touche le sol).
- **Vrais combos** : EWGF > nair > EWGF > fsmash, EWGF > fsmash / usmash / up B en kill confirm,
  DGF > fsmash sur l'effondrement, suites des lancers selon les routes. Un kill confirm doit être
  un ender de ce coup (fini « EWGF > jab > jab > fsmash »).
- **Infini au crouch jab** : le crouch dash du CDC part dans la fenêtre de répétition du crouch
  jab (frame 16) au lieu de la fin du coup (frame 27, trop tard) ; la frame exacte où le jeu
  l'accepte est apprise (journal : « infini : le crouch dash ne part pas à la frame … »).
- **Neutral** : feintes au crouch dash (CDC, crouch dash puis backdash, dash dance) presque en
  continu, segments plus courts ; coups espacés (bout de portée) préférés ; dragon uppercut et
  crouch dash à travers ses coups (intangibilité).
- **Désavantage** : dérive variée (loin, par-dessus lui, zigzag, fastfall), jamais immobile.
- **Projectiles** : reflect seulement sur un projectile rapide, à trajectoire tendue et proche ;
  bouclier ou écart face à un projectile posé (grenade, mine).

## v37 : ce qui change (journal session_20, la première partie en v36)

- **Les vrais CDC** : le bot n'avait jamais la bonne technique. Celle des joueurs (guide box de
  Sid, SmashWiki) : pendant le crouch dash, le stick revient au NEUTRE, puis une direction qui
  n'est ni bas ni bas-avant : bas-arrière = accroupi en gardant de l'élan (le CDC du crouch
  jab), haut = arrêt net debout, avant = dash (les crouch dashs rapides), arrière = backdash.
  Le bot essayait « bas » (le jeu l'ignore : le crouch dash continue) et des directions tenues
  une seule frame. Nouvel apprentissage (méthodes et frames), entraîné une fois sur deux en
  priorité pendant ses respawns, beaucoup plus de CDC en neutral, wavedash (crouch dash >
  annulé en dash > crouch dash) une fois l'annulation en dash apprise. Chaque essai est tracé
  frame par frame dans le journal (« trace annulation #… »).
- **Combos des bons joueurs seulement** (dragdown, page Combos) : une suite qui ne tue pas doit
  être une route (starter > EWGF > nair > filler > EWGF > nair > filler > ender, electric loops,
  table du WGF, Mizushi, jab 1-2). Fini « EWGF > dragon uppercut » à bas % et « nair > uair ».
  Un kill confirm passe toujours. L'up B depuis le sol est de nouveau permis quand il tue (sa DI
  le gardait plus bas que le saut + up B prévu : le kill ratait).
- **Hors bouclier** : le bouclier reste tenu jusqu'à l'option (avant : shield drop de 11 frames,
  tout arrivait trop tard) ; grab au bouclier frame 11, up B frame ~13, usmash annulé dans le
  jumpsquat (~13).
- **Punitions** : plus jamais de fsmash (frame 25), le dsmash seulement sur une fin de lag sûre,
  jamais pendant son intangibilité (relevés du rebord : les smashs « KILL » dans le vide du
  ledge trap). Fins de lag : l'apprentissage ne marchait pas (rien appris en 6 versions) : il
  apprend maintenant le vrai IASA de chaque coup. Fin de lag pas sûre : 3 frames de marge et
  rien après la frame 16.
- **Approche** : plus d'aerial « une fois sur quatre ». Les aerials viennent de la valeur
  attendue (plus chère qu'un coup au sol) ; le bair seulement espacé sur un bouclier, et
  seulement si son option hors bouclier la plus rapide (fiche matchup) ne le punit pas.
- **Rebord** : plus d'up B au niveau du rebord (il dérive dedans et l'attrape) ; s'il l'attend
  au bord, Kazuya va au rebord au lieu de retomber devant lui, puis relevés en mixup.
- **Plateformes** : s'il campe sur une plateforme, Kazuya monte le chercher (Ferps tech).
- **Mash** : à vitesse humaine (~9 inputs par seconde, irrégulier) au lieu de 30.
- **Temps de décision borné** (4 ms) : le journal montrait des décisions de 24 à 49 ms, le jeu
  bloqué 1 à 3 frames et les inputs en retard.

## v36 : ce qui change (journaux session_17 et 18)

Ces journaux commencent par « chargement de la version v34 » : la v35 n'a jamais tourné sur
la Switch. `./bot.sh maj` vérifie maintenant chaque étape (compilation, bon fichier, copie,
taille sur la Switch) et rappelle de fermer complètement le jeu avant de le relancer.

- **Le bon Kazuya** (`brain/ident.rs`) : le bot joue le combattant que pilote SA manette (son
  stick suit celui de la manette, délai en ligne compris), jamais un Kazuya d'en face, jamais
  un CPU. Avant : le premier Kazuya humain vu devenait le bot (en ligne, souvent celui d'en
  face). Le journal dit « la manette X pilote le combattant Y ».
- **Plusieurs manettes** : J1 par défaut (le raccourci bouclier + croix bas sur une autre
  manette la choisit) ; le bot ne change plus de manette tout seul.
- **Crouch dash cancels** : le mouvement de stick du crouch dash (et son annulation) n'est
  plus coupé en route par un nouveau plan (les CDC ratés de la v34, l'infini au crouch jab
  jamais vu en match). L'apprentissage des annulations repart de zéro (frames 3 à 14 ;
  celui de la v34 était faussé par l'horloge décalée). Le bot s'entraîne aux CDC (debout et
  accroupi) pendant les respawns, puis en fait beaucoup plus en neutral.
- **Inputs des commandes** : nouvelles statistiques (`learned/kazuya_inputs_v36.toml`), celles
  de la v34 avaient été comptées avec l'horloge décalée.
- **Il saute** : un engagement sur quatre se fait en l'air (short hop, saut complet, IDJ +
  nair / fair / bair / uair) quand ça rapporte.
- **Il met le bouclier** : un déplacement en cours ne passe plus avant la défense ; bouclier
  calé sur l'arrivée réelle du coup (latence comprise), contre-attaque seulement si elle
  touche avant ; bouclier aussi contre un coup inconnu quand il attaque collé et tourné vers
  Kazuya.
- **Combos** : fini « electric > dragon uppercut » partout. Le « kill s'il DI mal » valait
  autant qu'un vrai kill à mi-% ; il ne vaut ça que près du % où le coup tue. Après l'EWGF :
  nair quand il retombe > uair, EWGF > EWGF, bair, uair, et le dragon uppercut quand il tue.
- **Reflects** : seulement sur un vrai projectile qui arrive sur Kazuya (suivi depuis 2 frames,
  assez rapide, dans sa direction) ; annulé si le projectile disparaît avant le réflecteur.
  Plus de LSK en engagement ni à l'entraînement (pris pour des reflects « sans raison »).
- **Punitions qui tuent** : les smashs (usmash frame 12, fsmash...) quand son lag les couvre ;
  un whiff à haut % se punit par un kill.
- **Heaven's Door en pierre-feuille-ciseaux à haut %** : inchangé.

## v35 : ce qui change (horloge du jeu, buffer, tech, fiches kazuyamishima)

- **Horloge calée sur le jeu** : la décision est prise dans le hook de la manette, juste avant
  que le jeu lise l'input du bot, une seule fois par frame et sur l'état final de la frame
  (avant : dans le callback du perso, appelé deux fois quand le statut change ; des frames
  décidées deux fois, d'autres sur un état périmé). Secours automatique si le hook ne passe
  plus. Le bilan de la minute donne la ligne « horloge » (décisions à la lecture de la
  manette, durée moyenne / max, secours, callbacks en double).
- **Frames exactes du planificateur** : la frame du bouton est la frame 1 du coup (première
  frame active = bouton + startup - 1, FAF = bouton + FAF - 1) ; le jumpsquat de Kazuya
  (7 frames) compté juste. Avant, tout était décalé d'une frame : contacts cherchés trop tard,
  suites en retard.
- **Buffer d'Ultimate** (9 frames, SmashWiki) : un coup prévu sur la première frame libre après
  un lag a son bouton pressé une frame avant, pendant le lag : il sort exactement à la frame
  prévue, même si la fin du lag est décalée d'une frame. Jamais pendant un coup qui a une suite
  sur A (jab, crouch jab, tsunami kick, twin pistons, uftilt), en bouclier (A = grab) ni en
  tenant l'adversaire (A = pummel). Sauts complets bufferisés pareil, l'aerial toujours après
  le jumpsquat (pressée pendant, le jeu fait un short hop).
- **Sortie de hitstun bufferisée** : l'option de sortie (airdodge, nair, double saut) part
  pendant les dernières frames du hitstun et sort sur la toute première frame libre (l'airdodge
  dès que l'annulation du hitstun le permet, compteur lu dans le jeu).
- **Autocancel des aerials** lus dans les scripts du jeu (nair et fair 1-2 / 25+, bair 1-4 /
  35+, uair 1 / 30+, dair 50+) : le lag d'atterrissage prévu est le bon.
- **EWGF > nair > EWGF** : le nair prend l'adversaire quand il RETOMBE (bonus dans la fenêtre de
  % de kazuyamishima.com), avec des sauts retardés pour le timer ; recalé en vol sur sa vraie
  trajectoire, et la suite est recherchée de nouveau toutes les 4 frames.
- **EWGF > saut > up B** : plus jamais l'up B depuis le sol sur un adversaire en l'air.
- **Paralysie de l'EWGF** : le jeu interdit une 2e paralysie pendant 60 frames (compteur lu dans
  le jeu) : le planificateur ne compte plus sur une paralysie impossible.
- **Punitions** : fin réelle du lag de tous ses coups (apprise et gardée sur la SD par perso,
  learned/endlag_<perso>.txt), marges serrées quand elle est sûre.
- **Tech contre les stage spikes** : la trajectoire d'éjection est prévue frame par frame
  (pendant le hitlag avec la DI choisie, puis sur la vitesse mesurée) et les rayons du jeu
  trouvent le premier contact avec un sol, un mur ou un plafond. Le bouclier est pressé UNE
  fois, pour arriver 5 frames avant le contact (fenêtre de 11 frames du jeu), jamais si une
  pression récente le bloquerait (anti-mash du jeu : 40 frames, compteurs lus dans le jeu), et
  relâché tout de suite (tenu, il donnait un airdodge en fin de hitstun). Mur hors scène :
  wall jump tech. Tech roll en mixup. Paramètres lus dans le jeu (passive_trigger_frame,
  no_rapid_frame_value, air_escape_passive_trigger_frame). Le journal note chaque contact
  réel contre le prévu.
- **Vraies fiches matchup** (89 persos, `matchups/*.toml`) : tout kazuyamishima.com (fuite la
  plus rapide en hitstun, airdodge, quelles suites marchent sur lui, EWGF > nair > DGF par %,
  EWGF sur son bouclier, dragon uppercut au rebord, rapid jab, notes traduites) et un plan de
  jeu (danger, neutral, punitions, combos, rebord). Le bot ne tente jamais une suite que le site
  marque comme ratée sur ce perso, juge l'EWGF sur SON bouclier, et fait le dragon uppercut sur
  lui pendu au rebord quand la fiche dit que ça touche et que son intangibilité est finie
  (statut lu dans le jeu). Le plan s'affiche dans le journal au début du match.
- **Adaptation** : déjà là (modèle de l'adversaire : ses options à chaque situation, avec une
  mémoire qui s'estompe) ; le bot mixe aussi les siennes.

## v34 : ce qui change (journal de la partie v33 : Pokémon Stadium 2 contre Olimar)

Le journal v33 : 93 coups prévus, 12 qui touchent, aucun combo de 3 coups, la Ferps tech
écrasée dès la frame suivante, pas un crouch jab en vrai match.

- **Paralysie de l'EWGF enfin vue** : le jeu ne la montre pas comme un gel (StopModule). Le bot
  mesurait « paralysie 1 f » et préparait ses suites comme si l'adversaire s'envolait aussitôt
  (v33 : 16 frames sans rien faire après l'EWGF, puis un dragon uppercut dans le vide). Elle se
  mesure maintenant sur son déplacement (~23 frames sur place, Kazuya libre à 26), l'ancienne
  mesure est effacée, et la suite se décide pendant la paralysie ou dès sa libération.
- **Éjections accélérées d'Ultimate** (« balloon knockback », au-delà de 32 frames de hitstun,
  SmashWiki) : le vrai déplacement est comparé à la vitesse du jeu à chaque frame, la
  trajectoire prévue en tient compte.
- **Combos revérifiés en vol** : une suite sur un adversaire éjecté est revérifiée à chaque frame
  tant que rien n'est engagé (recalée, ou annulée s'il a dérivé), et une suite prévue loin dans
  son vol vaut moins (v33 : uair prévu 32 frames après le dthrow, quatre fois dans le vide).
- **Crouch dash annulé en « flick »** (SmashWiki : « flicking the control stick up / forward /
  back ») : stick au neutre une frame, puis la direction. CDC accroupi (flick bas) -> crouch
  jab, aussi depuis debout ou en marchant. Chaque méthode reste jugée sur son vrai résultat.
- **Approches IDJ** : saut, double saut instantané, nair / fair / uair qui annule la montée. Les
  aerials font partie des engagements du neutral ; la vitesse horizontale du double saut annulé
  est mesurée en jeu.
- **Ferps tech** : plus écrasée par une « punition » la frame d'après, et seulement sur un
  adversaire à terre sur la plateforme (v33 : lancée sur un simple atterrissage).
- **Punitions** : marge plus grande quand la fin de son lag n'est connue que par la fin de son
  animation (v33 : punitions lentes dans le vide sur ses rolls et ses relevés).
- **Plus fluide** : dash dance, moins d'accroupi sur place de loin, une lecture annulée n'est plus
  relancée 4 frames de suite (pause de 8 frames), la file d'inputs ne jette plus une frame de
  commande (v33 : jusqu'à 151 frames perdues par minute, des 623 + A cassés).
- **Double saut** : délai mesuré au début de la vraie montée (l'ancienne mesure « 1 f » est
  effacée), DJC par défaut d'après le journal v33 (6 frames, +20).
- Fuite au juggle corrigée quand il est à gauche (double saut et airdodge partaient vers lui) ;
  plateformes de Pokémon Stadium 2 coupées en deux à la lecture du stage, recollées.
- **Journal** : « trace éjection » après chaque coup du bot (vitesse lue, hitstun, déplacement /
  vitesse, positions toutes les 4 frames) pour vérifier le modèle physique sur tes parties.

## v33 : ce qui change (tous les combos de Kazuya, Ferps tech)

Recherche : pages Combos et Strategy de dragdown, SmashWiki (Kazuya, nair, Ferps tech, double
jump cancel), ultimateframedata, compendium JustNAir.

- **Ferps tech** (saut complet, double saut tout de suite, nair, fastfall) : pour se poser au
  plus vite sur une plateforme et suivre ton tech (tech raté, relevé ou atterrissage sur la
  plateforme au-dessus, après un dthrow ou un EWGF dessous). Le planificateur la traite comme
  une approche : nair qui coupe la montée du double saut (DJC), dérive vers toi ou montée
  droite, puis le coup au sol sur la plateforme. Nair au stick neutre (stick sur le côté :
  fair / bair), fastfall par petits coups de bas autour du sommet, jamais de bas tenu en
  arrivant (il traverserait la plateforme, SmashWiki) ; sans la place d'un fastfall sûr, chute
  normale (un fastfall raté d'une frame le poserait trop tard et le coup partirait en l'air).
- **Double saut retardé** : celui de Kazuya plane ~12 frames avant de monter (dragdown), une
  aerial pendant ce délai le fait monter plus tôt et moins haut (DJC). Les deux profils sont
  modélisés et mesurés en jeu (« double saut : montée après N f, +H de haut » et « double
  saut + aerial (DJC) » dans le journal) ; recovery, suites en l'air et Ferps tech s'en servent.
- **Coups en chaîne** : jab 1-2 (50/50 grab, EWGF derrière en Rage), Flash Punch Combo (tue au
  rebord vers 115 %), dftilt 1-2, utilt 1-2, uftilt complet (22 %, tue au rebord vers 105 %) :
  chaque A pressé au bon moment, la victime tenue entre les frappes, la dernière l'éjecte.
- **Gates of Hell** (3-2-3 + grab) : 24 % et lancé derrière Kazuya ; sur une lecture de
  bouclier quand il tue (rebord dans le dos de Kazuya).
- **Devil Wings en l'air** (après un saut : 18 %, puis 16 / 13 / 10 % en fin de coup), nair
  tardif, Rage Drive recalée (démarrage 15, FAF 59).
- **Routes** (bonus du planificateur) : EWGF > jab 1-2 > EWGF (Rage), utilt > EWGF, fair >
  grab > dthrow, nair > EWGF, EWGF > nair > nair au rebord, crouch jab > usmash / ftilt, dtilt >
  presque tout à bas %, Mizushi au fair (side B > fair tardif), dthrow 0-death à 0-30 %,
  finisseurs (dragon uppercut, uftilt complet, spinning demon, Heaven's Door, Gates of Hell,
  Rage Drive) au-delà de 90 %.
- **Fin de la Rage suivie** (SmashWiki) : grabs / bas B / Rage Drive ratés x 110 + dégâts reçus
  en Rage x 17.6 ; à 650 la Rage s'arrête (« Rage perdue : jauge » dans le journal) et le bot
  ne compte plus dessus.
- **Neutral** : jab 1-2, Flash Punch et uftilt complet parmi les engagements ; jab 1-2 aussi
  quand tu cours sur lui et sur tes atterrissages.
- **Stages connus d'avance** : les 9 stages du ruleset européen unifié (Battlefield, Small
  Battlefield, Final Destination, Smashville, Town and City, Hollow Bastion, Kalos, Pokémon
  Stadium 2, Yoshi's Story) ont leurs rebords et blast zones mesurés (kuroganehammer ; Small
  Battlefield = blast zones de FD ; Hollow Bastion et Yoshi's Story : blast zones apprises aux
  morts). Et sur TOUS les stages, la géométrie est lue dans le jeu dès la première frame
  (rayons contre les lignes de collision) : sol, rebords exacts, chaque plateforme avec sa
  hauteur et sa largeur, relue toutes les 10 frames pour les plateformes qui bougent
  (Smashville, Town and City) dont la vitesse est mesurée ; le planificateur ne compte que sur
  la partie qui restera sous lui. Journal : « stage N (nom) lu dans le jeu : sol ... |
  plateforme y ... ». Si la lecture échoue : « lecture de la géométrie impossible », et il
  apprend en jouant comme avant.

## v32 : ce qui change (journal de la partie en ligne, v31)

Le journal v31 : 5 EWGF qui touchent mais 1 seul combo de 2 coups en toute la partie, rien
quand tu es sur une plateforme, des crouch dashs qui ne se rechaînent pas, des smashs dans le
vide, une mort en recovery à 94 %.

- **Délai des inputs pris en compte partout.** Le journal montre ~3 frames entre la décision
  du bot et l'effet dans le jeu (traces des crouch dashs) ; le planificateur en comptait 1 :
  toutes ses suites, punitions et réactions arrivaient 2 frames trop tard. Le délai est
  maintenant mesuré en continu (stick envoyé / stick reçu, « délai des inputs mesuré » dans
  le journal) et chaque plan part de l'état où sera le jeu quand l'input arrivera : coups,
  bouclier au dernier moment, projectiles, reflect, rechaînage du crouch dash, vérifications.
- **Combos après l'EWGF.** Deux erreurs les tuaient : Kazuya se croyait occupé jusqu'à la fin
  de l'animation de l'EWGF (bien après sa vraie fin de lag : il compte maintenant le FAF de
  chaque coup, hitlag compris), et la suite n'était cherchée qu'après la paralysie. La
  victime est maintenant modélisée figée pendant la paralysie (SmashWiki : knockback x 0.3 + 1
  frames), la suite est choisie PENDANT la paralysie avec la DI qu'il tient au stick, et son
  premier input tombe sur la première frame libre de Kazuya : **EWGF > usmash**, **EWGF >
  saut > up B** (nouveau : Devil Wings en l'air, 18 % puis 16 / 13 / 10 % comme dans les
  scripts), EWGF > uair / nair... La vraie durée de la paralysie et la frame où Kazuya
  reprend la main sont mesurées à chaque EWGF (« EWGF : paralysie N f, Kazuya libre après
  M f » dans le journal) et le planificateur s'en sert dès la première mesure.
- **EWGF bufferisé** : le 623 part pendant la fin d'un coup ou d'un atterrissage, A tombe sur
  la première frame libre (vérifié à part dans le journal : « EWGF bufferisé »). Les sauts
  d'une suite sont pressés une frame avant la fin du lag (le jeu les garde).
- **Lectures à l'EWGF** : un engagement vaut aussi ce qu'il permet ensuite (l'EWGF est vu deux
  coups plus loin : s'il mène à un kill, il passe devant le reste).
- **Adversaire sur une plateforme** : uair en short hop / saut complet par en dessous (les
  hitbox traversent la plateforme), dragon uppercut, Rage Drive, Devil Wings pour tuer, Ferps
  tech pour monter ; sinon placement au bord de sa plateforme (jamais juste dessous).
- **Smashs seulement en combo ou sur un bouclier cassé** (plus de dsmash au rebord, plus de
  smash en neutral ni en punition). Bouclier cassé : il va sous toi et prend le coup qui tue.
- **Crouch dash rechaîné pour de vrai** : le jeu refusait « bas, bas-avant » depuis le stick
  relâché (trace v31) et acceptait le 3-2-3 complet. Rechaînage = bas-avant, bas, bas-avant,
  le bas arrivant à la frame apprise (16 par défaut, délai compris). Les déplacements jusqu'à
  ~40 unités se font en crouch dashs rechaînés (au-delà, la course, plus rapide).
- **Annulations du crouch dash jugées sur ce qu'elles donnent vraiment** : les traces v31
  montrent que stick relâché / haut / bas à la frame 2 ne l'arrêtent pas, que le stick arrière
  (frames 2-4) donne le backdash. Chaque méthode, à chaque frame (2, 3, 4, 6, 9), est notée
  par son vrai résultat (debout, accroupi, backdash, dash, demi-tour, rien), vérifié quand
  l'input a eu le temps d'arriver (v31 : vérifié trop tôt). Les feintes utilisent ce qui
  marche (surtout « crouch dash puis backdash »).
- **Recovery** : après un double saut, plus rien avant qu'il soit vraiment parti (délai) et
  qu'il ait fini de monter (v31 : Devil Wings 6 frames après, mort à 94 %).
- **Sens des tilts** : marche arrière (le jeu y tourne Kazuya dos à toi : btilt sorti en LSK)
  et dos à l'adversaire, il attend d'être de face.

## v31 : ce qui change (journal du match contre Ryu CPU, v30)

Le journal v30 montrait 1 vrai EWGF sur 17 essais (le reste : des WGF), aucun combo de 3 coups,
aucun crouch jab, 75 % d'arrêts de crouch dash ratés et une mort à 49 % en recovery.

- **Inputs transmis sans perte** : le cerveau décide sur le thread des combattants, le jeu lit
  la manette sur le thread principal. Le hook prenait le DERNIER input décidé : une frame
  pouvait sauter, et un 623 + A (une frame par direction, A sur une seule frame) devenait
  « 623 sans bouton » ou « 3 + A » (dftilt). Chaque input est maintenant donné dans l'ordre ;
  un retard n'est rattrapé que sur un stick tenu, jamais au milieu d'une commande. Le bilan de
  chaque minute dit combien de frames ont été répétées, rattrapées ou perdues.
- **Crouch dash comme dans le jeu** (SmashWiki : les annulations « must be input immediately
  after the animation starts ») : arrêt, backdash, dash ou accroupi seulement juste après le
  départ ; ensuite il glisse jusqu'au bout (A = WGF, A tenu = dragon uppercut ou Rage Drive,
  B = spinning demon), annulable à la frame 14 (rechaînage, appris de la frame 14 à 19), coups
  normaux à la fin (frame 20). Plus d'utilt ni de btilt qui sortent en WGF. La méthode et la
  frame des annulations immédiates (relâché, stick haut, bas, bas-arrière, arrière, avant ;
  frame 2, 3 ou 4) sont apprises en jeu, et les 8 premiers crouch dashs de chaque session sont
  tracés frame par frame dans le journal (stick vu par le jeu, drapeaux du statut).
- **CDC (crouch dash cancel)** : la vraie feinte des Kazuya, un départ de crouch dash annulé
  tout de suite (petit pas, haut du corps intangible), vers le debout, l'accroupi ou en
  backdash. En simulation : ~35 crouch dash par 20 s de neutral dont 2 sur 3 annulés tout de
  suite. Déplacements : marche (< 10), crouch dash entier (10 à 26), dash au-delà.
- **EWGF fiable** : 3-2-3 + A d'abord (dragdown : « 323 » vaut 623 ; le 6 à mi-course n'était
  pas toujours lu), A tenu 2 frames, plus jamais d'EWGF tenté en plein crouch dash (la fenêtre
  est celle du départ : 0 sur 6 en v30). Le bot garde la variante d'input qui réussit le mieux
  (avant : il changeait après 2 ratés de suite). Nouveau fichier `kazuya_inputs_v31.toml`.
- **Combos après l'EWGF** : l'EWGF paralyse (scripts : « collision_attr_paralyze »), la
  victime reste figée knockback x 0.3 + 1 frames (~33) pendant que Kazuya finit son coup :
  c'est ce qui le fait enchaîner à tout %. Le planificateur ne le savait pas (aucune suite
  trouvée à 110 %) ; maintenant il y a toujours une vraie suite (dragon uppercut, uair...).
- **Infini au crouch jab** : chaque crouch jab vaut maintenant l'entrée de l'infini (crouch
  jab répété, CDC accroupi, crouch jab... jusqu'au % du kill confirm), d'après la chance
  apprise en jeu que chaque crouch jab touche le suivant (80 % au départ : dragdown dit
  « Crouch Jab gives enough hitstun to combo into itself after a CDC »).
- **Rage Drive à l'input** : en Rage, 623 + A tenu (l'input du dragon uppercut) = la Rage
  Drive la plus forte (SmashWiki : « the command input version deals the most damage and
  knockback » ; scripts : lancer 16 % / BKB 55, contre 13 % / BKB 67 au grab ou en bas + B).
  Le bot l'utilise pour tuer (punition, bouclier tenu, atterrissage, routes de dragdown), plus
  jamais bas + B en Rage. Un grab en Rage bufferise le meilleur lancer, la Rage Drive du grab
  seulement si elle seule tue.
- **Recovery** : après un double saut, il le laisse monter avant Devil Wings (v30 : Devil Wings
  2 frames après, toute la hauteur perdue, mort à 49 %).
- **Tilts dans le bon sens** : dos à l'adversaire (après un roll), il attend son demi-tour
  automatique (v30 : btilt sorti en ftilt, dftilt en dbtilt).
- **Plus de Devil Blaster (neutral B) en ledge trap** ni en edgeguard, ni près d'un bord.
- **Il prend les kills** : lancers modélisés comme dans les scripts (laser de l'uthrow, bthrow
  KBG 340) ; au grab, le lancer qui tue avec la plus grande marge contre ta meilleure DI, puis
  celui qui tue si tu DI mal. Un coup qui tue si tu DI mal vaut bien plus que des dégâts.
- **Il ne reste plus planté** en neutral, en ledge trap et pendant ton respawn ; coincé dos au
  bord, il s'accroupit au lieu de reculer dans le vide. Heaven's Door peut servir à engager.

## v30 : ce qui change

- **EWGF** : la vraie cause des « WGF au lieu d'EWGF » est trouvée. Le lecteur de commandes
  du jeu (623+A, 6N6+A, 623+B...) ne lit que les boutons « bruts » (ATTACK_RAW, SPECIAL_RAW)
  qu'une vraie manette envoie avec A et B. Le bot n'envoyait que le bit « A » : le jeu voyait
  « 623 sans bouton », partait en crouch dash, et le A donnait un WGF ; debout, le A avec le
  bas rapide donnait un dsmash. Le bot envoie maintenant les bits bruts, et l'input canonique
  (A sur le bas-avant) est essayé en premier, puis les autres timings de la fenêtre de 3 frames
  (A une frame avant, une frame après, accroupi d'abord). Nouveau fichier d'apprentissage
  `kazuya_inputs_v30.toml` (les ratés de la v29 ne voulaient rien dire).
- Même cause, mêmes corrections pour le **dragon uppercut**, le **spinning demon**, le **LSK**
  (6N6+A, donc aussi le **reflect**) et les **tilts diagonaux**.
- **Crouch dash** : arrêt net (stick haut, ou bas si le jeu préfère : appris en jeu) au lieu du
  stick relâché, qui ne l'arrête qu'à sa frame 2 (il glissait jusqu'au bout). Rechaînage bas,
  bas-avant à la frame la plus rapide (~9) : plus rapide qu'un dash, intangible du haut du
  corps tout du long. Le détecteur de rechaînage comptait faux (d'où la frame 17 de la v29).
  Les coups non-commande depuis un crouch dash passent par cet arrêt (avant : WGF à la place).
- **Heaven's Door (bas + B)** : prise de commande. Elle bat le bouclier, attrape au sol et en
  l'air, tue à haut % (17 %, 60°, BKB 80, KBG 60 d'après les scripts), et son armure (coups de
  10 % ou moins, frames 5-13) passe à travers les petits coups : le bot s'en sert sur un
  bouclier tenu quand elle tue, en lecture, et contre un petit coup qui arrive.
- **Edgeguard hors scène** quand il a grillé ses options (plus de saut et up B / airdodge
  utilisés, ou chute spéciale) : nair (spike), bair, fair, dair, uair sur sa trajectoire, en
  gardant toujours double saut + Devil Wings pour revenir.
- **Jeu plus humain** : feintes de crouch dash, placement sous son atterrissage (avantage),
  juggle subi = dérive vers le côté libre / double saut loin / airdodge à l'atterrissage au
  lieu de tomber sur lui, punitions de roll et d'airdodge seulement quand il s'arrête,
  marge plus grande pour les punitions lentes, et les « kills » lents sur lecture ne passent
  plus devant un bon coup rapide (contre le CPU niveau 9 ils partaient tous dans le vide).
- **Corrections tirées du match contre le CPU niveau 9** : un grab ou une Heaven's Door qui
  attrape compte comme touché (avant : « dans le vide »), dash grab frame 9 / FAF 43, pas de
  smash depuis l'accroupi (le stick qui passe du bas à l'avant faisait un WGF), 8 frames
  d'accroupi avant un crouch jab après un atterrissage, entraînement deux fois plus fréquent
  pendant ton respawn, journal plus lisible (noms des statuts).

## Ce que fait le bot

- **Neutral « bait and punish »** : il se tient juste hors de ta portée, avance en crouch
  dash, recule au backdash, et n'engage que si la valeur attendue est positive (tes habitudes
  quand il approche, ton option hors bouclier, son endlag, le rebord dans son dos).
- **Punitions et combos calculés** (`kz/plan.rs`) : trajectoire réelle, recouvrement réel
  hitbox / hurtbox, DI des deux côtés, hitstun, airdodge possible dès la 40e frame de tumble,
  routes de dragdown (`kz/routes.rs`) dont dthrow > EWGF > nair > EWGF > nair > DGF > dbtilt >
  dftilt > EWGF > usmash, et l'infini au crouch jab (2 par 2, CDC) jusqu'au kill confirm.
- **Inputs vérifiés en jeu** (`kz/cmd.rs`) : pour chaque coup de commande, le bot regarde le
  statut obtenu et ce que le jeu a lu (drapeaux de commande), change de variante d'input si
  elle rate, et s'entraîne pendant ton respawn.
- **Défense** : bouclier au dernier moment, EWGF à travers ton coup (invincible 1-8), Heaven's
  Door à travers un petit coup, crouch dash sous les projectiles, reflect au LSK s'il n'y a
  pas mieux, DI / SDI / tech calculés sur le vrai coup reçu (`phases.rs`, `di.rs`).
- **Recovery** : Devil Wings avant le double saut quand il suffit, jamais sous la scène.
- **Il apprend** : tes habitudes (`opponent_model.rs`), la vraie fin de tes coups
  (`endlag.rs`), le stage (`stage.rs`), ses propres inputs et déplacements (`learned/`).

## Compiler et installer sur la Switch

Sur le PC (Linux) :
```
cd ~/Téléchargements && unzip -o kazuyabot.zip && cd kazuyabot && chmod +x bot.sh && ./bot.sh maj
```
`./bot.sh maj` compile (cargo-skyline), supprime l'ancien `libicie_bot.nro` s'il est encore
là, copie `libkazuyabot.nro` dans le dossier `plugins` de la Switch branchée en MTP et vérifie
la copie. Il finit par « == Bot v87 installé sur la Switch (… octets, vérifié) » ; une ligne
qui commence par « !! » veut dire que rien n'a été installé. Ferme ensuite complètement Smash
(HOME, puis X) avant de le relancer : un jeu resté en pause garde l'ancienne version. Le
journal (`ultimate/kazuyabot/logs/`) doit commencer par « chargement de la version v87 ».

Carte SD montée comme une clé USB (Hekate, « USB Tools » puis « SD Card ») au lieu du MTP :
```
cd ~/Téléchargements && unzip -o kazuyabot.zip && cd kazuyabot && chmod +x build.sh && ./build.sh /media/$USER/5A93-7F73 && sync
```
(`build.sh` compile puis copie `libkazuyabot.nro` dans le dossier `plugins` de la carte), et
éjecte la carte proprement avant de débrancher.

Pour relire une partie : ferme complètement Smash AVANT de rebrancher la Switch (tant que le
jeu tourne ou reste en pause, le journal et la trace de la session en cours sont invisibles par
le câble).

Sur la carte SD (Switch sous Atmosphère) il faut **Skyline** et **Smashline 2**
(`libsmashline_plugin.nro` dans `romfs/skyline/plugins/`). Le Training Modpack peut rester
installé : le bot se branche devant lui.

**Désactiver un plugin** : renommer en `.off` ne suffit PAS (skyline charge tout le dossier).
`./bot.sh off <nom>` le sort du dossier, `./bot.sh on <nom>` le remet.

## Utilisation

Le bot est **éteint au démarrage**. Avec ta manette :
1. Tu choisis Kazuya et tu lances la partie toi-même (local ou en ligne).
2. **Bouclier + croix bas** : le bot prend la main. Refais-le pour la reprendre.
3. **Bouclier + croix haut** : nouvel adversaire (il oublie les habitudes du joueur précédent).
4. **Bouclier + croix gauche** : mode automatique (le bot joue dès le début de chaque match).
5. **Bouclier + croix droite** : LABO (training) : enregistrement frame par frame ; si le bot a
   la main, il fait son banc d'essai (il cherche jusqu'à ce que ça marche) au lieu de combattre.

Confirmation : Kazuya devient **vert** (activé), **rouge** (coupé), **bleu** (nouvel
adversaire) ou **jaune** (labo) pendant 40 frames ; contre un CPU, une fenêtre s'affiche aussi.
Tant que le bot a vraiment les commandes, Kazuya fait un **flash vert de 8 frames chaque seconde**.

## Jouer en ligne

Lance ta partie en ligne, puis bouclier + croix bas : la manette qui fait le raccourci devient
celle du bot (en ligne c'est souvent l'index 1), et le bot vérifie qu'elle pilote bien Kazuya.
Comme tout mod qui joue à ta place, ça reste visible et risqué en ligne (signalements, ban) :
à réserver aux parties entre potes prévenus.

## Journal et données

- Journal : `sd:/ultimate/kazuyabot/logs/session_N.txt` (chaque plan avec sa raison, les
  inputs ratés et ce que le jeu a lu, les bilans de chaque minute).
- Boîte noire (v51) : `sd:/ultimate/kazuyabot/trace/tN_MMM.txt`, une ligne par frame où le
  bot pilote : `frame K x y vx vy statut frame drapeaux | O x y vx vy statut frame hN lN
  drapeaux % | S<k><o> | plan@bouton/contact | stick boutons`. K = Kazuya, O = l'adversaire ;
  drapeaux : g au sol / a en l'air, > ou < le sens où il regarde, c peut agir, i intangible,
  s en hitlag ; hN hitstun, lN lag ; S10 = le planificateur voit Kazuya sur un sol et pas
  l'adversaire ; `nair@3/11` = nair, bouton dans 3 frames, contact dans 11. Les lignes du
  journal y sont recopiées (`# …`). Session en cours et précédente gardées.
- Labo (v39) : `sd:/ultimate/kazuyabot/labo/labo_N_MM.txt` (même numéro N que la session du
  journal ; les 6 dernières sessions sont gardées).
- Apprentissage : `sd:/ultimate/kazuyabot/learned/` (`kazuya_inputs_v31.toml` : inputs et
  EWGF bufferisés, `kazuya_moves.toml` : crouch dash, annulations, paralysie de l'EWGF, double
  saut et DJC, infini au crouch jab, reflect, CDC, Devil Wings...). Les statistiques de rechaînage et
  d'annulation de la v31 (fausses, voir plus haut) sont remises à zéro au premier lancement.

## Tester la logique sur PC (`tools/sim_check`)

Les fonctions du jeu y sont remplacées par des versions factices :
```
cd tools/sim_check/app && cargo test --release -- --nocapture
```

## v97

- **EWGF > crouch dash > crouch jab > infini, tout au sol** : après un EWGF à bas %, le bot fait son crouch dash vers l'adversaire dès que l'EWGF finit, reste accroupi jusqu'à ce qu'il retombe (le jeu retourne Kazuya tout seul s'il passe derrière), puis met le crouch jab à l'atterrissage et part dans l'infini. Avant, ce crouch dash ne pouvait partir qu'à la frame exacte de fin de l'EWGF : à 0 %, l'adversaire était encore en l'air, et le bot faisait nair ou jab (match 75).
- **Plus de SD au dair** : le dair bloque Kazuya en chute droite (ni dérive, ni saut, ni Devil Wings). Il ne part plus qu'avec du sol sous Kazuya et 12 unités de marge de chaque côté (match 75 : dair collé au rebord, poussé dehors, mort à 0 %).

## v98

- **Plus de chute sans rien faire** : éjecté loin de l'adversaire (plus de 35 unités), Kazuya ne tombe plus en tumble avec le stick au neutre. Il revient vers le centre et fastfall pour reprendre la main (match 75 : 50 frames de chute, puis le rebord raté).
- **Moins de bthrow** : avant le % de kill, l'endroit où le lancer envoie l'adversaire compte moitié moins. Le dthrow et sa suite passent devant un bthrow qui ne fait que le pousser vers le bord.
- **CDC > DGF et CDC > EWGF** : le crouch dash cancel ne finit plus seulement sur un crouch jab. Crouch dash, annulation en accroupi, puis le DGF (bas relâché + A) ou l'EWGF accroupi. Le planificateur choisit entre les trois selon la valeur de chaque suite. L'apprentissage du CDC (frames accroupi avant le crouch jab) ne compte que les CDC > crouch jab.

## v99

- **Les coups de Terry que le bot ne voyait pas** : la descente du Power Dunk, le Burn Knuckle et le Power Geyser manquaient à sa liste de coups. Le bot ne savait donc ni quand ils allaient toucher, ni quand mettre le bouclier contre eux. Ils viennent maintenant des scripts du jeu. Les punitions après un Power Dunk ou un Burn Knuckle au bouclier passent par la table des fins de lag apprises.
- **Chaque coup reçu est noté dans le journal** : « TOUCHÉ par son coup », avec l'animation et la frame de l'adversaire, l'écart entre les deux persos, ce que faisait Kazuya et sa dernière décision. Ça permet de corriger la réponse à chaque coup qui passe (jab jab Power Dunk, plateformes, rebord).
- **Plus de blocage au bord** : quand Kazuya vacille au bord d'une plateforme ou de la scène (l'« ottotto »), le jeu ne dit pas qu'il peut agir et l'animation tourne en boucle. Le bot croyait Kazuya occupé et restait figé (match 76 : 290 frames au rebord, 270 au bord d'une plateforme). Cet état compte maintenant comme debout : tout part comme d'habitude.
- **Garde-fou anti-blocage** : libre au sol, sans plan ni input depuis 30 frames, alors que l'adversaire n'est ni touché ni en lag, Kazuya se remet en mouvement. Il approche jusqu'à la portée d'EWGF, ou fait ses CDC et son dash dance s'il y est déjà (match 76 : 150 frames debout sans rien pendant que Terry approchait en sautillant). Chaque déclenchement est noté dans le journal (« garde-fou »).

## v100

- **L'infini ne part plus s'il n'atteint pas le % de kill avant le bord** : d'après le match 77 contre Terry, chaque crouch jab de l'infini le pousse d'environ 8 unités et fait environ 3,2 %. Le bot calcule donc le % qu'il aura en arrivant au rebord. Ce match-là : infini de 18 à 79 %, poussé hors du terrain, rien de true derrière. Si ce % reste sous le kill (100 % au rebord), l'infini ne compte plus comme un kill garanti. Les routes au nair (EWGF > nair > EWGF / DGF…) passent devant pour monter les %, et l'infini ne part que quand la place suffit pour finir le travail.
- **Sortie en combo avant le bord** : déjà dans l'infini et sans assez de place pour tuer, le bot sort dès qu'il reste moins de 50 unités derrière l'adversaire. Il passe alors sur la meilleure suite au nair, à l'EWGF ou au DGF, au lieu de le pousser jusqu'au bord. Le journal note « le rebord arrive avant le kill ».

## v101

- **La sortie de l'infini voit 3 coups à l'avance** : le bot juge maintenant la route entière, EWGF > nair > DGF, et non plus seulement EWGF > nair. Il compare les sorties sur leur vraie fin (dégâts, kill, hors scène). Il commence à chercher dès qu'il reste moins de 70 unités derrière l'adversaire. Il sort tout de suite si la route tue, sinon à 50 unités comme avant.

## v102

- **Le nair suit la DI** : après un EWGF, le bot recale son nair à chaque frame sur la vraie trajectoire de l'adversaire. Si ce nair ne peut plus toucher, il n'abandonne plus le combo. Il cherche la meilleure suite qui touche encore, tous coups confondus : nair plus tard à la retombée, fair, bair, uair, double saut, dérive vers lui. Il change de suite jusqu'à 6 fois par combo (match 77 : EWGF > nair annulé 2 fois sur 2, « il a dérivé »). Le journal note « suit sa DI ».
- **Plus de nair dans le vide sur un relevé du rebord** : un roll, un relevé, une attaque ou un saut depuis le rebord n'est plus pris pour une recovery. Le bot attend la fin de l'intangibilité pour punir (match 77 : 5 nairs « edgeguard hors scène » sur des rolls du rebord, intangibles).
- **Le nair vise la pointe du pied** : le spike (11 %, 300°, vers le bas) ne sort que de la pointe du pied, sur un rayon de 2,8, aux frames 8 et 9. Partout ailleurs, le nair envoie à 65°, vers le haut, et la suite rate. Le bot ne compte plus un nair comme un spike quand il effleure l'adversaire : il faut 1,5 unité de recouvrement au lieu de 0,5, pour encaisser l'erreur de prédiction d'une à deux unités. Après un EWGF, il cherche donc le bouton et la dérive qui centrent la pointe du pied sur l'adversaire.

## v103 : le bon timing en ligne

- En ligne (session 78, délai des inputs de 4 frames), le bot attendait le contact de ses coups 3 frames trop tôt : il croyait avoir raté, cassait ses combos et apprenait de fausses portées d'aerials (Kazuya « à côté de 4.6 unités » contre 2 hors ligne). Le contact attendu compte maintenant le délai des inputs.
- Garde-fou : s'il vacille au bord en allant vers l'adversaire (un trou les sépare), il n'y retourne plus pendant 10 secondes (session 78 : 8 secondes de wavedash dans le bord).

## v104 : le bot en ligne

- **Grab à grappin** (Luigi, Samus, Dark Samus, Zero Suit, Young Link, Toon Link, Lucas) : sa ventouse / son grappin n'est plus pris pour un projectile. Avant, le bot levait le bouclier et se faisait attraper (sessions 76 et 78 en ligne contre Luigi : 8 grabs, puis dthrow et ses suites). Maintenant : esquive sur place calée sur l'arrivée du grappin (frames de la prise lues dans les scripts du jeu, délai des inputs compris, aussi depuis l'accroupi). S'il est trop tôt pour esquiver, il ne marche plus dans sa portée. Le grab raté se punit ensuite, plus jamais pendant la prise.
- **Accroupi** : un coup qui passe au-dessus d'un adversaire accroupi s'apprend même s'il rampe, et pour toutes les positions accroupies (session 78 : 3 EWGF de suite au-dessus de Luigi qui rampait en arrière).
- **Distance** : en ligne, le bot se tient un peu plus loin (1,2 unité par frame de délai en plus), car son bouclier sur réaction arrive plus tard.
- **Projectiles** : en ligne, le bouclier est décidé plus tôt, d'autant de frames que le délai en plus (les inputs déjà envoyés, crouch dash ou wavedash, passent avant).
- **Données apprises nettoyées** : ce que le bot avait mal appris en ligne sur Luigi avec le mauvais timing (avant la v103) est effacé : « EWGF passe au-dessus de son bas B », et les faux échecs de EWGF > nair, EWGF > jab 1-2, EWGF > usmash, dftilt > utilt.

## v105 : labo NAIR

- **Nouveau mode du labo : NAIR.** Labo allumé (bouclier + croix droite), bouclier + croix haut fait tourner le travail du banc : COMBOS → INFINI → NAIR. Le mode choisi est mémorisé sur la SD (`ultimate/kazuyabot/labo_mode.txt`).
- En NAIR, le banc règle d'abord la sortie de paralysie de l'EWGF > nair, puis joue toutes les routes qui passent par le nair, chacune à tous ses % : EWGF > nair (> EWGF / DGF / utilt / crouch jab), DGF > nair, Devil Fist > nair, utilt > nair, nair > EWGF / utilt / DGF, et les boucles EWGF > nair > EWGF > nair > EWGF / DGF. Il faut 4 vrais combos de suite pour maîtriser une route. Les routes déjà maîtrisées restent en entretien, après les autres.
- **Visée du spike apprise en vrai.** À chaque nair en combo (labo et matchs), le bot regarde dans quel sens l'adversaire part à la fin du hitlag : vers le bas, c'est le spike (pointe du pied) ; vers le haut, ce n'est pas le spike. Il le note selon le recouvrement du poing qu'il avait prévu, et vise ensuite le recouvrement à partir duquel le spike sort au moins 3 fois sur 4 (1,5 avant toute mesure).
- Pour qu'il apprenne aussi à suivre la DI : dans le menu du Training Modpack, régler la DI du CPU sur « au hasard ».

## v106 : labo NAIR corrigé

- Le mode NAIR ne fait plus des dizaines d'EWGF > nair seuls : il part directement des routes à 3 coups et plus (EWGF > nair > EWGF / DGF / utilt / crouch jab, les boucles, DGF > nair...).
- Visée du spike : elle ne monte plus au-dessus de 1,5 tant qu'un recouvrement plus petit n'a pas été mesuré et raté (labo 79 : montée à 3,0 après 3 spikes, puis la moitié des nairs « pas lancée »).
- Fastfall après le nair : aussi quand le nair touche en montée (le bas part au sommet) et quand le nair a été recalé en l'air pour suivre la DI.
- Dash, saut complet, nair, fastfall passe en premier, avec des dashs de 2 à 16 frames pour aller chercher une DI out.

## v107 : EWGF > nair toujours en dash

- Quand la suite prévue après l'EWGF est un nair (sur la scène, loin du rebord), il part toujours en dash : coup de stick vers l'adversaire, saut complet, nair en descente, fastfall. Il ne saute sur place que si aucun dash ne touche.
- Si la suite prévue n'est pas un nair (crouch jab de l'infini, suite au sol), rien ne change : pas de dash.
- Près du rebord, il reste libre (nairs enchaînés dehors pour tuer).

## v108 : le dash avant le nair, pour de vrai

- Session 81 : après l'EWGF, Terry partait 12 unités devant, et le bot sautait sur place (« saut complet », pas de dash trouvé) : le poing l'effleurait, jamais de spike (0 sur 15), donc jamais d'EWGF après. Maintenant, quand un nair est prévu et qu'il est devant (loin du rebord), le bot donne le coup de stick vers lui sur sa première frame libre après l'EWGF (du neutre à fond : un vrai dash), puis choisit le saut complet, le nair en descente et le fastfall depuis le dash.
- Avec une autre suite prévue (crouch jab de l'infini, suite au sol), pas de dash.

## v109 : plus de « deux EWGF d'affilée »

- v108 : le coup de stick vers lui avant le nair était compté par le banc comme le nair lui-même : la route passait au coup suivant (l'EWGF) sans nair. Le dash ne lance plus rien : il part à part (dash option select), et le nair est choisi ensuite depuis le dash, puis compté normalement.

## v110 : le labo NAIR règle tout seul l'EWGF > nair (toute la nuit)

- Labo 82-83 : le décalage de sortie de paralysie appris s'était emballé (+6, le maximum) sur des essais ratés : nair en montée, ou « pas lancée », et plus qu'un EWGF. Il n'est plus utilisé.
- À la place, chaque essai d'une route qui passe par EWGF > nair essaie un réglage : dash vers lui ou non, et décalage de -2 à +2 frames (10 réglages). Chacun est noté par perso et par tranche de 20 % (« nair passé » ou raté). Les réglages jamais essayés passent d'abord, puis surtout le meilleur, avec un peu d'exploration. En match, le bot joue le meilleur réglage mesuré à ce % sur ce perso (sans mesure : dash, décalage 0).
- Le journal du banc montre le réglage de chaque essai et le tableau des réglages à ce %.
- Au labo NAIR, plus rien n'est retiré ni sauté d'un tour à l'autre : il rejoue toutes les routes, à l'infini, toute la nuit.
- Visée du spike : les mesures prises avec le timing déréglé sont oubliées (repart à 1,5).

## v111 : nouvelle touche du labo

- Le labo s'allume / se coupe avec **bouclier + saut + croix droite** (avant : bouclier + croix droite, qui se mélangeait avec le mod de délai).
- Labo allumé, le travail du banc (COMBOS → INFINI → NAIR) change avec **bouclier + saut + croix haut**.
- Les autres raccourcis ne changent pas (bouclier + croix bas : bot ; bouclier + croix gauche : mode auto ; bouclier + croix haut sans labo : nouvel adversaire).

## v112 : ZR allume le labo NAIR

- Bot aux commandes contre un CPU : un appui court sur ZR seul (relâché en moins d'une demi-seconde, sans croix ni autre bouton) allume le labo directement en mode NAIR. Un autre appui court le coupe.
- Les raccourcis bouclier + croix ne changent pas.

## v113 : ordre du labo NAIR (kazuyamishima)

- Labo 87 (Terry) : le nair passe (5 spikes sur 6 avec les réglages « sans dash »), mais l'EWGF juste après ne combote pas à 0-20 % (le nair le touche trop haut, il sort du hitstun avant).
- EWGF > nair > DGF n'est essayé que dans la fenêtre de kazuyamishima (Terry : dès ~16 %, régulier de 26 à 52 %) : 30, 40, 20, 50 %, le cœur d'abord. Plus à bas %.
- EWGF > nair > EWGF ensuite, des % moyens vers les bas (30, 40, 50, 20, 10, 0).
- Au labo NAIR, il ne s'arrête jamais : même tout maîtrisé, il continue en boucle jusqu'à ce que tu coupes le labo.

## v114 : EWGF > nair > DGF vers 70 %

- Le labo NAIR essaie EWGF > nair > DGF à 70 % d'abord, puis 75, 65, 80, 60 % (plus à bas % : jamais true).

## v115 : EWGF > nair > DGF à 70 % après le nair

- Le 70 % est celui de l'adversaire après le nair : l'EWGF fait ~17 % et le nair ~13 % (1v1), donc le labo démarre la route vers 40 % (40, 45, 35, 50, 30).

## v116 : EWGF > nair > DGF testé partout

- Le labo NAIR essaie EWGF > nair > DGF avec le CPU à 60 % quand l'EWGF touche, puis 55, 65, 50, 70, 45, 75, 40, 35, 30 %.

## v117 : le finisher et les 0 à la mort au labo NAIR

- L'infini reste la base ; le nair sert à finir. En tête du labo NAIR : EWGF > nair > DGF (il s'effondre) > tsunami (dftilt) > EWGF > up smash, depuis l'EWGF (60, 55, 65, 50, 70, 45, 75 %), depuis la fin de l'infini (2 crouch jabs, 50, 55, 45, 60, 40 %), et sa fin seule (DGF > tsunami > EWGF > up smash, 70 à 90 %).
- Ajoutés aussi : les 0 à la mort qui passent par le nair (EWGF > nair > EWGF > nair > EWGF > usmash ; crouch jab x2 > EWGF > nair > EWGF > nair > DGF > EWGF > usmash ; grab > EWGF > nair > EWGF > nair > EWGF > usmash) et EWGF > nair > EWGF > usmash.
- Puis toutes les autres routes du nair, en boucle toute la nuit.

## v118 : en match, les routes du labo calculées en entier

- Quand le combo en cours est le début d'une route MAÎTRISÉE au labo sur ce perso, à ce % (6 % près, d'après le % estimé au départ de la route), le bot suit cette route jusqu'au bout, coup après coup (paralysie de l'EWGF comprise), au lieu de rechoisir à chaque coup avec 2 ou 3 coups d'avance. La plus longue d'abord, celle qui finit par un kill (up smash, fsmash, Devil Wings) avant tout.
- L'infini reste prioritaire : une route qui part du crouch jab n'est suivie que si l'infini seul n'atteint pas le % de kill avant le bord (ou si la route tue).
- Sans route maîtrisée à ce %, rien ne change (planificateur normal). Plus le labo NAIR a tourné, plus il y a de routes suivies.

## v119 : nair pressé en descente, plus d'« EWGF puis rien »

- En combo sur la scène, le bouton du nair ne part plus qu'en descente (2 frames après le sommet au moins), plus seulement le contact : pressé au sommet, le nair remontait Kazuya de ~4 en sortant (« il fait toujours son nair en rising »).
- Au labo, quand la suite d'une route ne peut pas partir, la route est notée cassée là, mais il continue le combo comme en match au lieu de rester sans rien faire.

## v120 : il attend qu'il retombe

- Après l'EWGF, sur la scène, le nair ne le prend plus que quand il RETOMBE (depuis 3 frames au moins) : plus de saut tout de suite après l'EWGF pour le prendre en montée (« il faut laisser le temps qu'il retombe un peu »). Au rebord et hors scène, libre comme avant.

## v121 : il ne décolle qu'après son sommet

- Après l'EWGF, sur la scène, Kazuya ne saute plus tant que l'adversaire monte encore : son saut ne part qu'une fois qu'il a passé son sommet (il retombe). Le nair reste pressé en descente (v119) et le touche quand il retombe (v120).
- Rappel (journal) : quand le nair sort, le jeu remonte la position de Kazuya d'environ +3,8 d'un coup : ce petit sursaut au début du nair reste visible.

## v122 : LE bug du nair en montée juste après l'EWGF

- Pendant la paralysie de l'EWGF, quand les règles du combo refusaient tous les nairs (pas de short hop, nair en descente, il doit retomber), le moins mauvais (noté négatif) restait, et la vérification contre ses DI, faite SANS l'historique du combo (donc sans ces règles), le jugeait bon : il partait quand même (labo 89-90 : « short hop », EWGF direct puis nair en montée). Un plan refusé ne part plus, et la vérification applique maintenant les règles du combo.
- Les règles du nair après l'EWGF s'appliquent aussi dès qu'il est figé par la paralysie (même si l'historique du combo ne montre pas l'EWGF), et la zone du rebord où elles sont levées passe de 25 à 12 unités.
- Labo : sur une petite scène, les persos ne démarrent plus collés au bord.
- Journal : chaque suite préparée pendant la paralysie note le coup d'avant et le réglage du nair.

## v123 : de vrais nairs au lieu de fairs

- La règle de la v121 (décoller seulement après son sommet) était trop stricte : la montée de Kazuya (~16 frames) et le nair (8) le laissaient retomber au sol avant, plus aucun nair possible, d'où des fairs. Kazuya peut maintenant décoller jusqu'à 12 frames avant son sommet (plus jamais juste après l'EWGF) ; le nair le touche toujours quand il retombe, pressé en descente.
- Au labo, quand la route demande un nair qui ne peut pas partir, il ne le remplace plus par une autre suite (le fair).

## v124 : il apprend TON timing de l'EWGF > nair

- Labo 92 (v123) : plus aucun nair ne partait (« pas lancée »), les règles faites à la main (dash, attendre son sommet, bouton en descente, spike) s'excluaient.
- Nouveau : quand TU joues Kazuya (bot coupé) contre un CPU, chacun de tes EWGF qui paralyse est suivi frame par frame : frames de dash, décollage par rapport à sa sortie de paralysie, frame de ton saut où part le nair, fastfall, nair touché ou non, spike. Le journal écrit « TA DÉMO EWGF > nair ... » à chaque fois, avec le modèle tiré de tes démos.
- Dès 2 démos où ton nair touche (les spikes d'abord), le bot copie ton timing : il décolle à 3 frames près du tien après sa sortie de paralysie et presse le nair à 2 frames près de ta frame de saut ; les règles faites à la main sont levées pour ce nair. Le labo NAIR affine ensuite autour (ses réglages de décalage).
- Tes démos sont gardées sur la SD (les 40 dernières qui touchent).

## v125 : tes démos sont vraiment enregistrées

- v124 : quand tu joues (bot coupé), le cerveau passe en « observation seulement » et ne suivait pas tes EWGF : aucune démo enregistrée (session 93). Le suivi de la démo tourne maintenant à part, même bot coupé : ton EWGF, sa sortie de paralysie, ton dash, ton saut, ton nair, ton fastfall. Le journal écrit « ta démo : EWGF à X %, je regarde ta suite » puis « TA DÉMO EWGF > nair ... ».

## v126 : il copie ton EWGF > nair

- Session 94 : 18 démos où ton nair touche (17 spikes), timing très régulier : dash ~15 f, saut 17 f après sa sortie de paralysie, nair à la 16e frame du saut, fastfall 3-4 f APRÈS le bouton du nair (avant le contact).
- Le bot copie maintenant tout ça pour le nair après l'EWGF : décollage à 3 f près, nair à 2 f près, ton fastfall juste après le bouton, et le dash dès que tu dashes dans tes démos.

## v127 : ton combo complet en démo

- Bot coupé, chacun de tes combos qui part d'un EWGF est suivi coup par coup jusqu'à ce qu'il puisse agir (ou meure) : chaque coup qui touche, frames depuis le coup d'avant, frames depuis que Kazuya s'est posé, vrai combo ou non, % de l'adversaire. Le journal écrit « TA DÉMO COMBO (n coups, KILL) : EWGF (60 %) > nair (+.. f, vrai) > demon god fist (+.. f, posé depuis .. f, vrai) > dftilt > EWGF > usmash ».
- Les enchaînements vrais de tes combos sont appris à leur % (le planificateur du match et du labo s'en sert). Les 60 derniers combos de 3 coups et plus sont gardés sur la SD.

## v128-v129 : il rejoue et combine tes combos

- Vrai combo = il ne pouvait pas agir (hitstun, paralysie, ET effondré après un DGF / Devil Fist : session 95, ta suite après le crumple était notée « PAS vrai » à tort).
- En match, quand son combo finit comme un MORCEAU de l'un des tiens (démos, à 8 % près du % où tu l'as fait), il enchaîne ta suite : les morceaux de plusieurs démos se combinent (dthrow > EWGF, puis EWGF > nair > EWGF > nair, puis nair > devil fist > dbtilt > tsunami > EWGF > up smash...). Ceux qui finissent par un kill d'abord, les plus longs ensuite. L'infini reste prioritaire quand il atteint le kill seul.
- Le timing du nair après l'EWGF dépend de ce qui précède l'EWGF (« après dthrow > EWGF ce n'est pas le même timing ») : chaque démo note le coup d'avant ; le bot prend les démos du même cas (2 au moins), sinon toutes.
- Les combos démo démarrent maintenant à n'importe quel premier coup (dthrow compris).

## v130 : il rejoue TON geste pour l'EWGF > nair

- Labo 97 : même avec ton timing, le nair n'était jamais lancé : le planificateur exigeait que SON modèle valide le contact et le spike, et son modèle ne connaît pas ton fastfall avant le contact.
- Avec tes démos (celles du même cas : après rien, après dthrow...), après l'EWGF le bot rejoue ton geste tel quel : attente, dash vers lui de ta durée, saut complet pour décoller à ton moment après sa sortie de paralysie, stick qui suit sa position en l'air (sa DI), nair stick au neutre à ta frame du saut, fastfall à ton délai. Le journal écrit « EWGF > nair : TON geste ... ». La suite, une fois posé, se choisit ensuite comme d'habitude (et tes combos démo).
- Au rebord (moins de 25 unités pour Kazuya, 20 pour lui), et en match hors des % de tes démos (±10), comme avant.

## v131 : le dash et le placement suivent sa DI

- Le dash avant le nair n'a plus ta durée fixe : il est calculé sur la trajectoire prévue de l'adversaire (sa DI tenue comprise) pour finir ~8 unités en retrait de là où il sera au contact ; il ne couvre que ce que la dérive en l'air ne rattrape pas (« il fait le dash trop long »). Le journal note la distance prévue.
- En l'air, il ne vise plus l'adversaire lui-même mais un point 8 unités en retrait (de son côté) : la pointe du pied du nair (6 à 12 devant Kazuya) tombe sur lui. Il suit sa position frame par frame (sa DI réelle après sa sortie de paralysie).

## v132-v133 : DI in, ordre du labo, finisher

- En l'air, le placement garde l'adversaire 8 unités DEVANT Kazuya (son sens : il ne se retourne pas en l'air, la pointe du pied est devant) : sur une DI in, il recule au lieu de passer sous lui.
- Labo NAIR : EWGF > nair > EWGF aux bas % d'abord (20, 30, 10, 40, 0, 50), puis le reste (« le labo met à trop haut % »).
- Après la route d'un essai, la suite du combo suit d'abord tes combos démo (et les routes maîtrisées) — ton finisher DGF / Devil Fist > dbtilt > tsunami > EWGF > up smash — au lieu de la recherche habituelle (« il re-EWGF derrière au lieu de faire le finisher »).

## v134 : placement qui suit la DI, DGF bufferisé, 15 réglages

- EWGF > nair : de la première frame libre de Kazuya jusqu'à son saut, le placement suit SA position frame par frame (sa DI se voit dès sa sortie de paralysie) au lieu d'un dash de longueur calculée d'avance (« il va trop loin sur la DI in ») : il avance si sa DI l'éloigne, reste ou recule si elle le ramène, puis le saut complet, le nair à ton timing et ton fastfall.
- Le DGF après le nair est bufferisé pendant le lag d'atterrissage (bas tenu, puis A sur la première frame libre), comme toi ; le geste du nair ne finit plus par 14 frames neutres qui couvraient ce lag.
- Labo : 15 réglages (distance visée devant Kazuya 8 / 6 / 10, au sol +3 ; décalage de sortie de paralysie -2..+2), notés par % sur ce perso, le meilleur gardé ; les anciens réglages (dash / sans dash) sont oubliés. Il tourne en boucle sur toutes les routes : tu peux le laisser l'après-midi (DI du CPU au hasard dans le Training Modpack pour toutes les DI).

## v135 : le labo NAIR travaille tout

- Tes combos démo (bot coupé), side B / Devil Fist compris, deviennent des routes du labo, d'abord : la partie vraie de chacun (le crumple du DGF / Devil Fist compte), au % arrondi où tu l'as commencé (16 au plus, sans doublon). Le journal les liste au démarrage du banc.
- Puis toutes les routes du nair, puis toutes les autres routes du mode COMBOS (crouch jab, grab, utilt, tsunami, kill confirms...), en boucle.

## v136 : l'infini revient en premier

- v129 avait cassé l'infini : le suivi de tes combos démo passait avant lui, et un seul coup en commun (le dernier) suffisait : après un crouch jab, n'importe quelle démo contenant un crouch jab le remplaçait. Maintenant, après un crouch jab, l'infini d'abord (il n'en sort que si le bord arrive avant le kill), en match comme au labo ; tes combos démo ensuite, et seulement quand ses 2 derniers coups au moins sont un morceau d'une de tes démos.

## v137 : les routes du labo ne se cassent plus toutes seules

- Labo 102 : « crouch jab > crouch jab > EWGF » ratait à chaque fois : le repli de la v119 (une autre suite quand celle de la route ne part pas) se déclenchait dès que la suite n'était pas possible À CETTE FRAME (après le 2e crouch jab, l'EWGF ne l'est que quelques frames plus tard) : crouch jab > crouch jab > spinning demon. Repli retiré : la route attend sa suite.
- Tes combos démo passent vraiment en premier au labo NAIR (le tri par probabilité les remettait derrière).

## v138 : l'infini s'arrête au % de ton finisher

- L'infini sortait seulement si un kill garanti se voyait à 2 coups (EWGF > up smash aux hauts % : toujours le cas) ou si le bord arrivait avant le kill. Maintenant il sort aussi au % de TON finisher : la fenêtre de % où ton EWGF a lancé, dans tes démos, EWGF > nair > DGF / Devil Fist > ... jusqu'au kill (±4 %). Sortie en EWGF, puis ta suite (nair à ton timing, DGF bufferisé, finisher).
- Après cet EWGF, ta suite démo démarre bien (un morceau de démo qui commence par l'EWGF n'a besoin que de l'EWGF en commun).

## v139 : il prévoit le combo entier

- Nouveau : la carte des enchaînements CONNUS sur l'adversaire (réussite mesurée au labo par tranche de 20 % sur lui, et tes combos démo, vrais ou pendant le crumple) : à chaque coup du combo, il y cherche la meilleure route jusqu'à 6 coups (les 4 meilleures suites à chaque étape), avec la chance de chaque lien, les % que chaque coup ajoute et le kill au bout (up smash ~105 %, fsmash ~95, dsmash ~110, Devil Wings ~115, ajustés au poids). Il joue le premier coup de cette route (le placement et le timing restent calculés par la physique) puis recommence au suivant. Sans route connue assez sûre, comme avant.
- L'infini s'arrête dès que la carte voit, depuis le crouch jab, une route qui TUE à ce % (40 % de chances au moins), en plus du kill direct, du % de ton finisher et du bord.
- Plus le labo tourne, plus la carte est complète et sûre.

## v140-v141 : labo qui ne se bloque plus, DU seulement sûr, DI in

- Labo 103 : 20 minutes de vrais essais sur 2 h 10, puis bloqué 1 h 50 sur « DGF > tsunami > EWGF > up smash à 70 % » (le DGF de départ ne partait plus ; la route n'était abandonnée que si AUCUN essai n'avait été fait). Maintenant : 8 départs ratés = route laissée pour ce tour.
- Après le crumple (DGF / Devil Fist), le dragon uppercut seulement s'il tue même avec 8 % de moins ; sinon le confirm de base (tsunami > EWGF > up smash), favorisé.
- Placement en l'air : 3 frames d'avance sur sa trajectoire au lieu de 6 (DI in : il reculait trop, trop loin pour la suite après le nair).
- La suite du combo se joue aussi quand il ne peut pas agir sans être en hitstun (crumple...).

## v142 : le tsunami après le DGF

- Labo 103 : crouch jab x2 > EWGF > nair > DGF passait (4 liens vrais), puis le tsunami « dans le vide » 12 fois sur 12 : la fin du DGF était supposée à 40 frames, trop tôt ; le tsunami (puis l'EWGF, l'up smash...) était pressé pendant la fin du DGF et perdu. La fin du DGF est maintenant lue dans le jeu (comme le Devil Fist).

## v143 : ZR allume le labo même si le CPU est pris pour un humain

- Session 104 : le CPU du training (piloté par le Training Modpack) était reconnu comme « humain », et l'appui court sur ZR n'allumait le labo que contre un CPU. Il suffit maintenant que le bot ait la main.

## v144 : la suite après le nair, et la DI in

- Labo 105 : le nair touchait, puis « pas lancée : rien ne pouvait toucher à temps » à chaque fois : le modèle le croyait libre trop tôt après le spike (le hitstun du nair n'est pas recalibré en jeu). Quand une de tes démos montre une vraie suite après ton nair à ce % (10 % près), il est compté coincé 8 frames de plus : la suite (EWGF, WGF, DGF, tsunami...) part.
- Placement : jamais de recul (DI in : il reste sur place).

## v145 : pas de jab après le nair

- Tes démos contenaient des jabs (ratés) : « EWGF > nair > jab > jab » était une route du labo, et la carte des enchaînements pouvait proposer « nair > jab ». Les démos sont maintenant coupées avant le premier jab (routes du labo et combos suivis en match), et « nair > jab » n'entre plus dans la carte : après le nair, l'EWGF (ou WGF, DGF, tsunami).

## v146 : le nair après dthrow > EWGF

- Labo 107 : après dthrow > EWGF, il était à +25 de lui au contact, sans dash : le nair dans le vide 14 fois sur 15. La dérive en l'air ne rattrape en vrai que ~0.45 par frame : le dash (calculé sur là où il sera au contact) part juste avant le saut quand il est loin ; tout près (DI in), le placement qui suit sa position comme avant.

## v148 : le vrai confirm (sature), l'up smash sur sa DI

- Le confirm, c'est DGF / Devil Fist > dbtilt (« sature ») > tsunami > EWGF > up smash : les routes du labo le suivent (depuis l'EWGF, le Devil Fist, la fin de l'infini, et la fin seule) ; en match, après le crumple, le dbtilt passe d'abord, puis le tsunami, puis l'EWGF.
- Nouvelles routes : dthrow > EWGF > nair > EWGF > nair > DGF > confirm ; EWGF > infini (crouch jabs) > EWGF > nair > DGF > confirm.
- L'up smash après l'EWGF ne se décide plus pendant la paralysie : après sa sortie, sur sa vraie DI, et seulement quand il retombe.
- Ta démo ratée « nair > tsunami » sous 50 % est oubliée (démos coupées là, lien effacé du livre).

## v149 : dthrow > EWGF > nair > EWGF > nair > DGF > confirm à 0 et 10 % seulement (à 20 % le 2e nair peut spiker).


## v150 : l'EWGF après le nair à TON frame

- Labo 108 : l'EWGF après le nair sortait bien (bufferisé), mais touchait 17 frames après le nair ; le tien touche 23-26 frames après (démos) : trop tôt, il le ratait. Il attend maintenant ton délai (médiane de tes nair > EWGF) avant de lancer l'EWGF, toujours bufferisé s'il est encore dans le lag d'atterrissage.

## v151 : ton timing le plus récent

- Le timing copié de tes démos (décollage, frame du nair, dash, fastfall) se prend sur tes 10 démos les plus récentes du même cas : labo 110, après dthrow > EWGF, tu décolles à 11-14 frames de sa sortie de paralysie ; avec les anciennes démos le bot décollait à 16 (son nair touchait plus bas, il se posait 3 frames après au lieu de 9, et l'adversaire était à +12 : EWGF dans le vide).

## v152 : ta POSITION au nair, pas seulement ton timing

- Labo 111 : avec ton timing de saut (décollage plus tôt), son nair ratait 6 fois sur 8 ; avec l'ancien, il touchait mais la suite ratait : le timing seul ne suffit pas, il faut aussi où tu étais.
- Tes démos notent maintenant où il est devant / au-dessus de toi quand tu presses le nair, et combien de frames après le contact tu te poses (le journal : « il était à +x devant, +y au-dessus, posé n f après le contact »). Le placement en l'air garde cette distance (médiane de tes démos récentes du même cas) au lieu de ses réglages 6 / 8 / 10.

## v153

- Le nair suit tes démos **au même %** (±15 %) : à 45 %+ il ne passe plus au-dessus de l'adversaire.
- Les routes qui commencent par une chope (down throw) ne sont plus abandonnées : la chope compte comme le départ.
- Après DGF / Devil Fist / sature / tsunami, si le planificateur ne voit rien, le bot lance la suite de tes démos **à ton délai** (médiane des frames entre les deux coups). C'est ce qui manquait pour le sature et le tsunami (« pas lancée »).

## v154

- Labo 115 : le sature partait PENDANT le DGF, avant que le DGF touche. Le délai partait d'un vieux coup, et tout le combo était décalé d'un cran : sature pris pour un tsunami, puis EWGF trop tôt dans le vide. Maintenant la suite de tes démos attend que le coup d'avant ait vraiment touché, puis applique ton délai (69 / 37 / 37 f).
- L'EWGF raté après ce tsunami avait fait « apprendre » que Terry est trop bas dans cet état (plus d'EWGF tentés là). C'est effacé, et le bot n'apprend plus ça pendant un combo : en hitstun, un raté vient du timing, pas de la hauteur.

## v155

- Labo 115-116 : le bot restait planté. Le départ des routes de tes démos (DGF) n'était plus vu par le planificateur après le 1er essai, donc rien ne partait, et les positions étaient remises toutes les 3 s. Maintenant, si le départ n'est pas vu après 20 frames, il est forcé à la commande (en s'avançant à portée s'il le faut), et le journal l'écrit (« départ forcé »).

## v156

- Labo 117 : après un sature raté (Terry se relevait intangible), le bot attendait pour toujours la suite et l'essai ne finissait plus : « il a arrêté de faire des trucs ». Corrigé : la suite de tes démos ne bloque plus rien si le coup d'avant n'a pas touché pendant cet essai, ou si sa fenêtre est passée.
- La suite de tes démos est maintenant bufferisée : l'input part 2 frames avant ton délai, au lieu d'attendre en plus la fin du DGF, qui donnait 20 frames de retard.
- DI séparées, pour qu'il ne régresse plus :
  - sa DI est lue 6 frames après sa sortie de paralysie (aucune / in / out) et écrite dans le journal (« DI après l'EWGF : in ») ;
  - tes démos EWGF > nair sont classées par DI ;
  - le geste EWGF > nair suit sa DI frame par frame : il vise là où il SERA au contact, avec ta distance pour cette DI. Il dashe sur une DI out, marche ou reste sur place sur une DI in ou sans DI. Le dash à l'aveugle décidé pendant la paralysie, quand la DI n'est pas encore visible, est supprimé ;
  - le labo écrit le bilan par DI (« nairs passés par DI : aucune 4/6, in 1/5, out 3/7 »).

## v157

- Sa DI est lue dès la fin de la paralysie de l'EWGF, puis relue à chaque frame : sa vitesse horizontale moyenne depuis sa sortie. Le journal écrit la première lecture (« DI lue à la sortie de l'EWGF : out ») et chaque changement. Le geste EWGF > nair utilise cette lecture en direct.
- EWGF > up smash : plus de marche décidée d'avance. Jusqu'au bouton de l'usmash, Kazuya va là où Terry SERA au contact (sa DI relue chaque frame) : il dashe s'il est loin, dans les deux sens (demi-tour compris), marche s'il est près, et ne bouge plus quand il est dessous. L'usmash part à la même frame qu'avant. Le journal écrit « usmash après l'EWGF : il suit SA DI ».

## v158 : l'apprentissage de chaque DI à part

- **Visée du spike** : apprise séparément pour la DI aucune, in et out. Chaque nair en combo est noté sous la DI vue après l'EWGF, et la visée utilisée est celle de la DI en cours (le journal : « spikes par recouvrement : DI in : … »). L'ancien tableau, toutes DI ensemble, ne sert plus que tant qu'une DI n'a pas encore de mesure.
- **Distance du nair** : pour chaque DI, d'abord tes démos de cette DI. Sinon, la distance apprise au labo pour cette DI. Sinon seulement, le reste.
- **Réglage du nair choisi avant sa sortie** (quand sa DI n'est pas encore visible) : celui dont le pire taux, sur les trois DI comptées à part, est le meilleur. Une DI out bien réussie ne cache plus une DI in ratée.

## v159

- Labo 119 : DGF > sature > tsunami était jugé « pas vrai » (« déjà sorti du hitstun »), 0 réussi sur 12, alors que c'est ton confirm, et il est true. Après le sature, Terry est effondré : il ne peut pas agir, mais il n'est pas en hitstun. Le labo compte maintenant ces coups comme vrais (comme pour tes démos), et la route peut être maîtrisée.
- Le bair à la place de l'up smash : l'EWGF après le tsunami partait deux fois (celui du planificateur, puis celui de tes démos par-dessus). Kazuya était encore dans le 2e EWGF quand il fallait l'up smash, donc il sautait faire un bair dans le vide. La suite de tes démos ne part plus quand un coup est déjà lancé et pas encore jugé.

## v160 : EWGF > up smash qui suit vraiment la DI

- Labo 120 : sur une DI out forte (+2 par frame), le planificateur ne voyait aucun up smash possible (« pas lancée »), donc Kazuya ne bougeait pas du tout. Maintenant, si le planificateur ne trouve rien, le bot calcule sa chute (DI comprise) et prend la première frame où il redescend dans la zone de l'up smash : l'up smash part à cette frame, et Kazuya court sous lui jusque-là.
- Sur l'up smash qui avait tué, il dashait mais filait 7 unités trop loin (freinage, demi-tour juste avant le coup). Il prolongeait la vitesse d'éjection du début, qui retombe vite. Maintenant, loin du contact, il vise le point de chute calculé, puis sa position réelle (sa DI) à l'approche. Il lâche le stick quand son élan suffit pour s'arrêter sous lui.

## v161 : le confirm en macro

- Labo 121 : ton confirm est MAÎTRISÉ partout (DGF > sature > tsunami > EWGF > up smash à 75 % et à 0 %, 4 sur 4 à chaque fois). Il est maintenant joué en macro : après un DGF / Devil Fist, chaque coup part à TES délais (69 / 37 / 37 f), sans repasser par le planificateur, en match comme au labo. L'up smash reste calé sur sa chute et sa DI.
- Les routes du confirm (celles qui commencent par le DGF / Devil Fist, dont les « 0 to death » à 0 % qui venaient de tes démos faites à 0 %) ne sont plus labées : le temps va au nair, au down throw et à l'infini. Les routes EWGF > nair > DGF > … restent labées pour le nair, et leur fin se joue en macro.
- Down throw > EWGF > nair : maîtrisé (4 sur 4). Ce qui ne marchait pas, c'était la suite down throw > EWGF > nair > WGF tirée d'une de tes démos (un EWGF raté) : « pas lancée » 5 fois sur 5, d'où « rien après le nair ». Un WGF dans tes démos est maintenant joué en EWGF.

## v162 : le 2e EWGF (après le nair) bufferisé comme toi

- Labo 122, frame par frame, après down throw > EWGF > nair : le nair touche (f1492) et Kazuya se pose 9 f après, comme toi (8-9 f). Mais il attendait la FIN de son lag d'atterrissage pour commencer l'input : EWGF sorti f1511, contact f1517 = nair + 25. Terry sort du hitstun f1514 et met son bouclier f1515 : 3 frames trop tard, « dans le vide » 7 fois sur 7.
- Tes démos : ton EWGF touche nair + 22-23 f (14 f après ton atterrissage), parce que tu fais l'input pendant le lag et que l'EWGF sort à la première frame libre.
- Maintenant, posé après le nair, il fait l'input de l'EWGF pendant le lag d'atterrissage, avec le A calé pour être lu à la première frame libre (bufferisé). Jamais avant ton délai moins une frame. Le journal écrit « EWGF après le nair, BUFFERISÉ… contact prévu nair + n f, toi : +22 f ».

## v163 : l'EWGF après le nair, de plus en plus tôt jusqu'au true, puis gardé

- Labo 123 : l'EWGF bufferisé partait 7 f après l'atterrissage (le lag restant était lu à 0, donc il attendait ton délai). Contact à nair + 26, Terry au bouclier 1 frame avant.
- Maintenant, le délai entre son atterrissage après le nair et l'input de l'EWGF est appris :
  - il part de 6 f ;
  - à chaque raté, une frame plus tôt ;
  - dès qu'il est TRUE, le timing est gardé (sauvegardé sur la SD) ;
  - après 3 ratés de suite avec le timing gardé, la recherche reprend ;
  - arrivé à 0 sans succès, il repart de 8.
- Le journal écrit « EWGF après le nair, n f après l'atterrissage : raté / TRUE -> timing GARDÉ ».

## v164 : pourquoi rien n'était true, et le fastfall avancé

- Labo 124, trace frame par frame : contact du nair f651, Kazuya posé f660 (nair + 9), lag d'atterrissage f660-666, EWGF sorti f667 = sa PREMIÈRE frame libre (le buffer à 4 f était déjà parfait). Contact f674, sur le bouclier : Terry sort du hitstun f673. L'EWGF ne peut pas sortir plus tôt : c'est l'atterrissage, 1 frame plus tard que toi (nair + 8).
- Sous 4 f, l'input part trop tôt pendant le lag et sort en WGF (« EWGF bufferisé RATÉ : sorti WGF »). La recherche reste maintenant entre 3 et 5 f, à partir de 4.
- Bug corrigé : après un raté, il relançait un 2e EWGF dans le vide (contact « nair + 44 »), compté comme un raté : la recherche descendait 2 fois trop vite. Maintenant c'est un seul EWGF par nair.
- Fastfall après le nair : 2 frames plus tôt que ton délai (stick bas juste après le A), pour se poser plus tôt. Ton timing d'avant est gardé : si 4 nairs ratent de suite avec le fastfall avancé, il revient tout seul à l'ancien (sauvegardé, écrit au journal).

## v165 : deux catégories de nair

- « Le 2e nair n'a pas le même timing » : tes démos le montrent. 1er nair après down throw : décollage +15 f après sa sortie de paralysie, pas de dash. 1er nair d'ouverture : +17 f, dash 14 f. 2e nair (l'EWGF qui suit un nair) : +19 f, dash 15 f.
- Le bot les mélangeait. Tes démos du 2e nair étaient notées « ouverture » ou « EWGF », parce que le coup avant ton 2e EWGF n'était pas suivi pendant ta démo d'avant. Et le choix se faisait d'abord par %, toutes catégories confondues.
- Maintenant :
  - tes démos sont rangées dans leur catégorie en les retrouvant dans tes combos enregistrés (le journal l'écrit au chargement) ;
  - le geste prend d'abord la catégorie (jamais mélangée), puis le % dans cette catégorie ;
  - la distance au bouton du nair aussi ;
  - les prochaines démos notent correctement le coup avant ton EWGF.

## v166 : la bonne suite au bon %

- Labo 126 : down throw > EWGF > nair > EWGF > nair, tout true. Mais ensuite il refaisait EWGF > nair (3e nair à 72 %), puis un sature dans le vide, au lieu de ta suite : Devil Fist / DGF > sature > tsunami > EWGF > up smash.
- La cause : ta suite n'était prise qu'à 8 % près du % de ta démo. Son EWGF, usé à force d'être répété au labo, fait 12 % au lieu de tes 18 %. Après le 2e nair, il était à 59 %, toi à 70 % : ta suite était écartée. La tolérance passe à 15 %. Entre plusieurs suites possibles, celle qui mène au kill (ton 0 to death) reste choisie d'abord.

## v167 : la paralysie de l'EWGF selon son %

- « Il confond le timing du nair après down throw > EWGF et après un EWGF seul. » Les catégories de tes démos étaient bien choisies (après grab : décollage +15 f, après nair : +18 f). Mais ces délais comptent depuis SA VRAIE sortie de paralysie, alors que le bot calait son saut sur une sortie prévue avec la moyenne de toutes ses mesures (≈30 f, tous % confondus). Or la paralysie de l'EWGF dépend de son % : après down throw il est vers 22 %, sur un EWGF seul souvent plus haut. Le même délai tombait donc à un moment différent.
- Maintenant, la paralysie est apprise selon son % (mesures à 6 % près, sauvegardées) et le geste l'utilise. Le journal écrit chaque mesure avec son % (« EWGF à 22 % : paralysie n f … à ce % : r / a »).

## v168 : la distance du nair apprise par catégorie ET par DI

- « Pour le 2e EWGF > nair il n'arrive pas à suivre la DI. » La distance devant Kazuya au bouton du nair est maintenant apprise séparément pour chaque case : 3 catégories (1er nair, après down throw, 2e nair) × 3 DI (aucune, in, out), soit 9 cases, sans jamais les mélanger.
- Au labo, pour chaque case, il essaie les distances 6, 8, 10, 12 et 14 (2 fois chacune, en partant de celle de tes démos), puis garde la meilleure avec un peu d'exploration. En match, il prend la meilleure mesurée.
- Le DI est celle qu'il lit après l'EWGF. Chaque nair est jugé (touché ou raté) et rangé dans sa case. Le journal écrit « nair (2e nair, DI in) à distance 10 : TOUCHÉ | appris pour ce cas : 8 : 1/2, 10 : 2/2 ». C'est sauvegardé.

## v169 : la distance du nair trouvée devient une macro

- Dès qu'une distance touche au moins 3 fois sur 4 (4 essais au moins) dans une case (catégorie de nair × DI), elle est TROUVÉE : jouée en macro pour cette case, en match comme au labo. Il n'explore plus cette case.
- Le journal écrit « nair (2e nair, DI in) : distance 10 TROUVÉE (3/4) -> jouée en MACRO ». La table de la case marque « MACRO ».
- Sécurité : si la distance macro retombe sous 1 sur 2 (6 essais au moins), la macro est retirée et la recherche reprend.

## v170 : le finisher au bon moment, jamais un nair de trop

- Labo 129 : down throw > EWGF > nair > EWGF > nair, tout true. Mais ensuite il refaisait un 3e EWGF > nair (vers 72 %), puis un sature sans DGF vers 85 % : pas de confirm, pas de 0 to death. En Rage ou à plus haut %, ce 3e nair peut aussi spiker et casser le combo.
- Tes démos : après le 2e nair, TOUJOURS Devil Fist (31-32 f après le nair), jamais de 3e EWGF. Après le 1er nair, EWGF jusqu'à ~65 %, Devil Fist / DGF au-delà (83 %).
- Maintenant :
  - après le 2e nair, ou dès 68 % après un nair (58 % en Rage), c'est Devil Fist à ton délai (bufferisé), puis le confirm en macro (sature > tsunami > EWGF > up smash) ;
  - le journal écrit « finisher après le 2e nair à n % : devil fist > confirm » ;
  - en match comme au labo.

## v171 : le confirm jusqu'au bout au labo, et le Devil Fist calé sur l'atterrissage

- Labo 130 : après Devil Fist > sature, le labo croyait l'essai fini et remettait les positions. Terry, effondré, n'est plus en hitstun, mais il ne peut pas agir. Le tsunami > EWGF > up smash n'étaient donc jamais joués. Maintenant, l'essai continue tant qu'il ne peut pas agir.
- Devil Fist après le nair : parfois sur le bouclier. Il était calé sur ton délai (31 f), fait à 70 %. Le bot y est à ~60 %, où Terry sort plus tôt du hitstun. Maintenant, il est calé sur son atterrissage et bufferisé, avec la même recherche que l'EWGF : une frame plus tôt à chaque raté, gardé dès qu'il est TRUE. Le journal écrit « devil fist après le nair, n f après l'atterrissage : TRUE -> timing GARDÉ ».

## v172 : le finisher seulement s'il est TRUE, calculé sur son hitstun

- Labo 131 : Devil Fist (side B) après le 2e nair à 60-63 % : sur le bouclier à chaque fois. Son contact arrive 16 f après l'input, alors qu'une fois Kazuya posé et libre, Terry n'a plus que ~6 f de hitstun à ce %.
- Maintenant, le bot calcule si c'est true. Quand il se pose après le nair, il lit dans le jeu le hitstun restant de l'adversaire (valable pour tous les persos, à tous les %, Rage comprise), puis compare avec la frame de contact de chaque coup :
  - Kazuya est libre à la fin du lag d'atterrissage de son nair (7 f) ;
  - un coup bufferisé touche à cette frame + son startup ;
  - le DGF demande d'être accroupi d'abord (8 f de plus).
- Devil Fist ou DGF ne part que s'il est TRUE. Sinon il n'est pas lancé, et l'EWGF (plus rapide) prend la suite. Le journal écrit le calcul : « devil fist contact fX / son hitstun finit fY : pas true ». Il l'écrit aussi pour l'EWGF après le nair.

## v173 : les liens true calculés pour chaque perso

- La carte qui prévoit les routes entières (jusqu'à 6 coups, jusqu'au kill) ne connaissait que les enchaînements déjà vus : le labo et tes démos. Maintenant, elle reçoit aussi une table de liens TRUE SIMULÉS, calculée pour l'adversaire en face. Le calcul tourne en tâche de fond, hors combo, 2 liens par frame, environ 4 s en tout.
- Chaque lien est simulé par le planificateur lui-même, avec :
  - la physique du jeu pour son perso : poids, gravité, vitesse de chute ;
  - le recul et le hitstun à chaque tranche de 20 %, l'usure des coups et la Rage ;
  - la paralysie de l'EWGF mesurée à ce % ;
  - sa fuite la plus rapide (airdodge frame 3, etc.) ;
  - les hauteurs où un coup passe au-dessus de lui, et le fastfall / les sauts / les dashs de Kazuya pour le rejoindre.
- Chaque lien répond à une question : après le coup A, Kazuya libre à la fin de A, le coup B le touche-t-il avant qu'il puisse agir ?
- Départs simulés : crouch jab, tsunami, utilt, ftilt, dtilt, EWGF. Suites : EWGF, crouch jab, tsunami, sature, utilt, DGF, Devil Fist, dragon uppercut, up smash, nair, ftilt. Les crumples (DGF, Devil Fist, sature) restent tirés de tes démos et du labo.
- Ce qui est mesuré en vrai (labo, tes démos) passe avant le calcul. Le journal écrit la table quand elle est finie : « liens TRUE calculés sur terry (poids 108) : n liens : dftilt > EWGF (0/20/40 %) ; … ».

## v174 : le tsunami après le sature, l'up B quand l'up smash est trop court

- Labo 132 : les macros marchent (nair 20/20 en macro, Devil Fist seulement quand il est true).
- **Pas de tsunami après le sature :** effondré, Terry a un lag restant que le jeu montre, et la suite du combo n'était cherchée qu'en hitstun ou au sol sans lag. Il se relevait et tapait. Maintenant, effondré par ton coup (DGF, Devil Fist, sature), la suite du confirm part (en match aussi).
- **Saturé sorti en dtilt :** le Devil Fist fait passer Kazuya de l'autre côté. Le stick bas-arrière était orienté vers Terry au lieu du sens où Kazuya regarde vraiment, donc le jeu lisait « bas ». Le sature et le tsunami sont maintenant orientés selon le vrai sens de Kazuya.
- **EWGF dans le vide après un nair qui n'a pas spiké** (Terry envoyé à +30 en hauteur) : l'EWGF ne part plus si Terry sera hors de portée en hauteur au contact. La suite est cherchée autrement.
- **Up smash hors de portée après l'EWGF :** saut > up B (Devil Wings en l'air), sur sa vraie chute (DI comprise).

## v175 : les liens true précalculés pour TOUS les persos

- Les 89 fiches de matchup (poids, gravité, chute, fuite la plus rapide, armure, tech du footstool) sont intégrées au plugin (src/brain/kz/bodies.rs, généré depuis matchups/*.toml).
- En tâche de fond, hors combo, la table des liens true est simulée pour chaque perso du jeu : mêmes départs, mêmes suites, 8 tranches de %. Chaque perso fini est sauvegardé sur la SD (learned/liens_true.txt), donc c'est calculé une fois pour toutes.
- Contre un perso jamais affronté, ses liens true sont déjà connus dès le début du match. Le perso en face garde sa table en direct (Rage comprise), qui passe avant. Le journal écrit chaque perso fini (« liens TRUE calculés pour pikachu (poids 79, …, fuite frame 2) : n liens (12/89 persos) »).

## v176 : le sature n'est plus remplacé par le tsunami

- Labo 133 : après le DGF / Devil Fist, « input dbtilt RATÉ : sorti dftilt » : le sature sortait en tsunami. La v174 orientait le stick selon le sens de Kazuya au moment de la décision, mais Kazuya se retourne tout seul vers Terry à la fin du Devil Fist, avant que le jeu lise le stick : bas-arrière devenait bas-avant.
- Maintenant, le stick est orienté vers Terry. Si Kazuya est encore de dos, il attend son demi-tour avant d'appuyer.
- Le coup s'appelle « sature » partout (journal, README).

## v177 : tranches de 5 %, online, et le confirm qui va au bout

- Labo 134 : Devil Fist true, puis plus rien. La v176 attendait le demi-tour de Kazuya avant le sature, mais il ne se retourne pas tout seul, donc le sature ne partait jamais. Retour au stick orienté vers Terry sans attente (c'est comme ça que le sature passait en v172).
- Tranches de 5 % : la carte des routes et les liens true calculés passent de 20 % à 5 %, de 0 à 180 % (36 tranches par perso). Tes démos comptent à 10 % près de leur %, et le labo (mesuré en tranches de 20 %) remplit les 4 tranches de 5 % correspondantes. La table de tous les persos est recalculée à 5 % (nouveau fichier, version « liens2 »).
- Online : le délai d'input est mesuré en jeu et compensé partout. Le seul timing appris en local qui ne l'était pas, l'EWGF bufferisé après le nair (4 f après l'atterrissage avec 1 f de délai), part maintenant d'autant plus tôt que le délai est grand, pour être lu par le jeu à la même frame.

## v178 : le 2e nair true sur la DI out forte

- Labo 134 : le 2e nair ratait sur la DI out FORTE (Terry qui file à +1,5 par frame) : la distance gardée était celle de la DI out légère, et il airdodgeait. La macro « 12 » est tombée de 17/20 à 11/20 sans être retirée.
- La DI out forte (plus de 1,2 par frame vers l'extérieur) est maintenant une catégorie à part (« DI out forte »), avec sa propre distance apprise : il essaie 6 à 14 puis la garde en macro quand elle est trouvée. Il la suit frame par frame dès qu'elle se voit.
- Une macro qui retombe sous 3 sur 4 (8 essais au moins) est retirée et la recherche reprend (avant : sous 1 sur 2). Le but : true à chaque fois.

## v179 : pas de regrab après le down throw, CDC online

- À mi / haut %, après le down throw, il attendait l'airdodge de Terry puis le rechopait à l'atterrissage : ça ne marche pas. Après un lancer (ou dans les 150 frames après un coup), le grab est retiré des punitions d'atterrissage. Le DGF y est ajouté et passe en priorité : il couvre la tech et le relevé.
- CDC online : la boucle fermée attendait de VOIR l'accroupi avant d'enchaîner, ce qui coûte tout le délai d'input en ligne. Maintenant, les CDC s'enchaînent sans attendre dès 2 frames de délai (avant : 3), et la prévision s'enclenche après 2 CDC vus (avant : 4), pour la même cadence qu'en local.

## v180 : recovery mélangée

- « En désavantage il recover toujours pareil » : à chaque retour sur la scène, une façon est tirée au hasard, et le journal l'écrit (« recovery n°n : mélange … ») :
  - rebord bas : il descend sous le rebord avant son double saut ;
  - haut sur la scène : il ne cherche pas forcément le rebord ;
  - double saut tout de suite, l'up B en réserve (le retour d'avant) ;
  - airdodge vers la scène dès qu'elle est à portée.
- Les sécurités restent : double saut d'abord s'il est trop bas pour Devil Wings seul, jamais sous la scène, Devil Wings en dernier recours.

## v181 : inputs, Gates of Hell, neutral moins prévisible

- Bug d'input vu au match 136 : la punition de l'atterrissage d'un airdodge se relançait à chaque frame (DGF relancé 3 frames de suite, donc input cassé et jab sorti ; dash attack relancée 4 fois en 10 frames). Un coup lancé est maintenant mené jusqu'au bout.
- Back throw : quand le lancer voulu au grab est le back throw, le grab part en Gates of Hell (3, 2, 3 + grab), debout, hors Rage. Le journal écrit « grab -> GATES OF HELL ».
- Neutral : plus de dash attack en engagement (13 au match 136, punissables au bouclier). Elle reste en punition.
- Mixups : chaque engagement retient les 8 derniers coups joués. Un coup déjà montré dans les 4 derniers perd de la valeur (il s'y attend), un coup pas encore montré en gagne un peu. Le journal dit pourquoi : « mixup : nouveau coup, il ne l'attend pas (derniers : EWGF, grab, EWGF) ; il bloque souvent : grab / Gates plus probables ».

## v182 : l'infini depuis un EWGF

- « L'infini peut commencer d'un EWGF qui touche. » En match, un EWGF d'ouverture à bas % (avant le % de ton finisher, tiré de tes démos, 45 % par défaut) enchaîne sur crouch jab, puis sur l'infini. L'infini s'arrête au % où EWGF > nair > DGF > confirm ou EWGF > up smash tue.
- Seulement si l'infini est prouvé sur ce perso à ce % (labo INFINI) et s'il reste au moins 45 unités jusqu'au bord. Pas au labo NAIR, qui garde ses routes. Le journal écrit « EWGF d'ouverture à n % : crouch jab > INFINI ».

## v183 : le labo ne lab plus de faux combos

- Labo 137 : le labo commençait par des routes tirées d'enchaînements enregistrés pendant ton match (ta manette), qui ne sont pas des combos : « devil fist > crouch jab > crouch jab » (le Devil Fist le fait passer de l'autre côté, le crouch jab part dans le vide, refait en boucle) et « grab, dthrow > grab, dthrow > grab, dthrow ».
- Une route tirée de tes démos est maintenant écartée si elle a un grab ailleurs qu'au départ, ou si, après le DGF / Devil Fist, elle ne continue pas par la suite du confirm (sature, tsunami, EWGF, dragon uppercut).
- Une route de démo jamais réussie (0 sur 12) est bannie du labo pour de bon (sauvegardé). Le journal l'écrit.

## v184 : l'infini vers chaque kill confirm, au labo

- Nouvelles routes au labo NAIR, de 5 en 5 % :
  - crouch jab > EWGF > nair > DGF > sature > tsunami > EWGF > up smash, de 35 à 70 % ;
  - la même avec Devil Fist, de 45 à 70 % ;
  - crouch jab > EWGF > up smash, de 80 à 125 %.
- Une route maîtrisée à un % = le kill confirm y passe à coup sûr. La carte des routes et la sortie de l'infini s'en servent pour savoir à quel % quitter l'infini.

## v185 : le nair qui spike, pas qui touche

- Labo 138, trace : au contact du nair après le down throw, Kazuya est à 5 de hauteur et Terry à 17. Le nair touche avec le POING (vers le haut) au lieu de la pointe du pied (spike), Terry part en l'air, et l'EWGF ne peut plus suivre.
- Cause : le fastfall avancé de 2 frames (v164) faisait tomber Kazuya trop vite. Retour à ton timing de fastfall.
- Les distances du nair par catégorie et par DI sont maintenant jugées sur le SPIKE. Touché sans spike = raté (journal : « touché SANS spike (poing, vers le haut) : raté »). Les anciennes distances, qui comptaient le poing comme réussi, sont oubliées et réapprises.
- L'EWGF après le nair n'est plus bloqué par la prévision de hauteur de la v174, qui se trompait. Il ne l'est plus que si Terry est vraiment déjà haut et monte encore.

## v186 : le nair pressé à TA hauteur, pas à une frame fixe

- Labo 139 : les nairs après le down throw et les 2e nairs touchaient tous SANS spike. Trace, au bouton du nair : Terry était 10 au-dessus de Kazuya (6 à 10 selon l'essai). Dans tes démos qui spikent, il n'est qu'à 2-3 au-dessus (après down throw) et à environ -1 (2e nair). Le poing touchait donc, vers le haut, et « des fois il y arrive, des fois non » selon la hauteur où Terry se trouvait.
- Maintenant, le nair part quand Terry n'est plus qu'à TA hauteur au-dessus de Kazuya : médiane de tes démos qui spikent, pour la même catégorie de nair. La hauteur est anticipée d'une frame (le délai d'input). Il appuie au plus tard 10 frames après le moment prévu. Jusqu'au bouton, il suit toujours sa DI, et le stick est au neutre sur la frame du bouton (nair, pas fair). Le journal écrit « nair pressé quand il est à +n au-dessus de Kazuya (ta hauteur) ».

## v187 : retour au nair des versions où ça marchait

- Vérifié dans les journaux : en v170 (labo 130), l'EWGF après le nair était true 29 fois sur 38 ; en v185 (labo 139), 3 sur 8. La différence : la v185 avait remis l'ancien fastfall (3 f après le nair). Le fastfall avancé de 2 frames des v164-v176 revient.
- Le nair « à ta hauteur » de la v186, jamais testé, est retiré : le nair repart à la frame prévue, comme en v170.
- Le verdict « touché SANS spike » de la v185 était faux : le spike n'était mesuré que pour les nairs du planificateur, jamais pour ton geste scripté, donc tout était compté sans spike. Le spike est maintenant mesuré pour chaque nair qui touche (journal : « nair : SPIKE » / « PAS de spike »), et c'est lui qui juge les distances apprises.
- Gardé : l'EWGF après le nair n'est plus bloqué par la fausse prévision de hauteur de la v174 (cause du « il n'arrive plus du tout » au labo 138), et les faux combos des démos restent écartés.

## v188 : suivre la DI quand il n'en met pas

- Labo 140 (v187) : en DI out, le nair spike et l'EWGF qui suit est true à chaque fois. Les ratés sont tous sans DI : Terry finit 5 à 10 unités DERRIÈRE Kazuya, et le nair (devant) passe dans le vide.
- Corrigé :
  - sans DI et en DI in, Kazuya anticipe moins sa trajectoire (sa vitesse d'éjection retombe vite) : il ne passe plus sous lui. En DI out, rien ne change ;
  - en l'air, il peut reculer pour le garder devant lui (il ne se retourne pas en l'air). Au sol, toujours pas de recul ;
  - la DI est classée après 4 frames au lieu de 2. À 2 frames, sans DI, Terry part encore à +0,6 par frame et était lu « out ».

## v189 : les liens true de tous les persos se calculent aussi au labo

- Le calcul des liens true (le perso en face, puis les 89 persos du jeu, par tranches de 5 %) n'était appelé qu'en match, jamais au labo : il ne tournait pas pendant tes nuits de labo.
- Il tourne maintenant aussi au labo, entre les essais (pauses, ou rien en cours et l'adversaire libre).
- Ordre de grandeur : la table du perso en face prend ~20 s, puis ~10 min de calcul pour les 89 persos (environ 30 min de labo). Chaque perso fini est sauvegardé (learned/liens_true.txt) et le journal l'écrit (« liens TRUE calculés pour pikachu … (12/89 persos) »).

## v190 : le confirm enchaîné dans la macro, plus de DU après le nair

- Labo 141 (v188) : nair 29 spikes sur 32 toutes DI confondues, EWGF après le nair true 15 sur 15. Mais après Devil Fist > sature, le tsunami ne partait jamais : la suite de tes démos attendait le verdict du sature avant de lancer le coup suivant, puis la fenêtre passait.
- Maintenant, la macro du confirm s'enchaîne d'elle-même : une fois un coup du confirm lancé, le suivant (sature > tsunami > EWGF) part à ton délai dès que le précédent a touché, sans repasser par le planificateur ni attendre son verdict. L'up smash final suit sa chute comme avant. Le journal écrit « MACRO du confirm : … ». En match comme au labo.
- « Le dragon uppercut après le nair, c'est nul » : retiré de tes routes de démos, de la carte des routes et des suites de démos en match.
- Sécurité : la suite de tes démos ne part plus si Terry est hors de la scène ou bien plus bas que Kazuya (un Devil Fist avait été lancé avec lui 59 sous le bord).

## v191 : pas de finisher lent après un spike au sol, l'up smash dans la macro

- « Quand le nair spike, il tente side B ou DGF, pas true. » Spiké, Terry est plaqué au sol et peut tech, ce que son hitstun lu ne montre pas. Après un nair qui l'a spiké au sol, plus de Devil Fist ni de DGF : c'est l'EWGF qui suit (true 15 sur 15 au labo 141). Ailleurs, le finisher demande maintenant une frame de marge sur son hitstun.
- « Il ne fait pas l'up smash après le finisher. » La macro du confirm s'arrêtait avant l'up smash. Maintenant l'up smash en fait partie : après l'EWGF, il attend sa sortie de paralysie, suit sa chute (DI comprise) et part quand Terry redescend dans sa zone. Hors de portée : saut > up B. Journal : « MACRO du confirm : up smash sur sa chute ».

## v192 : corrections après la nuit 142 (8 h 20 de labo)

- Bilan de la nuit (v190, 6 153 essais) :
  - nair qui spike : 92 % (4 508 sur 4 912) ;
  - 23 distances de nair passées en macro ;
  - macro du confirm enchaînée (sature > tsunami > EWGF) : 888 fois ;
  - 389 kills ;
  - liens true calculés pour les 89 persos.
- DGF / Devil Fist après le nair : 1 208 DGF dans le vide (Terry en l'air, en airdodge), parce que la route du labo l'imposait sans vérifier. Ils passent maintenant par le finisher vérifié : true d'après son hitstun (une frame de marge), jamais après un spike au sol. Sinon rien n'est lancé, et la route apprend qu'à ce % ce n'est pas true.
- Timing de l'EWGF après le nair (true 69 %, le timing gardé changeait sans arrêt entre 3, 4 et 5 f) et du Devil Fist après le nair (52 %, de 2 à 7 f) : chaque délai a son compte true / essais. Il joue le délai au meilleur taux après 10 essais de chacun, et le journal écrit le tableau (« par délai : 3 f 20/30, 4 f 28/32, 5 f 15/30 »).
- Le labo compte maintenant les coups lancés par la macro (592 tsunamis notés « pas lancée » à tort).

## v193 : plus de lag au nair, ce que la nuit a appris est gardé, side B au lieu du DGF

- Lag au nair : à chaque verdict (nair, spike, EWGF, Devil Fist), il réécrivait tout le fichier appris (démos, livre des combos, liens, distances) sur le fil du jeu, plusieurs fois par combo. La sauvegarde est maintenant regroupée : au plus une toutes les 30 s, et jamais pendant un combo.
- « Il a labé toute la nuit, ça doit servir » : la v192 repartait de zéro pour les délais de l'EWGF et du Devil Fist après le nair (elle les réessayait tous). Elle reprend maintenant les taux mesurés pendant la nuit (EWGF : 4 f à 73 %, le meilleur ; Devil Fist : 2 f à 59 %) et joue tout de suite le meilleur. Les 23 distances de nair en macro, les inputs et le reste appris cette nuit étaient déjà gardés.
- « Remplace les DGF par les side B » : après le nair, plus de DGF, mais Devil Fist, dans les routes du labo, dans tes démos et dans le finisher en match. (Le DGF debout demande 6 frames accroupi : jamais à temps après le nair.)

## v194

- Session 143 : après un nair qui spike au sol, le finisher vérifié refusait bien le Devil Fist, mais la suite de tes démos relançait un DGF juste derrière. Après le nair, un coup lent (Devil Fist) ne part plus que par le finisher vérifié true.

## v195 : plus d'essais au hasard sur ce qui est connu

- Session 144 : il rejouait exprès des délais déjà mauvais (EWGF après le nair : « 3 f 4/4, 4 f 4/4, 5 f 0/4 », et il repartait à 5 f), parce que la v192 voulait 10 essais de chaque délai avant de choisir. Les taux de la nuit n'avaient pas été repris : la v192 avait déjà commencé un nouveau compte.
- Plus d'exploration des délais : il joue toujours le délai au meilleur taux. Les résultats de la nuit 142 comptent d'office (EWGF : 4 f, 266 true sur 364 ; Devil Fist : 2 f, 119 sur 201), plus ce qu'il mesure depuis.
- Distances du nair au labo : un essai d'une autre distance une fois sur 12 au lieu d'une fois sur 4. Les cases déjà en macro ne bougent pas.

## v196 : la suite du nair seulement quand elle est true

- Labo 145 (9 h 31, 8 430 essais, 133 kills) :
  - nair qui spike : 94 % (6 231 sur 6 627) ;
  - EWGF après le nair, selon son % : 97 % à 40-59 %, 78 % à 60-79 %, mais 8 % à 20-39 % (après le down throw). Cette nuit c'était déjà 10 % à 20-39 % : ce cas n'a jamais marché. Le labo y a juste passé plus de temps aujourd'hui ;
  - Devil Fist après le nair : 0 sur 296, toujours sur un Terry éjecté en l'air (28 à 59 au-dessus) : le nair ne l'avait pas spiké.
- Corrigé :
  - l'EWGF et le Devil Fist après le nair ne partent qu'après un SPIKE mesuré. Sans spike, rien n'est lancé ;
  - le Devil Fist demande en plus que Terry soit à sa portée en hauteur ;
  - l'EWGF après le nair ne part que s'il est true d'après son hitstun, avec une frame de marge. Le journal écrit « PAS true : pas lancé » ;
  - au labo, son EWGF répété est usé (12 % au lieu de tes 18) et son nair après le down throw touchait à 22 % au lieu de tes 28 %. Les routes au grab partent maintenant 6 % plus haut ;
  - le fastfall avancé ne revient plus tout seul à l'ancien après 4 nairs ratés (c'était arrivé au bout d'une heure, et il y était resté toute la session).

## v197 : le confirm après le 2e nair, l'up smash qui tue

- Match 146 (contre le CPU) : après le 2e nair à 85 %, rien. La règle de la v191 interdisait le Devil Fist après un nair qui spike au sol, alors que c'est ton 0 to death (2e nair > Devil Fist > confirm). Il a lancé un EWGF trop lent, qui est passé dans le vide. La règle est retirée. Restent : spike obligatoire, Terry à portée en hauteur, et true d'après son hitstun avec une frame de marge.
- EWGF > bair à 98 % alors que l'up smash tuait : après un EWGF, quand l'up smash tue à son % (à environ 105 % × son poids / 100, moins 8), l'up smash sur sa chute passe d'abord.
- Pas corrigé dans cette version : le neutral (un seul CDC réussi dans le match, il en tente peu) et la DI en désavantage (morts à 121 % et 125 %).

## v198 : l'infini en neutral, l'EWGF > up smash hors confirm

- « Le CDC ne marche plus » : les inputs du CDC marchent (dash 2 100 sur 2 113, backdash 469 sur 481) et il a fait 27 wavedashs au match 146. Mais il n'a lancé qu'UN crouch jab de tout le match, donc jamais l'infini (CJ > CDC > CJ). Son neutral préférait l'EWGF et le grab, et la règle anti-répétition de la v181 pénalisait le crouch jab.
- Maintenant :
  - le crouch jab et l'EWGF sont hors de la règle anti-répétition ;
  - un crouch jab qui touche à un % où l'infini est prouvé, avant le % de ton finisher, vaut l'infini jusqu'au finisher : il devient prioritaire en neutral quand il est à portée.
- EWGF > up smash hors confirm (v197) : n'importe quel EWGF qui touche à kill % enchaîne l'up smash sur sa chute, comme la fin de la macro du confirm.

## v199

- « Le crouch jab, c'est bien après un EWGF, pas en neutral » : le bonus de la v198 est retiré. L'infini part de l'EWGF qui touche à bas % (EWGF > crouch jab > infini, v182). Le crouch jab et l'EWGF restent hors de la règle anti-répétition.

## v200 : EWGF > up smash, SDI sur le jab de Terry

- « Il fait toujours EWGF > bair » : au match 147, l'up smash prévu à 114 % était remplacé par un bair par la re-vérification du combo (toutes les 4 frames, « meilleure suite sur sa vraie trajectoire »). Après un EWGF, plus aucun bair, fair ni uair à la place : l'up smash sur sa chute d'abord, l'aerial seulement si l'up smash ne peut pas toucher.
- Contre Terry : son jab mène au Power Dunk. Touché par un petit coup au sol (3,5 % ou moins), le bot fait son SDI VERS Terry pour en sortir, comme tu le fais (SmashWiki confirme que le Power Dunk après le jab s'évite au SDI). Le Power Dunk raté se punit ensuite comme toute fin de lag.
- EWGF dans le vide (3 au match 147) : lancé avec Terry 25 plus bas, Kazuya sur une plateforme. Un EWGF ne part plus si Terry est plus de 8 unités en dessous.
- Pas encore fait : le ledgetrap (le mode n'est presque jamais déclenché au match 147, Terry ne s'est pas accroché au rebord), le fair qui atterrit > grab.

## v201 : ledgetrap sur son saut, fair qui atterrit > grab

- Ledgetrap : son relevé, son roll et son attaque de relevé étaient déjà punis pile à la fin de son intangibilité (« punition de son relevé »), mais son SAUT du rebord n'était couvert par rien. Maintenant, anti-air dessus : up smash, utilt, dragon uppercut ou uair, choisi par le planificateur sur sa vraie trajectoire. Journal : « ledgetrap : anti-air sur son saut du rebord ».
- « Fair qui atterrit > grab, c'est true souvent » : après un fair qui le touche, si Terry est au sol en hitstun ou dans son lag, le grab part tout de suite (vérifié par le planificateur). Journal : « fair qui atterrit > grab ».

## v202 : sortie de l'infini, SDI sur toute la séquence, rebord au lieu de la zone rouge, laser après Gates of Hell

- Match 149 : infini crouch jab de 6 à 67 %, jusqu'au bord, alors qu'à 50 % EWGF > nair > confirm tuait. La sortie demandait au planificateur de valider l'EWGF après le crouch jab, et il ne le validait jamais (alors que crouch jab > EWGF est maîtrisé au labo). Dès 50 % (ou le % de ton finisher s'il est plus bas), la sortie en EWGF est forcée à sa première frame libre, puis le nair et le confirm.
- SDI contre Terry : vers lui sur toute la séquence jab 1 > jab 2 > Power Dunk (tout coup de 6 % ou moins au sol, ou tout coup enchaîné), pas seulement sur le 1er jab.
- Recovery : plus de retour « haut sur la scène » ni d'airdodge vers la scène, ce qui posait Kazuya en zone rouge. Il revient au rebord : bas sous le rebord, ou double saut tout de suite vers le rebord. Il ne retombe sur la scène que si Terry est loin de ce bord, ou s'il est très haut.
- Après un Gates of Hell : Devil Blaster (laser) vers Terry s'il est à distance (25 à 110 unités), avec un demi-tour d'abord s'il est dans le dos. Ça couvre ses options. Journal : « après le Gates of Hell : Devil Blaster vers lui ».

## v203 : up throw qui tue au rebord

- « L'up throw tue au rebord à partir de 140-150 % » : le modèle sous-estime son laser (au match 150, à 141 % et 157 %, il a fait un fthrow et un bthrow). Au rebord (Kazuya à moins de 35 unités du bord), dès 140 %, c'est l'up throw, sauf si un autre lancer tue déjà à coup sûr.
- Match 150 (contre le CPU) : 27 touches seulement, dont 3 EWGF et 3 grabs, presque tous à plus de 100 %. Les combos ne partent pas parce que le neutral ne place presque pas d'EWGF ni de grab à bas %. Ses 6 nairs étaient des nairs de neutral (au poing) qui n'ouvrent pas de combo. C'est le prochain chantier.

## v204 : un neutral qui cherche ses ouvertures

- Match 150 : une dizaine d'engagements seulement, 3 EWGF et 3 grabs touchés, presque tous au-dessus de 100 %. Les combos et l'infini ne partaient jamais, faute d'ouverture.
- L'EWGF et le grab valent maintenant ce qu'ils ouvrent, pas seulement leurs dégâts :
  - EWGF sous 100 % : l'infini jusqu'au finisher, ou EWGF > nair > confirm ;
  - grab sous 25 % : down throw > EWGF > nair ;
  - grab dès 140 % : l'up throw qui tue au rebord.
  Le bonus est pondéré par sa chance de toucher : sur un bouclier, il compte peu.
- Rythme : une tentative toutes les 6 à 24 frames au lieu de 14 à 36. Il cherche ses ouvertures plus souvent.

## v205 : combos selon le placement, punitions plus réactives

- Placement : près d'un bord (moins de 60 unités), ou haut sur la scène, Terry meurt plus tôt. La carte des routes, la sortie de l'infini vers une route qui tue, et l'up smash après l'EWGF jugent le kill comme s'il avait jusqu'à 25 % de plus. Au bord, il part plus tôt sur la route qui tue.
- Punitions : quand la fin de lag de Terry n'est pas connue avec certitude, 1 frame de marge au lieu de 3, et des punitions jusqu'à la frame 20 au lieu de 16. Il punit dès 2 frames de lag restant au lieu de 4. (Son délai de réaction est déjà à 0 frame.)
- Liens true des 89 persos : calculés et sauvegardés pendant la nuit 142 (tranches de 5 %). La carte des routes les utilise contre n'importe quel perso.

## v206 : le tsunami n'est plus annulé, plus d'aerial après l'EWGF, recovery au rebord

- « Sature > EWGF en oubliant le tsunami » (match 151) : la macro lançait bien le tsunami, mais 4 frames plus tard la re-vérification du plan croyait Terry « sorti du hitstun », alors qu'il est effondré après le sature, et l'annulait. Le neutral relançait alors un EWGF dans le vide. Effondré, il n'est plus jamais considéré comme libre.
- « Sature > tsunami, c'est toujours true sur Terry » : la chaîne du confirm est figée dans le code (DGF / Devil Fist > sature > tsunami > EWGF > up smash), au lieu d'être déduite de tes démos (des enchaînements enregistrés en match pouvaient la fausser).
- « Il continue les EWGF > bair » : après un EWGF, plus aucun bair, fair ni uair, sauf s'il tue à coup sûr. L'up smash sur sa chute, ou rien.
- Recovery (match 151) : en « retour bas », il tenait le stick vers le bas, et ça empêche d'attraper le rebord. Il passait dessous, double saut trop bas, sous la scène, puis up B puni. Maintenant, il descend jusqu'au niveau du rebord en se rapprochant, sans stick bas sous la hauteur 15, et le jeu lui fait prendre le rebord. Il ne revient sur la scène que si Terry est à plus de 70 de ce bord, ou s'il est très haut.

## v207-v208 : labo Ferps tech

- Nouvelles missions au labo NAIR : EWGF qui envoie Terry sur une plateforme, puis la suite du match (le planificateur choisit le Ferps tech pour monter sur la plateforme au plus vite et le suivre). Réussi = Kazuya posé sur la plateforme avec Terry dessus ou tout près. Le journal note aussi s'il l'a retouché derrière.
- Paramètres testés : 5 positions de départ (décalage de Kazuya -30, -15, 0, +15, +30) × 4 % (40, 60, 80, 100), soit 20 missions.
- Chaque résultat est rangé sous la DI vue (aucune, in, out, out forte), jamais mélangé. Une mission n'est FINIE que quand chaque DI a au moins 4 essais (80 essais au plus si une DI ne sort jamais). Le journal écrit le tableau par DI à chaque essai et à la fin (« FINI à 60 % : … | par DI : aucune 3/4, in 2/5, out 4/4, out forte 1/4 »).
- Sur une scène à plateformes, ces missions passent en premier au labo NAIR. Sans plateforme (Destination Finale), elles se ferment tout de suite.

## v209 : Ferps tech labé PAR MAP

- Les plateformes n'ont pas la même hauteur d'une map à l'autre : les résultats Ferps (5 départs × 4 % × 4 DI) sont
  maintenant rangés par map ET par DI, et sauvegardés dans le fichier d'apprentissage (`ferps`), donc gardés d'une
  session à l'autre.
- Une mission déjà finie sur la map en cours n'est pas refaite. Quand les 20 missions sont finies sur une map, le journal
  écrit « FERPS TECH FINI SUR … | maps encore à faire : … » (Battlefield, Small Battlefield, Smashville, Town and City,
  Pokémon Stadium 2, Hollow Bastion ; ni Kalos ni Yoshi's Story ; Final Destination n'a pas de plateforme), le bot clignote
  et passe aux routes du nair.
- En match : le Ferps tech n'est plus tenté sur une map, à un % et une DI où le labo a prouvé qu'il rate (8 essais au
  moins, moins de 35 % de réussite). Sans mesure, il reste permis (le planificateur lit la hauteur des plateformes).
- Changer de map tout seul n'est pas possible : le hook de la manette ne marche qu'en combat, pas dans les menus.

## v210 : retours du match (CJ, rage drive, zone rouge, DU, GoH, footstool, ledgetrap)

- CJ après l'EWGF : le plus tôt possible, et jamais plus de 16 frames après la fin de l'EWGF (match 153 : prévu 30 à
  42 frames après, en crouch dash cancel jusqu'à lui, il airdodgeait). La règle v49, qui le faisait passer sous lui pour le renvoyer vers le centre,
  retardait le crouch jab ; elle ne compte presque plus après l'EWGF.
- Rage Drive à l'input : sa fiabilité reprend celle du dragon uppercut (même geste 623 + A tenu) tant qu'elle n'est pas
  mesurée. Elle vaut plus que le grab en Rage, et elle est essayée d'abord dans chaque punish au grab quand elle tue.
- Zone rouge : quand il attend près du bord, Kazuya reste dehors (6-10 du rebord) pendant le double saut et le Devil
  Wings, pour prendre le rebord en redescendant au lieu de dériver sur la scène devant lui. Retour sur la scène
  seulement s'il est à plus de 95 du bord (avant 70 : dash + Power Wave couvrent 70).
- Dragon uppercut : seulement s'il tue (lectures, punitions, ledgetrap). Le DU à travers un coup (intangible) reste.
- Gates of Hell : un grab où le Gates of Hell tue (rebord dans le dos) part en Gates of Hell avant tout lancer (plus d'up
  throw à la place).
- Footstool en match : seulement quand aucune suite ne touche, et jamais à kill %.
- Ledgetrap : à 20-32 du bord (avant 16-28), hors de portée de l'attaque de relevé et du saut + aerial. Edgeguard tant
  qu'il a ses options : à 20 du bord (avant 10).

## v211 : le bouclier contre Terry sort et tient

- Match 153 : la plupart des gros coups encaissés (15 à 33 %) l'ont été alors que la décision était « bouclier : son coup
  arrive », pendant un dash, un backdash ou un crouch dash. Le bouclier n'était levé qu'une frame, puis le plan d'avant
  reprenait.
- Bouclier TENU jusqu'à la fin de son coup (dernière frame active + 3), avant tout le reste hors combo.
- La défense sur réaction passe avant les déplacements en cours (dash, crouch dash, recheck), dès qu'il attaque.
- Ses coups qui avancent sont vus de loin : distance au contact = distance actuelle moins ce qu'il parcourt (sa vitesse
  vers Kazuya × frames avant le coup, + 55 pour un spécial côté (Burn Knuckle, Crack Shoot), + 30 pour un spécial bas
  (Power Dunk), + 25 pour une dash attack).

## v212 : vraies parties en boucle (Versus 3 vies 7 min contre le CPU Terry)

- Nouveau module `rematch.rs` : la lecture de la manette dans les menus (nn::hid : GetNpadState(s) FullKey / Handheld /
  JoyDual, cherchées par leur nom au lancement) est détournée. Pas armé : rien n'est changé.
- Enregistrement TOUT SEUL : chaque fois que tu passes d'un match au suivant (de l'écran des résultats au « GO », moins
  d'une minute), ce que fait ta manette (boutons et stick, au temps près) est gardé sur la SD (`rematch.txt`, relu au
  lancement). Aucune séquence spéciale à faire.
- Bouclier + saut + croix gauche pendant un match : revanche auto armée (et mode automatique allumé) : à chaque fin de
  partie, le bot rejoue ta dernière séquence. Parties en boucle, sans toi.
- Si la partie n'est pas relancée 8 s après la fin de la séquence (chargement plus lent), le dernier bouton de ta séquence
  est tapé toutes les 3 s.
- Si tu touches la manette pendant le rejeu, il s'arrête et la main te revient. Il ne touche jamais une manette non branchée.
- Journal : « revanche auto : séquence enregistrée … », « partie n°N relancée par le bot ».

## v213 : retours du match 154 (true d'abord, anti-air EWGF, revanche auto)

- Revanche auto : au match 154, la séquence s'est bien enregistrée toute seule (43 changements, 45 s), mais le rejeu
  s'est coupé tout de suite (un appui pendant l'écran de victoire). Il ne s'arrête plus que si tu TIENS un bouton 1,5 s.
- True d'abord : après l'EWGF, une suite au sol (crouch jab, dftilt, utilt, ftilt, dbtilt) qui n'est pas dans la table
  des liens true calculés sur lui à ce % n'est plus jouée. Match 154 : EWGF > CJ à 56 %, pas true sur Terry, airdodge.
  Le crouch jab après l'EWGF seulement sur lui au sol, sauf de 0 à 20 % avec peu de rage (« true de 0 à 20 % »).
- Dragon uppercut : seulement s'il tue, partout (le planificateur lui-même : punitions, après les CDC, combos).
- Anti-air : l'EWGF d'abord s'il le touche (anti-air et saut du rebord au ledgetrap), les autres coups ensuite.
- Bair « sans raison » : une aerial de punition qui ne tue pas seulement si elle touche dans les 16 frames (match 154 :
  bair prévus 30 à 33 frames à l'avance).
- GoH au lieu du back throw : rebord dans le dos dès 80 %, plus de grab (souvent en dash, donc bthrow) : le Gates of Hell.
- Footstool : encore en l'air au-dessus de lui qui tombe : nair (fastfall) sur sa chute, puis la suite au sol. Nouvelle
  route nair > Rage Drive en Rage.
- 2-frame au dsmash : il remonte vers le rebord (en dessous, il monte, à moins de 18 du bord) : dsmash lancé pour sortir
  quand il l'attrape (15 à 18 frames avant).
- Désavantage : plus de zigzag ni de dérive nulle, une direction tenue jusqu'au sol, à fond ; l'airdodge part en diagonale.
- Recovery : haut (plus de 30) et le rebord atteignable en dérivant (35 près) : il dérive d'abord et garde le double saut
  pour le bas (match 154 : double saut à 165 de haut, puis 255).

## v214 : Power Wave, ledgetrap, SDI

- Power Wave : match 154, wavedash vers Terry de 70 à 95 de loin, saut ou bouclier décidé 5 à 13 frames avant le contact,
  touché à chaque fois. Le jumpsquat de Kazuya dure 7 frames : il était à peine décollé. Projectile au ras du sol : SAUT
  COMPLET vers lui quand il arrive dans 15 à 23 frames, même au milieu d'un wavedash. Il passe au-dessus et retombe plus
  près de Terry. Même timing pour les autres projectiles bas.
- Ledgetrap : à 22-26 du bord (avant 20-32 ; match 154 : à 27, punitions de l'attaque de relevé en dftilt 35 frames
  après), position changée toutes les 1,5 à 2,5 s seulement. Placé : debout, tourné vers le rebord, immobile (EWGF debout,
  l'input le plus sûr), plus de danse au moment où il se relève.
- SDI : un coup inconnu (souvent ses spéciaux) n'est plus traité comme un jab (avant : SDI vers lui, dans le coup).
  Contre Terry, coup fort ou inconnu (Power Geyser, Buster Wolf, Burn Knuckle, Crack Shoot) : SDI pour sortir, loin de lui
  et vers le haut (vers le centre dos au vide). Jab et Power Dunk : SDI vers lui, comme avant. En l'air dans un
  multi-coups : SDI vers le bas et loin de lui pour en tomber (vers la scène hors de la scène).

## v215 : retours du match 155 (tsunami, rebord, Rage Drive input, revanche toute seule)

- Tsunami oublié après le sature (2 fois au match 155) : le dftilt de la macro était pressé pendant la fin du dbtilt,
  puis un EWGF de neutral partait 4 frames après par-dessus l'input en attente. La macro attend maintenant que Kazuya soit
  libre (le bouton sur sa première frame libre), et rien ne passe avant. Devil Fist > sature > tsunami > EWGF > usmash va
  au bout : le DF tue.
- Rebord : aucun choix de relevé de tout le match (matchs 154-155). Accroché, Kazuya est sous le niveau de la scène :
  il était classé « désavantage », et la recovery tenait le stick vers la scène (= relevé neutre à chaque fois). La phase
  rebord passe maintenant avant : relevé, roll, saut, attaque, lâcher + double saut, en mixup appris.
- 0 to death, nair trop tard : tes démos récentes (dthrow à 28 %) avaient changé le fastfall de toutes les catégories
  (1 frame après le nair au lieu de 3, celui des versions où ça marchait). Plus jamais moins de 3.
- EWGF > up B : l'up B du sol est refusé après l'EWGF, saut d'abord (Devil Wings en l'air).
- EWGF > nair > nair dehors : double saut et Devil Wings en réserve, lui en hitstun à moins de 40 : la suite du combo
  (le 2e nair) avant la recovery.
- Désavantage, « il retombe tout droit » : hors hitstun, à plus de 40 de lui, il ne dérivait pas du tout. Une direction
  tirée (loin de lui 55 %, vers le centre 30 %, vers lui 15 %), tenue à fond, jamais vers le vide.
- Rage Drive à l'input : elle est dans les punitions d'atterrissage et le corps à corps. Un grab qui part en Rage alors que
  la Rage Drive à l'input tue part en Rage Drive à l'input (match 155 : la seule Rage Drive était celle du grab).
- Approches : wavedash 40 %, marche 20 %, dash dance 15 %, saut complet vers lui 10 %, attente 15 %, retiré toutes les
  ~1 s (match 155 : 147 wavedashs, 2 dash dances).
- Revanche auto : contre le CPU avec le mode automatique, elle se fait toute seule, sans raccourci (match 155 : armée puis
  coupée tout de suite, le raccourci pris deux fois). Coupée si tu tiens un bouton 1,5 s, ou par le raccourci.

## v216 : tsunami verrouillé, labo Ferps réparé, retours du match 157

- Tsunami après le sature : au match 157, le dftilt de la macro partait, puis 1 frame après un EWGF de neutral passait
  par-dessus (Kazuya encore dans le sature). Verrou : tant que le coup de la macro n'est pas sorti (20 frames au plus),
  rien d'autre ne part, et il est réappuyé dès que Kazuya est libre.
- Labo Ferps : le drapeau de réussite valait la distance de départ (tout essai où Kazuya touchait une plateforme comptait
  réussi), et le départ décalé de -30 sur Small Battlefield tombait hors de la scène (« ZR le fait apparaître sur la
  plateforme »). Départ à 25 des bords au plus, Kazuya descend d'une plateforme avant l'essai, drapeau remis à zéro.
- Après le Ferps, à haut % (80 et plus), sur lui posé sur la plateforme : utilt puis EWGF d'abord.
- EWGF > up B : seulement sur un saut complet.
- Gates of Hell seulement dès 80 % (ou s'il tue) : à bas %, le grab (down throw > 0 to death).
- EWGF > up smash : la première frame où il est à portée (en montée aussi), plus seulement quand il redescend.
- Recovery : juste sous le rebord (à 0,5-3 du bord, jusqu'à 24 sous lui), il n'est plus poussé dehors : il attrape le
  rebord (match 157 : « j'attrape le rebord » puis « sous la scène : je ressors » en boucle).

## v217 : après le Ferps, side B (utilt à haut %)

- Lui posé sur la plateforme après le Ferps tech : Devil Fist (side B) sous 80 %, utilt dès 80 % (puis utilt > EWGF et le
  kill). Bonus de route +8 pour l'un ou l'autre, et nair > Devil Fist devient une suite permise.

## v218 : up smash de la macro, tsunami à ton délai, CJ à bas %, neutral CDC, Power Dunk, labo SBF

- EWGF > up smash : au match 159, l'up smash était lancé puis remplacé 1 frame après (« suit sa DI : bair / devil wings
  au lieu de usmash qui ne touche plus »). L'up smash après l'EWGF suit déjà sa DI lui-même : il n'est plus jamais
  remplacé ni annulé par la revérification.
- Tsunami « trop tard, pas true » : l'attente « Kazuya libre » de la v215 le retardait. Le bouton part à ton délai
  (bufferisé) ; le verrou de la v216 empêche tout autre coup de passer par-dessus et le réappuie s'il ne sort pas.
- EWGF à bas % : de 0 à 25 % avec peu de rage (Kazuya sous 70 %), EWGF > crouch jab d'abord (plus d'EWGF > nair > EWGF
  pas true à 0 %), même près du bord (20 de place suffisent).
- Neutral : « dès qu'il bouge, CDC spammés très vite, des dash back parfois » : CDC enchaînés 80 %, dash arrière 12 %,
  attente 8 %. Moins de coups inutiles : valeur attendue d'au moins 2 pour engager (avant : -0,5 au corps à corps).
- Power Dunk (tiger knee) : plaqué au sol par Terry à moins de 30, tech roll loin de lui ; à terre collé à lui, roll
  loin de lui.
- Labo sur Small Battlefield : départ à 40 des bords (sinon il voulait passer de l'autre côté du CPU et restait bloqué),
  CPU remis au sol toutes les secondes s'il est sur une plateforme.

## v219 : EWGF > CJ de 0 à 13 %

- EWGF > crouch jab seulement de 0 à 13 % (son % avant l EWGF, peu de rage), comme tu l as mesuré.

## v220 — labo : le CPU n'apparaît plus dans le vide

- « Terry apparaît en tombant dans le vide » : la remise en place du labo gardait l'écart voulu
  (jusqu'à 40) même quand Kazuya partait près d'un bord (départs Ferps décalés de ±30), donc le CPU
  était posé hors de la scène. Désormais les deux combattants restent sur le sol principal, à 15
  des bords ; si le CPU sortirait, Kazuya recule d'autant (l'écart est conservé), et une hauteur
  aberrante (> 6) est remplacée par le sol (0).
- Conseillé : laber sur Hollow Bastion (plus de place).

## v221 — labo : remises suivantes au bon endroit ; Ferps > RAR nair > side B

- « Le premier était au bon endroit mais pas les suivants » : après la Ferps, Terry restait sur la
  plateforme de Hollow Bastion et chaque remise en place (toutes les secondes) échouait : un
  combattant posé sur une plateforme reste collé à son sol. Maintenant, s'il est en hauteur, il
  est décroché du sol (en l'air), posé juste au-dessus du sol principal et retombe.
- « Il fait pas de RAR nair puis side B » : Kazuya sur une plateforme après la Ferps peut faire un
  RAR nair (avant : RAR réservé au bair), favorisé sous 80 %, puis Devil Fist (side B) derrière le
  nair sous 80 %.

## v222 — la Ferps tech commence par un RAR

- Correction de la v221 (mal comprise) : le RAR n'est pas un coup sur la plateforme, c'est le
  début de la Ferps tech. SmashWiki : demi-tour, « usually with a RAR », puis double saut + nair
  tout de suite (la montée est coupée), puis fastfall sur la plateforme.
- Le planificateur modélise maintenant la Ferps « vers lui » comme : dash 2 frames vers lui,
  demi-tour 1 frame (stick à fond à l'opposé), saut tenu tout le jumpsquat (l'élan du dash
  continue, dos à lui), double saut, nair, fastfall. Le nair part donc dos à lui. La variante
  « montée droite » (stick au neutre) reste possible.
- Retiré : le « RAR nair sur la plateforme » de la v221. Gardé : Devil Fist (side B) favorisé
  derrière le nair de la Ferps, sous 80 %.
- Les tests du simulateur (tools/sim_check) ne compilent plus depuis le module rematch (stubs
  manquants) : non lancés.

## v223 — up B si l'EWGF l'envoie dehors ; enregistrement de tes Ferps tech

- « Utilt > EWGF > up smash : pas toujours la place pour l'up smash si l'EWGF l'envoie dehors,
  alors up B » : l'up smash après l'EWGF ne vise plus que les frames où Terry retombe au-dessus de
  la scène (4 des bords). Sinon : saut > up B (Devil Wings) sur sa trajectoire. La macro du
  confirm ne s'arrête plus quand Terry sort de la scène après l'EWGF : elle passe à l'up B.
- Tes Ferps tech (bot coupé) : après chacun de tes EWGF qui touche, 75 frames sont notées (ton
  stick et tes boutons bruts, l'état de Kazuya, vitesse verticale, orientation, position de Terry),
  avec le verdict : posé sur une plateforme ou raté. Le tout dans le journal (lignes « ferps ») et
  dans ultimate/kazuyabot/ferps_demos.txt (réussis comme ratés).

## v224 — Ferps calée sur tes essais ; couverture des techs

- Tes 4 essais de Ferps (ferps_demos.txt, Hollow Bastion, 88 et 111 %) : dash bufferisé pendant
  la fin de l'EWGF (~4 frames), demi-tour, saut pendant le demi-tour, double saut 2-3 frames après
  le décollage, nair 3-4 frames après. Le seul raté : le double saut 1 frame trop tôt (sommet
  24.5 sous la plateforme à 25.2 ; réussis : 25.8 et 26.6). C'est bien la hauteur du double
  saut qui décide (calculée par le planificateur). Le dash du RAR passe de 2 à 3 frames.
- « Il peut ne pas tech, tech sur place, tech roll in / out : le bot doit couvrir » :
  - tech raté (à terre, plus intangible) : coup au sol tout de suite (dftilt, dtilt, crouch jab,
    ftilt ; dsmash dès 90 %) ;
  - tech roll in / out et roll de relevé : la longueur de chaque roll est apprise (journal :
    « roll de tech / relevé mesuré »). Kazuya va là où le roll le pose (à 9 devant) et la punition
    part à la fin de son intangibilité, sur la position de FIN du roll (avant : sur celle du
    début) ;
  - tech sur place et relevés sur place : Kazuya reste à 9, même punition ; attaque de relevé :
    il reste à 16.
  - Les relevés (sur place, roll, attaque) sont maintenant dans la punition de fin
    d'intangibilité.

## v225 — la Ferps de ta démo ; side B vers son roll

- Labo 166 (v224) : 0 Ferps sur 30. Après l'EWGF, le labo ne faisait pas de Ferps : la suite
  « EWGF > nair » de tes démos prenait la main (dash, saut complet, nair), et il ne montait jamais.
- La Ferps est maintenant TA démo (tes essais réussis de ferps_demos.txt), frame par frame depuis le
  contact de l'EWGF :
  - +22 stick vers lui (dash bufferisé, dash à +27) ;
  - +29 stick à l'opposé (demi-tour) ;
  - +31 saut pendant le demi-tour, tenu 6 frames (décollage +39) ;
  - double saut j frames après le décollage ;
  - nair 3 frames après le double saut, stick au neutre ;
  - chute sans fastfall.
- j règle la hauteur, par map. Tes essais : sommet = hauteur au double saut + 20.2. Avec j = 1 :
  24.5, raté (plateforme à 25.2). Avec j = 2 : 25.8 et 26.6, réussis. Le bot prend le plus petit j
  qui dépasse la plateforme visée.
- Si Kazuya n'est pas sous la plateforme (départs décalés du labo), il dérive vers elle pendant le
  saut, juste ce qu'il faut. Plus de 22 unités : pas de Ferps.
- Même Ferps en match, quand l'EWGF l'envoie sur la plateforme.
- « Après la Ferps, side B vers là où il roll » : Kazuya posé sur la plateforme et lui qui tech,
  roll ou se relève dessus : Devil Fist vers la position de fin de son roll, qui touche juste
  après son intangibilité. En attendant, il reste sur place (pas de déplacement qui le ferait
  tomber).

## v226 — Ferps : hauteur corrigée, sa DI décide

- « Il ne saute pas assez haut, il double saute trop tôt » : labo 167, toujours « double saut 1 f
  après le décollage » (ton essai raté). L'écart des plateformes (0.9) était retiré deux fois :
  plateforme visée à 24.3 au lieu de 25.2 sur Hollow Bastion. Corrigé, avec 0.6 de marge : double
  saut 2 frames après le décollage sur Hollow Bastion, comme tes réussis.
- « Il doit regarder la DI avant de choisir » : pendant la Ferps, dès que sa DI est lue (après sa
  paralysie, avant le double saut), sa chute prévue (DI comprise) est vérifiée. Si elle ne le
  pose pas sur la plateforme, la Ferps est abandonnée (Kazuya est en saut complet) et le combo
  normal reprend la main. Journal : « Ferps ABANDONNÉE : sa DI (…) ne le pose pas sur la
  plateforme » ou « sa DI le pose bien sur la plateforme ». En match comme au labo.

## v227 — labo Ferps : la suite après la Ferps ; CPU vraiment remis au sol

- Labo 168 : Ferps réussie 2 fois sur 2 (DI out), mais rien après : au labo, la suite sur la
  plateforme (side B vers son tech / roll) n'existait qu'en match. Le labo Ferps la joue
  maintenant (tech_cover) dès que Kazuya est posé : Devil Fist vers la fin de son roll, juste
  après son intangibilité ; coup au sol sur un tech raté.
- « Après, Terry apparaissait direct sur la plateforme » : 3 remises de suite, Terry toujours en
  haut. Il est maintenant décroché du sol (attache au sol coupée, correction en l'air), et la remise
  est refaite chaque frame tant qu'il est en hauteur (30 frames au plus ; sinon le journal le dit).
- Sur la plateforme, Kazuya ne se déplace plus en attendant son tech (il en tomberait).

## v228 — labo Ferps : l'essai attend la fin de son tech ; CPU descendu de la plateforme

- « Il fait toujours rien après la Ferps » : labo 169, Ferps réussie (posé f404). Mais l'essai
  était jugé fini 27 frames après (f431), lui encore à terre : à terre comptait comme « libre ».
  Son roll (-29.8) est venu après la fin de l'essai : rien à couvrir. Sur la plateforme, l'essai
  attend maintenant qu'il soit vraiment libre (ni à terre, ni en tech, relevé ou lag, ni
  intangible). Le journal écrit chaque état de Terry après la Ferps (« après la Ferps : lui … »).
- « Terry apparaît direct sur la plateforme » : remis au sol sous la plateforme, le jeu le
  remettait dessus (il y restait accroché). En hauteur sur une plateforme, il est d'abord poussé
  6 au-delà de son bord, à la même hauteur : il en tombe tout seul. La remise normale se fait une
  fois qu'il est au sol principal. Pareil pour Kazuya.

## v229 — Ferps : la DI décide AVANT le saut ; la couverture après la Ferps part vraiment

- DI in (labo 170) : sa DI n'était lue qu'à +36, Kazuya avait déjà sauté (+31). La Ferps abandonnée,
  il restait en jumpsquat et le planificateur lançait un « jab » dans le vide.
  - Maintenant la décision se prend dès sa sortie de paralysie (+33) : sa trajectoire prévue
    (vitesse lue, DI comprise) le pose-t-elle sur la plateforme ?
  - Le saut de la Ferps part 3 frames plus tard que ta démo (+34, dash prolongé). Si sa DI ne le
    pose pas sur la plateforme, Kazuya est encore en dash et le combo normal prend la main.
  - Si la décision tombe après le saut, le saut finit et le planificateur choisit en l'air.
- « Il ne couvre toujours pas après la Ferps » : la fin du plan de la Ferps (30 frames au neutre)
  tournait encore après l'atterrissage et bloquait la couverture (aucune ligne « après la Ferps »
  au journal). Le plan s'arrête dès que Kazuya est posé.
- Le side B attend la fin de son intangibilité. Si elle n'est pas encore apprise pour cette
  animation : environ 20 frames.

## v230 — après la Ferps : side B dès que son option est vue

- « Dès qu'il repère l'option, il fait direct le side B » : sur la plateforme, plus d'attente de la
  fin de son intangibilité. Dès que son tech, son roll (in / out) ou son relevé est vu, le Devil
  Fist part tout de suite vers l'endroit où il finit (fin du roll, ou sur place). Le trajet du
  Devil Fist couvre le reste.

## v231 — tech raté : crouch jab > EWGF instant > combo ou kill

- « Il peut crouch jab si Terry rate la tech, puis EWGF instant, et selon le % il combo ou il
  tue » : sur un tech raté (lui à terre, plus intangible), crouch jab d'abord (il le relève de
  force). Dès que le crouch jab a touché, l'EWGF part le plus tôt possible. Ensuite c'est la suite
  normale après l'EWGF : combo ou kill selon le %. En match et au labo (après la Ferps). Si le
  crouch jab ne peut pas toucher : les autres coups au sol comme avant.

## v232 — tech raté : crouch jab seulement

- « Les autres coups au sol c'est nul, laisse le crouch jab » : sur un tech raté, seulement le
  crouch jab (puis EWGF instant). Plus de dftilt, dtilt, ftilt ni dsmash.

## v233 — Ferps plus rapide ; Wi-Fi (sans câble)

- « Trop lent, et parfois il avance trop avant le nair (le nair le touche) » : la Ferps reprend ton
  essai le plus rapide (1er de ferps_demos.txt) : dash 1 frame (+27), demi-tour et saut sur la même
  frame (+28, tenu 6 frames), décollage +36, double saut, nair 3 frames après. La v229 avait un
  dash de 5 frames : 8 frames plus lent, et 6 unités de plus vers lui.
- Sa DI se juge toujours dès sa sortie de paralysie (+33), avant le double saut. Si elle ne le pose
  pas sur la plateforme : saut complet sans double saut, puis le planificateur choisit en l'air.
- Wi-Fi (bot.sh) :
  - `./bot.sh ip <adresse>` : note l'adresse de la Switch ;
  - `./bot.sh maj` : sans câble, envoie le bot par FTP (sys-ftpd-light, port 5000) et vérifie la
    taille ;
  - `./bot.sh direct` : journal en direct (skyline, port 6969), recopié dans live/, reconnexion
    automatique ;
  - `./bot.sh journaux` : récupère par FTP les 4 derniers journaux et ferps_demos.txt dans live/sd/.

## Wi-Fi installé (sys-ftpd 1.0.5)

- sys-ftpd 1.0.5 (github.com/cathery/sys-ftpd, ex sys-ftpd-light) sur la carte SD : module
  Atmosphère lancé au démarrage, FTP port 5000, connexion anonyme coupée, identifiants dans
  `.switch_ftp` (local, hors git). Pause du serveur : PLUS + MOINS + X.
- Adresse de la Switch : `.switch_ip` (non suivi par git).
- `./bot.sh maj` sans câble (ou `WIFI=1`) : envoi FTP sans supprimer avant (l'envoi remplace le
  fichier), 5 essais espacés de 15 s (sys-ftpd refuse parfois une connexion juste après une autre :
  erreur 451), taille vérifiée.
- `./bot.sh direct` : journal en direct (port 6969) dans live/direct_*.txt.
- `./bot.sh journaux` : derniers journaux et ferps_demos.txt par FTP dans live/sd/.

## v234 — couverture du tech raté et du roll out ; journal en direct

- Labo 172 :
  - Tech raté : le crouch jab partait pendant l'atterrissage de la Ferps, à 12 de lui (hors de
    portée). Il se relevait intangible et Kazuya partait en l'air (dair). Maintenant : crouch jab
    seulement si Kazuya est libre et à 10 ou moins. Sinon il attend son relevé, couvert comme un
    tech.
  - Roll out : side B « en marchant, contact dans 44 f », trop lent, pas true.
- « S'il voit un tech neutre ou out, il side B direct ; pour le in c'était bien » : tech sur place,
  relevé sur place et roll qui s'éloigne : Devil Fist tout de suite (à la première frame libre)
  vers là où il finit. Roll vers Kazuya : inchangé (planificateur). Attaque de relevé : pas de
  side B dedans.
- Journal en direct : le journal de skyline (port 6969) ne contenait rien. Le bot sert maintenant
  son propre journal sur le port 6970 (jusqu'à 4 PC). `./bot.sh direct` s'y connecte.

## v235 — il va tout seul en entraînement et allume le labo

- « Qu'il aille en lab sans que j'aie à intervenir » : ton chemin dans les menus, du lancement du
  jeu jusqu'à ton premier entraînement, est enregistré tout seul (chaque appui, au temps près
  depuis la première lecture de la manette). Seulement si ce premier match est un entraînement.
  Il est gardé dans sd:/ultimate/kazuyabot/labo_chemin.txt.
- Aux lancements suivants, le bot rejoue ce chemin (2 s plus tard que toi, marge pour les
  chargements). S'il n'est pas encore en entraînement à la fin, il retape le dernier bouton toutes
  les 3 s (90 s au plus). Dès que l'entraînement commence : LABO ACTIVÉ, comme ZR.
- Tenir un bouton 1,5 s pendant le rejeu : la main te revient. Pour enregistrer un autre chemin :
  supprimer labo_chemin.txt.
- Ce qui reste à toi : lancer Smash depuis le menu HOME (impossible depuis le PC).

## v236 — tsunami bufferisé dès le sature ; side B dès l'atterrissage, au bon moment

- « Le tsunami ne sort pas après le sature, corrige pour de bon » et « il doit buffer le tsunami dès
  qu'il sature » :
  - Au labo Ferps, la macro du confirm n'existait pas : le sature venait de la suite de tes démos
    et rien ne lançait le tsunami. La macro (et son verrou) tourne maintenant aussi au labo Ferps.
  - Partout : dès que le sature touche, le tsunami est appuyé tout de suite (bufferisé pendant la
    fin du sature), puis réappuyé à la première frame libre tant qu'il n'est pas sorti (30 frames).
  - Le Devil Fist de la couverture lance la macro : sature > tsunami > EWGF > up smash.
- « Il prend trop de temps, il doit regarder l'option pendant le nair et side B direct quand il
  arrive au sol » :
  - Labo : « contact dans 57 f », toute la fin de l'atterrissage était comptée. Maintenant, le
    bouton part à la fin de l'atterrissage du nair (8 frames au plus).
  - Option sur place (tech, relevé) : le Devil Fist est calé pour toucher juste après son
    intangibilité (labo : 3 Devil Fist dans son relevé intangible). Défaut 20 frames (tech) ou 26
    (relevé), sinon la valeur apprise.
- Roll : le sens se lit sur son vrai déplacement. Labo : « fin vers +3 » alors qu'il a fini à -33,
  parce que la longueur apprise changeait de signe d'un roll à l'autre. La longueur est maintenant
  apprise en valeur absolue (30 par défaut).

## v237 — chemin vers le labo : stick enregistré plus finement

- « À un moment il ne va pas assez à droite » : le chemin enregistré ne gardait un changement de
  stick qu'à 4000 près (sur 32000), zone morte 6000. Maintenant à 1200 près, zone morte 2500.
- Ancien chemin supprimé de la SD : il se réenregistre au prochain lancement.
- Conseil : dans les menus, la croix directionnelle se rejoue plus sûrement que le stick.

## v238 — tsunami à la première frame libre ; pas de footstool après une Ferps abandonnée

- « Il fait le tsunami trop lentement, pas true » : journal en direct, à chaque fois :
  - l'appui au contact du sature était perdu (le jeu n'avait lu que le « 3 », pas le A) ;
  - le réappui arrivait 28 frames après, à la fin estimée du sature : trop tard.
  - Maintenant, pendant toute la fin du sature : stick tenu en bas-avant vers lui (un tilt, sans
    à-coup) et A une frame sur deux. Le tsunami sort à la toute première frame libre. Verrou :
    45 frames.
- « Quand Terry DI in l'EWGF, Kazuya fait un footstool bizarre au lieu du nair pour combo » : Ferps
  abandonnée alors que Kazuya est déjà en saut, plus de footstool pendant 1,5 s. Le planificateur
  joue la suite en l'air (nair).

## v239 — chemin vers le labo : rejeu qui attend les chargements

- « Il a encore loupé le chemin » : le rejeu suivait tes temps à la milliseconde. Si un chargement
  était un peu plus lent, l'appui suivant arrivait trop tôt et était perdu.
  - Les appuis gardent leur durée exacte (le défilement à la croix ne change pas).
  - Les attentes entre deux appuis sont allongées de 25 %, plus 1,2 s après un A ou un B.
  - Départ 3 s après le tien (avant : 2 s).
  - Ton chemin de 46.9 s (41.3 s entre le premier et le dernier appui) se rejoue en 55.7 s.
- `./bot.sh chemin` : efface le chemin. Il se réenregistre au prochain lancement (pour changer de
  map : Hollow Bastion, puis PS2, puis Small Battlefield).
- Journal en direct : le bot garde ses 400 dernières lignes et les envoie à chaque PC qui se
  connecte (avant : tout ce qui précédait la connexion était perdu, y compris le rejeu du chemin).

## v240 — le chemin automatique mène aux matchs, plus au labo

- « Le chemin c'est surtout pour les matchs » : le chemin du lancement n'est plus enregistré que
  s'il mène à un vrai match (Versus), plus à l'entraînement (au labo, tu changes de map à la main).
  Rejoué, il amène au match, puis la revanche auto enchaîne les parties. Un chemin vers
  l'entraînement déjà enregistré allume toujours le labo.
- Chemin Hollow Bastion effacé (le labo passe à PS2).

## v241 — corrections de la partie (session 178, Final Destination)

- « La première approche était vraiment nulle » : plus d'attente (« j'attends qu'il vienne ») :
  CDC enchaînés 88 %, dash arrière 12 %.
- « Pour punir il a fait un down B alors que l'EWGF pouvait tuer après » : Heaven's Door seulement
  s'il tue.
- « Up smash OOS à bas % alors que l'EWGF permettait de tuer » : hors bouclier, l'up smash
  seulement s'il tue.
- « Back throw à 0 alors que le down throw avait plus de reward » (bthrow à 0 et 62 %) : sans lancer
  qui tue, sous 100 %, le down throw (dthrow > EWGF true sur lui).
- « Side B beaucoup trop tôt, il aurait dû re-EWGF » (nair > Devil Fist à 57 % sur son bouclier,
  réel 6 / 12) : après le nair, sous 70 %, l'EWGF ; le Devil Fist plus haut.
- « Il flop les EWGF > nair sur certaines DI » : le planificateur remplaçait le nair par un
  « dsmash KILL » sur lui encore en l'air (réel 0 / 2). Après l'EWGF, plus de dsmash sur lui en
  l'air.
- « Il prend trop de temps pour l'EWGF > up smash » : l'up smash était annulé 3 fois (« demande
  Kazuya debout face à lui », Kazuya en dash sous lui). L'up smash part maintenant d'un dash ou
  d'une course, dans les deux sens.
- Tsunami : en match, toujours « input dftilt RATÉ, le jeu a lu 3 », parce que le stick brut de la
  v238 n'était pas l'input vérifié. L'input vérifié du tsunami est maintenant relancé toutes les
  3 frames pendant la fin du sature.
- Bouclier : attrapé 3 fois dans son bouclier après « il descend sur nous avec un coup ». Le
  bouclier tombe dès qu'il est posé et n'attaque plus (punition hors bouclier ensuite), et n'est
  levé sur sa descente que s'il attaque vraiment.
- Recovery : lancé à 14 du bord, double saut gâché à 107 du bord, encore emporté par l'éjection.
  Tant que l'éjection l'emporte vers l'extérieur, il dérive et garde le double saut.

## v242 — ledgetrap à distance de roll, retour au rebord, nair en neutral, airdodges (session 179)

- Ledgetrap, « il se colle au ledge au lieu de se mettre à distance de roll » :
  - Kazuya se place à la distance où finit SON roll du rebord, + 2 à 6. La distance est mesurée en
    match (« roll du rebord mesuré »), 30 par défaut.
  - L'edgeguard ne le colle plus au bord (4) quand Terry n'a plus son saut : seulement s'il a
    vraiment tout grillé (chute spéciale, up B ou airdodge) ; sinon à 20.
- « Pourquoi il ne remonte jamais en attrapant le rebord » : à 6 du bord, le stick poussait vers
  l'extérieur. Il dérivait jusqu'à 13 en tombant, puis faisait un up B. Près du bord, le stick
  reste presque au neutre et il tombe sur le rebord.
- « Pourquoi il up smash quand Terry up B pour revenir » : 3 up smash « punition » sur lui sous le
  rebord, en Rising Tackle intangible. Plus de punition au sol sur lui hors de la scène sous le
  bord.
- « Les aerials comme le nair en neutral peuvent combo (nair > EWGF > nair) » : en neutral, le nair
  vaut aussi ce qu'il ouvre sous 80 %, sans le malus des aerials.
- « Un sature et il a EWGF après, pas tsunami » : ce sature venait d'un EWGF mal sorti, donc la
  macro n'était pas armée. Tout sature, DGF ou Devil Fist qui touche arme maintenant la suite du
  confirm. L'EWGF ne part plus pendant le relevé d'accroupi (le 6-2-3 y donnait un dbtilt).
- EWGF > nair à 64 %, DI out : le plan passait du nair au bair 6 frames de suite, puis le bair
  DJC partait dans le vide. Après l'EWGF, pas de bair, sauf s'il tue.
- « Il ne punit pas les airdodges » : 5 punitions lancées 20 à 29 frames trop tôt, toutes
  annulées. Kazuya se place sous son atterrissage et le coup part quand son bouton est à
  3 frames au plus.
- « Ses déplacements sont trop légers pour les feintes » : grand dash dance (6 frames vers lui,
  10 en arrière), toujours possible en neutral.

## v243 — nair > EWGF > nair 0-20 %, moins d'hésitation, double saut nair, infinis, Power Wave

- « Nair > EWGF > nair, c'est de 0 à 20 % » : en neutral, le bonus du nair (ce qu'il ouvre) et la
  levée du malus des aerials seulement de 0 à 20 %.
- « Il doit plus avoir d'hésitation » :
  - La « meilleure suite » ne remplace le coup prévu qu'une fois par coup, et seulement pour
    nettement mieux (+15 au lieu de +8).
  - Recalages limités : 3 en l'air (avant 6), 2 au sol (avant 3).
  - Quand le coup prévu ne touche plus, la suite de remplacement garde le même coup s'il touche
    autrement (plus de bascule nair > bair > nair).
- « Double saut nair pour temporiser » : nouvelle feinte à mi-distance (30-60) : saut, double saut
  + nair sur place, retombée.
- « Qu'il trouve plus d'infinis » : en neutral, le crouch jab qui touche là où l'infini est prouvé
  (labo) vaut l'infini jusqu'au finisher.
- « Quand il saute au-dessus d'une Power Wave, Terry peut juste Crack Shoot » : saut par-dessus
  seulement quand Terry est à 80 ou plus ; plus près, le bouclier, puis la punition.

## v244 — il garde tes habitudes d'une partie à l'autre

- « Il doit apprendre de nos matchs » : ce qu'il apprend sur un adversaire HUMAIN (options au
  rebord, techs, relevés, sorties de hitstun, atterrissages, réactions à ses approches, hors
  bouclier, coin, recovery, DI, initiatives en neutral, portée de ses attaques, temps au rebord)
  était perdu à chaque lancement. Il est gardé par perso dans
  sd:/ultimate/kazuyabot/learned/joueur_<perso>.txt, sauvegardé à chaque mort et en fin de partie,
  et relu au début de la partie suivante contre un humain. Le CPU n'est pas concerné.
- Pour jouer contre lui : donne la deuxième manette à Kazuya dans la sélection des persos, et prends
  Terry avec la tienne.

## v245 — plus de Heaven's Door hors kill (SD, airdodges après down throw)

- « Il s'est SD au down B » (match 180 : Heaven's Door dans le vide à 14 du bord, mort à 38 %) et
  « pourquoi il couvre les airdodges après un down throw avec un down B » (5 Heaven's Door
  « punition d'atterrissage », toutes dans le vide sur un airdodge ou un tech roll) :
  - Heaven's Door seulement s'il tue, et jamais avec moins de 35 de scène devant Kazuya. Ça
    s'applique partout : lectures, engagement, à travers son coup, sur son bouclier.
  - Retiré des punitions d'atterrissage : EWGF, grab, tilts, jabs à la place.

## v246 — premières règles tirées d'une VOD (Kazuya vs Terry)

- VOD analysée : un joueur pro (Kazuya) vs un joueur pro (Terry), re: Heaven's Arena #14. Détails dans
  vods_notes.md.
- Anti-air : à partir de 60 %, Terry presque à la verticale de Kazuya : utilt d'abord (le juggle de 70 à 125 %), l'EWGF sinon.
- Routes : bonus EWGF / tsunami / utilt > utilt de 65 à 130 %.
- Edgeguard : Terry loin hors de la scène (plus de 45 du bord) : Devil Blaster depuis le bord, au
  plus une fois toutes les 1,5 s.

## v247 — Heaven's Door vraiment filtré ; plus de crouch jabs (infini)

- « Il a down B après une SDI de jab alors que l'EWGF aurait tué » (match 181 : Heaven's Door en
  punition à 44 %). Le filtre de la v241 était placé après la branche des prises du planificateur,
  donc jamais atteint pour Heaven's Door, qui est une prise. Il est maintenant dans cette branche :
  Heaven's Door seulement s'il tue (en Rage, la Rage Drive est inchangée).
- « Il trouve trop peu d'infinis » (match 181 : aucun crouch jab de la partie, alors que crouch
  jab > crouch jab est true de 0 à 175 % sur Terry) : sous 60 %, ou là où l'infini est prouvé au
  labo, le crouch jab au corps à corps vaut l'infini.
- « Sur Town and City, un EWGF sous la plateforme du milieu mais pas de Ferps » : la Ferps (ta
  démo) n'était tentée que si aucune suite normale n'existait. Elle passe maintenant avant toute
  suite qui ne tue pas, quand l'EWGF l'envoie sur une plateforme (sa DI est vérifiée avant le
  double saut).
- « Des EWGF > jab sans raison au lieu du crouch jab » (match 181 : « jab, contact dans 33 f » sur
  lui en l'air à 18 %) : après l'EWGF, plus de jab, sauf s'il tue.

## v248 — fin du confirm sur une plateforme : saut > up B (VOD un joueur pro vs un joueur pro)

- VOD : un joueur pro (Kazuya) vs un joueur pro (Terry), Smashville. 0 à la mort : EWGF > nair > EWGF, il le suit
  sur la plateforme, EWGF, DGF > sature > tsunami > EWGF > saut + up B qui tue à ~103 % sur la
  plateforme. Détails dans vods_notes.md.
- Kazuya sur une plateforme après l'EWGF du confirm : saut > up B directement (pas d'up smash : la
  plateforme est étroite).

## v249 — EWGF à bas % : crouch jab (plus de footstool) ; EWGF accroupi ; revue des règles

- « EWGF > footstool à 0 % alors qu'il y avait crouch jab puis infini » : à la fin de la paralysie,
  lui 36 plus haut, le planificateur ne trouvait aucune suite « true » (crouch jab seulement dans
  les 16 frames et sur lui au sol), et le footstool de secours partait. Maintenant :
  - EWGF d'ouverture à bas % (0 à 13 % avant) : Kazuya passe sous lui et le crouch jab part à son
    atterrissage, puis l'infini ;
  - le footstool de secours seulement dès 50 %.
- EWGF sorti en sature (5 fois au match 183) : l'input « en marche » partait avec Kazuya accroupi.
  Accroupi, c'est l'input accroupi. Pendant le relevé d'accroupi, l'EWGF attend toujours.
- Revue de l'ordre des décisions et des règles : revue_regles.md.

## v250 — fair en atterrissage, up B qui tue, plus d'up B en edgeguard, Spinning Demon, Ferps sur Smashville

- « Il ne fait jamais de fair en atterrissage pour approcher » : nouvelle approche (14 %) : saut
  court vers lui, fair tardif, fastfall (le fair tombe en atterrissant). CDC 74 %, dash arrière
  12 %.
- « EWGF > fair alors que l'up B aurait tué » (match 184 : saut > up B KILL prévu à 151 %, annulé
  par le contrôle d'état, Kazuya en backdash) : le saut > up B part de tout état au sol.
- « Il a voulu 2-frame l'up B de Terry avec son propre up B » : plus d'up B du sol en edgeguard,
  les aerials seulement.
- « Un coup qui tourne sur lui-même, c'est inutile » : Spinning Demon seulement s'il tue.
- « Il a loupé la Ferps sur Smashville » : la plateforme bouge. La Ferps vise maintenant sa
  position à l'atterrissage de Kazuya (vitesse mesurée), plus sa position du moment.
- Grab sur une plateforme : après le down throw, rien pendant 70 frames (match 184). En attente
  de ta suite préférée.

## v251 — retour au rebord, Ferps sur SBF, mixups de désavantage, SDI contre le jab, coups inutiles

- « Il refuse toujours de revenir en attrapant le rebord » (recover) :
  - « j'attrape le rebord » se déclenchait de 1 à 24 SOUS le rebord, stick vers la scène : il
    passait sous la scène. Maintenant seulement à portée de prise (8 dessous à 2 dessus), ou plus
    bas sans saut ni up B ; sinon le double saut ou l'up B d'abord.
  - « il m'attend au bord » : le stick ne pousse plus vers l'extérieur près du bord.
  - Retour sur la scène seulement très haut (60), ou haut (30) avec lui loin. Sinon le rebord
    (nouveau cas « vers le rebord (lui loin) »).
- « Même sur SBF il n'a pas fait la Ferps, il s'est juste baissé » : la v247 jetait la suite
  normale avant de savoir si la Ferps était faisable (plateforme trop haute) : il ne restait rien.
  La suite normale n'est maintenant remplacée que si la Ferps part vraiment.
- « Ses options de désavantage toujours au même timing » : à chaque juggle, une option tirée au
  hasard (airdodge entre 6 et 24 au-dessus de lui, atterrissage en fastfall sans airdodge, double
  saut entre 18 et 45, nair en descendant).
- « Il SDI pas assez contre le jab jab Power Dunk » : sur ses jabs, SDI vers lui sur toutes les
  frames du hitlag (avant : seulement s'il en restait plus de 3, donc 1 ou 2 entrées par jab).
- « Un coup qui tourne sur lui-même en neutral » : plus de crouch spin kick ni de tombstone
  « d'entraînement » pendant son respawn en match (seulement au labo), et crouch spin kick
  seulement s'il tue.

## v252 — délai caché (en ligne) corrigé tout seul

- « En ligne il fait n'importe quoi, c'est le décalage » : le délai mesuré restait à 1 frame en
  ligne, mais le bot se faisait toucher juste après avoir décidé de mettre le bouclier (7 fois en
  un match contre Mario). Chaque coup pris dans les 12 frames après une décision de bouclier
  ajoute 1 frame de « délai caché » (6 au plus) à tous ses calculs (bouclier, punitions, combos,
  CDC). Sans nouveau raté pendant 30 s, il en retire 1 : hors ligne, il revient tout seul à 0.
  Journal : « bouclier trop tard : délai caché (en ligne ?) estimé à +n frame(s) ».

## v253 — l'EWGF d'abord dans les punitions ; délai en ligne calé sur les contacts

- « Plein de moments où il pourrait faire une meilleure punition qui donnerait directement un
  EWGF » (derniers matchs : 19 uair, 11 grabs, 6 dftilts, 3 flash punch en punition) : dans toutes
  les punitions (fin de lag, relevé / roll / tech, atterrissage, airdodge), si un EWGF (ou WGF)
  touche aussi à temps, il passe avant toute punition qui ne tue pas.
- Délai en ligne : la v252 le déduisait des boucliers trop tardifs. C'était faux : il est monté à
  +6 et les coups touchaient 6 frames trop tôt (journal en direct). Il se cale maintenant sur les
  contacts réels : un coup qui touche 2 frames ou plus en retard sur la prévision ajoute 1 frame,
  2 frames ou plus en avance en retire 1. Hors ligne, les contacts sont à l'heure : il reste à 0.
  En ligne, il se cale dès les premiers coups.
- « Il est en mode labo quand je le fais jouer contre Terry en ligne » : le labo (ZR) ne s'allume
  plus qu'en entraînement. S'il est allumé dans un vrai match (Versus, en ligne), il est coupé
  tout de suite (journal : « labo coupé : ce match n'est pas un entraînement »).

## v254 — plus d'infinis

- « Fais qu'il fasse plus d'infinis » : au labo, l'infini passe à 100 % (454 essais), mais en match
  son record est de 0 coup. Il ne part que d'un crouch jab qui touche : en neutral, Terry n'est
  presque jamais à sa portée, et l'entrée prévue (EWGF à bas % > crouch jab) partait ailleurs
  (footstool, corrigé en v249). Sur les derniers matchs : 12 EWGF à 16-18 % et 10 à 28 %.
  - Après l'EWGF, le secours « passer sous lui + crouch jab à son atterrissage, puis l'infini » va
    maintenant jusqu'à 30 % avant l'EWGF (avant : 13 %).
  - Sur son atterrissage, sous 45 % : crouch jab d'abord (l'entrée de l'infini), puis les autres
    punitions.

## v255 — fini les recos hautes ; coups à gros lag moins utilisés en neutral

- « Faut vraiment arrêter avec les recos hautes, il ne fait que ça » (match en v254 : double saut à
  62 du bord dès 2 de haut, puis 50 à 84 de haut et une longue descente) : loin et encore au-dessus
  du rebord, il descend d'abord en dérivant vers la scène (la distance de la chute est gratuite).
  Il garde son double saut jusqu'à ~18 sous le rebord, puis double saut et up B : retour bas, au
  rebord.
- « Il fait des trucs trop laggy par rapport à la capacité de l'adversaire à punir » (grabs ratés
  punis) : en neutral, grab, Gates, dash attack, smashs, Devil Fist, DGF et Heaven's Door perdent
  de la valeur quand il ne tient pas son bouclier, sauf s'ils tuent.
- CDC en ligne plus lents : la boucle du CDC attend que le jeu montre chaque étape (délai
  compris). En v252, le faux « délai caché » à +6 frames la ralentissait d'autant. Depuis la v253,
  le délai se cale sur les contacts réels.

## v256 — le nair avant les autres aerials en punition

- « Il n'optimise aucune punition quand il a le temps : il tombe avec un uair alors qu'un nair
  aurait fait un 0 à la mort » : dans les punitions, après l'EWGF (v253), une aerial qui ne tue pas
  (uair, fair, bair, dair) cède la place au nair s'il touche aussi (dans les 16 frames). En l'air au
  contact : le nair d'abord, les autres seulement s'il ne touche pas.

## v257 — le bot ne se coupe plus tout seul en match ; chemin automatique arrêté au moindre appui

- « En match, sur certaines maps, il bug, il se croit en mode labo » : journal en direct (match en
  ligne sur Hollow Bastion) : « bot coupé » à f295, réactivé, recoupé à f764, puis coupé pour de
  bon à f929. Après, il ne faisait plus qu'observer. Le raccourci on / off (bouclier + croix bas)
  doit maintenant être TENU une demi-seconde : un appui bref ou parasite ne coupe plus le bot.
- Le chemin automatique du lancement (181 appuis rejoués) s'arrête dès que tu touches la manette
  (avant : bouton tenu 1,5 s), pour qu'il ne joue plus dans tes menus (en ligne). Si ce chemin
  t'emmène au mauvais endroit : `./bot.sh chemin` l'efface.
- Le labo ne peut plus tourner en match (v253) : ZR seulement en entraînement, coupé tout seul
  ailleurs.

## v258 — le mode automatique ne se coupe plus sur un appui bref

- « Je lui ai lancé une partie sur Hollow Bastion mais il ne joue pas » : le mode automatique
  s'était coupé (auto.txt à 0 sur la SD, sans doute pendant le match en ligne). Le bot ne
  s'activait donc plus au début des matchs, et le raccourci manuel demande maintenant un appui
  tenu (v257). auto.txt remis à 1 par le Wi-Fi.
- Bouclier + croix gauche (mode automatique on / off) doit maintenant être tenu une demi-seconde,
  comme bouclier + croix bas (bot on / off).

## v259 — Ferps sous la plateforme, plus de course, actif au corps à corps, manette rendue après la partie

- « Un EWGF sous la plateforme, et pas de Ferps » : ton geste EWGF > nair (démos) partait AVANT la
  vérification « l'EWGF l'envoie sur la plateforme ? ». Si la Ferps est faisable, elle passe
  maintenant d'abord.
- « Il ne doit pas courir en neutral, toujours se déplacer en CDC » : plus de grand dash dance (v242).
- « Il y a des moments où il ne fait rien, alors que c'est au corps à corps qu'il est fort » :
  - au contact, seuil d'engagement abaissé de +2 à +0.5 ;
  - un coup toutes les 6 à 10 frames (avant 8 à 14) ;
  - sur son bouclier au contact (avant : rien) : grab ou Gates of Hell.
- « Après la partie ma manette ne bouge plus » : la revanche automatique rejouait tes menus et
  remplaçait tes appuis (il fallait tenir un bouton 1,5 s). Le moindre appui ou mouvement de stick
  la coupe pour cette fois. Elle reprend à la fin de la partie suivante.

## v260 — un vrai schéma du reward pour les ouvertures

- « Il fait des jabs à 0 %, c'est débile, il n'y a pas de reward : fais-lui un vrai schéma du
  reward » : chaque ouverture vaut maintenant ce qu'elle MÈNE à ce % (dégâts attendus de la suite
  connue), multiplié par sa chance de toucher (`reward_of`) :
  - EWGF : 55 sous 30 % (crouch jab > infini, EWGF > nair > EWGF), 40 jusqu'à 100 %, 30 au-delà ;
  - crouch jab : 45 là où l'infini marche ;
  - grab : 30 sous 40 %, 25 dès 140 %, 14 entre les deux ;
  - dftilt, utilt : 25 (> EWGF true) ;
  - DGF, Devil Fist : 35 (confirm) ;
  - nair : 25 de 0 à 20 %, 6 au-delà ;
  - dtilt : 10 ;
  - jab, flash punch, ftilt : 2 ; un coup qui tue : 60.
- Au contact, sous 80 %, un coup sans suite (reward sous 5 : jab, ftilt...) n'est plus lancé.

## v261 — up smash qui tue avant ton geste nair ; Ferps avec sa DI

- « Il a fait nair alors qu'il pouvait up smash » (match : EWGF à 91 et 95 %, ton geste EWGF > nair
  lancé pendant sa paralysie) : au % où l'up smash tue après l'EWGF, l'up smash passe d'abord dès
  la paralysie (il suit sa chute ; saut > up B s'il part dehors ou sur une plateforme).
- « Il ne fait pas la Ferps » (EWGF, lui à côté de la plateforme, sa DI l'y emmenait) : la Ferps
  accepte une plateforme jusqu'à 30 de lui (avant : 10).

## v262 — l'EWGF vaut un kill ; crouch jab juste derrière sous 60 %

- « L'EWGF vaut la mort si le combo réussit, ça doit être la priorité » : dans le schéma du reward,
  l'EWGF vaut 60 (un kill) à tous les %.
- « Je vois 0 infini » (dernière partie : 2 crouch jabs en tout, 2 EWGF sous 30 % seulement, l'un
  vers la plateforme, l'autre au rebord ; 11 EWGF entre 50 et 110 %) : sous 60 %, le crouch jab
  vaut 55, juste derrière l'EWGF, pour qu'il sorte bien plus souvent au contact.

## v263 — la Ferps ne le fait plus se baisser

- « Pourquoi il se baisse pour la Ferps ? » :
  - Le premier geste de la Ferps (copié de ta démo) tenait le stick bas-avant (-0.3 vers le bas)
    pendant la fin de l'EWGF : quand Kazuya était déjà libre ou accroupi, il restait accroupi.
    Stick droit vers lui maintenant.
  - Pour monter le chercher sur la plateforme (tech chase, il campe), l'ancienne Ferps (saut
    droit) partait après un placement en crouch dash qui finissait accroupi. C'est maintenant la
    Ferps de ta démo (RAR, double saut, nair), et le plan s'arrête dès qu'il est posé.

## v264 — plus de retours hauts (double saut / up B)
- Double saut : seulement s'il est à plus de 10 sous le rebord, ou trop loin pour l'atteindre en dérivant. Si le rebord est à portée de dérive, il tombe dessus et garde son double saut.
- Devil Wings (up B) : seulement quand il est assez bas sous le rebord (entre 3/4 de la montée et la montée complète), pour que la montée finisse au rebord. Plus haut, il tombe d'abord sous le rebord.
- Devil Wings de loin : seulement sous le rebord (avant, il le lançait jusqu'à 30 au-dessus).

## v265 — plus d'EWGF dans le vide
Journal v263 : l'input sort presque toujours (10056 / 10089), mais environ 11 EWGF du match sont partis dans le vide pour 10 qui ont touché. La cause, c'est la décision de lancer, pas l'input.
- Plus d'EWGF / WGF quand l'adversaire sera encore intangible au contact (tech, airdodge, esquive, roll). La fin de son intangibilité est apprise par animation.
- Plus d'EWGF sur un adversaire libre en l'air qui monte, ou qui est plus de 14 au-dessus : il passerait au-dessus.
- Le garde-fou « 3 plans annulés, il part quand même » ne force plus l'EWGF / le WGF (depuis un backdash, il partait dans le vide).

## v266 — reco, Ferps, tsunami > EWGF, esquive sur place > punition
- **Up B dès la sortie du hitstun** : loin du bord, il partait en « devil wings (dernier recours) » à 55-64 du bord et à hauteur du rebord, puis finissait haut sur la scène. Maintenant il dérive d'abord vers le rebord en tombant, et lance l'up B le plus tard possible.
- **Toujours le même retour** : trois façons, tirées au hasard et jamais la même deux fois de suite :
  - rebord bas (double saut tard) ;
  - double saut tout de suite ;
  - up B au plus bas, avec un autre timing.
- **Ferps en match** :
  - Les ratés du labo, enregistrés avec les versions boguées, ne bloquent plus la Ferps en match. Il faut maintenant 20 essais avec moins de 20 % de réussite pour l'interdire.
  - Chaque Ferps refusée après un EWGF écrit pourquoi dans le journal (« Ferps pas tentée : … »).
- **Tsunami > EWGF** : 4 frames plus tôt que ton délai, jamais avant que Kazuya puisse agir.
- **Esquive sur place > punition** :
  - Quand son coup tombe dans l'intangibilité de l'esquive (frames 3-17) et qu'il reste bloqué au moins 38 frames, il esquive sur place puis punit.
  - Il le fait une fois sur deux ; l'autre fois il met le bouclier, pour varier.

## v267 — un objectif par match
Avant chaque partie, il choisit un objectif : la mesure la plus loin de sa cible sur ses 8 dernières parties. Il joue la partie en fonction, puis fait le bilan.

| Objectif | Cible | Ce qui change dans son jeu |
|---|---|---|
| Précision EWGF | 70 % | EWGF en neutral seulement à plus de 60 % de chance de toucher |
| Combos 3+ / minute | 1 | crouch jab / EWGF / dftilt valent plus, jab / ftilt / dtilt moins |
| Coups dans le vide | 25 % max | n'engage qu'à plus de 55 % de chance de toucher |
| Neutral (dégâts donnés / reçus) | 1.5 | coups laggy fortement pénalisés |
| Désavantage (dégâts encaissés / stock) | 140 % | esquive sur place > punition chaque fois qu'elle passe |
| Kills / stock | 1.2 | les coups qui tuent valent plus |

- Le journal affiche « OBJECTIF DE LA PARTIE » au début, puis « BILAN DE L'OBJECTIF » à la fin : atteint, en progrès, ou à retravailler.
- L'historique est gardé dans `learned/objectifs.txt`.
- Après 3 parties de suite sur le même objectif, il passe au deuxième plus faible, puis revient.

## v268 — RAR bair qui tue, suite du down throw, diagnostics
- **RAR bair qui tue** : après l'EWGF, près du rebord, quand ni l'up smash ni l'up B ne passent et qu'il est à 80 % ou plus, il fait un RAR bair sur sa chute, seulement s'il tue.
- **Down throw au-dessus de 15 %** (pendant 2 s) : il réagit à son option.
  - S'il saute : up air.
  - S'il airdodge : DGF ou Devil Fist (side B) sur son atterrissage, en premier.
- **Suite de l'EWGF** : quand rien ne passe (ni up smash, ni up B, ni bair), le journal le dit, avec sa position et sa vitesse. Ça servira pour le cas « EWGF où il aurait pu up B mais a attendu l'airdodge ».
- **Ferps sous les plateformes** : dans le journal v264, aucune Ferps n'est partie juste après un EWGF. Elle partait plus tard, sur un Terry déjà posé. Depuis la v266, les vieux ratés du labo ne la bloquent plus, et chaque Ferps refusée dit pourquoi.

## v269 — défense pierre-feuille-ciseaux
Contre chaque coup adverse, une seule décision, tirée au hasard parmi toutes les options possibles contre ce coup :
- coup plus rapide ;
- EWGF / dragon uppercut / tombstone à travers son coup (Heaven's Door seulement s'il tue) ;
- esquive sur place (punition à la sortie s'il reste bloqué) ;
- crouch dash dessous ;
- roll en arrière ;
- recul en dash arrière ;
- bouclier.

Comment le tirage est pondéré :
- ce que l'option rapporte ;
- son poids est multiplié par 0.4 à chaque fois qu'elle apparaît dans ses 4 derniers choix ;
- elle pèse moins si elle s'est fait punir contre lui (touché dans les 40 frames).

L'option tirée part à sa bonne frame. Si sa fenêtre est passée, il met le bouclier. Le journal affiche « défense (pierre-feuille-ciseaux) : X | tiré parmi : … » avec les probabilités.

## v270 — les progrès ne se perdent plus
- En plus de tout ce qui était déjà gardé dans `learned/kazuya_moves.toml` (inputs, combos, démos, Ferps, spikes…), il garde maintenant :
  - les stats de défense ;
  - ses 16 derniers choix défensifs ;
  - le nombre de retours ;
  - les fins d'intangibilité apprises sur l'adversaire.
- Fin de partie et chaque stock perdu : sauvegarde immédiate. Avant, elle attendait la prochaine accalmie, jusqu'à 30 s : un jeu fermé juste après la partie perdait ce qu'elle avait appris.
- Déjà gardés à part : les objectifs (`learned/objectifs.txt`) et les habitudes de chaque joueur humain (`learned/joueur_<perso>.txt`).
- `./bot.sh maj` remplace seulement le plugin, jamais le dossier `learned/` : les mises à jour ne l'effacent pas.

## v271 — il ne sauve plus Terry, plus de Ferps sur un simple atterrissage
- **Edgeguard sur un Terry sans options** (plus de saut, up B / airdodge grillés, ou chute spéciale) :
  - Kazuya ne le touche que si le coup tue. Se faire toucher lui rend son up B : dans le journal, un nair sans spike l'avait envoyé vers le haut (+15) et sauvé.
  - Sinon, il le laisse tomber.
- **Ferps vers sa plateforme après un nair raté** :
  - Elle partait dès qu'il atterrissait avec du lag (18 f), alors que la Ferps met ~40 f : il était libre avant.
  - Maintenant, seulement s'il est à terre (tech raté) ou s'il campe sur la plateforme.

## v272 — la Ferps uniquement après un EWGF qui l'envoie vers une plateforme
- Plus de Ferps dans la poursuite sur plateforme : ni sur son atterrissage, ni à terre, ni quand il campe. Cela annule la règle « à terre ou il campe » de la v271.
- Dans les combos, le planificateur ne propose la Ferps que si le dernier coup qui a touché est un EWGF.
- La Ferps qui suit l'EWGF reste inchangée (elle vérifie que sa trajectoire se pose sur une plateforme).

## v273 — le combo raté sur FD
- **Le combo** : EWGF (56 %) > nair spike > dftilt > EWGF (91 %, DI out).
- **Ce qui a raté** : il a rejoué ton geste « EWGF > nair » avec un nair 72 frames après le saut. Le nair est sorti bien après Terry et a raté, alors qu'à ce % l'up smash ou l'up B étaient la bonne suite.
- **Correction** : ton geste n'est rejoué qu'à bas / moyen % (70 % au plus avant l'EWGF), et seulement si le nair sort au plus 30 frames après le décollage. Sinon, la suite est choisie normalement, les coups qui tuent d'abord. Le journal dit quand le geste est écarté.

## v274 — plus accroupi avant la Ferps
- **La cause** : pendant le hitstun de Terry après l'EWGF, la poursuite (« il est en hitstun : je le suis ») se plaçait en crouch dash et finissait accroupie, ou attendait accroupie pour un EWGF accroupi. Accroupi, Kazuya ne peut pas faire le dash du RAR, donc la Ferps était gâchée.
- **Correction** : dans les 40 frames après un EWGF, quand la Ferps est possible sous la plateforme, la poursuite le laisse debout sur place.
- **Garde-fou** : à ce moment-là, aucun « bas sans bouton » ne passe. Les inputs des coups engagés (crouch jab, 6-2-3 de l'EWGF) ne sont pas touchés.

## v275 — détection de la plateforme, timing du nair rendu, plus de WGF
- **Plateforme mal détectée** (PS2, dthrow > EWGF, deux fois) :
  - Terry est retombé sur la plateforme, mais le bot a fait ton geste nair au lieu de la Ferps (« vers plateforme false »).
  - La cause : la trajectoire prévue s'arrêtait avant qu'il retombe (l'EWGF le monte de ~40).
  - Maintenant, il est aussi compté « sur la plateforme » quand, en fin de trajectoire, il redescend au-dessus d'une plateforme, ou y retomberait en prolongeant sa chute.
- **Timing / distance du nair** :
  - Ces deux nairs avaient été comptés « ratés à distance 14 » (après down throw, DI out). Ils sont retirés une fois au chargement.
  - Un nair raté parce qu'il s'est posé sur une plateforme n'est plus compté dans la distance apprise.
- **WGF au lieu d'EWGF** :
  - Le planificateur choisissait le WGF lui-même (punitions, dont une en crouch dash). Le WGF n'est plus choisi que s'il tue ; sinon c'est l'EWGF.
  - L'autre WGF venait d'un input EWGF accroupi (variante 5) sorti en WGF. L'apprentissage des variantes d'input s'en occupe déjà.

## v276 — les objectifs de match sont vraiment notés
- La v267 n'avait branché les objectifs que sur une des deux détections de fin de partie, celle qui ne se déclenche presque jamais. La fin de partie passe en général par « changement de stage » : aucun objectif n'avait été noté. Maintenant, les deux chemins font le bilan et choisissent l'objectif suivant.
- Les compteurs de Kazuya (EWGF lancés, coups dans le vide, coups prévus) couraient sur toute la session. Les mesures sont maintenant celles de la partie seule.

## v277 — EWGF en anti-air, 2e nair dehors
- **EWGF jamais lancé en anti-air** : le filtre de la v265 jugeait la hauteur de Terry au moment de la décision (+30 en tombant : « trop haut »). Le bot se rabattait alors sur une autre option, moins rentable. Maintenant il juge la hauteur prévue au contact : l'EWGF est bloqué seulement si Terry sera à plus de 12 de haut au contact, ou s'il montera encore à ce moment-là.
- **EWGF > nair > nair dehors** : quand le nair l'a envoyé hors de la scène (en hitstun), Kazuya enchaîne le 2e nair sur sa trajectoire (le planificateur garde de quoi revenir), avant la recovery.
- **Devil Fist** : plus tenté après le nair quand Terry est plus bas ou hors de la scène (avant, il le lançait du sol sur un Terry 61 plus bas, dans le vide).

## v278 — relance en boucle réparée, objectifs « croissance continue »
- **Relance automatique** : juste après chaque relance, elle s'arrêtait (« tu as touché la manette »), alors que personne ne touchait. Certaines lectures de la manette en appellent une autre, et la 2e voyait le bouton que le bot venait d'injecter. Maintenant, un état égal à ce que le bot injecte n'est jamais compté comme toi, et il faut un vrai appui sur 4 lectures de suite. Il peut tourner en boucle toute la nuit.
- **Objectifs : tout est noté** : 10 mesures par partie (EWGF, combos 3+ et 2+, coups dans le vide, neutral, désavantage, kills, techs, grabs, touches/min), chacune avec sa tendance ↑ / ↓ et sa cible.
- **Les cibles montent avec lui** : une cible vaut 10 % au-dessus de sa meilleure moyenne récente, jamais sous la cible de départ. Objectif atteint, la barre monte.

## v279 — tsunami, infinis, crouch jabs au rebord
- **Tsunami au hasard** : après un lancer, plus de tsunami (dftilt), sauf s'il tue (journal : « lancer > dftilt » à 26 et 41 %). L'EWGF ou le nair d'abord.
- **Plus d'infinis** : ton geste EWGF > nair passait avant le planificateur jusqu'à 70 %. L'infini (EWGF > crouch jab > …) n'avait plus sa chance. Le geste est remis de 0 à 20 % ; au-dessus, c'est le planificateur qui choisit.
- **Infini qui tue** : le crouch jab vaut un kill quand l'infini est prouvé à ce % et mène au % de kill.
- **Crouch jabs collé au rebord** : quand Kazuya glisse du bord pendant les crouch jabs et que Terry est encore en hitstun devant lui, il fait saut instantané + side B vers lui.

## v280 — Ferps : décidée sur ce qu'on voit
- **La cause** (journal v275) : aucune Ferps n'a été tentée (« vers plateforme false » partout). Sa trajectoire prévue avec sa DI le faisait passer à côté de la plateforme alors qu'il est retombé dessus. Sans Ferps, Kazuya restait accroupi en attendant : c'est le « il s'accroupit ».
- **Décision** : la Ferps part si Terry est au-dessus d'une plateforme (son x dedans à 10 près) et plus haut qu'elle, ou si sa trajectoire, même prolongée, y retombe.
- **Vérification avant le double saut** : elle suit la même règle, donc elle ne l'annule plus à tort.

## v281 — la Ferps manquée ne touche plus au nair
- Après un EWGF qui envoie Terry au-dessus d'une plateforme (une Ferps était à faire), un nair, raté ou pas, n'est jamais noté dans la distance apprise du nair.

## v282 — plusieurs objectifs par partie
- À chaque partie, il prend un objectif par famille, tous actifs ensemble :
  - le plus faible du **neutral** (EWGF, coups dans le vide, dégâts donnés / reçus, grabs, touches/min) ;
  - le plus faible du **désavantage** (encaissé/stock, techs, dégâts reçus/min, défenses punies) ;
  - le plus faible des **combos / kills**.
- Deux nouvelles mesures : dégâts reçus par minute, et choix défensifs punis.

## v283 — infini jusqu'au kill, Gates of Hell, EWGF > up B, situations difficiles
- **Infini jusqu'au kill** : avant, l'infini s'arrêtait vers 40 % pour sortir en EWGF > nair > confirm, et ce relais ratait sur la DI. Maintenant, si l'infini peut l'emmener jusqu'au % de kill avant le rebord, il continue jusqu'au kill. La sortie au finisher ne se fait que si le rebord arrive avant.
- **Gates of Hell à 0 %** : interdit partout sous 80 %, sauf s'il tue. Avant, la règle n'existait que pour le corps à corps et la punition passait outre.
- **EWGF > up B** : plus en short hop (Kazuya arrivait 8 plus bas que prévu, Terry passait au-dessus) ; saut complet.
- **Situations difficiles** :
  - Chaque décision note sa situation (« au corps à corps », « approche », « recovery »…), et compte si elle s'est fait punir dans la seconde qui suit.
  - En fin de partie, le journal affiche « SITUATIONS OÙ IL A DU MAL » et la liste des situations difficiles (punies plus d'une fois sur deux).
  - Quand une situation difficile revient au contact ou en approche, il teste d'autres options : plus de mélange, et un bonus aux coups pas encore montrés.
  - Tout ça est sauvegardé.

## v284 — labo NUIT
- Nouveau mode du labo, NUIT. Il est mémorisé sur la SD et reste au prochain lancement. Labo allumé, bouclier + saut + croix haut change de mode : COMBOS > INFINI > NAIR > NUIT.
- Il travaille tout, en boucle et sans jamais s'arrêter :
  - les routes du nair à tous leurs %, avec la visée du spike ;
  - toutes les routes de combo, avec kill confirms et 0 to death ;
  - l'infini ;
  - les routes de cette session : dthrow > EWGF > nair, EWGF > nair > nair, DGF > fsmash à 65-75 %, EWGF > 4 crouch jabs, sature > tsunami > EWGF, tsunami > EWGF > up smash, grab > EWGF > up B ;
  - chaque enchaînement vu en match qui rate encore sur ce perso (au moins 3 essais, moins de 80 % de réussite), à 0, 30 et 60 %.
- Pas de Ferps dans ce mode (il tourne sur FD).

## v285 — Ferps après dthrow > EWGF, DGF > fsmash au rebord
- **Ferps** : la décision se prend pendant la paralysie de l'EWGF, quand Terry est encore figé près du sol. Le test « au-dessus de la plateforme » de la v280 ne passait donc jamais. Pendant la paralysie, c'est maintenant sa hauteur après la montée de l'EWGF (~38, mesurée) qui compte.
- **DGF > fsmash** : un DGF qui touche de 60 à 90 %, Terry à moins de 35 du bord : fsmash bufferisé tout de suite, au lieu du sature.

## v286 — micro-situations et remise en question des options
- **Ce qui est suivi** : chaque situation de jeu est un épisode, jugé sur son vrai résultat :
  - **ledgetrap** : réussi s'il le touche avant que Terry revienne libre ; raté si Terry revient (1 s libre) ou le touche ;
  - **edgeguard** : réussi si Terry meurt ou est touché ; raté s'il revient ;
  - **recovery** : réussi au rebord ou sur la scène sans être touché ; raté s'il est touché ou meurt ;
  - **juggle subi** : réussi s'il se pose sans être touché ;
  - **neutral** : réussi s'il touche le premier ; raté s'il est touché le premier ;
  - **bouclier** : réussi s'il en sort sans être touché ni attrapé.
- **Micro-situations** : chaque situation est précisée par son contexte :
  - la distance (collé / mi-distance / loin) ;
  - ce que fait Terry (au sol, saute, au-dessus, en bouclier, en power wave, dans un coup) ;
  - la hauteur, et si le bord est gardé ;
  - au rebord, l'option que Terry prend.
- **Les options sont jugées dans leur micro-situation exacte** : chaque coup lancé, chaque réaction, chaque façon de revenir, chaque place au ledgetrap, chaque choix défensif.
- **Remise en question** : une option qui rate dans une micro-situation (4 essais au moins, moins de 35 %) est jouée moins, et d'autres sont essayées. Ce qui marche y gagne de la valeur. Une option écartée revient si elle se remet à marcher.
  - neutral : la valeur de chaque coup, ±3 ;
  - recovery : une autre façon de revenir ;
  - ledgetrap : une autre place ;
  - défense : le poids de chaque option.
- **Bilan en fin de partie** : « MICRO-SITUATIONS DE LA PARTIE », les pires d'abord. Puis « À TRAVAILLER » pour les 3 pires, avec les options remises en question et celles qui marchent.
- Tout est sauvegardé.

## v287 — compteur de combos, EWGF après airdodge, ZR lance le labo NUIT
- **Compteur de combos** : deux coups identiques de suite étaient fusionnés (« 4 crouch jabs > EWGF » compté 2 coups, combos 3+ toujours à 0). Maintenant, chaque nouveau départ de l'animation compte comme un nouveau coup. Les touches d'un même coup multi-touches restent un seul coup.
- **EWGF sur l'atterrissage de l'airdodge (après le down throw)** : il partait trop tôt. Il touche maintenant au moins 2 frames après qu'il s'est posé, plus le délai en ligne.
- **ZR (appui court, en entraînement, bot aux commandes)** : lance le labo NUIT.

## v288 — tsunami en neutral, analyse des morts
- **Tsunami en neutral** : le tsunami qui ne tue pas n'est plus lancé de mi-distance (là où l'EWGF n'est pas encore à portée). Kazuya avance en CDC jusqu'à la distance de l'EWGF.
- **Analyse de chaque mort** : à chaque stock perdu, le journal affiche « MORT à X % dans « micro-situation » (joué : …), juste avant : … -> mieux : … ».
  - La partie « mieux » donne l'option qui marche le mieux dans cette micro-situation (prouvée, au moins 2 essais, 50 % ou plus), sinon une piste selon la situation.
  - Les options jouées juste avant la mort comptent un échec de plus, donc elles sont remises en question plus vite.
  - En fin de partie : « SES MORTS DE LA PARTIE ET CE QU'IL CHANGE ».

## v289 — Gates of Hell à 0 % bloqué partout, EWGF debout, remise en question en edgeguard et en juggle
- **Gates of Hell sous 80 %** (sauf s'il tue), maintenant bloqué partout :
  - dans la branche des grabs du planificateur, que l'interdiction de la v283 ne voyait pas ;
  - dans la conversion grab -> Gates of Hell (back throw voulu). Avant 80 %, le grab reste un grab (down throw et sa suite).
- **EWGF / WGF** : l'EWGF accroupi ne sort qu'à 78 % (variante 5 : WGF ou sature), l'EWGF debout à 99,6 %. Tant que l'accroupi est sous 90 %, Kazuya attend debout au lieu d'accroupi (poursuite, atterrissage de l'airdodge).
- **Remise en question en edgeguard** : les aerials qui ratent dans la micro-situation ne sont plus proposées.
- **Remise en question en juggle subi** : une sortie qui rate est remplacée par une autre (airdodge, fastfall, double saut loin, nair en descendant).
- **Wind God Step** : c'est le crouch dash, déjà appris et vérifié (517 / 530). Il sert pour toutes ses approches (« CDC enchaînés », wavedash) et le labo le règle.

## v290 — plus d'EWGF dans l'invincibilité de son tech
- Après le down throw, Terry encore en hitstun (tumble) qui se pose avant le contact peut tech (intangible ~20 f). Le bot lançait l'EWGF sur son atterrissage, en plein dans l'invincibilité.
- Maintenant, pas d'EWGF dans ce cas : il attend de voir s'il tech, et la punition du tech (à la fin de son intangibilité, apprise par animation) prend la suite.
- Le contact en l'air avant qu'il se pose reste permis. Les coups qui ne mettent pas en tumble (crouch jab, nair qui spike) ne sont pas concernés : ils ne se techent pas.

## v291 — tsunamis à la chaîne, Ferps sur plateforme mobile
- **Trois tsunamis d'affilée** : sa grande portée en faisait souvent le seul coup qui touche, en punition d'airdodge, en « suite au sol » et en « dftilt > dftilt ». Le tsunami n'est plus permis qu'après le sature (ta macro sature > tsunami > EWGF) ou s'il tue. Ailleurs, c'est l'EWGF.
- **Ferps refusée sur Smashville** : la plateforme mobile était prévue 48 frames après la décision, donc trop loin. Elle est maintenant prévue à l'atterrissage réel (contact + 48), et sa position actuelle est aussi essayée.
- **Ferps non lancée alors que l'EWGF l'envoie au-dessus d'une plateforme** : le journal donne maintenant la raison, avec les positions de Kazuya, de Terry et des plateformes.

## v292 — tech chase
- **Punition du tech** : le bouton part plus tôt du délai des inputs, pour que le contact tombe à la première frame après son intangibilité, en ligne comme hors ligne.
- **Tech raté** : plus toujours le crouch jab. Il fait un mixup : crouch jab, ou il attend son option de relevé pour la punir. Le choix est pondéré par ce qui marche dans la micro-situation.
- **Nouvelle micro-situation « tech chase / son option »** : réussie s'il le touche avant qu'il soit libre, ratée s'il est libre 20 frames.

## v293 — labo NUIT : footstool > Rage Drive, suite de l'EWGF annulée
- **Labo NUIT** : nouvelle route EWGF > footstool > nair > fastfall > Rage Drive, avec Kazuya mis à 110 % (en Rage) et Terry à 50, 60 et 70 %.
- **EWGF qui touche, puis Kazuya reste au sol** : quand la suite de l'EWGF était annulée parce que Terry avait dérivé, aucune autre suite n'était cherchée. Maintenant, si Terry est encore en hitstun, une nouvelle suite est cherchée tout de suite.

## v294 — labo NUIT : routes footstool complètes, dsmash au rebord, mise de côté, exploration
- **Routes footstool complètes** : avant, la mission footstool ne jugeait que le footstool et ne jouait pas la suite. Maintenant, après le footstool, il joue le nair (fastfall choisi par le planificateur), puis le finisher. La route n'est réussie que si le finisher touche.
  - EWGF > footstool > nair > fastfall > Rage Drive : Kazuya à 110 % (Rage), Terry à 50, 60 et 70 %.
  - EWGF > footstool > nair > dsmash au rebord (nouveau) : départ à 45 du bord droit, Terry entre Kazuya et le bord, Terry à 50, 60, 70 et 80 %. La bonne hitbox du nair se trouve en essayant (spacing choisi par le planificateur).
- **Mise de côté** : une route passe déjà à la suivante après 10 essais ratés. En plus, au labo NUIT, une route qui finit 3 tours de suite sans aucune réussite est mise de côté pour la nuit (« MISE DE CÔTÉ » dans le journal) ; le temps va aux autres.
- **Exploration** : après tout ce qu'il connaît, il ajoute jusqu'à 60 enchaînements jamais essayés sur ce perso (8 coups de départ × 12 suites), chacun à un %, soit environ une heure. Ce qui marche entre dans ses enchaînements réels, et le match s'en sert.

## v295 — contradictions entre garde-fous corrigées, et LA cause des Ferps ratées en match
- **Ferps** : la Ferps de ta démo devait démarrer au plus tard 24 frames après le contact de l'EWGF. Au labo, elle part à +22. En match, la décision tombe quand Kazuya sort de l'EWGF (~+27) : elle était donc toujours refusée, et il continuait le combo comme s'il n'y avait pas de Ferps.
  - Démarrée en retard, toute la séquence est décalée d'autant, jusqu'à 8 frames. Le mouvement reste celui de ta démo.
  - Distance acceptée jusqu'à la plateforme : 28 au lieu de 22.
- **Planificateur contre garde-fous** : un EWGF refusé au lancement (intangible, tech possible, trop haut, trop bas) était rechoisi à chaque frame, et Kazuya restait planté. Même chose pour le contrôle d'état, qui l'annulait 3 fois de suite. Maintenant, un EWGF refusé est retiré du choix pendant 8 à 10 frames, et il fait autre chose.
- **Labo contre match** : les routes que le match interdit (WGF, tsunami ailleurs qu'après le sature, GoH sous 80 %, Heaven's Door) ne pouvaient jamais partir au labo ; il y perdait 8 essais par route à chaque tour. Elles sont retirées du labo NUIT.
- **Recovery** : depuis la v264, le mélange « double saut tout de suite » faisait la même chose que « rebord bas », alors que les micro-situations les jugeaient comme deux options. Maintenant il fait vraiment son double saut dès qu'il est sous le rebord.
- **Journal** : les messages « Ferps refusée » et « rien ne passe après l'EWGF » partageaient un même compteur et pouvaient se masquer l'un l'autre. Ils sont séparés.

## v296 — après le jab 1-2, il punit l'option de Terry
- Après le jab 1-2 qui touche, il lit ce que fait Terry, et punit son option :
  - Terry bloque : grab, ou Gates of Hell dès 80 % ;
  - Terry saute : EWGF en anti-air, ou up smash / uair ;
  - Terry encore en hitstun : EWGF, ou crouch jab ;
  - Terry attaque ou bouge : EWGF (invincible au démarrage).
- C'est noté comme option dans la micro-situation, donc remis en question si ça rate.

## v297 — compteur des situations
- « Bouclier puni 4/3 » : un même passage dans une situation pouvait être compté puni plusieurs fois. Maintenant, une punition au plus par passage.

## v298 — labo des recovery (mode NUIT)
- **Au début de chaque tour du labo NUIT**, il travaille ses recovery : Kazuya est posé hors de la scène (avec son double saut) à 5 distances (25 à 105 du bord) et 4 hauteurs (-55 à +30), et il essaie 5 façons de revenir :
  - rebord bas (double saut tard) ;
  - double saut tout de suite ;
  - up B au plus bas ;
  - up B en angle large ;
  - up B vertical.
- C'est 100 essais par tour. Revenu au rebord ou sur la scène = réussi ; mort, trop bas ou 7 s = raté. Le bilan donne la distance max d'où chaque façon remonte.
- **En match**, la façon de revenir est tirée au hasard parmi celles qui ont marché depuis cette distance et cette hauteur (le mixup), jamais celles qui y ratent. L'angle de l'up B suit la façon choisie. Tout est sauvegardé.

## v299 — ledgetrap avec feintes, spéciaux de Terry qui tombent, respawn
- **Ledgetrap** : placé, il ne reste plus immobile. Toutes les 0,4 à 1 s, une feinte tirée au hasard, jamais la même deux fois de suite :
  - un pas vers le rebord puis retour ;
  - accroupi (pour appâter son attaque de relevé) ;
  - recul ;
  - bouclier bref ;
  - pause, EWGF prêt.
  Les feintes sont jugées dans la micro-situation ledgetrap : celles qui ratent sont remises en question.
- **Crack Shoot / Power Dunk (ses spéciaux) qui descendent sur Kazuya** : il recule hors de portée, et son atterrissage est puni par la punition normale. Sans place derrière lui, il met le bouclier.
- **Respawn** : tant que Terry est invulnérable (plateforme, puis ~2 s), aucun coup. Kazuya garde 45 de distance, vers le centre, jamais vers le vide.

## v300 — EWGF dans le Crack Shoot / Power Dunk
- Quand un de ses spéciaux descend sur Kazuya : d'abord l'EWGF dedans, calé par le planificateur sur sa descente. Sinon il recule hors de portée, puis la punition normale prend son atterrissage. Plus jamais de bouclier dans ce cas.

## v301 — le 1er nair au rebord = le même que le combo normal
- EWGF > nair > nair collé au rebord : le 1er nair est maintenant ton geste habituel (même timing, même distance, même fastfall), comme au milieu de la scène. Avant, il fallait 25 de place, sinon le planificateur jouait un autre nair. Seules conditions : Kazuya à plus de 8 du bord, Terry encore au-dessus de la scène. Le 2e nair dehors suit.

## v302 — PLANTAGE corrigé, fair en edgeguard, recovery au rebord, Heaven's Door à stock d'avance
- **Plantage du jeu après EWGF > aerial** : c'était une récursion sans fin.
  - Après un EWGF, un bair / fair / uair passait par la recherche d'up smash sur sa chute (usmash_chase).
  - Cette recherche relance elle-même un RAR bair (v268), et ce bair repassait par la recherche d'up smash, et ainsi de suite jusqu'au débordement de la pile.
  - Une garde empêche maintenant la recherche de se rappeler elle-même.
  - Note : le seul crash.txt sur la SD date du 18 novembre ; celui de ce soir n'a pas laissé de trace (une pile qui déborde n'écrit rien).
- **Edgeguard** : le fair passe avant l'up air. L'up air seulement si rien d'autre ne passe.
- **Labo des recovery** : réussi = accroché au rebord. Revenir sur la scène sans prendre le rebord compte comme raté.
- **Stock d'avance** : après un EWGF près du bord, si rien d'autre ne tue (ni up smash, ni up B, ni RAR bair), il fait saut > Heaven's Door en l'air sur sa trajectoire (DI comprise). Kazuya l'emmène au fond et la double mort lui donne la victoire.

## v303 — Ferps : les quatre chemins qui la court-circuitaient
Partie PS2 (journal v302, f12371) : grab > EWGF, Kazuya juste sous la plateforme, Terry qui part au-dessus, et pourtant « Ferps PAS lancée ». Quatre chemins passaient avant la Ferps ou la coupaient :
1. **La route maîtrisée au labo** (grab > EWGF > nair) imposait le nair : la Ferps était exclue d'office. Plus il avait appris de routes, moins il faisait de Ferps.
2. **L'infini au crouch jab** sur un EWGF d'ouverture à bas % imposait le crouch jab, pareil.
3. **La macro du confirm** (sature > tsunami > EWGF > up smash) et **l'up smash au % de kill** attendaient sa DI pendant toute la paralysie, puis la Ferps était hors délai.
4. **Un pile ou face** : sa DI tenue et le combo normal possible, la Ferps n'était jouée qu'une fois sur deux.

Maintenant, quand l'EWGF l'envoie vers une plateforme d'où la Ferps est faisable, la Ferps passe en premier, avant l'infini, les routes du labo et la macro, et à chaque fois. Seules exceptions : un up smash qui peut vraiment tuer, ou une suite normale qui tue. La vérification de sa DI avant le double saut reste là pour annuler si, finalement, il ne va pas sur la plateforme.

## v304 — la Ferps décidée sur sa trajectoire
La Ferps ne dépend plus de la position de Terry au moment de l'EWGF, mais de l'endroit où il va.

**Comment c'est calculé**
1. **Sa DI** : le stick qu'il tient pendant la paralysie.
2. **Son éjection** : le modèle, avec la montée réelle mesurée (x1,33 à 1,38).
3. **Le croisement** : la frame où il redescend à la hauteur d'une plateforme, et là où il est à ce moment-là.

**La règle**
- Il croise sur la plateforme : Ferps.
- Il ne monte jamais au-dessus, ou il croise à côté : pas de Ferps, combo normal (route du labo, infini, nair…).
- Une fois libre (fin de son hitstun), Terry peut dériver d'environ 1 par frame : la marge grandit avec ses frames de liberté avant le croisement, jusqu'à 12.
- DI tenue : sa DI décide. Stick au neutre : il faut 2 trajectoires sur 3 (DI in / aucune / out) qui se posent dessus.

**Quand c'est tranché**
À la dernière frame utile, juste avant que Kazuya redevienne libre. La vérification de sa DI avant le double saut reste en place.

**Dans le journal**
« Ferps ? sa trajectoire après l'EWGF : … », avec le résultat pour chaque DI (où il croise la hauteur de la plateforme, la marge).

## v305 — la nuit perdue corrigée, Ferps apprises par map
- **Ce qui s'est passé cette nuit** : environ 2 h 07 de vrai labo, puis plus rien jusqu'au matin.
  - Le 1er tour a tout fait : les 100 recovery, les combos et l'exploration.
  - À la fin du tour, l'infini était mesuré à tous les %, et une vieille règle a basculé le labo en mode COMBOS (« le banc passe aux COMBOS »).
  - En mode COMBOS, tout ce qui était déjà fait est retiré, et il ne restait que les missions Ferps, qui se ferment aussitôt sur FD. Résultat : environ 2 400 tours vides.
- **Corrections** :
  - Ce basculement ne se fait plus que depuis le mode INFINI.
  - Sans plateforme sur la scène, les missions Ferps sont retirées au début du tour.
  - Un tour vide n'est plus possible : il garde au moins l'infini.
- **Ferps par map** :
  - En mode NUIT sur une map à plateformes (PS2, Hollow Bastion…), il fait les Ferps d'abord (5 positions × 4 %, toutes DI), puis tout le reste.
  - Le moment du double saut de ta démo s'apprend PAR MAP. Au labo, il essaie les décalages 0, +1, -1 et +2 frames, 3 fois chacun, puis garde le meilleur pour cette map. En match, il prend le meilleur de la map en cours.
  - Ce qu'il apprend sur PS2 ne touche pas Hollow Bastion.

## v306 — plantage au labo des recovery, nouveau raccourci du bot
- **Plantage** : après un essai de recovery raté, Kazuya réapparaissait, et le labo le replaçait de force hors de la scène (avec un changement d'état) pendant sa réapparition, ce qui faisait très probablement planter le jeu. Maintenant il ne le replace que debout, libre et sur la scène (attente, marche, accroupi), au moins 1 s après une réapparition, et jamais pendant une entrée en scène, une mort, au rebord ou pris.
- **Prendre / rendre le contrôle du bot : ZR + X tenus 0,5 s** (bouclier + saut, sans croix). Bouclier + croix bas ne fait plus rien. Les raccourcis avec bouclier + saut + croix (labo, revanche, mode du labo) ne changent pas.

## v307 — sur une map à plateformes, les Ferps directement
- Labo NUIT sur une map à plateformes (PS2, Hollow Bastion…) : plus de labo des recovery, les Ferps passent tout de suite en premier. Les recovery se font seulement sur une scène sans plateforme (FD).

## v308 — timings du nair, EWGF qui sortaient en WGF
- **Timings du nair** : son geste EWGF > nair se calait sur tes 10 démos les plus récentes. Tes 8 démos du matin à 53 % n'avaient fait qu'un spike, donc il copiait des nairs qui touchaient SANS spike. Maintenant le geste ne se règle que sur des démos qui ont spiké (les 10 plus récentes de tout l'historique). Une démo qui touche sans spike ne compte plus.
- **La nuit n'a pas cassé les inputs** : EWGF debout 99,4 %, en marche 91 %, accroupi 80 %, comme avant.
- **WGF** : ils venaient des EWGF lancés en marche (1 sur 10 raté) et accroupi (1 sur 5). Leur fiabilité compte maintenant au cube (0,75 et 0,51 au lieu de 0,91 et 0,80). Le planificateur prend l'EWGF debout dès qu'il passe au même moment.

## v309 — side B après la Ferps, la DI décide la Ferps, l'infini à bas % aussi avec le labo allumé
- **Side B après la Ferps** :
  - Le bouton part pendant la fin de son atterrissage (le jeu le garde en mémoire), 4 frames plus tôt qu'avant.
  - Sur un relevé qui commence, il attend la fin de l'intangibilité apprise pour cette animation (avant, f4308, il est parti dans l'intangibilité, dans le vide).
- **Ferps ou combo : la DI décide** :
  - DI tenue pendant la paralysie : elle décide tout de suite.
  - Stick au neutre : la Ferps part si une DI le pose sur la plateforme, puis sa vraie DI, lue à sa sortie de paralysie avant le double saut, tranche : il continue, ou il l'abandonne pour le combo en l'air.
- **EWGF > nair > EWGF à 0 %** : la règle « EWGF à bas % -> crouch jab > infini » était coupée dès que le labo était allumé. Contre toi en entraînement, il repartait donc au nair. Elle n'est plus coupée que pendant une mission de route du labo.

## v310 — recovery au rebord, EWGF en marche, combos true, labo
- **Recovery** : éjecté haut (plus de 60 au-dessus, ou plus de 30 avec Terry loin), il retombait SUR la scène. Maintenant, toujours le rebord : il tombe juste à l'extérieur, à 6-10 du rebord, en fastfall s'il est haut, puis le prend.
- **Régression de la v308 corrigée** : l'EWGF en marchant, son outil principal en neutral, était pénalisé au cube (0,75), et le bot jouait d'autres coups. Il est maintenant pénalisé au carré (0,83). L'accroupi reste au cube.
- **Combos pas true** :
  - La route du labo relançait l'EWGF après un nair même sans spike. Après un nair, elle ne continue maintenant qu'après un spike.
  - Garde-fou général : une suite de combo dont le contact arriverait après la fin de son hitstun (délai des inputs compris) n'est plus lancée. Dans le journal : « … PAS lancé : pas true ».
- **Labo** : Terry est toujours replacé dans les bords réels de la scène du moment (à 15 près), en plus des bornes mémorisées.

## v311 — plat drop en crouch dash (CDC-DB)
- La tech du Wind God Step sur une plateforme : le Crouch Dash Cancel Crouch (CDC-DB, wiki Dragdown : avant, bas, bas-avant, neutre, bas-arrière). Sur une plateforme, il fait passer Kazuya à travers (plat drop), en crouch dash, haut du corps intangible, plus vite qu'un saut ou qu'une marche.
- Kazuya debout sur une plateforme, Terry plus bas sur la scène (à moins de 70), pas en hitstun ni invulnérable : il descend vers lui comme ça, au plus une fois par seconde. Noté dans les micro-situations.

## v312 — Wind God Step (la glissade du bord de plateforme, vidéo de Parz)
- **Déclenchement** : le sature (stature smash) touche sur une plateforme, le bord de la plateforme est devant Kazuya à 30 au plus, et Terry est près de ce bord (ou déjà en train de tomber). La macro ne lance alors pas le tsunami.
- **La glissade** :
  - crouch dash bufferisé pendant la fin du sature, puis laissé filer, stick au neutre, jusqu'à ce qu'il pousse Kazuya hors de la plateforme (~8-9 frames dans la vidéo) ;
  - dès que Kazuya est en l'air : bas-arrière 2 frames ;
  - en tombant : le nair, pour faire tomber Terry aussi ;
  - une fois posé : DGF dès 55 %, EWGF en dessous, pour la suite du combo.
- Seulement de 30 à 65 % (à privilégier vers 50). Vers 70 % et au-dessus, le confirm de base (sature > tsunami > EWGF > up smash).
- Pendant la descente, il se place à ~8 devant Terry avant le nair.
- Abandon au bout de 1,5 s. Le journal écrit « WIND GOD STEP » et chaque étape.
- **Limite** : il le fait quand la situation se présente (sature au bon endroit), mais il ne cherche pas encore à se placer exprès pour la provoquer.

## v313 — le Wind God Step au labo (avec les Ferps), réglé sur la vidéo
- **Nouvelles missions du labo NUIT** : « Wind God Step » à 40, 50 et 60 %, sur les maps à plateformes. Les Ferps restent en premier.
  - **Placement (comme la vidéo)** : les deux posés sur la plus large des plateformes, Kazuya à 28 du bord droit, Terry à 14 (entre Kazuya et le bord), Kazuya tourné vers lui.
  - **Essai** : le sature, puis le jeu du match (la glissade se déclenche toute seule).
  - **Réussi** si le sature, le nair et le DGF / l'EWGF touchent (3 coups). 3 réussis de suite = maîtrisé ; 10 essais sans y arriver = réessayé au tour suivant.
  - Retirées sur une scène sans plateforme.
- **Vérifié avec la vidéo de Parz** :
  - le crouch dash est bufferisé dans les 3 dernières frames du sature (« I get it on frame 3 »). Avant, il était appuyé dès que le sature touchait, trop tôt pour être gardé par le jeu ;
  - le % est compté avant le sature (30 à 65 %) : à 60 %, le sature le passait à ~71 % et la glissade ne partait jamais.

## v314 — fenêtre de version au lancement
- 12 s après le lancement du jeu, une fenêtre affiche « KAZUYABOT vXXX chargé », avec les deux raccourcis principaux. Elle se ferme avec A.
- Ce n'est pas un bandeau en haut de l'écran : le mod ne sait afficher que la fenêtre du système.
- Elle est lancée depuis un fil à part : si le jeu plante au démarrage, c'est elle, et il suffit de la retirer.

## v315 — fenêtre ON / OFF du bot remise
- Les fenêtres de confirmation (bot ON / OFF, labo, mode auto) étaient coupées dans la configuration depuis la v57. Elles reviennent : contre un CPU, ou contre un humain en local (délai des inputs mesuré de 2 frames au plus). Jamais en ligne, où la pause casserait la partie.
- Le texte de la fenêtre donne les raccourcis à jour (ZR + X pour le bot, ZR pour le labo NUIT).

## v316 — progrès du labo écrits tout de suite, timings de nair protégés
- Au labo, chaque résultat d'essai (Ferps et décalage par map, Wind God Step, routes…) est écrit sur la SD tout de suite. Avant : à la prochaine accalmie, jusqu'à 30 s plus tard. Couper le jeu ne perd plus rien, et tout est rechargé au lancement suivant.
- Le nair du Wind God Step (en tombant d'une plateforme) n'apprend pas la visée du spike : les réglages du nair de combo restent ceux d'avant. La Ferps ne touchait déjà pas aux réglages de nair.

## v317-v318 — Ferps apprise par map, Rage Drive, recovery sous la scène, edgeguard
- **Ferps** (Small Battlefield : lancée alors que l'EWGF ne l'envoyait pas sur la plateforme) :
  - Lancement : sa DI tenue décide ; stick au neutre, il faut 2 DI sur 3 (v309 : 1 suffisait).
  - Vérification avant le double saut, stricte, sur sa vraie trajectoire (DI lue) : il doit croiser la plateforme (à 2 près, plus la dérive possible une fois libre, 10 au plus). Fini le « il est à peu près au-dessus ».
  - Apprise par map : à chaque Ferps vérifiée, il note où il avait prévu que Terry croise la plateforme et où il la croise vraiment, et corrige ses prévisions de cet écart moyen sur cette map (« Ferps apprise : prévu x…, réel x… »). Sauvegardé dans learned/ : les mises à jour ne l'effacent pas.
- **Rage Drive qui le faisait SD** : en Rage, près du bord (moins de 30 devant lui) et sans stock d'avance, ni Rage Drive ni grab (qui part en Rage Drive).
- **Recovery sous la scène** : mort à y-132 sans avoir fait l'up B. Sous la scène et déjà bas, il fait l'up B en ressortant le long du mur.
- **Edgeguard sur un Terry sans options** : la règle « seulement s'il tue » est élargie. Un fair, bair ou dair (spike) passe aussi quand il est déjà sous le rebord ou à plus de 35 du bord : ça le tue en pratique.
- **dthrow > EWGF au rebord** : si rien de mieux ne passe, les options du bord (up smash, up B, RAR bair), et en dernier un fair qui le met dehors pour l'edgeguard.

## v319 — edgeguard sans dair, ledge trump > drop > bair, fair d'approche en auto-cancel
- **Edgeguard** : plus jamais de dair hors de la scène (il emporterait Kazuya).
- **Ledge trump** : quand Terry pend au rebord (une fois sur trois environ, au plus toutes les 4 s, sauf si ça rate dans cette micro-situation) : Kazuya court au bord, tombe et reprend le rebord sous lui, ce qui l'en éjecte. Ensuite, au rebord, il le lâche (bas) et fait un bair vers lui, puis revient avec sa recovery.
- **Auto-cancel en neutral** : l'approche « fair en atterrissage » sortait le fair à mi-saut puis fastfall. Kazuya se posait vers la frame 12-14 du fair, avec 10 frames de lag. Maintenant le fair sort dès le début du saut court, sans fastfall : Kazuya se pose après la frame 25 du fair (auto-cancel), avec 3 frames de lag seulement.
- Frames des aerials (UltimateFrameData) : nair AC dès 25, fair dès 25, bair 1-4 et dès 35, uair dès 30, dair dès 50. Le planificateur les utilisait déjà.

## v320 — confirm hors de portée, Ferps sans demi-tour inutile
- **Confirm** : la macro lançait l'EWGF « à ton délai » même quand le tsunami avait envoyé Terry hors de portée (y110 à 88 %). L'EWGF de la macro part maintenant seulement s'il est à portée (moins de 30 au-dessus, 25 de côté). Sinon la macro s'arrête et le planificateur choisit.
- **Ferps** : le RAR (demi-tour à +28) partait avant que sa vraie DI soit lue (+33). Quand la Ferps était abandonnée, Kazuya était déjà retourné et ratait son combo normal.
  - Sans DI tenue, la séquence attend sa DI avant le dash et le demi-tour (7 frames plus tard).
  - Abandonnée avant le saut, il n'y a ni saut ni demi-tour : combo normal.

## v321
- Confirm tsunami → EWGF : la relance du tsunami s'arrête dès qu'il est sorti (plus de A en trop = plus de 2e coup du tsunami), et le A de l'EWGF n'est appuyé qu'une fois le tsunami fini (avant, 4 frames plus tôt, il tombait dans la fenêtre du 2e coup).
- Ledge trump : déclenché pile quand Terry accroche le rebord (≤ 3 frames), au lieu d'une fois sur trois au hasard ; toujours max une fois / 4 s et mis de côté si ça rate.

## v322
- Ferps : le demi-tour (RAR) part toujours après la sortie de paralysie de Terry (+33), DI tenue ou pas : la vérification de sa vraie trajectoire tranche avant de se retourner (avant, DI tenue : demi-tour à +28, abandon une fois en saut, nair dos à lui).
- Ferps : si Terry est à portée du nair pendant la montée (trajectoires prolongées sur ses frames actives), le nair est retiré : Kazuya se pose sur la plateforme sans le toucher.

## v323
- Ferps : le nair est remis (v322 le retirait : double sauts sans nair).
- Ferps : décision avant d'agir : tant que la trajectoire de Terry est illisible (paralysie longue à haut %), le dash est prolongé, jamais de demi-tour avant la vérification (abandon au sol au-delà de +46). Fini le « EWGF > saut > up smash ».
- Up B après EWGF (DI out) : saut complet seulement (plus de dash + short hop, 7 unités trop court).
- Up smash après EWGF : seulement quand Terry redescend, 6 sous le haut de la zone (il partait trop tôt).
- Couverture du tech après la Ferps : table apprise et sauvegardée (DGF / side B / crouch jab / utilt, par option et tranche de 20 %), DGF favori a priori.
- Petits lags au kill : sauvegarde 100 frames après la mort, mise en texte du fichier appris hors du fil du jeu.

## v324
- Couverture du tech : si Terry est libre (bouclier, ou sorti de son tech / relevé / roll) avant le contact, l'essai est compté RATÉ même si le coup touche ensuite (pas true).
- Rage : Kazuya connaît l'effet de ses propres % (éjection x1.0 à 35 % jusqu'à x1.1 à 150 %, et dégâts x1.1 en Rage dès 100 %) : son % « équivalent » sans rage (même éjection de l'EWGF) sert à lire tout ce qui est appris par % (timings du nair, paralysie de l'EWGF) et à enregistrer les nouvelles mesures. Le journal le dit (« lui 80 % se joue comme 92 % sans rage »).
- Ferps : DGF bufferisé pendant la descente du nair (bas tenu) quand Terry tech déjà sur la plateforme et que la table de couverture choisit le DGF.

## v325
- Ferps : le décalage de la séquence (v320-v324) ne marchait pas (le trou entre deux étapes était sauté : demi-tour toujours à +28). Corrigé : toute la séquence de ta démo part plus tard, Kazuya debout en attendant : la vraie DI de Terry est lue AVANT le demi-tour ; s'il ne va pas sur la plateforme, pas de demi-tour, combo normal.
- Ferps : le nair attend (jusqu'à 12 frames) tant qu'il toucherait Terry pendant ses frames actives (trajectoires prolongées), jamais retiré.
- EWGF > up smash : tout up smash après l'EWGF passe par la macro (suivi de sa DI sous lui), même quand le planificateur / une route le propose.
- Après la Ferps : DGF instant (tech, roll à portée, et tech raté sur la plateforme), bufferisé pendant la descente du nair.

## v326
- Footstool : seulement quand AUCUNE suite de combo n'est trouvée, au labo comme en match (avant, au labo : dès qu'il « valait plus »). Ferps abandonnée au sol : pas de footstool, combo normal.
- Ferps : dès que le nair a touché, fastfall jusqu'à la plateforme, puis l'EWGF bufferisé de la suite du nair à la 1re frame (labo : 21 frames à redescendre, EWGF dans son bouclier).

## v327 : passe sur les règles contradictoires
- Fair au rebord après dthrow > EWGF : il était demandé puis refusé deux fois (routes + verrou « pas d'aerial après l'EWGF ») : Kazuya ne faisait rien. Autorisé.
- Side B > sature (ton confirm) permis aussi quand le planificateur reprend la main.
- Après la Ferps : DGF favori partout (plus de side B sous 80 % / utilt au-dessus) ; tech raté : DGF instant partout.
- Détail dans revue_regles.md.

## v328
- Temps de décision : chaque décision de plus de 6 ms (le jeu a 16,7 ms par frame) est notée dans le journal (« DÉCISION LENTE », avec ce qui se décidait) pour supprimer les pointes une à une (moyenne 0,5-1,2 ms, pointes mesurées à 19 et 388 ms). Délai de réaction : déjà 0 frame (seule la frame de l'input du jeu reste).

## v329
- SDI : une entrée de SDI à CHAQUE frame du hitlag (stick qui alterne entre deux directions à ±45° de la direction voulue, jamais au neutre) au lieu d'une frame sur deux (direction / neutre). Mêmes directions qu'avant (vers Terry sur jab > Power Dunk, hors du coup sur ses gros coups, vers le bas pour tomber d'un multi-coups).

## v330 : lecture du neutral de Terry
- Ses initiatives (aerial, dash attack, grab, Power Wave / Burn Knuckle, saut, poke au sol, attente) sont apprises PAR DISTANCE (moins de 20, 20-40, 40-70, plus de 70), avec leur rythme (à quel point il lance vite quelque chose à cette distance). Gardé d'une partie à l'autre contre un joueur humain (learned/joueur_terry.txt).
- Chaque engagement de Kazuya est jugé sur TOUS les scénarios : sa réaction (bouclier, saut, attaque, esquive, recul) et ce qu'il lance lui-même avant le contact, chacun avec ce que le coup y gagne ou y perd (anti-air contre son aerial, coup qui le dépasse en portée contre son dash attack / poke, toute hitbox contre son grab, coup dans le vide s'il saute). Le coup choisi est celui qui vaut le plus en moyenne sur ses scénarios probables.
- Journal : « lecture neutral : à 35 il lance 40 % du temps en 20 f ; surtout dash attack 45 %... ».

## v331
- Journal : « HABITUDE VUE : au rebord : il fait surtout « saut » (48 %, sur 12 fois) : je la couvre », « HABITUDE PUNIE : ... », puis s'il la refait (il ne s'adapte pas : j'insiste) ou s'il change (il s'adapte : je mélange). Pour toutes ses situations (approche, hors bouclier, coin, atterrissage, sortie de combo, tech, relevé, rebord, neutral).
- Placement en neutral selon ses habitudes à cette distance : il campe / zone -> Kazuya se colle à la portée de l'EWGF côté centre (il doit agir ou finir au rebord) ; il attaque souvent -> juste hors de sa portée pour punir son coup dans le vide à l'EWGF. Le journal dit le placement choisi.
- Nouvel adversaire (bouclier + croix haut sur la manette du bot, labo coupé) : la fiche du joueur gardé (learned/joueur_<perso>.txt) n'est plus écrasée par le nouveau jusqu'au redémarrage du jeu.

## v332 : contre Terry, Kazuya joue en second
- Placement par défaut juste hors de sa portée (il attend son engagement pour le punir), plus de ruée en CDC ni de fair d'approche : replacement en dansant (dash dance / CDC sur place) à sa distance.
- À mi-distance, il n'engage de lui-même que sur un coup qui rapporte vraiment (seuil +5) ; au corps à corps (Terry venu à lui) et sur les punitions, rien ne change.
- Exception : Terry qui campe plus de 3 s (rien lancé, à plus de 30) : Kazuya vient se coller à la portée de l'EWGF côté centre pour le forcer.

## v333 : infini jusqu'à 110 %
- Infini crouch jab : si la place derrière Terry suffit pour l'emmener à ~110 %, il continue jusqu'à 110 puis sort en EWGF > up smash (macro : suivi de sa DI). Pas de sortie risquée avant : seulement un kill sûr (pire DI), ou une route du graphe sûre à 90 % (40 % avant).
- Pas la place pour 110 : comme avant (sortie EWGF > nair > side B / confirm aux % de ton finisher, ou la sortie avant le rebord).
- Contradiction corrigée : après l'EWGF dès 100 %, la Ferps vers une plateforme ne remplace plus l'up smash / up B qui tue.

## v334 : premières leçons de la masterclass Neutral
- Règle de 3 : une option punie deux fois de suite (dans une même situation) ne revient presque jamais la 3e fois : sa probabilité est divisée par ~7 pour la décision suivante ; le journal le dit (« RÈGLE DE 3 »).
- « Chaque mouvement est une question avec des réponses attendues ; le dash dance sans but rend indisponible » : en second contre Terry, à sa portée d'engagement, Kazuya se commet à sa position, accroupi et disponible (bouclier, EWGF, crouch jab prêts), au lieu de danser.
- « L'intention faible est obligatoire pour que la forte refonctionne » : toutes les 4 à 7 s, une question : dash vers lui puis bouclier (sa réponse est notée, ce qui tape dans le bouclier est puni hors bouclier).

## v335 : jouer en second sans rien lâcher
- « Jouer en second ne veut pas dire ne pas mettre de hitbox » : la pénalité de +5 sur ses engagements contre Terry (v332) est retirée : il remet ses coups, ceux qui battent les engagements probables de Terry (valeur v330). Placement entre sa portée et celle de l'EWGF (plus de recul hors de portée par défaut).
- Approches contre Terry : CDC vers lui 45 %, fair auto-cancel 15 %, replacement 28 %, dash arrière 12 %.
- Accroupi « disponible » seulement quand Terry arrive (il avance, ou il lance souvent quelque chose à cette distance), 40 frames au plus.
- Masterclass Adaptation (« catégoriser le joueur : bourrin ou patient ») : nouvelle habitude « après avoir tapé mon bouclier » (il retape / reshield / grab / recule). Bourrin : Kazuya garde le bouclier pour son 2e coup (moins safe) ; patient : grab tout de suite.
- Masterclass Reco / Situations (« en setplay, sans info, garder le shield couvre tout ») : sans données sur lui, bouclier gardé 8 frames après son coup sur le bouclier, puis grab s'il reste en bouclier ou ne fait rien.

## v336
- Edgeguard (masterclass Reco / Situations : « brûler ses options, faire peur ne coûte rien ») : Terry a encore son saut : petit saut sur place au bord toutes les 1,5 à 2,5 s (sans coup) pour lui faire griller son saut / airdodge ; dès qu'il n'en a plus, l'edgeguard fair / bair prend la main.

## v337
- Masterclass Adaptation (« je tapais puis je shieldais, toujours le même rythme, il me grabait à chaque fois ») : après un coup de Kazuya sur le bouclier de Terry, la suite varie (bouclier 35 %, recul 30 %, retaper 20 %, grab 15 %), pondérée par ce qui marche dans cette micro-situation, jamais trois fois la même de suite. Le journal la note.

## v338 : tout ce que les masterclass apprennent, branché dans le bot
Les trois vidéos lues en entier. Ce qui manquait le plus : ses habitudes étaient notées (rebord, atterrissage, hors bouclier, coin, retour) mais JAMAIS utilisées pour décider. Maintenant :
- Mode de Terry (« un joueur reste dans un mode un moment ; on le voit à ses mouvements ») : offensif / défensif / bait / neutre, sur ses mouvements de la dernière seconde (il avance, il recule, il attaque, il shield). Honnête ou menteur (« il fait semblant de venir puis recule »). Le journal : « MODE de Terry : ... », « lecture : il a fait semblant de venir ».
- Placement selon son mode : offensif -> juste hors de sa portée (whiff punish) ; défensif -> on gagne du terrain, il finit au coin ; bait -> plus loin, on ne mord pas à son début de mouvement. Il recule (défensif / bait) à portée : EWGF là où il va (overshoot). Contre un menteur : pas de coup sur son début d'approche.
- Coin (« celui qui coince ne commet pas, il punit l'option évidente ») : Terry coincé -> Kazuya ne commet pas (sauf bouclier / kill) et se place pour SON option habituelle de sortie (saut par-dessus, roll vers le centre, bouclier, attaque, attente). Kazuya coincé : patient, pas de ruée.
- Rebord : la place de Kazuya couvre l'option habituelle de Terry au rebord ; s'il change dès qu'il est puni, l'info est gardée pour le % où elle tue (« je garde l'info pour quand elle tuera »).
- Atterrissage de Terry (« la cloche ») : d'après son habitude : aerial -> hors de sa zone d'atterrissage ; airdodge -> sur son point d'atterrissage ; dérive loin -> là où il va ; fastfall -> près.
- Hors bouclier : après un coup de Kazuya sur son bouclier, la suite (bouclier, recul, retaper, grab) suit son OOS habituel.
- Retour de Terry : haut -> Kazuya couvre son atterrissage sur la scène ; rebord / bas -> près du bord (2-frame, ledgetrap).
- Setplay selon les % (« le jouer quand tu as plus de reward que lui ») : Kazuya bien plus haut en % -> il sort du corps à corps sauf coup très sûr.
- Changement de rythme / ambiguïté : après deux « questions » bouclier, une sur trois devient une vraie venue (EWGF / grab).
- Désavantage : l'airdodge part près du sol (~14), plus en plein air.

## v339
- EWGF à bas % : plus d'up smash juste après (il finissait le combo à 18 %) : sous 60 %, le nair (EWGF > nair > EWGF) ; l'up smash après l'EWGF seulement dès 60 % ou s'il tue.
- Anti-air : l'EWGF sur Terry qui descend est permis jusqu'à +20 de haut au contact (avant +12 : refusé, l'up smash partait à la place).

## v340 : combos optimaux, notion de reward
- Après l'EWGF (ou le nair), l'up smash et les autres enders seulement au % où ils TUENT (100, moins le bonus du bord ; routes : 95) : avant, à 60-70 %, l'up smash coupait le combo alors que nair > side B > confirm menait au 0 to death.
- Reward des combos : un ender qui ne tue pas en plein combo perd 18 (il arrête tout ce que la suite aurait rapporté) ; ce qui garde le combo vivant (EWGF, nair, side B, DGF, crouch jab) gagne 6.
- La recherche du combo entier compare plus de fins qui tuent (dragon uppercut, Rage Drive, bair, fair, EWGF à très haut %), pèse le kill plus fort (150 × sa chance) et explore plus de branches ; le journal dit le combo le plus rentable prévu (« combo le plus rentable prévu : ... »).

## v341 : game du 28/11 (journal relu)
- DGF au rebord > fsmash : le fsmash était appuyé pendant le DGF (perdu), la relance expirait avant la fin du DGF, puis le sature de tes démos partait et le tsunami poussait Terry hors de la scène. Maintenant le fsmash part à la 1re frame libre de Kazuya (jusqu'à 100 frames après le DGF, réappuyé tant qu'il n'est pas sorti). Aussi quand c'est Kazuya qui est collé au bord (moins de 12), de 50 à 120 %.
- Up smash « débiles » : la fin de la confirm (sature > tsunami > EWGF > up smash) ne fait plus l'up smash avant le % où il tue (journal : up smash à 34 %) : la macro s'arrête après l'EWGF et le combo continue.
- Haut % : après l'EWGF, saut > up B qui tue passe avant l'up smash dès 120 %, ou quand le labo l'a mesuré plus fiable sur lui (Terry : up B 12/12, up smash 6/12), ou quand l'up smash ne serait pas true.
- Footstool au lieu du 0 to death (EWGF à 62 %) : ton geste EWGF > nair était refusé au-dessus de 20 % ; il est rejoué jusqu'à 80 % quand la carte des combos dit que le nair est la meilleure suite ; sinon le nair quand même ; footstool seulement dès 85 % et sans aucune suite.
- Punitions « nulles » selon le % : quand l'EWGF n'arrive pas à temps, la punition est celle qui rapporte le plus à ce % (crouch jab > infini, DGF / side B > confirm, grab à bas %, utilt > EWGF) ; left splits kick, flash punch, utilt 1-2 et uftilt complet ne sont plus des punitions s'ils ne tuent pas ; plus d'aerial de punition qui emmène Kazuya hors de la scène.

## v342 : régressions mesurées au banc de tests, grabs remplacés par l'EWGF, zones rouges
Le banc de tests hôte (`tools/sim_check`, plus de 220 scènes rejouées sur le vrai code) a été remis en marche et sert maintenant à
chaque version ; le journal des parties du 28/11 a été relu coup par coup (89 coups dans le vide, 76 grabs, 26 décisions de plus
d'une frame).
- « À mi-%, trop de grabs au lieu d'EWGF » : trois causes, toutes corrigées.
  - Accroupi (fin de CDC), le planificateur ne rendait que son meilleur EWGF toutes attentes confondues (« en marche », 8 frames
    pour se relever), jeté ensuite parce que trop tard ; l'EWGF direct depuis l'accroupi (2 frames) n'était jamais proposé, il
    restait le grab. La limite d'attente est maintenant donnée au planificateur (`Know::root_max_wait`), et les punitions prennent
    le meilleur coup qui arrive À TEMPS (`plan::best_where`).
  - En dash (wavedash), le planificateur ne connaît que le grab couru : l'EWGF depuis le dash (bas, bas-avant + A, comme la
    relance du wavedash) part d'abord, en engagement comme en punition. Il se vérifie tout seul (journal : « EWGF depuis le dash :
    SORTI / RATÉ ») et s'abandonne s'il rate 3 fois de plus qu'il ne réussit.
  - Punition de loin : Kazuya court et l'EWGF part du dash dès qu'il est à portée, quand il arrive avant la fin de son lag.
  - Plus jamais de grab sur un jumpsquat, ni de « punition » pendant que son grab attrape encore.
- « Les combos, il les a beaucoup moins qu'avant » : le % « équivalent sans rage » de la v324 était calculé sur l'éjection de
  l'EWGF (presque indépendante du %) : dès que Kazuya avait des dégâts, Terry à 132 % « se jouait comme 331 % » et plus aucun
  timing appris par % (nair, paralysie, démos) n'était retrouvé. Recalculé sur un coup ordinaire, borné à +15 %, et identique au
  vrai % sans rage.
- « Down throw > EWGF > nair > jab » : le re-EWGF après le nair part 3 frames après l'atterrissage (au lieu de 4 : 4 sur 4 au
  labo), avec 2 frames de tolérance après un spike mesuré ; plus aucun jab dans la seconde qui suit un nair ou un EWGF.
- CDC : dash, backdash et accroupi sortent tous à la frame 5 du crouch dash : les 3 frames où tout le corps est intangible
  (2 à 4) sont toujours prises en entier (avant : backdash à la frame 3, accroupi à la frame 4).
- Zones rouges de Kazuya :
  - anti-air : 6 EWGF anti-air sur 8 ratés étaient partis à travers ton airdodge. Quand tu retombes libre avec ton airdodge et
    que tu t'en sers souvent (sortie de combo, atterrissage, saut du rebord), plus d'anti-air engagé : il se place à 10 de ton
    atterrissage et punit ton option (airdodge : son lag ; aerial : bouclier ; rien : l'atterrissage) ;
  - plus d'EWGF jeté sur ton saut du rebord tant que tu airdodges derrière ;
  - au rebord (Kazuya pendu) : il attend que tu aies fini de couvrir, temps d'attente varié, option choisie selon ta distance au
    bord (relevé puis bouclier, roll, saut, attaque) ;
  - plus d'aerial « au contact » sur ton airdodge ; fair d'approche rare, jamais quand tu es en mode offensif ;
  - bouclier possible pendant le dash (après ses 3 premières frames).
- « Des bair random » : plus de bair espacé sur le bouclier, plus de bair de punition au double saut (le double saut n'est plus
  brûlé pour une punition qui ne tue pas), bair seulement s'il tue ; hors scène, le fair d'abord et rien sur toi 30 plus bas.
- Ledgetrap : feintes pendant ton intangibilité seulement, ledge trump une prise sur deux, rolls (du rebord, avant, arrière)
  punis là où ils finissent (longueur apprise).
- Temps de décision : les trajectoires de Kazuya ne sont simulées que pour les approches utiles, un engagement teste ses 17 coups
  en UNE recherche, et les recherches de suites s'arrêtent au budget : une décision de neutral coûte jusqu'à 10 fois moins.

## v343 : Ferps, recovery très basse, attaques de relevé
- « EWGF > down B alors qu'il devait Ferps » : une seule mesure faussée (le nair l'avait touché entre la prévision et la mesure)
  avait décalé toutes les prévisions de Ferps de +31,6 sur la map : plus aucune Ferps. La correction apprise ne compte plus
  qu'après 3 mesures propres, bornée à 8 unités ; les mesures prises après un coup sont ignorées, les valeurs aberrantes oubliées.
- « Il rentre dans la zone au-dessus du rebord au lieu de reco très low » : dès que Terry est du côté de ce bord, Kazuya reste
  dehors (14 à 20 du bord), descend en fastfall sous le rebord jusqu'à la profondeur d'où l'up B finit au rebord, puis up B ; le
  double saut reste en réserve.
- « Il se prend toutes les getup attacks » : sur ton attaque de relevé à portée (moins de 32) : bouclier jusqu'à la fin de la
  hitbox, plus aucune punition lancée dedans, la punition part ensuite dans ton lag. Place de ledgetrap jamais à moins de 24 du bord.
- Infini au crouch jab : plus lancé dès 90 % s'il reste moins de 30 derrière toi (journal : poussé hors de la scène, EWGF de
  sortie dans le vide).
- Plus d'uair répété sous la plateforme quand le précédent a fini sur ton bouclier (4 s).

## v344 : nair après l'EWGF sans distance « apprise »
- « Le nair après l'EWGF est toujours true aux bons %, enlève le calcul de distance » : en match, la distance au bouton du nair
  n'est plus tirée de la table apprise par essais (elle visait 6 avec 10 réussites sur 20 : nair dans le vide à 46 %) ni des
  réglages du banc : c'est celle de tes démos pour cette DI, Kazuya suit ta vraie position jusqu'au bouton. Le labo seul
  continue d'essayer des distances.

## v345 : ce que font les IA de Melee, appliqué au neutral et au désavantage
Les IA de Smash Melee et ce qu'on peut leur prendre ici (tout par la manette, sur la console, sans réseau de neurones) :
- SmashBot (altf4, libmelee) : pas d'apprentissage, des règles en couches et une exécution à la frame près (powershield, punition
  exacte) ; sa stratégie de base, « Bait », consiste à entrer et sortir de la portée adverse sans jamais y être sans réponse.
- Phillip (Firoiu) : renforcement pur en self-play, la récompense = dégâts infligés - dégâts reçus.
- slippi-ai (son successeur) et Hal (Eric Gu) : imitation de replays humains d'abord, puis renforcement en self-play.
Le journal du 28/11 relu avec cette grille : sur ~120 premiers coups encaissés, 32 l'ont été pendant un dash, un backdash ou un
crouch dash à 10-20 de Terry (pas de bouclier possible), 14 pendant le shield drop (bouclier lâché entre deux de ses coups), et
le parry n'a été tenté qu'une fois de toute la session (il était réglé « comme un humain » : 13 % des coups, timing flou).
- Parry à la frame près, sur tous les coups prévisibles (parry.rs réécrit) : coups au sol à fenêtre active courte (jab 1-2-3,
  coup bas, tilts, smashs, attaque de relevé), à portée : le bouclier est lâché pour que le contact tombe sur la frame 2 du shield
  drop (fenêtre du jeu : 1 à 5). Le jeu corrige la prévision coup par coup (touché pendant le drop : +2 frames ; bloqué
  normalement : -1 ; coup pas arrivé : portée réduite) ; coupe-circuit de session (6 ratés sans réussite). Aerials, dash attack et
  coups à plusieurs touches : blocage normal.
- Après un parry : la punition part tout de suite (l'EWGF d'abord), rien ne la coupe.
- Bouclier jamais lâché « à nu » : en bouclier devant lui, libre et à portée de ses coups rapides, le bouclier reste levé ; son
  coup -> parry, son grab -> esquive sur place à la réaction, il attend collé -> grab hors bouclier, il attend plus loin -> le
  bouclier tombe (il ne peut pas réagir), 45 frames sans rien -> roll arrière.
- Déplacement à sa portée : quand il est libre et à moins de sa portée mesurée (+ ce qu'il parcourt en 8 frames), plus de dash,
  de backdash, de crouch dash annulé en dash / backdash, de dash dance ni de « question » en dash : seulement des CDC annulés
  accroupis (intangibles aux frames 2 à 4, puis bouclier / EWGF / crouch jab disponibles) ; à moins de 16 il tient sa place.
  Le wavedash d'approche s'arrête à l'entrée de sa portée et continue en petits pas CDC.
- En dash quand son coup arrive : l'EWGF depuis le dash, à travers son coup (avant : « bouclier » demandé en plein dash, sans effet).
- EWGF « en dash » depuis debout (avant 2 à 5 frames, bas, bas-avant + A) quand l'EWGF debout est trop court et que le coup choisi
  serait un grab ou un coup sans suite (11 grabs debout lancés à 15-19) ; vérifié par le jeu comme l'EWGF depuis le dash.
- Désavantage : la sortie de juggle est choisie par sa réussite mesurée dans la micro-situation en cours (échantillonnage de
  Thompson : ce qui marche revient plus souvent sans devenir fixe ; avant, poids fixes : 5 morts en « juggle subi / Terry à côté »
  sans jouer l'airdodge, 7 sur 7 dans cette situation).
- Mesure des micro-situations réparée : « touché » = des dégâts reçus (avant : le drapeau de hitstun, qui clignote pendant une
  éjection : chaque recovery comptait ~9 échecs, « recovery haut » 3 sur 365) ; les résultats faussés (recovery, juggle) sont oubliés.

## v346 : neutral appris par le gain réel, sparring de nuit contre Terry CPU
- Neutral « pas toujours pareil, l'option la plus optimale selon plein de paramètres » : chaque option jouée reçoit son GAIN
  RÉEL (dégâts infligés - dégâts reçus dans les 150 frames qui suivent, combo compris ; +40 pour une vie prise, -40 pour une vie
  perdue), rangé par contexte : distance, ce que fait Terry (au sol, en bouclier, en l'air, dans un coup, Power Wave), son %
  (bas / moyen / kill), la Rage de Kazuya, le coin, et humain / CPU. La valeur du modèle (ses habitudes, sa réaction,
  l'espacement, le lag) compte pour 4 essais ; ensuite c'est ce qui se passe vraiment qui décide. Mémoire glissante de 40
  essais : quand il s'adapte, les vieux résultats s'effacent. Un coup jamais essayé dans un contexte garde la valeur (optimiste)
  du modèle : il est essayé. Entre deux coups de valeur proche, le choix varie d'une fois à l'autre.
- Attaquer ou attendre, appris aussi : ce que rapporte « tenir sa place » (bouclier, parry, punition de ce qu'il lance) relève
  le seuil de l'engagement dans ce contexte.
- Contre un CPU, tout est rangé à part (« cpu : ... ») : ce qui marche sur le CPU ne remplace pas ce qui est mesuré contre toi ;
  sans mesure contre toi, le CPU sert de point de départ (compté pour 4 essais au plus).
- Parry : ce qui est appris sur les coups d'un perso (frame de contact, portée, correction, réussis / ratés) est gardé sur la
  carte SD (`learned/parry_<perso>.txt`) et relu : le sparring de nuit cale le parry pour tes parties.
- Journal : à chaque fin de partie, le cumul depuis le lancement (parties, gagnées, kills, morts, dégâts, parry, EWGF en dash).
- un joueur pro : ses 3 VODs déjà analysées (voir vods_notes.md) restent la référence (déplacements au sol à mi-distance, peu de
  sauts, bouclier puis punition, routes du confirm) ; l'imitation plus poussée demande d'analyser d'autres VODs.

## v347 : suite garantie après l'EWGF, revanche automatique plus robuste
- « Il a réussi 0 combo » (partie en v346 : EWGF à 32 % puis rien ; EWGF à 74 % puis un nair 22 frames trop tard) : quand la route
  prévoyait un crouch jab après l'EWGF (true seulement de 0 à 13 %) ou un coup que le planificateur refusait, la paralysie se
  finissait sans suite. Repli : ton geste EWGF > nair part pendant la paralysie, de 14 à 80 % avant l'EWGF.
- À sa portée : il « ne menace pas » seulement s'il lui reste plus de 24 frames de lag (8 avant : recul en backdash pendant son
  atterrissage, touché).
- Revanche automatique : il faut tenir la manette ~une demi-seconde (40 lectures de suite) pour reprendre la main ; avant, 4
  lectures : la relance était coupée à chaque fin de partie (« tu as touché la manette » ~200 fois, 0 partie relancée).
- L'EWGF depuis le dash est confirmé en jeu : « SORTI » 2 fois sur 2.

## v348 : EWGF > crouch jab > ftilt, parry mal compté, EWGF > up B sur DI out
- « EWGF > crouch jab > ftilt » : après un crouch jab ou un EWGF, plus aucun coup sans suite s'il ne tue pas (ftilt, jab, flash
  punch, btilt, dtilt, uftilt complet, left splits kick) : la route continue au crouch jab ou à l'EWGF.
- Nair raté à 46 % : Terry est sorti en airdodge avant le contact (le nair arrive ~75 frames après l'EWGF pour 57 de hitstun).
  S'il sort de l'EWGF en airdodge plus d'une fois sur deux (mesuré), plus de nair en saut : Kazuya reste dessous et punit l'airdodge.
- Parry : les 6 tentatives étaient comptées « bloqué normalement » ; un bouclier touché qui ne perd aucun point est un parry :
  compté réussi, et la punition part.
- EWGF > up B : l'up B ne part que s'il est à 9 ou moins de lui à l'horizontale (DI out : dash vers sa DI puis saut ; sinon up smash).
- Vérifié en jeu : la revanche automatique relance les parties toute seule (« partie n°2 relancée par le bot »).

## v349
- Dtilt : seulement s'il tue, partout.
- Journal : un plan en cours coupé par la défense est signalé (pour trouver pourquoi ton geste nair s'arrête parfois sans suite).

## v350 : nair après l'EWGF en boucle fermée, comparé par le bot
Ce que le labo a mesuré sur Terry après un EWGF (réussis / essais, par tranche de 20 %) : nair 6 à 7 sur 12 à tous les %, crouch
jab 7 sur 12 de 0 à 20 % puis 6 sur 12 jusqu'à 60 %, 0 sur 12 au-delà, up smash 9 sur 9 de 40 à 60 % et 12 sur 12 de 60 à 80 %,
up B en l'air 7 sur 12 dès 120 %. Le nair n'est donc fiable nulle part : c'est son exécution qu'il faut améliorer.
- Nair « en boucle fermée » : appuyé quand le poing va le recouvrir (positions et vitesses lues à la frame, 9 frames plus tard),
  dans une fenêtre de 12 frames autour de ton timing, au lieu d'une frame fixe.
- En match, les deux façons (timing fixe, boucle fermée) sont comparées par le bot : 8 essais chacune, puis la meilleure 5 fois
  sur 6 ; journal « nair après l'EWGF (...) : SPIKE / raté | timing fixe a/b, boucle fermée c/d ».

## v351 : retour aux distances du labo pour le nair après l'EWGF
- Comparé dans les journaux : les timings du geste (tes démos : décollage +13 à +20, nair 22 à 25 frames après) n'ont jamais
  changé. Ce qui a changé : la v344 avait retiré en match les distances apprises au labo (DI out : 14 ; elle visait 9 à 11
  partout). Spikes : 12 gestes sur 16 en v341, 7 sur 14 en v347. Les distances du labo reviennent.
- Le nair en boucle fermée de la v350 n'est plus joué : le timing de tes démos, toujours.

## v352 : crouch jab après l'EWGF à bas %, plus de nair en montée dans un combo, plus de calcul de rage
- « Après un EWGF il n'a rien fait alors qu'il pouvait crouch jab » (journal : EWGF à 0 %, DI out, Kazuya immobile jusqu'à son
  tech, sans une ligne). Deux causes : le crouch jab n'était prévu que dans une fenêtre de ~7 frames (16 frames avant le contact,
  règle de la v210), et s'il retombait trop loin Kazuya attendait dessous. Maintenant, de 0 à 13 % avant l'EWGF (sans Rage) :
  le crouch jab se prévoit dès la paralysie (crouch dash cancel jusqu'à lui compris), et s'il retombe hors de portée Kazuya va
  se placer à 9 de son point de chute (journal « je me place à 9 de son point de chute »). Au-dessus de 13 % : inchangé.
- « Durant un combo il a nair en rising » (journal : EWGF à 72 %, nair en double saut instantané 20 frames après sa sortie).
  Deux causes : (1) ton geste nair (timings de tes démos) ne partait JAMAIS en repli quand la route voulait un autre coup :
  la tentative refusée marquait la paralysie « décidée » et le repli s'arrêtait sur cette marque ; corrigé, le geste part pendant
  la paralysie. (2) le nair de repli d'après passait par la lecture du neutral, sans les règles du nair de combo : maintenant
  saut complet pris en descendant, sinon rien (jamais de double saut, de short hop ni de nair en montée).
- « Enlève le calcul de la rage, depuis ça marche moins bien » : le % « équivalent sans rage » (v324 / v342) est retiré : les
  timings du nair (tes démos), la paralysie de l'EWGF et les mesures se lisent et se notent sur son vrai %.
- Tests hôte : 217 réussis / 20 en échec (les 20 mêmes qu'avant, attentes périmées).

## v353 : audit complet sur les journaux (EWGF > crouch jab, grabs, parry, Ferps, défense, exécution)
Chiffres des journaux du jour avant correction : 202 grabs lancés, 75 réussis ; 3 parrys réussis, 0 punition lancée ;
crouch jab « accroupi » raté 27 fois sur 132 ; EWGF « debout » sur une plateforme sorti en dftilt 22 fois sur 37 ;
défense : « EWGF à travers » puni 7 fois sur 10, esquive 48 %, recul 49 %, parry 10 sur 10.
- **EWGF > crouch jab** (« il flop, il ne s'avance pas assez ») : la v352 lançait le crouch jab 29 frames à l'avance sans
  bouger (lui à 19 de Kazuya et 8 unités plus haut que prévu : dans le vide deux fois sur deux). Maintenant : Kazuya avance
  d'abord (crouch dash annulé accroupi, ~5 unités en 6 frames, autant de fois qu'il faut) jusqu'à 7-12 de son point de
  chute, attend accroupi, et le crouch jab part à 16 frames du contact au plus (sa chute est alors bien prévue).
- **Ta route au rebord** (EWGF > 4 crouch jabs, le rebord le fait tomber, saut + side B) : dos au rebord (22 au plus derrière
  Kazuya), les crouch jabs se répètent sur place jusqu'au 4e au lieu de repartir en avant avec l'infini ; la chute du bord
  enchaîne saut + side B (v279). Tes démos de cette route ne sont plus dans les 60 dernières gardées : refaite d'après ta
  description.
- **Grabs** (« il cherche beaucoup des grabs quand ça ne sert à rien ») : plus de grab en punition (relevé, roll, atterrissage,
  lag) sauf s'il tient son bouclier : un coup qui touche à la place (EWGF, crouch jab, utilt, DGF). En neutral, grab / Gates
  of Hell seulement s'il bloque (bouclier levé, ou 30 % et plus de mes engagements bloqués).
- **Punition après un parry** (« il parry, il aurait le temps de punir mais il ne le fait pas ») : la punition était cherchée
  après les 11 frames du shield drop puis jetée ; elle est cherchée depuis la frame du parry, la meilleure parmi celles qui
  arrivent à temps (le coup qui tue, l'EWGF, sinon ce qui rapporte le plus).
- **Punitions annulées pendant un backdash** (« plan annulé : EWGF demande Kazuya en marche, il est : backdash », 3 fois de
  suite puis un coup dans le vide) : le coup attend la fin du backdash, stick au neutre ; un « dash » dans le dos de Kazuya
  (c'est un backdash : ni grab couru ni dash attack n'en sortent) n'est plus lancé (roll du rebord qui passe derrière lui).
- **Parry / défense** : plus de coups parryables (portée 18) ; au tirage de la défense le bouclier pèse 6 (avant 2), l'EWGF à
  travers 1.2 (avant 3.5), dragon uppercut 0.5, crouch dash dessous 0.8, recul 0.7.
- **Ferps** : sur une plateforme le « bas » d'une commande n'est plus ralenti (seulement plafonné sous le seuil de passage) :
  l'EWGF y sort enfin (c'est ce qui cassait la suite après le nair). La séquence part sans la recherche de 38 ms qui la
  retardait de 2 frames. Tech sur place quand le DGF arriverait 3 frames ou plus trop tard : EWGF calé sur la fin de son
  intangibilité.
- **Crouch jab / tombstone / crouch spin kick** : le bouton ne part que Kazuya complètement accroupi (avant : A pendant qu'il
  s'accroupissait encore = dtilt).
- **Neutral** : pas de wavedash qui finirait en dash à la portée mesurée de ses attaques (jusqu'à 40) : petits pas (crouch dash
  annulé accroupi). Respawn : il arrive invulnérable -> bouclier tenu, plus de fuite dos à lui. Aerial « au contact » : jamais
  sur un adversaire libre au sol ni en brûlant le double saut (sauf le coup qui tue). Anti-air : seulement utilt / uair en 10
  frames au plus (plus de btilt à 14 frames).
- **Revanche automatique** : sur l'écran des résultats le bot ne « joue » plus ; si la partie n'est pas relancée 20 s après la
  séquence, elle est rejouée du début ; la manette de la séquence est rendue « branchée » le temps des menus si elle s'est
  endormie ; le journal dit ce qui est lu (branchée / pas branchée).
- Tests hôte : 219 réussis / 20 en échec (les 20 mêmes qu'avant, attentes périmées).

## v354 : anti-air uniquement à l'EWGF
- « Les anti-air, ça doit être que à l'EWGF » : plus d'utilt, d'uair, de btilt ni de dragon uppercut en anti-air (ni sur son
  saut du rebord). Si l'EWGF ne le touche pas : bouclier / parry, ou punition de son atterrissage.

## v355 : side B plus tôt après le nair
- « Parfois c'est les % de side B et il refait EWGF > nair » : après le nair, side B dès 60 % (52 % en Rage) au lieu de 68 / 58 ;
  après le 2e nair, toujours side B (inchangé).
- « Il a loupé l'EWGF après un nair » (journal : il tech après le nair, l'EWGF sur son tech annulé car Kazuya était en marche
  arrière) : un coup lancé en marche arrière attend, stick au neutre, comme pendant un backdash.

## v356 : plus de grab à haut %
- « Il cherche trop de grabs à haut % » : dès 80 %, plus de grab ni de Gates of Hell (neutral, bouclier, punition), sauf s'il
  tue ; la Rage Drive n'est pas concernée.

## v357 : up B au lieu du dragon uppercut, down B suicide, recovery au rebord, marges en ligne
- « Il a tenté EWGF > dragon uppercut au lieu de up B » (journal : EWGF au sol à 152 et 168 %, dragon uppercut dans le vide
  deux fois) : la règle « up smash / up B d'abord à % de kill » était sautée quand l'EWGF touchait Terry au sol (pendant la
  paralysie il est encore « au sol ») ; corrigé. Plus jamais de dragon uppercut après l'EWGF (mesuré : 1 touche sur 5).
- « Il ne fait pas l'EWGF > down B suicide quand il peut et qu'il a une stock ou deux d'avance » : ce n'était tenté qu'en
  dernier recours à % de kill. Maintenant : un stock d'avance et l'EWGF touche Terry à moins de 30 du bord (ou l'envoie
  dehors), à n'importe quel %, avant toute autre suite : saut, dérive sur sa DI, Heaven's Door, les deux au fond.
- « Il ne space pas bien pour reco avec son jump et son up B, il arrive au-dessus du rebord » : près du bord, le double saut
  (~49 de montée) ne part plus qu'à 85 % de sa montée sous le rebord (avant : dès 10 sous le rebord, il finissait 30
  au-dessus) ; l'up B à 90 % de la sienne partout (avant 75 % hors « retour très bas »).
- En ligne : la portée de Terry prise en compte pour tenir sa place, garder le bouclier et interdire le wavedash grandit de
  1.5 à 2 unités par frame de délai des inputs (hors ligne : rien ne change).

## v358 : EWGF > crouch jab calé sur le timing de tes démos
- « Pour l'EWGF > CJ tu as encore accès à ma démo, ce sera plus simple pour le timing » : tes 3 démos (crouch jab qui touche
  73, 75 et 75 frames après le contact de l'EWGF, à 0 % comme à 54 %) ; les fois où le bot l'a réussi : 68 à 70 frames. Le
  crouch jab est maintenant calé sur ce timing fixe (contact visé 72 frames après l'EWGF : 2 frames avant ta moyenne, son
  hitstun finit à 73), plus sur le calcul de sa chute. Kazuya avance d'abord si Terry retombe trop loin, s'accroupit, et le
  bouton part à la frame voulue ; hors de portée à ce moment-là : pas de crouch jab dans le vide.
- Sans démo (ou timing déjà passé) : comme en v353 (crouch jab du planificateur, 16 frames du contact au plus).
- Tests hôte : 220 réussis / 20 en échec (les 20 mêmes qu'avant).

## v359 : désavantage (esquive en l'air à la réaction, coups en deux temps, rebord, timings)
Journaux v351 à v353 : 1575 % encaissés en 193 coups, dont 981 % dans des séquences de plusieurs coups. Le schéma qui revient :
jab > jab 2 > Power Dunk de Terry, dont le 2e temps arrive 26 à 31 frames après le genou alors que Kazuya est déjà libre en
l'air (16 à 21 % à chaque fois). En l'air, Kazuya ne réagissait à aucun coup : la défense à la réaction n'existait qu'au sol.
- **Esquive en l'air à la réaction** : libre en l'air, si un coup arrive (son coup en cours d'après les scripts du jeu, ou la
  suite apprise d'un coup en deux temps), airdodge calé pour que son intangibilité couvre le coup (loin de lui et vers le sol
  au-dessus de la scène, sur place hors de la scène, jamais quand il est déjà trop bas) ; airdodge déjà utilisé : double saut
  loin de lui. Passe avant la recovery.
- **Coups en deux temps appris** : un coup d'une autre animation reçu 8 à 50 frames après le précédent est noté comme sa suite
  (par perso, gardé d'une session à l'autre). Le Power Dunk de Terry est déjà connu au départ.
- **Sortie de hitstun** : quand un coup est attendu juste après, la sortie n'est plus tirée au hasard : airdodge bufferisé sur
  la première frame libre.
- **Juggle** : plus d'aerial « au contact » quand Terry est dessous et attaque ou monte (5 nairs / fairs lancés comme ça, 5
  touchés) : Kazuya esquive.
- **Rebord** (« le mindgame, les timings d'options ») : trois rythmes au lieu de deux (tout de suite 30 %, 12 à 28 frames 40 %,
  30 à 52 frames 30 %) ; plus de relevé simple quand Terry est collé au bord et libre (journal : 18.9 % comme ça).
- **Atterrissage** : la hauteur de l'airdodge est tirée à chaque fois (8 à 24 au-dessus du sol, avant toujours 14).
- Tests hôte : 222 réussis / 20 en échec (les 20 mêmes qu'avant).

## v360 : down B suicide seulement au bord, crouch jab 2 frames plus tôt
- « Il n'était pas assez près du rebord pour l'EWGF > down B » (journal en ligne : lancé avec Terry à 32 du bord) : seulement
  si Terry est à 14 du bord au plus (ou dehors), Kazuya à 30 au plus, et si Terry sera au-dessus du vide au moment de la prise.
- EWGF > crouch jab : contact visé 70 frames après l'EWGF (avant 72 : en ligne il a airdodgé juste avant le contact).

## v361 : plus d'up air en punition depuis le sol
- « Terry fait un up B et Kazuya punit à l'up air alors qu'il pourrait faire mieux » : Kazuya au sol, une aerial qui ne tue pas
  (uair, fair, dair, bair) n'est plus une punition ; il prend la meilleure punition au sol qui arrive à temps (EWGF d'abord).

## v362 : plus de blocage debout
- Journal en ligne : Kazuya planté 1000 frames debout, Terry à 12 dans son dos. Le refus « dash dans mon dos » revenait à
  chaque frame sans se retourner : il se retourne maintenant, et le coup part après 12 frames de refus ; l'attente pendant un
  backdash est limitée à 25 frames ; le garde-fou « 30 frames sans rien faire » engage un coup quand il est à portée.

## v363 : jeu en ligne (délai des inputs), down throw, macro du confirm
Journaux en ligne (2 parties contre un joueur, 5 à 6 frames de délai) : 654 % encaissés. Les deux tiers suivent une défense à la
réaction arrivée trop tard (« bouclier : son coup arrive dans 4 à 7 f » : 48 coups ; bouclier lâché devant lui : 141 % en trois
séquences) ; l'EWGF rate 8 fois sur 25 (hors ligne 1 sur 10), le crouch dash depuis l'accroupi 12 fois.
- **Commandes en ligne** : avec un délai mesuré de 3 frames et plus, chaque direction de l'EWGF et du crouch dash est tenue 2
  frames (bas-avant, bas-avant, bas, bas, bas-avant + A) : une frame perdue par le jeu ne casse plus le 6-2-3. Comptées à
  part des variantes apprises hors ligne ; si cette forme rate nettement plus qu'elle ne réussit, retour aux inputs habituels.
  Le journal écrit « EN LIGNE : input ... » avec le compte réussis / essais.
- **Bouclier d'avance** : en ligne, à sa portée et lui libre (à moins de 16 + 2 par frame de délai, ou s'il fonce), le
  bouclier est levé avant son coup au lieu d'attendre de le voir.
- **Bouclier gardé** : en ligne il n'est plus lâché pendant son saut ou le début de son coup (seulement quand il est en vrai lag
  de fin ou loin).
- **Marges** : sa portée grandit de 2 unités par frame de délai (placement, wavedash interdit, bouclier gardé).
- **Macro du confirm** : le sature / tsunami ne part plus si le Devil Fist l'a touché en l'air ; en ligne le tsunami n'est
  réappuyé que quand l'appui précédent a eu le temps de sortir (avant : deux tsunamis, confirm cassé).
- **Down throw** : plus aucun coup lancé pendant l'animation du lancer (un EWGF « j'engage » y partait et se perdait) ; après le
  lancer, rien n'est lancé sur sa chute tant qu'il peut encore tech (tumble compris) : la punition de son tech prend la suite.
- Tests hôte : 223 réussis / 20 en échec (les 20 mêmes qu'avant).

## v364 : mini freezes, bot coupé par accident, confirm / nair / recovery en ligne, parry puni
Journal en ligne v363 (session 237, 5 frames de délai) lu ligne par ligne, et la trace image par image du début de la partie.
- **Mini freezes (pour les deux joueurs)** : toutes les décisions de plus d'une frame (18 à 23 ms) tombaient sur une
  sauvegarde : toutes les 30 s, et 100 frames après chaque mort / kill. Pendant un vrai match, plus AUCUNE sauvegarde : tout
  part une fois à la fin de la partie. À l'entraînement, comme avant. Les sauvegardes passent par un thread permanent (avant :
  un thread créé à chaque fois sur le fil du jeu). Le journal « DÉCISION LENTE » dit maintenant si une sauvegarde est dedans.
- **« Quand je relance une game il ne joue même plus »** : partie 2, « bot coupé » en pleine recovery très basse : le raccourci
  ZR + X (bouclier + saut tenus 0,5 s) était parti tout seul, manette prise en main pour le sauver. Le geste doit maintenant
  être net : bouclier + saut SEULS, stick au repos, sans attaque / spécial / grab. Et si le bot est coupé pendant qu'il pilote
  (mode automatique) et qu'aucun input ne suit pendant 1,5 s, il reprend la main tout seul. Pour jouer toi-même : ZR + X puis
  bouge tout de suite.
- **Confirm en ligne** (trace) : les appuis du tsunami partaient toutes les 9 frames ; l'un était déjà dans la mémoire d'input
  du jeu, le suivant arrivait PENDANT le tsunami : 2e coup, confirm cassé. En ligne : un seul appui, envoyé pour être lu dans
  les 5 dernières frames du sature. L'EWGF qui suit (et les autres coups de la macro) part en avance du délai.
- **Nair en ligne** (trace) : paralysie de l'EWGF prévue 32 frames, réelle 29 : le saut de ton geste, calé sur la prévision,
  décollait 27 frames après sa sortie au lieu de 19. Le geste est recalé sur sa VRAIE sortie de paralysie dès qu'elle est vue.
  Et l'esquive en l'air « son coup arrive » ne coupe plus une séquence d'attaque du bot (elle envoyait bouclier + stick loin de
  lui par-dessus le nair pas encore sorti).
- **Délai des inputs** : la mesure prenait le plus petit délai qui collait (dash dance, crouch dash : un faux délai court
  collait aussi) : « EN LIGNE / hors ligne » basculait pendant 13 s. Tous les délais qui collent reçoivent une voix ; le vrai
  colle à chaque mesure et gagne vite.
- **Recovery** : en ligne l'up B « au rebord » sortait 15 unités plus bas que prévu (5 frames de chute pendant le délai), et un
  double saut était appuyé par-dessus. L'up B est envoyé en avance (hauteur où Kazuya SERA) et tenu jusqu'à sa sortie. Plus
  d'airdodge hors de la scène sans double saut (mort à 128 %). Au-dessus de la scène, plus d'airdodge vers le sol près du sol
  (mort à 158 %, puni à l'atterrissage) : à l'horizontale, et seulement assez haut.
- **Edgeguard subi** : le double saut partait toujours 18 à 20 sous le rebord (touché 3 fois dedans) : sa profondeur change à
  chaque retour (8, 14, 20 ou 26). Au rebord : une seule option à la fois (en ligne une 2e partait 3 frames après), plus
  d'attaque de relevé quand il est à plus de 20 du bord.
- **Parry sans punition** : « parry 0/0 » dans le journal : les parrys vus venaient d'un bouclier lâché pour autre chose, le bot
  ne les voyait pas. Tout parry est maintenant vu (son coup touche le bouclier qui ne perd rien) et puni.
- **Power Dunk qui tombe à côté** : depuis son bouclier, Kazuya n'avait aucune punition à temps (11 frames pour lâcher le
  bouclier ; grab interdit hors bouclier adverse depuis la v353). Le grab depuis SON bouclier sur un adversaire au sol en plein
  lag est de nouveau permis (seulement si rien de mieux n'arrive à temps). Le journal écrit « PAS DE PUNITION à temps » avec
  l'état des deux quand un lag de 12 frames et plus n'est pas puni.
- `./bot.sh traces [session]` : récupère la trace image par image dans live/sd/trace/.
- Tests hôte : 229 réussis (6 nouveaux) / 20 en échec (les 20 mêmes qu'avant).

## v365 : spéciaux de Terry faits en commande
- Trace en ligne : le Power Dunk, le Crack Shoot et le Burn Knuckle faits EN COMMANDE passent par des statuts propres à Terry,
  que le bot ne voyait pas comme « un spécial ». La règle de la v300 (spécial qui tombe sur Kazuya : EWGF dedans, sinon reculer
  puis punir l'atterrissage, jamais de bouclier) et la défense à la réaction s'appliquent maintenant aussi à ces versions.
- Tests hôte : 230 réussis / 20 en échec (les 20 mêmes qu'avant).

## v366 : délai caché hors ligne, parry, hors bouclier, reflect, up B au rebord, neutral qui ne tape pas
Trace image par image de la session v365 (contre Terry CPU, hors ligne) et journal en ligne v363.
- **« Il fait des inputs au hasard, il se met tout seul en désavantage », « il loupe le 2e EWGF après le nair », « il a eu un
  infini, il a fait EWGF direct »** : une seule cause. Hors ligne (délai mesuré : 1 frame), le « délai caché » montait dès
  qu'un coup touchait 2 frames en retard (+1 à f660, +2 à f1669) et ne redescendait presque jamais : tous les timings décalés,
  les sécurités d'input coupées (crouch jab de l'infini sorti en WGF, crouch jab sorti en dtilt, EWGF après le nair sorti en
  WGF), et le mode « en ligne » activé pendant 18 s. Le délai se mesure sur le stick (par vote depuis la v364) : dès qu'il est
  mesuré, le délai caché ne compte plus. Le dernier délai mesuré est gardé pour le lancement suivant (avant : 3 supposé au
  début de chaque session).
- **« Pas de down smash hors bouclier »** (trace, 2 fois) : après un parry, Kazuya reste ~21 frames dans l'état « bouclier
  touché » ; la punition était lancée tout de suite : le crouch jab resté en mémoire sortait en DOWN SMASH, l'up smash en saut >
  aerial. Maintenant : aucun bouton tant qu'il n'est pas libre, puis la punition cherchée sur l'état réel (le coup qui tue,
  sinon l'EWGF, jamais un smash qui ne tue pas ni un grab). Plus de down smash en punition depuis le bouclier.
- **« Des saut > airdodge hors bouclier »** (trace) : l'up smash hors bouclier partait, puis le bouclier « gardé après un coup
  sur le bouclier » repassait par-dessus pendant le jumpsquat. Ce bouclier ne coupe plus un coup lancé ; le C-stick de l'up
  smash est tenu 3 frames, sans bouclier derrière.
- **« Des reflect au corps à corps »** (trace) : dash attack demandé, stick à 63 pendant le dash puis 64 avec A : pour le jeu
  « avant, neutre, avant + A » = Left Splits Kick. Le stick reste à la même valeur (72) du dash jusqu'au bouton.
- **« EWGF > fair au rebord alors que l'up B tuait »** (journal : 155 %, « ni up smash ni up B », RAR bair puis fair dans le
  vide) : l'up B était refusé dès que Kazuya finissait à plus de 3 unités du bord. Permis quand il y arrive haut, à 20 du bord
  au plus, avec son double saut en réserve.
- **Nair** : des « démos » enregistrées pendant tes vraies parties (nair 63 et 71 frames après le saut) avaient été gardées
  comme ton geste : « nair 72 f après ». Retirées au chargement, plus jamais enregistrées ni utilisées (nair à plus de 30
  frames du saut).
- **« En ligne il bougeait mais ne tapait pas »** (journal : 22 s sans un seul coup lancé) : compteur de frames de neutral
  sans bouton d'attaque ; au-delà de 2 s, Kazuya vient droit à portée d'EWGF et le seuil d'engagement baisse (-1 toutes les
  10 frames). Le bouclier d'avance en ligne ne se lève plus que quand il vient (il fonce, ou il est en l'air à portée).
- `./bot.sh traces` : les morceaux sont demandés un par un (le FTP de la Switch coupait la connexion en listant le dossier).
- Tests hôte : 235 réussis / 20 en échec (les 20 mêmes qu'avant).

## v367 : down B suicide à égalité, up B au lieu d'up smash, parry sans suite, side B > sature, Ferps visée
Journal (8 morceaux) et trace image par image de la session 241 (v366, hors ligne, contre Terry CPU, 6 parties).
- **« Il vient de se SD au down B alors qu'il y avait le même nombre de vies »** : le compte des vies perdues n'était remis à
  zéro que quand le jeu tournait 5 s sans combattants ; avec la revanche automatique il s'ajoutait d'une partie à l'autre
  (journal : « STOCK D'AVANCE (2) », puis (4), puis (6)). Remis à zéro au GO de chaque partie.
- **« Il a fini un combo par up B alors que l'up smash passait, et l'up B n'a pas tué »** (135 %) : deux causes. 1) Pendant la
  paralysie de l'EWGF, le jeu ne dit l'adversaire ni « en hitstun » ni « gelé » : la règle « à % de kill, l'up smash d'abord »
  sortait tout de suite et ne servait jamais (d'où aussi une Ferps à 120 %). La paralysie suivie par le bot compte maintenant.
  2) Le contact de l'up B était prévu à sa 1re frame active (16 %) ; arrivé 3 frames plus tard, c'est la hitbox à 13 % qui a
  touché. L'up B passe avant l'up smash seulement si cette hitbox tardive tue aussi ; sinon l'up smash sur sa chute (l'up B
  reste le repli quand l'up smash n'est pas à portée ou pas true).
- **« Parfois il parry ou a le temps de punir, puis il ne fait rien »** : la v366 attendait la FIN de l'état « bouclier
  touché » (frame 22) alors que le jeu laisse agir dès la frame 7-8 (drapeau « peut agir ») : 11 à 22 frames perdues sur 8
  parrys (un smash de Terry parré, 25 frames de lag, rien). La punition part dès que le jeu le libère ; Kazuya compte alors
  comme debout (pas de frames de shield drop).
- **« Il trouve des side B mais il est trop loin pour le sature »** (11 side B / DGF suivis du sature) :
  - touché à 14, 15, 22, 25, 25 ; raté à 32, 33, 34 (side B donné de tout près : Kazuya traverse et finit loin derrière). Au-delà
    de 27 : plus de sature dans le vide, le coup qui arrive avant la fin de l'écroulement (EWGF d'abord). **Reste à faire** :
    avancer puis sature (la marche ne gagne que 2 unités en 10 frames ; la façon d'avancer est à enregistrer en démo) ;
  - side B qui touche EN L'AIR (pas d'écroulement) : la macro s'arrête (avant : sature dans le vide 67 frames plus tard) ;
  - Kazuya au bord, dos au vide : le bas-arrière du sature le faisait reculer d'un pas, il est tombé de la scène. 6 frames de
    marche vers lui d'abord.
- **« Il a flop 2 nair en combo », « pour la Ferps il faut qu'il sache quand avancer, il ne connaît pas le timing sans DI »** :
  le dash, le saut, le double saut et le nair rejouaient la démo à l'aveugle. Mesuré sur 23 nairs de la session : le spike sort
  quand il est de 7 à 12.5 devant Kazuya à la 1re frame active. Maintenant : 1 à 6 frames de dash selon l'écart (prolongé si sa
  vraie trajectoire l'emmène loin), dérive en l'air vers 9.5 au-delà de là où il sera, nair appuyé quand il sera dans la zone
  du spike 8 frames plus tard (attente de 16 frames au plus). Non vérifié en jeu : le simulateur ne joue pas la Ferps.
- Tests hôte : 240 réussis / 20 en échec (les 20 mêmes qu'avant ; 5 nouveaux tests v367).

## v368 : en ligne : il ne jouait plus à la 2e partie, commandes jugées ratées à tort, nair qui dépasse
Journal et trace image par image de la session 242 (v367, EN LIGNE contre un humain, 6 frames de délai mesurées).
- **« Quand je relance une game il ne joue pas »** (2e partie : « garde-fou : 30 frames sans rien faire » 3 fois en 4 s, stick
  au neutre entre deux) : en ligne, chaque nouvelle partie remettait le compteur de frames à ZÉRO, alors que tous les
  minuteurs du bot (« pas avant la frame X ») gardaient les frames de la partie d'avant : bloqués « dans le futur » pendant
  toute la partie suivante. Hors ligne la revanche ne passe pas par ce chemin, d'où le bug seulement en ligne. Le compteur ne
  recule plus.
- **« Il fait n'importe quoi »** : 26 « input crouch dash RATÉ : sorti accroupi » dans le journal, alors que dans la trace le
  crouch dash sort à chaque fois, une frame APRÈS le verdict : le verdict d'une commande tombait 5 frames après l'envoi, sans
  compter le délai. Commandes comptées ratées à tort (crouch dash, EWGF) : fiabilité en chute, variantes d'input changées pour
  rien, options refusées. La fenêtre du verdict est décalée du délai mesuré.
  - Accroupi dos à la direction demandée (il ne se retourne pas accroupi), le crouch dash était commandé quand même : 9 fois
    de suite, 2,5 s sur place. Refusé d'ici.
- **« Il loupe tous ses nair en combo »** (4 gestes EWGF > nair : 3 dans le vide, 1 sans spike) : deux causes.
  - Le dash d'avant le saut est arrêté « en regardant » ; avec 6 frames de délai l'ordre d'arrêter arrivait 6 frames trop
    tard (~9 unités) : Kazuya dépassait Terry, nair dos à lui. La poursuite compte maintenant ce que les sticks déjà envoyés
    vont encore produire.
  - De 45 à 77 %, le contact du nair tombait 43 frames après sa sortie de paralysie pour 39 de hitstun (airdodge). Sa sortie
    vue, si le contact tomberait après son hitstun, le saut est avancé (5 frames au plus).
- **« Il se fait read toutes les recoveries »** : PAS corrigé. Les 3 morts : Kazuya sans double saut, loin, Terry saute hors
  scène et Power Dunk ; Kazuya dérive tout droit dedans. L'airdodge l'aurait tué aussi (trop bas pour revenir) ; s'écarter
  aussi (trop loin). À concevoir : ce que Kazuya doit faire avant d'en arriver là.
- Tests hôte : 241 réussis / 20 en échec (les 20 mêmes qu'avant ; 1 nouveau test v368).

## v369 : les spéciaux de Terry enfin reconnus, sa préparation vue, Power Dunk hors scène esquivé, fiche du matchup
Étude des deux persos (ultimateframedata, scripts du jeu) croisée avec les traces des sessions 240 à 242 : voir
`MATCHUP_TERRY.md` (données, punitions exactes, plan de jeu, audit du bot en 18 points).
- **Le plus gros trou** : le Burn Knuckle, le Crack Shoot, le Power Dunk parti du sol, le Rising Tackle, l'attaque d'esquive
  et le Power Geyser n'étaient PAS dans la table des coups de Terry. Le générateur les enregistrait sous le nom du script
  (`special_s_f_attack`...) alors que le jeu joue les animations `special_f_attack`, `special_b_attack`, `special_lw_attack`...
  (noms retrouvés à partir des codes relevés dans les journaux). Le bot ne les voyait donc pas arriver : 213 % des 426 %
  encaissés dans la partie en ligne (Burn Knuckle 105 %, Power Dunk 75 %, Crack Shoot 33 %). 12 animations ajoutées, avec
  leurs frames mesurées en match ; le générateur (`tools/gen_movedb.py`, TERRY_FIX) les garde.
- **La préparation des spéciaux** (13 à 21 frames, animation sans hitbox) n'était pas vue non plus : dans la trace, 20 frames
  de préparation du Burn Knuckle pendant lesquelles Kazuya continue son dash, touché à la frame 0 du coup. Maintenant : dans
  un statut de spécial, animation inconnue et aucune hitbox encore sortie = préparation : une défense est tirée tout de suite,
  aucune approche ne part, le bouclier monte avant le départ du coup.
- **« Il peut airdodge, ou juste ne pas être dans la situation où il peut prendre un Power Dunk »** (3 morts sur 3 en ligne) :
  - la descente du Power Dunk part 27 frames après le début de la montée et suit une diagonale connue : si la trajectoire de
    Kazuya passe dedans, airdodge sur place envoyé pour que l'intangibilité (frames 3 à 30) commence juste avant le coup, délai
    des inputs compris ; hors de la scène, dérive vers la scène ensuite ;
  - le double saut de la recovery ne part plus tant qu'il monterait dans la descente (la mort à 147 %).
- Tests hôte : 244 réussis / 20 en échec (les 20 mêmes qu'avant ; 3 nouveaux tests v369).
- Non vérifié en jeu. Restent à faire (audit) : rester hors de portée de ses pokes, table directe « coup bloqué > punition »,
  règles dès 100 % de Terry (GO), retour haut en recovery, grabs et edgeguard en ligne.

## v370 : le Power Dunk n'est plus bloqué (Kazuya se place derrière et punit l'atterrissage)
« Si Terry fait son Power Dunk à une certaine hauteur et qu'il tape notre bouclier, c'est lui qui a l'avantage. » La fiche
notait -19 (la version au sol) et proposait de le punir hors bouclier : faux dès qu'il est fait en l'air à la bonne hauteur.
Aucun Power Dunk bloqué dans les traces pour chiffrer l'avantage par hauteur : la règle du joueur est appliquée telle quelle.
- **Au sol, dès la montée** (27 frames avant la descente, dont la trajectoire et le point d'atterrissage se calculent) :
  Kazuya se place DERRIÈRE le départ de la descente (elle ne touche que devant lui), 4 à 14 unités en retrait, soit ~18 à 28
  de son atterrissage ; si ce n'est pas possible, au-delà de sa portée devant. Aucun bouclier, aucun coup tant que Terry
  est en l'air (avant : bouclier « de précaution », ou up smash lancé dans sa montée). Terry atterrit dos à Kazuya, 20 à 24
  frames de lag : la punition part à la première frame (test : EWGF lancé à l'atterrissage, contact dans 14 f).
- Pendant la descente, la fenêtre de punition comptée est « atterrissage + 22 frames », plus la fin de l'animation de chute
  (jusqu'à 60 frames : des punitions trop lentes partaient).
- **Mesure en jeu** : chaque Power Dunk qui touche quand même le bouclier écrit au journal la hauteur de Terry au contact et
  qui redevient libre le premier (« MESURE Power Dunk sur mon bouclier ») : de quoi régler la règle par hauteur.
- Buster Wolf : sa recherche part frame 14 (la table disait 20) : bouclier plus tôt (il ne se déclenche pas sur un bouclier).
- Vérifié par test : un Burn Knuckle vu dès sa préparation, bloqué, puis puni à l'EWGF.
- Fiche `MATCHUP_TERRY.md` et fiche du bot corrigées (Power Dunk : ne pas bloquer).
- Tests hôte : 246 réussis / 20 en échec (les 20 mêmes qu'avant ; 2 nouveaux tests v370). Non vérifié en jeu.

## v371 : tech sur place puni dès la première fois, plus de saut par-dessus la Power Wave, GO toujours bloqué
Suite de l'audit (`MATCHUP_TERRY.md`, points 10 et 13).
- **Kazuya attendait accroupi à côté d'un Terry en tech** (trace en ligne : tech sur place à 12 unités, Kazuya libre depuis 25
  frames, puis dtilt encaissé) : la punition « calée sur la fin de son intangibilité » ne partait que si ce tech avait déjà
  été vu dans la session. Valeurs du jeu par défaut : tech sur place et tech roll intangibles jusqu'à la frame 20, roll avant
  15, roll arrière 16. (Test : EWGF lancé à la frame 1 d'un tech jamais vu, contact entre les frames 21 et 26.)
- **Plus de saut par-dessus la Power Wave contre Terry** (3 séquences encaissées en ligne, 46 % ; un joueur pro reste au sol) :
  bouclier, sauf de très loin (plus de 70).
- **Power Geyser et Buster Wolf** : toujours le bouclier (le Buster Wolf ne se déclenche pas dessus), jamais d'esquive ni de
  coup dedans ; la punition suit (-29 et -45).
- Tests hôte : 247 réussis / 20 en échec (les 20 mêmes qu'avant ; 1 nouveau test v371). Non vérifié en jeu.

## v372 : Burn Knuckle bloqué vraiment puni, plus d'edgeguard dans le Rising Tackle
Suite de l'audit (`MATCHUP_TERRY.md`, points 12, 17 et 18), à partir de la trace en ligne de la session 242.
- **Burn Knuckle bloqué** (trace f352-f400 : Kazuya +25, et pourtant aucune punition) : trois défauts enchaînés.
  1. Le bot ne voyait que la fin de l'animation du coup (« libre dans 1 f »), pas l'animation de FIN qui suit (25 frames) :
     elle est maintenant connue (`terry_chain_lag`), la fenêtre de punition est la vraie.
  2. Une fois libre, la règle « setplay : je garde le bouclier 8 frames pour voir, puis grab s'il attend » passait avant la
     punition et prenait Terry, dans son lag, pour un joueur patient. Elle ne se joue plus que contre un adversaire libre.
  3. Le grab hors bouclier partait alors que Kazuya glissait encore en arrière (repoussé) : dans le vide à 9.7 d'écart. Pas de
     grab hors bouclier tant qu'il glisse.
  Résultat (test sur la séquence de la trace) : hors ligne, EWGF décidé à la sortie du shieldstun ; avec 6 frames de délai,
  EWGF préparé PENDANT le shieldstun (bouclier relâché en avance), contact prévu 5 frames avant que Terry soit libre.
- **Edgeguard contre le Rising Tackle** (3 tentatives sur 3 ratées : bair et fair lancés dedans, Kazuya touché au bord pendant
  son jumpsquat) : quand son spécial de retour a une hitbox active, Kazuya n'attaque plus dedans et ne reste plus au bord :
  il se tient à 26 du bord et punit la suite (chute spéciale, atterrissage, prise du rebord).
- Grabs en ligne (1 sur 4) : la portée du grab n'est pas en cause (11 grabs sur place réussis entre 10 et 14 d'écart sur les
  sessions gardées) ; le seul vrai défaut était le grab après un coup bloqué (ci-dessus).
- Tests hôte : 248 réussis / 20 en échec (les 20 mêmes qu'avant ; 1 nouveau test v372). Non vérifié en jeu.

## v373 : les esquives et roulades de défense sortent enfin, plus de dash dans un coup qu'il a décidé de bloquer
Suite de l'audit, sur la trace hors ligne de la session 241 (6 parties contre le CPU).
- **Les esquives sur place et roulades décidées en défense ne sortaient pas** : sur 17 décidées, UNE seule est sortie. La
  réaction (bouclier, puis bouclier + direction) était relancée à chaque frame tant que le coup adverse n'était pas là : seule
  sa première étape partait (« bouclier » tout seul dans la trace). Une réaction lancée va maintenant jusqu'au bout, puis
  relâche tout : dans la seule esquive sortie de la session, elle part au relâchement.
- **Esquive sur son grab depuis le bouclier tenu** : 2 grabs sur 2 subis en tenant « bouclier + bas » jusqu'au bout (Kazuya
  resté en bouclier). Bouclier + bas 2 frames, puis relâché.
- **Coups pris « pendant dash » alors que le bouclier était décidé** (« bouclier : son coup arrive » : 12 séquences sur 25 en
  ligne, 7 hors ligne) : la défense tirée attend sa frame, et d'ici là la suite de la décision lançait un déplacement vers
  l'adversaire ; Kazuya était en dash, sans bouclier, quand le coup arrivait. Une défense choisie pour un coup qui arrive :
  Kazuya attend sur place, rien d'autre ne part.
- **Terry invulnérable après son respawn, Kazuya dans le coin** (7 séquences, 75 % hors ligne) : la fuite repartait VERS
  Terry, en dash, puis grab. Dans le coin : plus de fuite vers lui, il l'attend en garde.
- Tests hôte : 249 réussis / 20 en échec (les 20 mêmes qu'avant ; 1 nouveau test v373). Non vérifié en jeu : la sortie réelle
  de l'esquive au relâchement repose sur un seul exemple de la trace.

## v374 : le bouclier du bot était verrouillé (aucune esquive ni roulade possible), tech roulée, garde à bout portant
Suite de l'audit, sur les traces image par image (session 241 hors ligne, partie en ligne à 6 frames de délai).
- **Le bouclier du bot était un bouclier VERROUILLÉ, depuis toujours.** À chaque bouclier, le bot envoyait « bouclier +
  maintien » : c'est ce que le jeu reçoit quand DEUX boutons de bouclier sont tenus, et c'est le verrou de bouclier (le stick
  incline le bouclier, aucune roulade ni esquive ne part). Preuve dans la trace : « bouclier + bas » tenu 5 frames de suite en
  garde, Kazuya libre, aucune esquive, grab subi (2 fois sur 2) ; et les 4 seules esquives sorties dans les traces sont parties
  à la frame exacte où le bouclier a été relâché. Maintenant le verrou ne reste que quand le stick est au repos (le bouclier
  simple, vérifié en jeu des centaines de fois, ne change pas) ; dès qu'une direction part avec le bouclier au sol (esquive
  sur place, roulade, esquive de son grab), le bouclier est envoyé seul : la direction est lue tout de suite, plus 3 frames
  après.
- **Esquives sur place parasites en ligne** (3 en une partie, 2 punies : 40 %) : bouclier relâché et, à la même frame, le
  stick partait vers le bas (accroupi, début d'un crouch dash) ; le jeu, encore en garde, lisait une esquive. La règle qui
  l'empêchait regardait l'écran, qui avec 6 frames de délai ne montrait pas encore le bouclier. Tant que le bouclier envoyé
  n'est pas visible, le bot décide comme s'il était déjà en bouclier (comme hors ligne) ; et aucun coup de stick ne part à
  la frame où le bouclier est relâché.
- **La tech roulée ne sortait jamais hors ligne** (6 sur 6 sorties sur place) : hors hitstun, le bouclier du tech lance un
  airdodge dès la frame suivante ; Kazuya n'étant plus « en tumble », le tech était abandonné avant d'avoir envoyé sa
  direction (en ligne, le délai gardait le tumble à l'écran et la direction partait). Le tech reste suivi pendant
  l'airdodge, la direction est tenue jusqu'au contact. En ligne, une tech « vers le centre » est aussi sortie sur place à
  côté de Terry (dtilt, 22 %) : le fastfall automatique écrasait la direction ; il ne touche plus au stick d'un tech.
- **La place à tenir quand Terry est libre et collé.** Mesuré : sur 10 engagements lancés à moins de 15 d'un Terry libre
  (« au corps à corps : j'engage » : crouch jab, EWGF), 6 contrés avant de sortir (son jab touche en 3 frames, son coup bas
  en 6 ; le jab et le crouch jab de Kazuya en 6, l'EWGF en 8 + sa commande), 1 dans le vide, 3 touchent ; les feintes de
  crouch dash à cette distance se font attraper. Terry prêt (au sol, libre, ni bouclier ni saut, pas en train de reculer) à
  moins de 17 : bouclier d'avance au lieu d'un coup. La suite est celle du bouclier gardé : son coup -> parry puis punition,
  son grab -> esquive (elle sort maintenant), il attend collé -> grab hors bouclier, il attend plus loin -> le bouclier
  tombe et Kazuya reprend l'initiative (45 frames sans cette garde).
- **Bouclier préparé pendant la fin d'un lag** (atterrissage, tech, fin de coup) quand Terry sera prêt et collé à la première
  frame libre de Kazuya : le jeu le sort à cette frame-là. En ligne c'est ce qui rattrape le délai (trace : Kazuya atterrit à
  12 de Terry accroupi qui l'attend, bouclier décidé une fois libre : 3 frames trop tard ; et jab pris à la sortie d'une
  tech roulée, Terry arrivant en courant).
- Mesuré aussi, pas encore corrigé : l'EWGF bloqué de près n'est PAS sûr (2 fois sur 2 : Terry libre 5 frames avant Kazuya,
  son grab touche à 14 d'écart) ; la fiche du matchup le dit maintenant.
- Tests hôte : 257 réussis / 20 en échec (les 20 mêmes qu'avant ; 8 nouveaux tests v374). Rien n'est vérifié en jeu : à
  regarder au journal, « collé à lui, il est libre : bouclier d'avance », « fin de lag … bouclier préparé », « ESQUIVE SUR
  PLACE », et dans la trace que les esquives / roulades / tech roulées sortent bien.

## v375 : l'EWGF bloqué de près n'est plus compté comme sûr
- Le modèle d'engagement comptait l'EWGF sur le bouclier de Terry à +2 (fiche), quel que soit l'espacement. Mesuré dans la
  trace 241 (2 sur 2) : bloqué de près, Terry est libre au moins 5 frames avant Kazuya et son grab touche à 14 d'écart. Donné
  du bout de sa portée : la valeur de la fiche ; de près : compté punissable (-11, estimé d'après la trace), ce qui fait
  passer le grab / Gates of Hell devant quand Terry bloque souvent.
- Compilée et committée, PAS installée (Switch éteinte) : `./bot.sh maj` à la prochaine session.

## v376 : les suites de l'EWGF qui ne sortaient pas, bair du rebord, nair plafonné, attaque de relevé, airdodge de retour puni
Retour du joueur (session 244, v375, hors ligne, CPU Terry) : « il n'abuse pas assez des faiblesses de Terry ; au ledge il fait
des EWGF > fair au lieu de bair ; il tente des nairs à trop haut % en combo ; il n'a pas up smash après l'EWGF final de la
macro ; quand il getup attaque il est trop prévisible ; il a des EWGF où il ne fait rien après, ça arrive beaucoup ».
Mesuré dans le journal et la trace : 12 EWGF qui touchent, 2 suites réussies ; 3 sans aucune suite (32, 54, 68 %), 3 nairs
ratés ou sans spike (39, 83, 93 %), 1 up smash décidé jamais appuyé (110 %), 1 bair sorti en fair (132 %).
- **Up smash final de la macro jamais appuyé** (f8370, 110 %) : les coups portés n'étaient comptés que dans la décision
  normale ; pendant que la macro répond elle-même (toute la confirm, puis l'attente de sa DI depuis la v367) le compteur
  restait sur son % d'avant. À la première frame de décision normale, l'EWGF d'il y a 35 frames passait pour « un coup vient
  de toucher » et le plan en cours (l'up smash lancé une frame avant) était jeté pour être recalculé. Depuis la v367 l'up
  smash de la macro ne sortait donc plus jamais. Le compteur suit maintenant aussi les frames de la macro ; une surveillance
  d'up smash restée après un plan jeté ne bloque plus sa relance.
- **Bair du rebord sorti en fair** (f5149, 132 %) : le « demi-tour sur place » (stick arrière à mi-course) donne une marche
  arrière : au sol Kazuya regarde toujours l'adversaire. Remplacé par le demi-tour de la Ferps (démos du joueur) : 1 frame de
  dash vers lui, puis arrière à fond + saut ; le planificateur compte ce pas. Un bair qui part quand même face à lui est
  signalé au journal (« DEMI-TOUR RATÉ »).
- **Nair de combo plafonné à 80 % après l'EWGF** (`EWGF_NAIR_MAX` ; avant : 80 % AVANT l'EWGF, soit 96 %) : à partir de là,
  l'up smash sur sa chute (true), dans la macro comme hors macro. D'après le modèle, il ne tue Terry qu'à 122 % (108 % en
  Rage) : entre 80 et ce %, c'est ~20 % garantis au lieu d'un nair sans suite.
- **Plus jamais « rien » après un EWGF** : s'il sort de combo en airdodge plus d'une fois sur deux (le geste nair, contact ~75
  frames après l'EWGF pour ~57 de hitstun, ne passe pas), l'up smash sur sa chute part à la place de « je reste dessous » ; et
  quand aucune suite n'est trouvée, lui encore en hitstun au-dessus : l'up smash plutôt que rien. Pas de 0 à 13 % avant
  l'EWGF (crouch jab > infini).
- **Attaque de relevé du rebord** : 2 sur 2 (sessions 241 et 244) lancées sur Terry libre à 6-7 du bord, bloquées et punies
  (grab > lancer dehors, stock perdu à 154 %). Maintenant seulement quand il ne peut pas bloquer : dans le lag d'un coup (20
  frames ou plus) à sa portée ; contre lui libre, jamais.
- **Son airdodge de retour** (2 sur 2 : fair lancé dans son intangibilité, dans le vide ; à 115 % c'est Kazuya qui a pris le
  combo) : aucun coup dedans ; Kazuya reste au sol, se place à 13 de son atterrissage et punit son lag.
- **Bouclier lâché devant lui pendant un lag court** (f4661 : dtilt bloqué, 9 frames de lag, bouclier lâché, jab pris pendant
  le shield drop) : tant que son lag restant est plus court que shield drop + coup le plus rapide (17 frames), le bouclier
  reste levé (parry / esquive / grab hors bouclier ensuite).
- Tests hôte : 268 réussis / 20 en échec (les 20 mêmes ; 10 tests v376 + 1 dans plan.rs). Rien n'est vérifié en jeu.
  À regarder au journal : « MACRO du confirm : up smash sur sa chute » suivi d'un up smash qui SORT dans la trace, « plus de
  nair à ce % », « il sort en airdodge … up smash », « DEMI-TOUR RATÉ », « il revient en AIRDODGE », « rebord -> attaque ».

## v377 : revue de tous les combos : le nair de combo spike enfin (hauteur réelle, fastfall adaptatif), nair après down throw > EWGF
Retour du joueur (session 245, v376, hors ligne, CPU Terry) : « il n'a même pas fait down throw > EWGF > nair et il ne fait
même pas les bons combos opti alors qu'il les avait avant : corrige absolument tous les combos, review tout, comprends pourquoi
ça ne marche pas ». Chaque maillon mesuré dans les journaux et les traces 240 à 245 :

| Maillon | Mesuré | Cause | v377 |
|---|---|---|---|
| EWGF > nair (ton geste) | 10 spikes sur 21 nairs qui touchent ; 1 sur 3 en session 245 | le pied (ce qui spike : rayon 2.8 à 9.25 devant, 6 de haut) ne touche que si Terry est à +10 ou moins au-dessus de Kazuya au contact : 8 sur 8 de -3 à +10.4, 0 sur 4 de +11.2 à +13.1. Au timing fixe, le fastfall partait 3 frames après le nair : Kazuya tombait sous lui pendant que le pied sortait | le nair part, près du sommet du saut, à la frame où le pied va le toucher (hauteur lue à chaque frame) ; fastfall 3 f après (tes démos) s'il reste dans le pied, sinon APRÈS le coup (`Step::NairWhen`) |
| EWGF > nair dans le vide | à 39 % : parti à 15.7 de lui, 2 frames après la fin de son hitstun | distance « apprise » de 14 contre une DI vers l'extérieur ; timing fixe trop tard | 11.5 visé pour toutes les DI en match ; le nair part dès que possible (jusqu'à 5 frames avant ton timing) |
| down throw > EWGF > ? à 0 % | crouch jab (annulé 3 fois, sorti en dtilt, dans le vide) | la règle « EWGF de 0 à 13 % : crouch jab » s'appliquait aussi après un lancer | après un lancer : ton geste nair « après grab », à tout % |
| EWGF à 80 % > up smash | 80 % > 100 %, pas de kill, au lieu de nair > side B > confirm | ma limite v376 (« plus de nair dès 80 % ») : le nair ne spikait pas à cause du fastfall, pas du % | limite retirée : up smash au % où il tue, comme avant |
| EWGF quand il sort en airdodge | v375 : rien ; v376 : up smash | le nair n'était pas true (trop tard) | le nair s'il touche avant la fin de son hitstun, sinon l'up smash sur sa chute |
| Side B > sature | lancé à 5 de Terry : Kazuya le traverse, finit à 33 ; sature dans le vide | le side B continue 45 unités, Kazuya libre 53 frames après le coup | en ouverture / punition à moins de 20 : l'EWGF à la place |
| EWGF accroupi | 5 ratés sur 17 (WGF / sature), debout 1 sur 12 | accroupi en bas pur juste après un crouch dash : le jeu relance le crouch dash dès le « avant » de la commande, le A arrive une frame trop tard (3 ratés sur 3 ainsi, 2 réussis sur 2 avec le stick en bas-arrière) | dans les 20 frames après un crouch dash, l'attente accroupie se fait en bas-arrière |
| grab > down throw > EWGF | 2 sur 2 | | inchangé |
| nair qui spike > EWGF | true (1 sur 1 en 245) | | inchangé |
| nair qui spike > DGF > sature > tsunami > EWGF | 1 sur 1 en 244 | | inchangé |
| EWGF > crouch jab > infini > EWGF > up smash | 2 fois, dont un kill (7 coups, 43 %) | | inchangé |
| EWGF > up smash au % de kill | 3 sur 3 (118, 109, 139 %) | | inchangé (réparé en v376 dans la macro) |

- Gardé de la v376 : up smash de la macro réparé, demi-tour du bair, attaque de relevé seulement dans son lag, airdodge de
  retour puni, bouclier gardé pendant son lag court, « plus jamais rien après un EWGF » (up smash en dernier recours).
- Fiche du matchup : section « Ses faiblesses (sources en ligne) » (SmashWiki, Terry Ultimate Catalog, Game8).
- `bot.sh traces` : transferts FTP coupés réessayés.
- Tests hôte : 270 réussis / 20 en échec (les 20 mêmes ; module v377 : 5 tests, dont les nairs ratés des traces rejoués).
  Rien n'est vérifié en jeu. À regarder au journal : « nair de combo appuyé : … prévu au contact … (fastfall …) » suivi de
  « nair : SPIKE », « nair après l'EWGF (boucle fermée) : … | timing fixe a/b, boucle fermée c/d », « EWGF > nair : TON
  geste (démos après grab) » après un down throw à 0 %, « side B de trop près », « input EWGF RATÉ (accroupi… ».

## v378 : parry du dtilt puni tout de suite (plus de jab encaissé), marche au lieu du dash sous Terry avant le nair, labo « EWGF > nair > EWGF par % et par DI »
Demande : « parfois il parry le dtilt mais il prend le jab après ; regarde les logs et trouve les plus gros problèmes ; on va
refaire le lab, les EWGF nair EWGF au bon %, il a du mal sur certaines DI : prépare ça ».
Session 247 (v377, contre un Terry CPU) : 211 % reçus en 15 séquences.

| Défaut | Mesuré (journal + trace 247) | Cause | Correction |
|---|---|---|---|
| Parry puis jab encaissé | 58 % sur 211 (3 séquences), la première cause de dégâts | Kazuya est libre 9 frames avant Terry (f1682 / f1691). Le bot le comptait occupé jusqu'à la fin de l'animation « bouclier touché » : punition cherchée une frame trop tard, bouclier relevé entre deux, lag du dtilt compté 3 frames trop long, rien « à temps », puis bouclier relâché pour avancer : 11 frames à découvert | Libre dès que le jeu lève « peut agir » ; lag réel du dtilt ; punition à la première frame libre (jab 1-2, 5 frames) ; de dos : une frame de bouclier pour se retourner ; rien à temps : bouclier tenu, jamais relâché à nu |
| Parry d'un dash attack | 20 frames d'avance, seulement un uair à 13 % | même frame perdue + bouclier relevé (punition hors bouclier seulement) | même correction : la punition part de l'état libre (EWGF possible) |
| EWGF > nair dans le vide | 2 ratés sur 5 (boucle fermée 3/5, timing fixe 20/40 avant) | Terry part presque à la verticale, 6 unités à faire : au-dessus de 5 c'était un dash, qui ne s'arrête pas (17 unités au décollage) : Kazuya pile sous lui, dos au pied | Avant le saut : marche sous 10.4 ; dash seulement quand la distance le vaut, lancé au dernier moment (1.58 x frames + 8.8 de glissade) |

Mesuré aussi, pas corrigé : 44 % reçus avec la décision « bouclier : son coup arrive » prise pendant un crouch dash ou un dash
(le bouclier ne sort pas de ces états) ; EWGF dans le vide 7 fois.

Labo, mode 4 « EWGF > NAIR > EWGF par % et par DI » : EWGF > nair > EWGF de 0 à 80 % (de 10 en 10) et down throw > EWGF >
nair > EWGF de 0 à 40 %, 6 essais par % puis le % suivant, en boucle. Le bot y joue exactement le geste du match (11.5 visé,
nair appuyé à la hauteur, placement de la v378). Chaque essai est rangé sous la DI vue après le premier EWGF (aucune, in, out,
out forte) : lignes « LABO DI » du journal, tableau complet à chaque changement de %. ZR lance ce mode quand c'est le travail
mémorisé (`labo_mode.txt` = 4), sinon le labo NUIT comme avant ; bouclier + saut + croix haut change de travail.

- Tests hôte : 274 réussis / 20 en échec (les 20 mêmes ; module v378 : 4 tests, dont le parry de la trace rejoué).
  Rien n'est vérifié en jeu. À regarder au journal : « PARRY : punition : jab 1-2 » dès la libération, plus de « TOUCHÉ …
  dernière décision : parry », « PARRY de dos », « LABO DI ».

## v379 : labo par DI sur les routes des anciens labos (side B après le nair), grab en punition d'un parry
Retour : « EWGF nair EWGF c'est pas true à 80, t'as complètement zappé le side B ; base-toi sur les anciens combos ; les grabs
tu peux quand c'est le plus opti ».
- Le mode 4 du labo (v378) faisait « EWGF > nair > EWGF » jusqu'à 80 % : faux. Il reprend les routes et les % des anciens
  labos (`NAIR_ROUTES`) : EWGF > nair > EWGF de 0 à 50 % ; EWGF > nair > side B > sature > tsunami > EWGF > up smash de 45
  à 75 % ; down throw > EWGF > nair > EWGF > nair > side B > confirm à 0 et 10 % ; EWGF > nair > EWGF > nair > side B de 0 à
  20 % ; crouch jab > EWGF > nair > side B > confirm de 35 à 60 %. (Le match, lui, n'avait pas changé : side B / DGF après le
  nair qui spike aux % de side B.)
- Après un parry : le grab (frame 7) est permis s'il arrive à temps et que ni un kill ni l'EWGF ne passent : sous 80 %
  toujours (down throw > EWGF > nair), au-dessus s'il vaut plus que l'autre coup. Test : dtilt de Terry parré -> grab à la
  première frame libre.
- Tests hôte : 274 réussis / 20 en échec (les 20 mêmes). Rien n'est vérifié en jeu.

## v380 : labo par DI : side B d'abord, EWGF > nair > EWGF seulement de 20 à 50 % ; revue de l'historique des combos
- Labo v379 en direct : EWGF > nair > EWGF à 0 et 10 % : le nair est vrai 12 fois sur 12 (toutes les DI) mais l'EWGF d'après
  part dans le vide 12 fois sur 12 ; à 20 % : entier 2 fois sur 3. Les routes du side B passent d'abord ; EWGF > nair > EWGF
  reste de 20 à 50 %, en dernier ; la route à deux nairs à 0 / 10 % est retirée.
- Historique (tous les journaux gardés, v233 à v377) : après l'EWGF le bot lance ton nair environ une fois sur deux depuis la
  v245 (up smash au % de kill sinon) : la décision n'a pas changé. Le nair spike 73 fois sur 107 (68 %) de la v285 à la v353,
  12 sur 36 (33 %) de la v359 à la v376, 3 sur 5 en v377. La bonne période est jouée surtout contre le CPU, la mauvaise surtout
  contre un humain : pas de version « à remettre ». Le compteur « COMBO RÉEL » coupe le combo à chaque paralysie d'EWGF : le
  bilan sous-compte les longs combos (à corriger).
- Tests hôte : 274 réussis / 20 en échec (les 20 mêmes).

## v381 : confirm remis comme en v340 hors ligne, bouclier tenu après son dtilt / jab bloqué
Demande : « garde son neutral actuel et remets les confirms et combos comme quand ça marchait ; il ne joue pas bien contre le
dtilt et les Crack Shoot ».
- Mesure corrigée (lignes « MACRO du confirm » et « infini crouch jab » des journaux, pas le compteur « COMBO RÉEL » qui coupe
  à chaque paralysie d'EWGF) : confirm side B / DGF > sature > tsunami > EWGF > up smash : 22 départs pour 20 up smash de la
  v233 à la v284 ; 24 > 19 > 18 > 11 de la v341 à la v353 ; 18 > 10 > 6 > 5 de la v359 à la v367. L'infini, lui, va mieux
  depuis la v359 (4,7 coups en moyenne, 16 au plus, contre 2,1).
- Macro du confirm : les annulations ajoutées depuis la v340 (v363 : sature / tsunami annulés s'il est en l'air ; v367 : pas
  de sature si le side B l'a touché en l'air, ni de plus de 27) ne valent plus qu'en ligne ; hors ligne la macro joue tes
  délais jusqu'au bout. Up smash final de la macro dès 80 % (la v377 l'avait remonté à 100 %). Neutral inchangé.
- Dtilt / jab de Terry (journaux v359 à v377) : 764 % reçus sur les séquences qu'ils ouvrent, 18 sur 43 pendant le
  relâchement du bouclier (il annule son dtilt en jab). Bloqué de près : bouclier tenu 16 frames de plus. (Le parry puis jab
  encaissé est corrigé en v378.)
- Crack Shoot : 231 % reçus sur 16 séquences qu'il ouvre, toujours pendant un déplacement de Kazuya (dash, backdash, crouch
  dash, wavedash). Pas corrigé : aucune de ces séquences n'est dans une trace image par image.
- Tests hôte : 274 réussis / 20 en échec (les 20 mêmes ; le test v367 du sature « trop loin » suit la nouvelle règle).

## v382 : DI et SDI coup par coup contre Terry
Demande : « gère les manières de gérer et SDI les coups de Terry ». Table `di::terry_answer`, d'après le guide des joueurs de
Terry (Terry Ultimate Catalog, page DI / SDI) et SmashWiki (Power Dunk) ; elle passe avant le calcul général de la DI.

| Coup de Terry | SDI | DI |
|---|---|---|
| Jab 1, jab 2, dtilt (il n'a pas ses supers) | vers lui, toutes les frames (le Power Dunk ne prend pas) | calculée |
| Jab 1, jab 2, dtilt (il a ses supers, 100 % et plus) | en haut et vers l'extérieur (Buster Wolf derrière) | calculée |
| Power Dunk, la montée | vers lui au sol ; en haut et vers lui en l'air | calculée |
| Power Dunk (descente), Burn Knuckle, Buster Wolf | vers lui | vers lui ; envoyé à travers toute la scène : vers le bas |
| Rising Tackle | vers l'extérieur | loin de lui |
| Up smash | générale | loin de lui |
| Power Geyser | générale | en bas et loin de lui ; près du rebord : vers le bas |
| Ftilt, nair | générale | en haut et loin de lui |
| Utilt | générale | vers lui (Power Geyser derrière) |
| Down throw / up throw | | vers lui / vers l'extérieur |
| Lancer avant / arrière | | vers la scène près du rebord, sinon en haut |

Pas dans la table (aucune source trouvée) : Crack Shoot, dash attack, fair, bair, dair : DI calculée et SDI générale, comme
avant. Pas fait : l'airdodge dirigé après la SDI haut-extérieur contre dtilt > jab > Buster Wolf. Journal : « touché à X % par
Terry : … -> DI (…), SDI (…) ». Tests hôte : 275 réussis / 20 en échec (les 20 mêmes). Rien n'est vérifié en jeu (en
particulier : que la DI des lancers est bien lue pendant le lancer).

## v383 : EWGF dès la préparation de son Crack Shoot
Demande : « il doit directement faire un EWGF quand il y a un Crack Shoot qui peut le toucher ».
Lu dans le jeu (traces 240, 241, 244 : 31 Crack Shoot) : 10 frames de préparation dans un statut propre à Terry, puis le
coup de pied part à ~3.8 par frame ; 14 encaissés en ouverture, de 7 à 53 de distance, 12 à 25 frames après le début de la
préparation, Kazuya en déplacement ou en attente du bouclier.
- Dès la préparation, Terry à moins de 58 et pas plus de 12 au-dessus, Kazuya au sol : EWGF, avant la punition et toute autre
  défense, jamais de bouclier. Calé pour toucher à son arrivée : tout de suite s'il est près (frame 0 à 15 de distance),
  après une courte attente sur place s'il est loin (frame 3 à 25.7, frame 9 à 47). En dash : l'EWGF depuis le dash.
- Pas couvert : Kazuya déjà dans un crouch dash ou en l'air ; Crack Shoot lancé de plus de 12 au-dessus ; au-delà de ~47
  (l'attente dépasse la préparation).
- Tests hôte : 276 réussis / 20 en échec (les 20 mêmes ; module v383). Rien n'est vérifié en jeu : le calage repose sur les
  31 Crack Shoot des traces ; à contrôler : « son CRACK SHOOT (préparation…) : EWGF tout de suite » suivi d'un EWGF qui touche.

## v384 : le labo de nuit ne finissait aucun combo à side B

Demande : « dis-moi combien de temps il a réellement labbé, s'il y a eu des progrès, des régressions, j'ai l'impression qu'il
ne fait pas les combos en entier », puis « corrige tout et garde que quand ça marche ».

Mesuré sur la session 249 (v379, 9 h 45, environ 6 900 essais, journal lu un morceau sur huit, trace image par image des
dernières minutes) :

| Route | Entiers / essais |
|---|---|
| EWGF > nair > EWGF, 20 à 50 % | 892 / 1 150 |
| EWGF > nair > EWGF, 0 et 10 % | 0 / 576 |
| les quatre routes à side B | 0 / environ 5 170 |

Aucun progrès d'une heure à l'autre : 17 tours des mêmes cases, cassées au même endroit.

Corrections :

- **Tsunami jamais réappuyé au labo.** Le pilote des routes du labo n'appelait que `macro_step`, pas le verrou de la macro
  (`macro_pending`) qui réappuie le tsunami pendant la fin du sature. Trace : A appuyé aux frames 13 et 14 du sature, perdu
  (« le jeu a lu 3 »), puis rien jusqu'à la frame 39 où Kazuya redevient libre : 305 sature touchés sur 305 sans tsunami. Le
  verrou est sorti dans `confirm_pending_step`, appelé par le labo avant son plan en cours, comme en match. En match ce
  verrou tournait déjà : ce défaut était propre au labo.
- **Side B refusé pour 0 ou 1 frame** (108 refus sur 109 relevés). Les marges serrées sont maintenant essayées au labo et
  comptées à part (`fin_margin`, sauvegardé) ; en match elles ne sont jouées que si le labo les a vues passer (10 essais, 70 %).
- **EWGF après le nair dans le vide avec DI in.** Trace : l'EWGF touche quand Terry est à 21,7 ou moins à son départ, part
  dans le vide à 23,6 ou plus (12 cas). Au-delà de 23 (distance + 3,6 frames de sa vitesse) : pas d'EWGF dans le vide, le
  side B s'il est true, sinon la suite normale.
- **Le labo garde ce qui marche.** Mode 4 : une case (route, %) à 0 entier après 18 essais est mise de côté et retentée un
  tour sur cinq ; à chaque verdict, une ligne « LABO DI : CE QUI MARCHE » liste les cases finies au moins 7 fois sur 10.

Pas fait : le tableau par DI n'est pas gardé d'une session à l'autre et ne règle pas encore les routes du match. Rien n'est
vérifié en jeu.

Tests : module `v384` (4 tests). Banc hôte : 280 réussis, les 20 échecs connus.

## v385 : side B après le 2e nair au lieu d'un 3e EWGF

Demande : « regarde le dernier combo qu'il a fait, il a re-EWGF une troisième fois alors qu'il devait side B ».

Session 250 (v384), f10580 à f10877 : down throw > EWGF > nair > EWGF > nair à 66 %, puis « finisher après le nair : rien de
true (devil fist contact f10846 / son hitstun finit f10843) » et un 3e EWGF à la place (81 %), sans suite qui tue.

Trace : le 2e nair touche à f10811 avec Kazuya à 20,5 de haut (le hitstun de l'EWGF finissait : 6 frames restantes, pas le
temps d'attendre que Terry tombe plus bas). Kazuya se pose 13 frames après le nair (9 au labo, où le nair touche à 10,8 de
haut), est libre à f10831, et le side B touche au plus tôt à sa 16e frame : 3 frames après la fin lue du hitstun.

Correction : après le 2e nair (ta route : side B > confirm), le side B part jusqu'à 3 frames après la fin lue du hitstun.
Chaque essai est compté par marge (`fin_margin`, 5 classes, sauvegardé) ; une marge mesurée mauvaise (6 essais, moins d'un
sur deux qui touche) n'est plus tentée. Après le 1er nair, rien ne change : seulement s'il est true ou validé au labo.

Limite : à 3 frames de retard ce n'est pas un vrai combo, un bouclier tenu le bloque. Le compte par marge dira si ça passe
contre toi. Rien n'est vérifié en jeu.

Tests : `v384::side_b_after_the_second_nair_instead_of_a_third_ewgf` (frame f10824 rejouée). Banc hôte : 281 réussis, les 20
échecs connus.

## v386 : SD par le bas, bouclier lâché sous la pression, réaction au ledgetrap, infini sous une plateforme

Demandes : « regarde, je l'ai fumé, fais que ça n'arrive plus », « il se SD quand je le ledgedrop », « il gère mal la pression
on shield », « il se SD trop », « il réagit frame perfect en ledgetrap, c'est pas humain », « quand il a un infini il ne doit
pas favoriser la Ferps s'il peut continuer l'infini ».

Session 251 (v385, hors ligne, contre le joueur) : 8 morts du bot, 905 % reçus en 54 séquences.

- **5 morts sur 8 par le bas** (à 90, 91, 94, 71 et 34 %). Trace f5735, f9195, f17010 : chaque fois un airdodge hors de la
  scène (sur son Power Dunk, en « défense », après un rebord volé), puis toute la chute sans saut ni up B : pendant la chute
  le jeu garde le statut d'airdodge et la recovery ne faisait que dériver. Corrections : aucun airdodge hors de la scène à
  moins de 15 au-dessus du rebord, d'où qu'il vienne (filtre sur l'input final ; seul l'airdodge dirigé de la recovery
  passe) ; dès que Kazuya peut agir après un airdodge, la recovery normale reprend ; plus d'airdodge sur le Power Dunk dans
  cette zone.
- **Bouclier lâché sous la pression** : 10 séquences encaissées pendant le relâchement du bouclier (187 %), 11 ouvertures
  au ftilt (249 %). Trace f8736, f16872 : bouclier levé, Terry lance son ftilt, et « j'attends sa frame sur place » renvoyait
  un input neutre : bouclier lâché à la frame 1 du ftilt, touché à sa frame 9. Même défaut en attendant son spécial (f4205 :
  Burn Knuckle à 148 %, mort). Le bouclier levé reste levé pendant ces attentes. La portée du « bouclier gardé » suit celle
  de ses coups (25 au lieu de 17 : f10148, ftilt à 24).
- **Ledgetrap** : son option de rebord (relevé, roll, attaque, saut) n'est prise en compte qu'après 15 frames
  (`LEDGE_REACT`) : ni punition, ni bouclier, ni anti-air avant.
- **Infini sous une plateforme** : tant qu'il reste de la place, l'infini continue (plus de sortie volontaire en EWGF, qui
  menait à la Ferps) ; restent le kill sûr, la sortie à 110 % et le rebord atteint.

Pas traité : l'esquive-attaque de Terry (6 ouvertures, 107 %), ses nairs (158 %). Rien n'est vérifié en jeu.

Tests : module `v386` (les deux échouent sur l'ancien code). Banc hôte : 283 réussis, les 20 échecs connus.

## v387 : la route par le tsunami (Wario) et le % du finisher par personnage

Demande : « j'aimerais qu'il soit fort contre tous les persos de manière générale » et « il doit connaître toutes les routes,
il y en a qu'il ne connaît pas, par exemple sur Wario : CJ > CJ > tsunami > EWGF, renseigne-toi ».

Sources lues : la page Combos de dragdown (déjà à l'origine de `routes.rs`) et le tableau par personnage de kazuyamishima.com
(89 personnages : quelles suites marchent, fenêtre de % d'EWGF > nair > DGF, avantage de l'EWGF sur bouclier).

Constat : les liens par personnage (dthrow > EWGF, nair > EWGF, crouch jab > EWGF, tsunami > EWGF, sature > EWGF, DGF >
fsmash) étaient déjà dans les fiches `matchups/*.toml` et lus par le planificateur (`ComboFacts::link`). Ce qui manquait :

- **La route par le tsunami.** Sur Wario, le tableau dit « crouch jab > EWGF : ça dépend » et « tsunami > EWGF : oui ». La
  sortie de l'infini forçait pourtant un EWGF après le crouch jab. Nouveau `chars.rs` (le tableau, compilé dans le bot) :
  sur les persos où le crouch jab > EWGF n'est pas sûr et le tsunami > EWGF l'est, la sortie de l'infini passe par le
  tsunami et la macro enchaîne l'EWGF. La route « crouch jab > crouch jab > tsunami > EWGF » est ajoutée aux routes connues
  et au labo (0, 20, 40, 60 %).
- **Le % du finisher par personnage.** Le side B après le nair partait à 60 % (réglé sur Terry) ; sur les légers la fenêtre
  est plus basse (EWGF > nair > DGF régulier dès 19 % sur Fox). Le seuil suit le tableau, jamais plus haut que 60 %.

Déjà général (rien à changer) : la règle du bouclier tenu après un jab / dtilt bloqué (mêmes animations pour tous les
persos), les corrections de la v386 (SD, bouclier, ledgetrap). Reste propre à Terry : la table de DI / SDI coup par coup et
l'EWGF sur le Crack Shoot.

Rien n'est vérifié en jeu, et aucune partie contre un autre perso que Terry n'a été analysée.

Tests : `chars::tests` (2). Banc hôte : 285 réussis, les 20 échecs connus.

## v388 : mode de labo WIND GOD STEP

Demande : « je veux le voir faire des wind god step (la tech sur la plateforme) en labo, prépare ce mode de labo » ; précisé :
les deux sur la plateforme, assez près pour que le crouch dash après le sature fasse tomber de la plateforme, puis le nair
en descendant.

Cette tech était déjà codée (v311 à v316 : sature sur la plateforme, crouch dash jusqu'à glisser du bord, nair en tombant,
puis DGF / EWGF) mais seulement comme mission du labo NUIT, au milieu de tout le reste. Aucun essai n'apparaît dans les
journaux gardés : elle n'a pas encore été mesurée.

Nouveau mode 5 du labo, « WIND GOD STEP » : rien que cette tech, de 30 à 70 %, en boucle. Il faut une map à plateformes
(sans plateforme, les missions se ferment). ZR le lance quand c'est le mode mémorisé ; bouclier + saut + croix haut change
de mode.

Banc hôte : 285 réussis, les 20 échecs connus.

## v389 : le mode Wind God Step n'était jamais lancé

Demande : « pour le wind god step j'arrive pas à le faire faire ».

Journal 254 (v388) : le mode mémorisé était bien WIND GOD STEP, mais l'arrivée automatique en entraînement (« arrivé en
entraînement tout seul : LABO ACTIVÉ ») remettait le labo NAIR par-dessus : 185 missions, les Ferps d'abord. ZR relançait
ensuite le labo NUIT. Le Wind God Step n'a donc jamais tourné.

Correction : l'arrivée automatique garde le mode mémorisé quand c'est un travail précis (4 : routes par DI ; 5 : Wind God
Step) ; le journal dit quel mode est lancé.

Outil ajouté : `tools/publish_github.py` (publie sur GitHub une copie sans commentaires ni ligne de co-auteur ; la branche
locale `main` garde tout).

## v390 : Wind God Step au labo : Kazuya descendait de la plateforme

Demande : « je l'ai fait mais il est tombé de la plateforme et ne fait rien ».

Trace 255 (v389) : le mode se lance bien et pose les deux sur la plateforme (Kazuya x-4, CPU x10). Puis la préparation
d'essai applique une règle de la v216, « posé sur une plateforme : il en descend » : bas tapé, Kazuya traverse la plateforme
(statut 0x74) et se retrouve au sol, le CPU reste dessus. La remise au centre toutes les 4 s ne remettait personne sur la
plateforme : bloqué.

Correction : pour le Wind God Step, la préparation reste SUR la plateforme (ni descente, ni remise au sol du CPU) ; bloqué
4 s, les deux sont reposés sur la plateforme.

Pas encore vu : la suite (sature, crouch dash hors de la plateforme, nair). Elle n'a jamais tourné en jeu.

### v390, suite : le Wind God Step calé sur ta démo

Demande : « je viens d'en réussir un, base-toi sur ses timings et distances, juste le DGF n'était pas encore true ».

Ta démo (enregistrement du labo, session 255, f6447 à f6605), image par image :

| Moment | Frame | Détail |
|---|---|---|
| DGF touche | 6459 | lui à 11, effondré |
| sature part | 6517 | 70 frames après le DGF, lui à 13 |
| sature touche | 6529 | frame 12 du sature ; il trébuche et glisse jusqu'à 18 |
| dash | 6557 | stick vers l'avant dès la dernière frame du sature ; 6 frames de dash |
| crouch dash | 6563 | 6 frames, stick au neutre puis bas, bas-arrière |
| accroupi | 6569 | 2 frames, bas à fond |
| traversée de la plateforme | 6571 | 16,4 plus loin que la fin du sature ; lui à 9 devant |
| nair appuyé | 6576 | 5 frames après le début de la traversée, stick au neutre ; bas tenu dès la frame 3 du nair |
| nair touche | 6584 | frame 7 du nair ; lui 8 devant et 5 au-dessus, encore sur la plateforme |
| Kazuya posé | 6593 | 9 frames après ; lui se pose à 6597 |

Avant, le bot faisait autre chose : crouch dash jusqu'à glisser du BORD de la plateforme. Maintenant il rejoue ta séquence
(traversée de la plateforme elle-même), avec tes frames ; après le nair, l'EWGF d'abord (le DGF arrivait trop tard chez toi).
Au labo, les deux partent comme dans ta démo : lui à 13 devant, Kazuya côté opposé de la plateforme pour avoir la place.

Différence assumée : pour passer du dash au crouch dash, le bot utilise son geste déjà vérifié en jeu (bas, bas-avant) au
lieu de ton coup de stick droit. Si la distance parcourue n'est pas la même, c'est le premier endroit à regarder.

Rien n'est vérifié en jeu.

## v391 : au labo, le Wind God Step ne partait pas (le sature était coupé)

Demande : « il lab pas les wind god step, il fait juste des combos ».

Journal 256 (v390) : le mode tourne et pose bien les deux sur la plateforme (Kazuya x-19, Terry x-6), le sature est lancé
à f36. Mais dès f37 le jeu du match reprenait la main, avant que le sature sorte : « replacement en dansant », crouch dash,
et Kazuya traversait la plateforme ou partait en EWGF > nair. Sur 10 essais, le sature n'a touché qu'une fois, et la ligne
« WIND GOD STEP (ta démo) » n'apparaît jamais.

Corrections :
- le labo garde la main jusqu'à ce que le sature ait touché ; alors seulement le jeu du match prend la suite (la macro du
  sature lance le Wind God Step de ta démo) ; sature pas touché 45 frames après : essai fini ;
- marge de 2 % sur le % d'avant le sature (à 30 % pile, l'arrondi pouvait refuser) ;
- quand le Wind God Step n'est pas lancé après un sature sur une plateforme, le journal dit quelle condition a manqué.

## v392 : le tsunami partait par-dessus le Wind God Step

Demande : « il fait des tsunami après le sature, et il est un peu trop loin ».

Journal 257 (v391) : le sature touche maintenant, et le Wind God Step de la démo est bien lancé à f51. Mais à f52 la macro
du confirm se réarmait sur le même sature et bufferisait le tsunami par-dessus (réappuyé toutes les 3 frames). Au 2e essai
le Wind God Step n'était même plus lancé : celui du 1er essai restait marqué « en cours ».

Corrections :
- Wind God Step en cours : la macro du confirm ne se réarme pas, et c'est lui qui répond en premier ;
- un Wind God Step d'un sature précédent est oublié au sature suivant, et à chaque nouvel essai du labo ;
- départ du labo rapproché : Terry à 11 devant Kazuya (13 avant).

## v393 : Wind God Step : le placement exact de ta démo, pas de tsunami au labo

Demande : « il modifie tout seul la distance ? c'est trop près, trop à gauche par rapport à où est Kazuya, base-toi sur la
distance que j'avais faite ; et il se remet à faire des tsunami, bloque-le pour cet exo mais que pour le labo ».

Journal et trace 258 (v392) : la séquence sort maintenant en entier avec tes frames à 1 près (dash à +44 après le début du
sature, crouch dash +47, accroupi +53, traversée +55, nair +61). Mais le nair passe dans le vide : Terry est resté SUR la
plateforme, 16 au-dessus. Dans ta démo il était 5 au-dessus : le sature le fait glisser, la course de Kazuya le pousse, et il
tombe du bord gauche de la plateforme pendant que Kazuya la traverse. Tout dépend donc de la distance au bord, et je
l'avais changée en v390 (Kazuya de l'autre côté).

Corrections :
- placement exact de ta démo, compté depuis le bord : Kazuya à 29,1 du bord gauche, tourné vers la gauche, Terry à 16,1
  (13 devant lui) ; plus aucun pas de replacement avant le sature ;
- dash de 5 frames au lieu de 3 (le crouch dash du bot va plus vite que le tien : 13,2 parcourus contre tes 16,4) ;
- au labo du Wind God Step : aucun tsunami, d'où qu'il vienne, et le % ne bloque plus le déclenchement (les essais 4 et 5
  repartaient en tsunami parce que le sature, usé, faisait 1 % de moins que prévu). En match rien ne change.

## v394 : Wind God Step : la suite après le nair, et les deux côtés

Demande : « c'est bien, mais il ne fait rien après le nair ; à certains % il peut EWGF puis nair et probablement side B puis
kill, à d'autres DGF et confirm » ; « fais qu'il labo des deux côtés aussi ».

Journal du labo (v393) : la tech sort et le nair spike à chaque essai (9 sur 9 à 60 %). Mais l'essai était clos 5 frames
AVANT que le nair touche : dès que le nair partait, le « dernier coup qui a touché » n'était plus le sature, le banc croyait
le sature raté et remettait les deux en place. D'où « il ne fait rien après ».

Corrections :
- le sature touché est retenu pour tout l'essai : l'essai continue après le nair ;
- posé après le nair, c'est la suite de combo habituelle qui décide selon son % : EWGF bufferisé après le nair (puis nair,
  side B...) ou le finisher > confirm ;
- le tsunami n'est bloqué que tant que Kazuya est sur la plateforme (le confirm, en bas, en a besoin) ;
- un essai sur deux en miroir : Kazuya à 29,1 du bord droit, tourné vers la droite.

## v395 : le Wind God Step en match, seulement quand il est le meilleur choix

Demande : « fais qu'en match, quand c'est le plus opti de faire ça, il fait ça » ; « il faut aussi les bons % et qu'il n'y
ait rien de mieux ».

En match, après un sature qui touche sur une plateforme, le Wind God Step part à la place du tsunami seulement si tout est
réuni :

- **Terry va tomber de la plateforme** : il est à 14 ou moins du bord devant Kazuya au moment du sature. Mesuré : à 8 du
  bord (ta démo) et à 10 (labo v393), nair touché 10 fois sur 10 ; à 23 du bord (trace 258), il reste sur la plateforme et
  le nair passe dessous, 3 fois sur 3.
- **Le bon %** : seulement aux % où le labo a vu la tech aller au bout (sature, nair et la suite au sol), 3 essais au moins
  et 6 réussis sur 10. Le labo retient ses résultats par % (30, 40, 50, 60, 70, sauvegardés) ; tant qu'un % n'est pas
  validé, la tech n'est pas jouée en match à ce %.
- **Rien de mieux** : jamais quand le confirm de base tue déjà (dès 80 % après le sature, bonus du bord compris).
- La place : Kazuya traverse encore au-dessus de la plateforme et de la scène, Terry sur la même plateforme, à portée.

Quand la tech n'est pas lancée, le journal dit quelle condition a manqué.

Limite : je n'ai mesuré la tech que sur Terry et sur Hollow Bastion. Tests : `v395` (1). Banc hôte : 286 réussis, les 20
échecs connus.

## v396 : après le nair du Wind God Step, le DGF, jamais le side B

Demande : « c'est mieux de DGF après le nair du Wind God Step que side B ; fais qu'il ne side B jamais dans cette situation
et remplace par le DGF ; normalement il a déjà trouvé la fenêtre de % ».

Dans le combo qui suit un Wind God Step (5 secondes après son nair), le finisher après un nair est le DGF et jamais le
side B (`nair_finisher`). Le DGF ne part que s'il est true d'après le hitstun lu ; sinon l'EWGF bufferisé prend la suite,
comme d'habitude. Partout ailleurs, le finisher après le nair reste le side B (v193).

Rien n'est vérifié en jeu. Banc hôte : 286 réussis, les 20 échecs connus.

## v397 : fins de combo : side B ou DGF selon la plateforme, plus de side B après un Wind God Step, DGF plus rapide

Demandes : « pour les fins de combo, pour choisir entre side B et DGF, il faut qu'il fasse en fonction de où est la
plateforme, pour ne pas faire dans son sens » ; « il continue les side B après le Wind God Step » ; « parfois dans les combos
il refait EWGF alors qu'il peut DGF ou side B ».

État mesuré (labo v396, Hollow Bastion, Terry) : le Wind God Step réussit 3 fois sur 3 à 30, 40, 50, 60 et 70 %.

- **Side B ou DGF selon la plateforme.** Le DGF garde Kazuya du même côté : le confirm emmène l'adversaire vers l'avant. Le
  side B le traverse : le confirm le ramène vers l'arrière. Le finisher choisi est celui dont le confirm ne finit pas sous
  une plateforme (à 18 devant pour le DGF, 14 derrière pour le side B). Pas de plateforme en jeu : le side B d'abord, et le
  DGF s'il est le seul des deux à être true.
- **Side B après un Wind God Step.** Journal : « route maîtrisée au labo : devil fist » 97 frames après le nair du Wind God
  Step, quand le DGF n'était pas true : le side B venait du planificateur, pas du finisher. Dans les 5 secondes qui suivent
  un Wind God Step, le side B est retiré du choix du planificateur et refusé au lancement.
- **DGF plus rapide.** Le DGF était refusé pour 3 frames (contact f6961, hitstun fini f6958) et un EWGF repartait. Le DGF
  debout coûtait 8 frames (6 accroupi d'abord). Comme dans ta démo : bas tenu pendant le lag d'atterrissage du nair, 2 frames
  accroupi, relevé, A : il part 5 frames après la fin du lag, soit 3 frames gagnées.

Rien n'est vérifié en jeu. Tests : `v397` (1). Banc hôte : 287 réussis, les 20 échecs connus.

## v398 : en ligne, le bot jouait avec son délai hors ligne

Demande : « identifie pourquoi il flop tous les combos en ligne et corrige, il rate même ses recos, et il prend trop de temps
pour faire ses punitions ».

Session 261 (v396) : labo au lancement, puis dans le même lancement une partie contre un humain : perdue 2 à 3 en 112 s,
101 % infligés, 331 % reçus, parry 0 sur 13, 2 morts en revenant par le bas à 89 et 86 %.

Mesuré dans la trace de cette partie : le bouclier et le saut sortent **5 frames** après l'envoi de l'input (3 mesures sur 3
chacun) : la partie était en ligne. Mais le bot jouait avec **1 frame** de délai : aucune ligne « (en ligne) », la macro du
confirm en version hors ligne, punitions annoncées « contact dans 20 à 25 f ».

Cause : le délai retenu était celui qui collait le plus souvent DEPUIS LE LANCEMENT du jeu. Les 250 mesures à 1 frame du labo
écrasaient celles de la partie en ligne, pour toute la partie. Tout ce que le bot envoyait arrivait donc 4 frames trop tard :
suites de combo, punitions, parry, up B de la recovery. (Avant que le bot aille seul au labo à chaque lancement, une partie en
ligne était la première chose mesurée : le délai était bon.)

Correction : le délai est celui qui colle le plus souvent dans les 12 dernières mesures, et dès que les 5 dernières sont
d'accord sur un même délai, c'est lui tout de suite. Le journal écrit « délai des inputs : passé de 1 à 5 frames (en ligne) »
à chaque bascule.

Pas traité ici : la façon de revenir « rebord bas » (il descend à -50 / -60 sous le rebord avant de remonter, 2 morts dans
cette partie), à revoir une fois le délai juste. Rien n'est vérifié en ligne.

Tests : `v398` (labo à 1 frame puis 5 mesures à 5 frames : le délai passe à 5, et revient). Banc hôte : 288 réussis, les 20
échecs connus.

## v399 : le délai des inputs mesuré pendant le décompte, avant le GO

Demande : « je n'ai pas envie qu'il prenne un temps d'adaptation, mais qu'il soit direct fort ».

Depuis la v398 le délai suivait les dernières mesures, mais il fallait encore quelques secondes de jeu pour basculer. Le bot
mesure maintenant son délai pendant le décompte du début de partie : il agite le stick (gauche, neutre, droite, neutre, 5
frames chacun) et compare avec ce que Kazuya reçoit. Trois secondes de décompte donnent une quinzaine de mesures ; il en faut
5 d'accord. Au GO, le journal écrit « délai des inputs au GO : N frames (en ligne / hors ligne) ».

Seulement au tout début d'une partie (personne n'a de dégâts), jamais sur l'écran des résultats.

À vérifier en jeu : que Kazuya reçoive bien le stick pendant le décompte (sinon aucune mesure n'est prise et le bot retombe
sur la bascule de la v398, 5 mesures après le GO). La ligne « au GO » du journal le dira.

### v399, suite : DGF près du bord : fsmash direct

Demande : « s'il trouve un DGF près du bord en fin de combo, il peut juste fsmash, parce que le sature peut le faire tomber
au ledge, ce qui n'est pas ouf ».

Avant : le fsmash après un DGF seulement de 60 à 90 % (lui à moins de 35 du bord) ou quand Kazuya est collé au bord. Ajouté :
dès que l'adversaire est à moins de 22 du bord vers lequel Kazuya le pousse (le sature le ferait glisser dehors), fsmash
direct à tous les % dès 30, sauf sur les persos où DGF > fsmash ne touche pas (tableau par perso). La distance de 22 est une
estimation (glissade du sature ~8 + poussée ~8), pas une mesure au bord de la scène.

## v400 : EWGF > up B à haut %, et un journal lisible pour la Ferps

Demandes : « il sait Wind God Step sur SBF ? », « il a du mal à se décider pour Ferps ou combo parfois, et des fois c'est
obvious et il ne fait rien », « quand il a trop de % et qu'aucun combo ne marche, il doit EWGF > up B ».

- **EWGF > up B.** Journal 250 : à 102 et 121 %, après l'EWGF, « usmash PAS lancé : pas true » puis « bair PAS lancé : pas
  true », et rien. Dès 90 %, quand l'up smash n'est pas true, le saut > up B part dès que le planificateur lui trouve un
  contact (avant : seulement s'il tuait d'après la simulation).
- **Wind God Step sur Small Battlefield.** Rien de propre à Hollow Bastion dans le code : il se cale sur la plateforme où il
  se trouve. Small Battlefield : plateformes à 25,3 de haut (26,1 sur Hollow Bastion), larges de 34,5 : le départ de la démo
  (Kazuya à 29 du bord) y tient. Mais il n'y a jamais été mesuré.
- **Ferps ou combo.** Les seuls cas gardés où « il va sur la plateforme : Ferps » n'est pas suivi d'une Ferps : Kazuya à 27
  du bord de la plateforme, plus loin que les 25 que couvre la dérive ; le combo normal part à la place. Aucune partie sur
  une scène à plateformes contre un humain n'est dans les journaux gardés : pas de quoi corriger sans deviner. Le journal dit
  maintenant quelle condition a manqué.

### v400, suite : parry du dernier coup du Power Dunk ; le down throw « raté » était un Heaven's Door voulu

- **« Il se prend toujours le coup après le jab 2 : si c'est un Power Dunk il doit parry le dernier coup puis punir, si c'est
  un jab 3 il doit parry et punir aussi. »** Le jab 3 est déjà dans le parry (frame 7, testé) et le bouclier reste levé après
  un jab bloqué (v381). Pour le Power Dunk, le parry ne tentait rien (coup en plusieurs touches, Terry en l'air) : le bouclier
  est maintenant tenu pendant la montée, puis relâché pour que la descente tombe dans les 3 premières frames du relâchement ;
  la punition du parry prend la suite. Le moment de la descente vient du modèle du Power Dunk (mesuré sur peu de cas) :
  à vérifier en jeu. Si le jab 2 TOUCHE Kazuya, le Power Dunk derrière est un vrai combo : là il n'y a rien à parry (SDI
  seulement, v382).
- **« Il a loupé un down throw > EWGF > nair > EWGF. »** Journal (f16817 à f17148, contre le CPU) : down throw > EWGF à 26 %,
  puis « STOCK D'AVANCE (2) : EWGF > saut > HEAVEN'S DOOR au rebord » : Kazuya, à 119 % avec deux stocks d'avance, a choisi
  le suicide au down B (règle des v302 / v357). Les deux sont morts et la partie a été gagnée 3 à 1. Ce n'était pas un combo
  raté ; rien changé.

### v400, suite : side B sur sa chute après l'EWGF ; grab quand l'EWGF après le nair n'est pas true

- **« Il devait side B après l'EWGF et il a up smash. »** Journal f18997 à f19033 : route prévue « EWGF > devil fist > sature
  > tsunami > EWGF > up smash », EWGF à 66 %, une Ferps commencée puis abandonnée (« sa trajectoire ne le pose pas sur la
  plateforme »), « rien de true trouvé », puis l'up smash « plutôt que rien ». C'est aussi le cas « il hésite entre Ferps et
  combo ». De 50 à 95 %, avant ce repli, le side B part maintenant sur sa chute, calé pour le toucher quand il redescend à
  sa hauteur, s'il arrive avant la fin de son hitstun. Les deux distances utilisées (hauteur 11, portée 24) viennent des
  données du coup et d'une trace : à vérifier en jeu.
- **« Il n'a rien fait après un EWGF > nair. »** Journal f25392 et f21521 : nair spiké à 37 et 39 %, l'EWGF aurait touché 4
  et 10 frames après la fin de son hitstun : « PAS true : pas lancé », puis retour au neutral. Quand l'EWGF est en retard de
  6 frames au plus après un spike, le grab part à la première frame libre (sous 80 %). À 10 frames de retard, rien ne
  change : le vrai défaut est en amont (à bas %, le nair touche trop haut et Kazuya se pose trop tard), pas corrigé ici.

### v400, suite : la Ferps ne se décide plus sur la DI tenue ; plus de fair après l'EWGF

- **« Il fait n'importe quoi sur les Ferps. »** Journal f19021 à f19033 : la Ferps était décidée sur la DI que l'adversaire
  TENAIT pendant la paralysie de l'EWGF ; il en change à la sortie (c'est la tech anti-combo), la Ferps déjà lancée est
  abandonnée, et le temps du combo normal est perdu. Les trois DI (in, aucune, out) sont maintenant jugées à chaque fois, et la
  Ferps ne part que si toutes le posent sur la plateforme ; sinon le combo normal, qui suit sa vraie DI. Conséquence assumée :
  moins de Ferps (seulement les évidentes).
- **« Stop les EWGF > fair, c'est nul. »** La règle « rien de mieux après l'EWGF au rebord : fair » (v318) est retirée, et le
  fair est hors du choix du planificateur pendant les 70 frames qui suivent un EWGF qui touche.
- **Wind God Step en match.** Déjà actif depuis la v395, aux % validés au labo : le labo v396 a validé 30, 40, 50, 60 et 70 %
  (3 sur 3 chacun, sauvegardé). Conditions : sature qui touche sur une plateforme, adversaire à 14 ou moins du bord devant
  Kazuya, et le confirm de base qui ne tue pas déjà.

### v400, suite : après le 2e nair du 0 to death, toujours le DGF ou le side B

Demande : « sur le gros 0TD entier il doit DGF ou side B, pas ce qu'il fait actuellement ».

Après le 2e nair d'un combo, le finisher (DGF ou side B, choisi selon la plateforme) part maintenant toujours à la première
frame libre, même quand le calcul le donne en retard sur son hitstun, et même s'il vient de sortir de son hitstun au sol à
portée. Avant : refusé au-delà de 3 frames de retard, puis un EWGF de plus ou la couverture de son tech.

À savoir : les side B « serrés » mesurés jusqu'ici ont raté (0 sur 3). Si le finisher arrive trop tard, c'est que le 2e nair
touche trop haut (Kazuya se pose 12 à 13 frames après, au lieu de 9) : le journal compte chaque essai par marge, c'est là
qu'on verra s'il faut corriger la hauteur du nair.

## v401 : une règle de la v400 retirée (side B à 35 %), l'up B qui passait par-dessus le rebord, l'infini coupé, le Burn Knuckle hors scène

Demandes : « il a tenté un side B à 35 %, c'est quoi ça, tu fais n'importe quoi, avant ça marchait » ; « il a zone rouge trois
fois en n'attrapant pas le ledge » ; « il pouvait avoir un infini mais il a fait un EWGF alors qu'il avait la place, fais
gaffe aux règles qui se contredisent » ; « s'il voit que Terry veut le Burn Knuckle offstage il doit airdodge ».

- **Side B à 35 % : erreur de la v400, retirée.** Journal f11566 : « finisher après le 2e nair à 47 % », side B annoncé 9
  frames après la fin de son hitstun, parti quand même à cause de la règle « le finisher part toujours après le 2e nair »
  ajoutée en v400 : dans le vide. Retour au comportement de la v385 : après le 2e nair, side B jusqu'à 3 frames de retard au
  plus, et plus du tout quand cette marge a été mesurée mauvaise.
- **Zone rouge.** Trace 263, f3384 à f3426 : up B parti à 23 du bord et 54 dessous, stick à fond vers la scène pendant toute
  la montée ; Kazuya arrive à la hauteur du rebord en montant encore, passe par-dessus (2 au-dessus de la scène, 4 à
  l'intérieur) et se fait cueillir : mort à 144 %. La règle « rester à l'extérieur » ne valait qu'à partir de 4 sous le
  rebord. Pendant toute la montée de l'up B, Kazuya vise maintenant 6 à 10 à l'extérieur du rebord et l'attrape en
  redescendant (sauf le retour « haut sur la scène »).
- **Infini coupé par un EWGF.** Journal f5109 : sortie après 1 coup, à 25 %, sur une « route qui tue prévue (48 % de
  chances) », avec 98 de place. Trois règles se contredisaient (v139 : route qui tue dès 40 % de chances ; v202 : sortie au %
  du finisher ; v333 : pas de risque quand l'infini monte à 110). Une seule règle : avec 60 de place ou plus derrière lui,
  l'infini continue, seule une sortie quasi sûre (90 %) ou un kill sûr le coupe ; en dessous de 60, les sorties d'avant
  reprennent.
- **Burn Knuckle hors scène.** Kazuya en l'air hors de la scène, Terry dans son Burn Knuckle qui arrive à sa hauteur :
  airdodge dirigé vers le rebord (vers la scène et vers le haut), seulement s'il reste le double saut ou l'up B. Compatible
  avec la v386 (pas d'airdodge qui fait tomber) : celui-ci va vers le rebord. Vitesse et portée du Burn Knuckle estimées,
  pas mesurées hors scène.
- **« Il parry mal le jab 3. »** Journal f16462 à f16507 (deux fois le même déroulé) : le jab 1 est parré, puis « punition :
  ftilt (contact dans 22 f, il est libre dans 24 f) » : ces 24 frames étaient le DÉBUT du coup suivant de Terry (il enchaîne
  jab 2 > jab 3), pas la fin du premier ; le jab 3 touche Kazuya pendant son relâchement de bouclier. Après un parry, si un
  nouveau coup de l'adversaire est déjà en préparation, le bot relève le bouclier au lieu de punir, et le parry est retenté
  sur ce coup (avant : aucun autre parry tant que le premier comptait comme « réussi »). La punition part après le dernier
  coup de la suite.

## v402 : la punition du parry (erreur de la v401) et le nair qui se pose trop tard

Demandes : « le bot parry mais il ne punit jamais et il ne fait pas les combos, trouve pourquoi » ; « il fait mal les nair ».

- **Parry sans punition : erreur de la v401.** La règle « son coup suivant arrive : bouclier » testait si l'animation de
  l'adversaire n'avait pas encore atteint sa première frame active. Or un coup parré se FIGE une frame avant sa première frame
  active : le coup parré lui-même passait pour « le coup suivant », et le bouclier était relevé après chaque parry, sans
  punition. La règle ne vaut plus que pour un AUTRE coup que celui qui vient d'être parré (autre animation, ou la même
  repartie de plus tôt). Test `a_parried_move_frozen_before_its_hit_frame_is_still_punished` : échoue sur la v401 (bouclier
  10 frames, aucune punition), passe ici.
- **Nairs et combos.** Journaux de match : 8 nairs de combo sur 18 partent avec le fastfall APRÈS le coup ; Kazuya se pose
  alors 12 à 13 frames après le nair au lieu de 9, et la suite arrive 3 à 4 frames trop tard (« EWGF après le nair : PAS
  true », side B refusé). Le nair partait dès que le fastfall tardif entrait dans la zone du pied. Tant que le hitstun de
  l'adversaire le permet, le nair attend maintenant que le fastfall de tes démos y entre aussi : il touche quelques frames plus
  tard, mais Kazuya se pose plus tôt après le coup. C'est la cause en amont des finishers « pas true » des v400 / v401.

Rien n'est vérifié en jeu. Banc hôte : 289 réussis, les 20 échecs connus.

## v403 : le nair de combo attend que son hitstun soit presque fini, le fastfall part tout de suite

Session 271 (v402, Final Destination, Terry CPU, hors ligne, délai 1 frame). Deux fois dans la partie (f1376 et f2956), la suite
nair > EWGF > nair > side B s'arrête au side B : il touche le bouclier.

Mesure dans la trace (f2956 à f2995) : nair appuyé f2956 alors qu'il restait 13 frames de hitstun à Terry, contact f2964 (il lui en
restait 6), Kazuya posé f2973, libre f2980, side B au contact f2995. Le hitstun du nair finissait f2994 : 1 frame trop tard.
Statistique du bot sur cette marge : 1 réussi sur 5.

Cause : le nair partait dès que la hauteur était bonne. Or chaque frame d'attente fait toucher le nair une frame plus tard, donc
finir son hitstun une frame plus tard, sans retarder l'atterrissage de Kazuya si le fastfall part à la même frame.

- Le nair attend tant qu'il reste 12 frames de hitstun (plus le délai des inputs) et que l'écart de hauteur garde de la marge.
- Quand il part au sommet du saut, le fastfall est envoyé dès la frame suivante (au lieu de 3 frames après).
- Une marge de side B qui rate est écartée après 4 essais (au lieu de 6) quand moins de la moitié touchent.

Tests hôte : 290 réussis, 20 échecs connus (les mêmes), 1 test nouveau tiré de la trace, 1 ancien test mis à jour (il attendait le
nair « tout de suite » sur un Terry bas). Pas encore vérifié en jeu : à contrôler dans la prochaine trace (ligne « nair retardé
pour son hitstun » puis « side B après le nair »).

## v404 : le side B après le nair décidé par le calcul, plus de marge « essayée puis abandonnée »

Demande : « non, il n'abandonne pas, il n'a plus besoin de ça car il connaît les % normalement : fais qu'il sache quand il doit faire quoi ».

- Avant : après le 2e nair, le side B partait jusqu'à 3 frames après la fin lue du hitstun, puis cette marge était abandonnée une fois mesurée mauvaise (4 essais, moins d'un sur deux) ; les marges serrées étaient aussi essayées au labo et gardées en match à 70 %.
- Le compte par marge de la session 271 tranche : jugé true 38 sur 39 ; marges serrées 2 sur 8 (contact à sa frame libre 0/1, 1 frame après 1/5, 2 frames après 1/1, 3 frames après 0/1). Le calcul sait donc déjà.
- Maintenant : le side B (et le DGF) part quand le calcul le donne true d'après le hitstun de Terry à ce %, et jamais sinon ; rien n'est appris ni abandonné. Quand il n'est pas true, la suite true la plus forte prend la main (l'EWGF). Le compte par marge reste écrit au journal, pour vérifier.
- Avec le nair retardé de la v403, le 2e nair laisse assez de hitstun pour que le side B soit true : à vérifier dans la trace.
- Tests hôte : 289 réussis, les 20 échecs connus, aucun nouveau (un test de l'ancienne règle retiré, un autre remplacé par `side_b_after_the_nair_only_when_the_calculation_says_true`).

## v405 : tech roll à travers Kazuya, bouclier sur un spécial hors de portée, punition du parry

Session 273 (v403, hors ligne, Terry humain) et trace 271 relues.

- **« Le nair a fait rebondir Terry et il a saturé sans raison : qu'il réagisse frame perfect à l'option prise. »** f4346 : nair spike à 91 %, tech roll VERS Kazuya et à travers lui (x48 -> x12, Kazuya à x29). L'EWGF était visé sur la FIN du roll, de l'autre côté, alors que Terry était encore devant : Kazuya regardait à droite, l'input parti vers la gauche est sorti en sature (bas-arrière + A), dans le vide ; dsmash pris derrière. Maintenant le roll est suivi frame par frame (`roll_x_at` : forme du déplacement mesurée dans la trace, 41 frames, erreur 0.2 au plus sur 4 points) : la cible est sa position AU CONTACT ; s'il doit passer derrière Kazuya avant, Kazuya se place à 10 de sa fin de roll et attend qu'il soit passé ; aucun input ne part tant que Kazuya ne le regarde pas ; un roll encore en cours après la fin de l'intangibilité reste couvert. Rejoué en test : il passe derrière à la frame 22 du roll, EWGF de face lancé à la frame 23, bouton à la frame 25.
- **« Des fois il lève le bouclier sur un spécial de Terry sans aucun risque : qu'il lise mieux les unités de placement. »** Trace 271 f2367 : Rising Tackle de retour, Terry hors scène à 70 de Kazuya et 22 plus bas, bouclier tenu 16 frames. Le trajet d'un spécial en statut propre était compté 55 d'office. Maintenant : hitbox sortie, c'est sa vitesse lue vers Kazuya sur les frames actives qui restent ; avant la hitbox, le trajet d'office reste sauf s'il est en l'air hors scène ou nettement plus bas (un retour). Test : 0 frame de bouclier à 70, bouclier gardé à 18 (là il a touché le bouclier deux fois, trace 273 f4658).
- **« Parfois il a le parry mais il prend étonnamment son temps pour punir. »** f3960 : jab parré, Kazuya libre f3981 avec 22 frames d'avance, crouch jab choisi, jamais sorti : la règle anti-roulade de la v54 / v56 (stick remis au neutre tant que le jeu montre un état de bouclier) effaçait le bas à tenir pendant les 18 frames de l'état « bouclier touché ». f2779 : même chose pour le 6-2-3 du Gates of Hell, sorti en grab simple 2 frames plus tard, à la dernière frame du lag de Terry. Et le 6-2-3 d'un EWGF de punition était effacé pareil (vu dans le test : neutre, neutre, bas-avant + A). Après un parry, le bouclier est déjà relâché et le jeu a rendu la main : le stick passe tel quel. Test : l'EWGF part à la première frame libre, bouton 2 frames après.
- Non traité : pourquoi, sur ce jab parré, ni l'EWGF ni le grab n'ont été retenus en jeu (le test les retient) ; à revoir dans la prochaine trace.
- Tests hôte : 293 réussis, les 20 échecs connus, aucun nouveau.

## v406 : la trace s'écrit aussi quand le joueur pilote Kazuya

Demande : « je viens de faire une game avec Kazuya : inspire-toi de comment je me place, de la fluidité des mouvements ; il doit faire pareil, avec en plus les EWGF, les CDC frame perfect et les combos ».

- Session 275 (v405, contre Roy) : le premier morceau de trace ne contient aucune frame. La trace image par image n'était écrite que quand le bot pilotait ; d'une partie jouée par le joueur il ne restait rien à analyser.
- Maintenant, quand le joueur a les commandes pendant un match, une ligne par frame est écrite aussi (`trace_human`), au même format, marquée HUMAIN, avec son stick tel que le jeu le lit (pas ses boutons : les coups se lisent dans les statuts de Kazuya).
- Rien n'est changé au jeu du bot dans cette version : l'analyse du placement (distance tenue, temps en dash / marche / CDC / saut / bouclier, rythme des changements de direction) se fera sur la prochaine partie enregistrée, comparée aux traces du bot.
- Tests hôte : 293 réussis, les 20 échecs connus, aucun nouveau.

## v407 : le saut > double saut > nair du joueur, en dérivant, dans le placement du bot

Demandes : « inspire-toi de comment je me place, de la fluidité des mouvements », « utilise mes mixups de mouvement aussi (hors les CDC, il garde les siens frame perfect) », « je reste quand même à une certaine distance en fonction des options ».

Trace 277 (v406, hors ligne, Terry CPU) : 8 730 frames où le joueur pilote Kazuya (146 s), comparées au bot des traces 273 et 271.

| En neutre | Joueur | Bot (273) | Bot (271) |
|---|---|---|---|
| Debout en attente | 0.6 % | 10.7 % | 9.9 % |
| Bouclier | 2.0 % | 9.6 % | 17.7 % |
| En l'air | 35.6 % | 11.3 % | 0.9 % |
| Aerials par minute | 20 | 5 | 7 |
| Sauts par minute | 14 | 5 | 7 |
| Crouch dash par minute | 6 | 25 | 15 |
| Distance médiane | 15 | 16 | 13 |
| Plus près du centre que lui | 50 % | 31 % | 39 % |

- Son mixup de mouvement mesuré : 27 sauts partis en neutre (11 par minute), 16 sur 23 avec double saut, un aerial vers la frame 15 du saut, depuis un dash ou un backdash, de toutes les distances (médiane 26, quartiles 11 / 57), 10 fois en avançant, 10 fois en reculant, 3 sur place ; atterrissage à 20 de lui (médiane) ; touché pendant 4 de ces sauts.
- Le bot avait déjà ce saut (« double saut nair pour temporiser », v243), mais seulement sur place, entre 30 et 60, rarement. Maintenant (space_dance, choix 8) : il part de toute distance où le bot se place, en dérivant comme le joueur (de près ou à sa portée : en reculant ; au-delà de 30 : en avançant ; entre les deux : au hasard), jamais vers un bord à moins de 35, au rythme mesuré (un toutes les 3 à 6 s, le premier après 5 s). Le stick revient au neutre 2 frames avant le A (nair, pas fair / bair). Les CDC ne changent pas.
- Dans le test statique, le saut ne part qu'à 20 (en reculant) : au-delà de 22 environ le bot est en phase d'approche, pas dans space_dance. À voir dans la prochaine trace : combien il en fait par minute, et dans quel sens.
- Son kill relevé (f7098 à f7203) : EWGF à 53 % à 23 du bord, saut vers l'avant, nair f7160 (touche f7167, Terry à 16 de haut au-dessus du bord, 31 frames de hitstun), dérive avant puis fastfall hors scène f7179, second nair lancé vers y -33 qui touche f7203 à (106, -54), à la frame où son hitstun finit ; Terry meurt en bas à 95 %. PAS encore donné au bot (il faut prévoir le retour à la scène).
- Pas encore traité : l'attente debout (10 % du neutre) et le bouclier (10 à 18 %) du bot, le centre de la scène.
- Tests hôte : 294 réussis, les 20 échecs connus, aucun nouveau (nouveau test `the_jump_mixup_drifts_and_keeps_the_stick_neutral_on_the_nair`).

## v408 : le saut ne copie plus le joueur, il part sur une lecture ; analyse de ses échanges

Demandes : « en fait il ne doit pas faire comme moi, mais comprendre pourquoi je le fais et s'adapter en fonction des intentions adverses », puis « tu dois analyser le jeu en profondeur, les intentions, le neutral, comprendre tout ça toi-même avant de pouvoir le donner au bot ».

### Ce que la trace 277 dit vraiment (146 s où le joueur pilote Kazuya contre Terry CPU)

Ses 27 sauts > double saut > aerial en neutre, reliés à ce que faisait Terry dans les 20 frames d'avant et les 35 d'après :

- en avançant (10 sauts, jamais touché) : 5 de loin (56 à 67 de distance) pendant le Power Wave de Terry ou juste avant : il passe par-dessus le projectile et retombe à 20-35 ; les autres à mi-distance, sans raison constante ;
- en reculant (14 sauts) : de près, quand Terry est en l'air sans avoir encore attaqué : 4 sauts, 0 touché, 2 nairs qui touchent ; quand le coup de Terry était DÉJÀ parti : 4 sauts, 2 punis ; devant un Terry libre au sol tout près : puni ;
- le reste (reculs de loin, sauts sur place) n'a pas de raison lisible sur cet échantillon.

Ses échanges (première touche après 1,25 s sans touche) : il ouvre 18 fois, Terry 14 fois.

- Ses ouvertures partent du SOL, à 12 de distance en médiane : EWGF (3), up tilt (3), crouch jab (3), grab (2), aerial (2 seulement). Les sauts sont donc surtout du déplacement, pas son outil pour toucher.
- Sur un Terry en l'air tout près, ses réponses sont au sol (up tilt, dftilt, crouch jab), pas un saut.
- Les 14 ouvertures de Terry tombent presque toutes pendant un coup du joueur parti dans le vide (EWGF, crouch jab, up tilt, dtilt, aerial) : il se fait punir sur ses engagements ratés, pas en restant passif.
- Même découpage sur le bot (trace 273, contre le joueur au Terry) : 8 ouvertures, toutes des punitions (grab ou EWGF sur un coup de Terry, sur un roll) ; sur un Terry immobile, le bot répond bouclier ou rien, le joueur répond EWGF, backdash ou saut.

### Ce qui est donné au bot, et ce qui ne l'est pas

- Retiré : le saut de la v407 (de toute distance, en dérivant, au rythme du joueur) : c'était une copie sans raison. Le saut « temporise » de la v243 (30 à 60, sur place, rare) revient tel qu'il était.
- Ajouté (`jump_read`), la seule lecture nette de la trace : un projectile au ras du sol qui arrive (8 à 40 frames), ou Terry qui lance son Power Wave de 30 à 75 de distance : saut vers l'avant par-dessus, double saut, nair en retombant ; 6 fois sur 10, jamais vers un bord à moins de 35, jamais deux en 2,5 s.
- Pas ajouté : le saut en reculant quand il arrive par les airs. Le bot a déjà sa réponse (`air_reaction` : anti-air à l'EWGF, punition de l'atterrissage), et dans la trace le joueur lui-même répond surtout au sol.
- Pas ajouté : « sur un adversaire immobile à portée, ouvrir à l'EWGF » (2 cas sur 4 chez le joueur). Trop peu de cas, et c'est un changement de fond du neutral : à valider d'abord sur des parties de haut niveau.

### Hypothèses à vérifier avant de toucher au neutral du bot

1. Le bot est seulement réactif (toutes ses ouvertures sont des punitions) ; un bon Kazuya ouvre-t-il aussi de lui-même, avec quoi, d'où, sur quelle intention adverse ?
2. Que fait-il de loin quand rien ne se passe (le bot attend debout 10 % du neutre et tient le bouclier 10 à 18 %) ?
3. Qui tient le centre, et comment ?

- Tests hôte : 296 réussis, les 20 échecs connus, aucun nouveau (module v408 : pas de saut devant un Terry libre au sol, saut vers l'avant sur le Power Wave lancé de loin mais pas à chaque fois, pas de saut sur un Power Wave lancé à bout portant).

## v409 : la règle « sauter par-dessus le Power Wave » est retirée ; début de l'étude de parties de haut niveau

Demande : « analyse 15 VODs pour toi-même et comprends chacune de ses intentions » (10 Kazuya contre Terry, 5 contre d'autres persos), « tu dois analyser le jeu en profondeur avant de pouvoir le donner au bot ».

### Outil

- 15 VODs téléchargées (accord donné), lues automatiquement : les pourcentages des deux joueurs sont reconnus 10 fois par seconde (repérage des chiffres cernés de noir, modèles des dix chiffres fabriqués à partir de la vidéo elle-même), ce qui donne la frise de chaque partie : touches, stocks, « ouvertures » (première touche après 1,25 s sans touche) et dégâts de chaque conversion.
- Pour chaque ouverture, une planche de 12 vues (de 2,4 s avant à 0,5 s après) que je regarde et que j'annote : situation, ce que faisait chacun, type d'ouverture. Les notes détaillées et les noms des joueurs restent dans un fichier local non publié.

### Premier set étudié en entier (Kazuya contre Terry, 3 parties, 3-0 pour Kazuya ; 48 ouvertures regardées sur 70)

Frise : Kazuya ouvre 36 fois pour environ 30 % par ouverture en médiane (jusqu'à 94 %, et un 0 à la mort à 78 %) ; Terry ouvre 34 fois pour 15 à 20 %.

Comment ce Kazuya ouvre (26 ouvertures regardées) :

| Source | Nombre | Dégâts cumulés |
|---|---|---|
| Bouclier puis punition (grab hors bouclier, coup après blocage) | 5 | 235 % |
| Anti-air / attendre sous Terry qui saute ou retombe | 8 | 277 %, 5 kills |
| Rebord (attendre et punir le saut du rebord) | 3 | 169 %, 2 kills |
| Punition de whiff (pas de côté, atterrissage retardé) | 2 | 75 %, 1 kill |
| Riposte à bout portant sur un spécial pas safe | 1 | 94 % |
| Riposte hors scène contre l'edgeguard | 2 | 31 % |
| Proactif, mais invincible (respawn) ou en Rage (Rage Drive) | 2 | 87 % |
| Jab au contact | 2 | 6 % |

Il ne va jamais frapper le premier un Terry libre au sol sans être invincible : l'hypothèse « un bon Kazuya ouvre de lui-même » (notée en v408 d'après les parties du joueur contre un CPU) ne tient pas sur ce set. Le jeu « en second » du bot va dans le sens de ce qu'on voit.

Comment il se fait toucher (22 ouvertures de Terry regardées) : 6 fois en redescendant après avoir fui par les airs ou sur une plateforme ; 2 fois en plein crouch dash sans bouclier sur une ruée ; 3 fois en insistant au contact après sa propre touche (dont 1 mort) ; 2 fois en sortant edgeguarder (dont 1 mort) ; 3 fois au rebord.

Face au Power Wave (6 fois) : 5 sauts par-dessus (plateforme, sur place, devant Terry), le neutral perdu les 5 fois ; 1 blocage au sol, suivi d'un grab hors bouclier et de 64 %.

### Ce qui change dans le bot

- Retiré : `jump_read` (v408), le saut vers l'avant par-dessus le Power Wave. Il venait des parties du joueur contre un CPU et va à l'encontre du set étudié. Le bot retrouve sa défense d'avant contre les projectiles (bouclier d'abord).
- Rien d'autre : les six hypothèses tirées de ce set (bouclier plutôt que danse à portée, pas d'edgeguard hors scène contre le Rising Tackle, pas de fuite sur plateforme, offensive pendant sa propre invincibilité, Rage Drive au contact, prudence à son % de mort) restent à confirmer sur les 14 autres VODs avant de devenir des règles.
- Tests hôte : 296 réussis, les 20 échecs connus, aucun nouveau.

## v410 : en ligne : le délai ne retombe plus à « hors ligne » quand il est touché, le dash arrière de Terry n'est plus pris pour un spécial, l'esquive part sur son atterrissage ; ce qu'il apprend en ligne ne touche plus à sa mémoire hors ligne

Demande : « je le fais jouer contre quelqu'un en arène ; quand je relance la deuxième partie il bouge mais il ne tape jamais, trouve pourquoi ; il ne s'adapte pas bien au timing du online, il flop tous les infinis », puis « il ne faut pas que ses timings loupés en ligne changent ses timings hors ligne : hors ligne il y arrive, ça ne doit pas changer ».

Session 280 (v409), journal et trace image par image, 3 parties en ligne contre un Terry, 5 puis 6 frames de délai : 3 kills / 1 mort ; 0 kill / 3 morts (53 s, le bot aux commandes 26 s) ; 3 kills / 2 morts. Sur les trois parties : 19 touches, 3 combos de 2 coups, aucun de 3.

### Ce que la trace montre

1. **Le délai des inputs retombait à 1 frame à chaque coup reçu** : 36 fois « délai des inputs : passé de 5 à 1 frames (hors ligne) ». Trace f386-f432 : pendant la paralysie le stick alterne bas-gauche / haut-gauche à chaque frame (SDI). Un geste qui se répète toutes les 2 frames colle au vrai délai (5) mais aussi à 3 et à 1 ; la mesure (v398) prenait le plus petit délai commun aux 5 dernières mesures. Pendant une dizaine de frames après chaque coup reçu, le bot jouait ses timings hors ligne et quittait le mode en ligne, puis remontait à 3, puis 5. Vérifié en rejouant la mesure sur les sticks envoyés de la trace : l'ancienne méthode donne 36 chutes à 1-2 frames, aux mêmes frames que le journal.
2. **Le dash arrière de Terry pris pour un spécial** : 19 fois « il prépare un spécial (fin dans 20 f) : pas d'approche dedans, j'attends sur place puis bouclier » ; les 19 fois Terry est en dash arrière (statut backdash, frame 0, 19 frames de lag). C'est un statut propre au perso, rangé après les spéciaux communs, sans hitbox : la règle de la v369 (préparation d'un spécial) le comptait. À chaque dash arrière à portée, Kazuya s'arrêtait 20 frames, levait son bouclier, tirait une défense contre un coup qui n'existe pas et annulait son approche ou sa punition (f8064 : EWGF lancé puis coupé, touché à 89 %). Cet adversaire fait 41 dash arrière en 5 minutes ; il n'y en a que 3 dans la trace 277 contre le joueur : jamais vu avant.
3. **Partie 2, avant toute coupure (22 secondes) : 6 coups lancés, 0 touche, 2 grabs subis (60 %).** Les deux fois Kazuya tient son bouclier pendant que Terry retombe devant lui (après un aerial bloqué, puis après un saut à vide) ; Terry se pose (4 frames de lag) et attrape : contact 9 et 10 frames après l'atterrissage. L'esquive « à la réaction sur son grab » est partie quand le grab s'est vu (f7641) et serait sortie à f7646, la frame où Kazuya est attrapé. La première fois, le bouclier avait en plus été lâché une frame (f7372) parce que son aerial, hitbox passée, comptait comme « fin de coup sans danger » alors qu'il touchait le sol à la frame suivante.
4. La suite de la partie 2 : le bot est coupé 3 fois par ZR + X sur la manette (f8151, f8249, f9058) et repris une fois ; coupé, il n'envoie rien (2 des 3 morts).
5. **Chaque lien raté en ligne entrait dans les mêmes comptes que le labo** (délai de l'EWGF et du side B après le nair, liens réels sur Terry, infini, choix défensifs), écrits sur la carte SD à la fin de chaque partie. La première partie a aussi ajouté 607 observations d'un inconnu à la fiche d'habitudes du joueur gardé (1204 -> 1811).

### Corrigé

- **Mesure du délai** (`LatLearn::settle`) : une mesure dit quels délais sont possibles, le vrai en fait toujours partie. Le délai retenu reste tant qu'il fait partie des possibles de chaque mesure (un geste répété ne le contredit pas) ; il change quand 2 mesures de suite le contredisent en étant d'accord entre elles (une seule : oubliée). Rejouée sur la trace 280 : 0 changement au lieu de 140, et un vrai passage (1 -> 5, 5 -> 6, 5 -> 1) est suivi en 2 à 3 mesures (avant : 5).
- **Dash arrière** (`own_special`) : les statuts de déplacement propres à Terry, Ryu / Ken et Kazuya (marche arrière, dash arrière, demi-tours automatiques, chute du bord en arrière) ne sont plus des spéciaux, quand l'adversaire est un de ces persos.
- **Bouclier en ligne** (`net_landing`, en ligne seulement) : mesuré dans la trace, l'esquive sort « délai » frames après l'input (f2072 -> f2077 à 5 frames, f15613 -> f15619 à 6) et est intangible 2 frames plus tard. Réagir au grab est impossible avec 5 frames de délai ; réagir à l'atterrissage ne l'est pas. Quand Terry vient de se poser à portée de son grab devant le bouclier, l'esquive est envoyée à la seule frame où elle sort après son jab le plus rapide (encore bloqué par le bouclier) et est intangible avant son grab le plus rapide : quand il lui reste (délai - 3) frames de lag. Si elle se fait punir à répétition, elle est remise en question comme les autres options. Et un aerial qui touche le sol avant la fin de son animation ne compte plus comme une fin de coup : le bouclier n'est plus lâché là.
- **Deux mémoires** (`net_memory`) : dès que le délai mesuré dit « en ligne », la mémoire hors ligne est mise de côté telle quelle, et c'est elle qui est écrite sur la carte SD pendant toute la partie. Le bot apprend en ligne dans une copie ; ses comptes en ligne (délai de l'EWGF et du side B après le nair, liens réels, infini, EWGF depuis le dash, choix défensifs, micro-situations) sont gardés à part (`kazuya_en_ligne.toml`) et repris à la partie en ligne suivante. De retour hors ligne (délai de 1-2 frames pendant 1,5 s), la mémoire hors ligne revient à l'identique. En ligne aussi : les habitudes de l'adversaire vont dans une fiche à part (celle du joueur gardé n'est ni lue ni écrite), les timings de parry ne sont pas écrits, la partie n'entre pas dans l'historique des objectifs.

### Pas fait, et pourquoi

- Le grab hors bouclier sur son atterrissage quand son aerial a fini de frapper (ce serait une vraie punition) : le planificateur compte ce grab à 11 frames et je n'ai aucune mesure en jeu depuis un bouclier tenu. À mesurer d'abord. Constat au passage : « il attend devant moi : grab hors bouclier » n'apparaît dans aucun journal gardé, l'attente tolérée (2 frames) étant plus courte que celle que le planificateur lui impose (4).
- Les combos qui ratent en ligne ne sont pas tous un problème de délai : « EWGF > crouch jab » a raté 3 fois sur 3 parce que l'adversaire saute ou airdodge avant (6 touches sur 12 essais au total). Ses comptes en ligne étant maintenant à part, la route sera abandonnée en ligne si elle continue de rater, sans rien changer hors ligne.
- Les 607 observations déjà écrites dans la fiche du joueur gardé ne peuvent pas être retirées (la fiche ne garde que des totaux) ; elles pèsent un tiers et s'effacent au fil de ses prochaines parties.
- La punition qui suit l'esquive (son grab dans le vide) est laissée aux règles existantes ; à regarder dans la prochaine trace en ligne.

### Tests

Module `v410` (6 tests) : la SDI ne fait plus croire à un délai hors ligne (échoue sur l'ancien code : délai retenu 1 au lieu de 5) ; un vrai changement de délai est suivi en 2 à 3 mesures ; le dash arrière de Terry n'est pas un spécial, ses vrais spéciaux le restent ; 14 liens ratés en ligne laissent le fichier hors ligne identique, la mémoire hors ligne revient à l'identique, et les comptes en ligne sont repris à la partie en ligne suivante ; l'esquive part 2 frames après son atterrissage à 5 frames de délai (1 frame à 6, 0 à 7), rien ne change hors ligne (échoue sur l'ancien code) ; le bouclier reste levé sur un aerial qui va toucher le sol (ce dernier passait déjà dans la simulation : il ne prouve pas la correction, qui vient de la trace). Tests hôte : 302 réussis, les 20 échecs connus, aucun nouveau.

## v411 : l'esquive part dès la première frame de son grab en dash

Suite de l'étude de la session 280 (en ligne, v409). Les 37 ouvertures subies, classées par dernière décision du bot : « bouclier : son coup arrive » 14 fois (210 %), « bouclier gardé » 9 fois (178 %), petit pas en crouch dash 5 fois (97 %). 14 ouvertures commencent par un grab, dont 8 sur le bouclier tenu de Kazuya ; avant son grab, Terry vient de se poser 4 fois (cas corrigé en v410), lance un grab en dash 5 fois, s'approche au sol et attrape sur place 3 fois.

- **Grab en dash** (f15929) : il part à 22 de Kazuya, Terry glisse de 1.8 par frame et attrape 8 frames plus tard. L'esquive à la réaction attendait qu'il soit à moins de 18 : envoyée à sa frame 3, elle sortait la frame où Kazuya était attrapé. `dodge_grab` compte maintenant la distance au moment où il attrape (ce qu'il parcourt d'ici sa frame 9) : l'esquive part à sa frame 0 ; à 5 frames de délai elle est intangible une frame avant son contact. Hors ligne elle part aussi 3 frames plus tôt (elle était déjà à temps).
- Pas fait : le grab sur place d'un Terry qui s'approche au sol d'un bouclier tenu (3 fois) ne se voit que 5 frames avant le contact : aucune réaction possible en ligne. C'est un choix à faire d'avance (tenir, esquiver, reculer, attraper le premier), à mélanger selon ce qu'il fait : à construire avec le tirage par situation déjà en place, après une nouvelle trace en ligne.
- Mesures de la session 280 avec les définitions de l'étude des parties de haut niveau : Kazuya ouvre 4,4 fois par minute, l'adversaire 8,6 ; 18 % par ouverture en médiane (23 en moyenne), 10 % des ouvertures à 40 % ou plus, 24 % de ses ouvertures juste après avoir été touché. À suivre sur la prochaine session en ligne.

Test `v411` : grab en dash lancé à 22, l'esquive part à sa frame 0 (avant : 3), à 1, 5 et 6 frames de délai ; lancé de trop loin, pas d'esquive. Tests hôte : 303 réussis, les 20 échecs connus, aucun nouveau.

## v412 : en ligne : rester libre dans le rayon de ses coups, choix bouclier / esquive au contact qui suit ce que fait l'adversaire, bouclier incliné, neuf causes corrigées

Demande : « corrige le problème du en ligne, ça doit être corrigé à 100 % », puis « il faut que tu comprennes que [le joueur étudié] fait évoluer son jeu en fonction de ce que fait l'adversaire, donc le bot doit le faire aussi ».

Pas de nouvelle partie en ligne depuis la v411 (elle n'a pas encore tourné) : tout vient de la trace de la session 280 (v409, 3 parties, 5 puis 6 frames de délai), relue en entier.

### Les 32 ouvertures subies avec le bot aux commandes (521 %), une par une

| Cause | Ouvertures | Dégâts | Frames de la trace |
|---|---|---|---|
| Grab (bouclier tenu 7 fois, accroupi ou en crouch dash dans sa zone 3 fois, pendant un EWGF, à la fin d'un tech roll) | 12 | 243 % | f1431, f3307, f4703, f7383, f8929, f13637, f14465, f15132, f15660, f15937, f17900, f18440 |
| Coup pris pendant un crouch dash, un « petit pas » ou un dash en cours à 16-39 de lui (le bouclier décidé à temps ne sort pas d'un crouch dash) | 8 | 165 % | f363, f847, f2677, f4107, f8092, f16874, f17624, et f4703 / f18440 ci-dessus |
| Coup passé AU-DESSUS du bouclier (montée du Power Dunk après des jabs bloqués 3 fois, dair sur un bouclier tenu longtemps) | 4 | 74 % | f1127, f5107, f10912, f2143 |
| Relevé du rebord puni à la fin de l'intangibilité | 2 | 20 % | f11655, f14790 |
| Punition lancée dans la préparation de son Power Wave | 2 | 20 % | f7266, f19095 |
| Sortie hors scène (edgeguard) | 1 | 23 % | f11269 |
| Autres (dash attack dans le vide puni, etc.) | 3 | | |

Et l'attaque : 70 coups lancés, 19 touchent, 23 dans le vide, 10 interrompus (touché avant), 3 annulés. Sur 26 atterrissages de Terry à moins de 24 de Kazuya, 1 seul puni (Kazuya est en bouclier 17 fois). 6 « uair : aerial au contact » lancés à moins de 2 du sol : Kazuya est posé avant que l'input n'arrive, il sort un up tilt et se fait retoucher. « EWGF > crouch jab » : 3 sur 3 dans le vide (l'adversaire saute ou airdodge avant), et le compte restait à « 6 touches / 12 essais ».

### Le principe

Avec 5 à 6 frames de délai, Kazuya ne peut répondre qu'à ce qui se voit au moins (délai + 1) frames avant de toucher : dash attack (9 frames), grab en dash (8), spéciaux, atterrissages. Son jab (3), son coup bas (5) et son grab sur place (6) ne se voient pas à temps. Donc : être LIBRE quand il vient (pas au milieu d'un déplacement qui ne s'annule pas en bouclier), et au contact choisir d'avance entre ce qui bat ses coups (bouclier) et ce qui bat son grab (esquive), en suivant ce que cet adversaire fait vraiment.

### Corrigé (tout est limité au jeu en ligne ; hors ligne rien ne change)

1. **Rester libre** (`net_walk`) : dans le rayon de ses coups et de ses ruées (ou quand il retombe vers Kazuya), plus de crouch dash, de dash, de feinte ni de « question » : debout, accroupi ou en marche. En marchant vers lui, jamais plus près que 23 + ce qu'il parcourt pendant le délai. Plus de bouclier levé d'avance sur sa ruée au sol (c'est lui qui se faisait attraper) : son dash attack est bloqué à la réaction (test : bouclier envoyé à sa frame 1, il touche à la 9), son grab en dash esquivé (v411). Après 2 secondes sans attaquer, il vient en marchant jusqu'à 20 et engage (test : EWGF en dash à la frame 153 contre un Terry qui attend).
2. **Au contact** (`net_contact`, `net_evidence`) : chaque fois que l'adversaire attrape Kazuya (ou que son grab part pendant une esquive), c'est un grab ; chaque fois que son coup tombe sur le bouclier ou touche Kazuya de près, c'est un coup ; chaque observation fait oublier 15 % des anciennes. Quand Terry devient libre à portée de jab / grab : s'il lui reste du lag (atterrissage, fin de coup), l'esquive est envoyée à la frame où elle sort après son jab le plus rapide et est intangible avant son grab le plus rapide ; elle est jouée d'office tant que rien n'a été vu, puis selon le compte. S'il est déjà libre (il s'arrête devant le bouclier, il sort de son propre bouclier) : esquive avec la probabilité de ses grabs (40 % au départ ; 80 % contre un adversaire qui attrape, 8 % contre un adversaire qui tape, mesuré dans le test), sinon bouclier. Même règle quand il arrive invincible après un respawn (f14456).
3. **Bouclier incliné vers le haut** (`net_tilt`) : bouclier tenu et coup qui vient d'en haut (Power Dunk, aerial lancé plus de 8 au-dessus) : stick à 45 % vers le haut, sous le seuil du saut. Garde-fou : si un saut sort juste après une inclinaison, elle est coupée pour le lancement et le journal le dit. JAMAIS testé en jeu : à vérifier dans le premier journal en ligne.
4. **Pas d'aerial à ras du sol** (`net_low_air`) : en l'air à côté de lui, si Kazuya touche le sol avant qu'un aerial ait le temps de sortir : pas d'aerial ; s'il se pose avant que l'input n'arrive, le bouclier est envoyé pour la pose.
5. **Défense réalisable** : au tirage défensif, l'esquive demande 5 frames avant son coup (3 hors ligne), la roulade 7, le recul 8.
6. **Power Wave** (`net_wave`) : devant lui au sol, plus de punition lancée dans la vague (elle sort vers sa frame 11 et avance de 2,9 par frame, mesuré) ; le bouclier est levé à temps, même pendant un déplacement (test : à 17 et à 40).
7. **Rebord** : le choix de la remontée compte la distance qu'il AURA à la fin du relevé s'il court vers le bord.
8. **Edgeguard** : en ligne Kazuya ne sort que sur un adversaire en chute spéciale.
9. **Mémoire en ligne** : une suite qui a 12 essais et 6 touches ou moins ne pouvait plus descendre (l'oubli arrondissait 5,5 à 6) ; en ligne l'oubli est arrondi dans le sens du nouveau résultat : 3 ratés de suite et elle est abandonnée, 3 touches et elle revient ; « EWGF > crouch jab » n'est plus forcée en ligne une fois abandonnée. « bouclier gardé : il attend devant moi : grab hors bouclier » sort enfin en ligne (attente tolérée 6 frames au lieu de 2). L'horizon de la punition d'atterrissage s'allonge du délai.

### Pas fait, et pourquoi

- Punir un atterrissage qui suit un aerial bloqué : avec 5 frames de délai rien n'est garanti sauf sur son dair (15 frames de lag), et le grab hors bouclier n'est pas mesuré depuis un bouclier tenu.
- L'EWGF d'engagement battu par son coup bas ou son grab en dash (2 fois) : 4 EWGF « j'engage » sur 8 ont touché dans la session, la valeur attendue reste positive ; laissé à l'apprentissage.
- Le tech roll lu et attrapé (1 fois), l'anti-air contre un saut croisé qui sort en tombstone (3 fois, dont 1 qui touche) : pas propres au jeu en ligne.
- Rien de tout ça n'a tourné sur la console : seulement les tests sur PC, construits à partir des frames de la trace.

### Tests

Module `v412` (11 tests, dont un diagnostic sans assertion) : libre dans son rayon et bouclier à temps sur le dash attack ; le compte grab / coup et le choix qui le suit ; Terry invincible qui se pose sur Kazuya ; bouclier incliné (et son garde-fou) ; pas d'aerial à ras du sol ; ni roulade ni recul trop tard ; grab hors bouclier quand il attend ; pas de punition dans le Power Wave ; une suite qui rate est abandonnée en ligne seulement ; un Terry qui attend finit engagé. L'ancien test « bouclier levé d'avance sur sa ruée » (v363) est remplacé. Tests hôte : 314 réussis, les 20 échecs connus, aucun nouveau.

## v413 : en ligne : bouclier d'avance ou punition de l'atterrissage selon ce que fait l'adversaire en retombant ; pas d'anti-air quand il saute par-dessus Kazuya

Suite de « il fait évoluer son jeu en fonction de ce que fait l'adversaire, donc le bot doit le faire aussi », et de l'étude des parties de haut niveau.

### Étude (mesures sur les sets déjà lus, puis image par image)

- Partie par partie, l'écart de dégâts par minute du joueur étudié : premier set contre Terry +144, +64, +167 (l'adversaire s'adapte en partie 2, lui en partie 3 : il encaisse 82, 139 puis 77 % par minute) ; contre Byleth +18, +51, +93 ; deuxième set contre Terry +219, -14, +58. Chez les autres Kazuya, pas de tendance.
- Ce qui change, vu image par image : face au Power Wave il saute 5 fois (touché 5 fois) puis le bloque au sol (+64) ; l'option de rebord de Terry vue deux fois est lue d'avance la troisième (0 à la mort) ; ce qui lui a coûté 2 stocks en partie 2 (sorties hors scène, fuites en l'air) disparaît en partie 3. Contre-exemple : dans le deuxième set il monte sur une plateforme devant Terry 5 fois, touché 5 fois, sans corriger.
- La règle qui en sort : tenir le compte, pour chaque situation qui revient, de ce que fait CET adversaire et de ce que sa propre réponse a rapporté ; remplacer la réponse qui se fait punir.

### Dans le bot (en ligne seulement)

- **Quand il arrive par les airs** : le bouclier levé d'avance seulement contre un adversaire qui retombe d'habitude AVEC un coup (35 % et plus de ses atterrissages mesurés, ou pas encore 4 observations). S'il retombe à vide, Kazuya reste libre et la punition d'atterrissage part à son heure (test : envoyée 11 frames avant sa pose). À l'inverse, cette punition lancée d'avance sous lui ne part plus contre un adversaire qui retombe en frappant (elle perdait contre l'aerial tardif, que le délai empêche de voir).
- **Anti-air** : session 280, 7 « anti-air : EWGF », 1 seul touche ; les 4 lancés quand il sautait vers Kazuya de 13 à 22 se croisent avec lui (l'EWGF avance Kazuya de 5 à 9) : Kazuya se retourne en cours de commande, tombstone ou crouch spin kick. Pas d'anti-air si, au contact, il serait à moins de 6 devant Kazuya ou derrière lui (les 4 ratés sont écartés, celui qui touche, lancé à 25, reste).

Rappel de ce qui suit déjà l'adversaire depuis la v412 : le choix bouclier / esquive au contact (compte de ses grabs et de ses coups), l'abandon en ligne d'une suite qui rate 3 fois.

Pas fait : la lecture d'avance d'une option de rebord vue deux fois ; un bilan entre deux parties qui retirerait ce qui a coûté des stocks.

Tests `v412` (2 de plus) : son habitude d'atterrissage décide entre bouclier et punition ; pas d'anti-air quand il saute par-dessus Kazuya. Tests hôte : 316 réussis, les 20 échecs connus, aucun nouveau. Rien de la v412 ni de la v413 n'a encore tourné sur la console.

## v414

Demandes : « il ne faut pas qu'il le fasse au bout de 2,5 secondes, ça le rend prévisible : identifie pourquoi il ne jouait pas vraiment et corrige » ; « il ne part pas, et seulement sur la seconde partie qu'on lance : trouve pourquoi » ; « améliore-le aussi hors ligne ».

### Pourquoi il ne jouait pas vraiment (session 280, v409, 3 parties en ligne à 5 puis 6 frames de délai)

Le bot lançait un coup toutes les 4 secondes environ dans les trois parties (25 plans en 98 s, 6 en 21 s, 39 en 165 s), et 13 de ses venues étaient déclenchées par le minuteur de la v366 (« 2 s sans attaquer : je viens à portée »). Mesuré, distance par distance, contre un Terry immobile et libre :

| Distance | Hors ligne | En ligne (v413) |
|---|---|---|
| 12 à 16 (18 en ligne) | bouclier d'avance | bouclier d'avance |
| 20 à 24, debout | EWGF en dash en 4 à 6 frames | EWGF en dash en 4 à 6 frames |
| 26 à 34 | danse en crouch dash, pas de coup | accroupi sur place, aucun coup |

- La distance que le bot se donnait à tenir (`ideal_x`) est la portée de Terry + 3, à laquelle la v104 ajoutait 1,2 par frame de délai : 30 en ligne. Son coup le plus long, l'EWGF en dash, touche jusqu'à 24. Il se tenait donc hors de portée de tout ce qu'il a.
- Depuis la v412 il s'y tenait accroupi (pour rester libre). L'EWGF en dash ne part que debout.
- Le minuteur n'était que le remède à ces deux points : c'est lui qui rendait la venue prévisible.

### Pourquoi surtout la deuxième partie

Temps passé par Kazuya, parties 1, 2, 3 : roulade arrière 2,0 %, 9,5 %, 1,2 % ; dash et crouch dash 5,6 %, 14,0 %, 6,9 % ; statut d'EWGF 5,8 %, 0 %, 5,7 %. En partie 2 aucune attaque n'est sortie en 21 s.

Cause : le tirage défensif (bouclier, esquive, roulade, recul, coup). Poids moyens du bouclier : 42 % en partie 1, 19 % en partie 2 ; roulade arrière + recul : 34 % puis 55 %. Le bot note « puni » un choix quand Kazuya est touché dans les 40 frames. Sur les 16 choix notés punis de la session, 13 sont « bouclier », et 10 de ces boucliers ne sont jamais sortis : décidés 2 à 5 frames avant son coup avec 5 frames de délai (f363, f17624, f19996...), pendant un crouch dash (f847, f19620) ou un relevé du rebord (f11655, f14790). Les 3 autres sont de vrais coups passés au-dessus du bouclier (f2143 : son dair ; f5107, f10912 : montée du Power Dunk ; réponse : le bouclier incliné de la v412). Le bot en concluait « le bouclier ne marche pas contre lui » et, à la partie suivante, fuyait : une roulade arrière ne punit rien.

### Ce qui change

1. **Plus de minuteur d'engagement**, hors ligne comme en ligne. Le compteur de frames sans attaquer ne décide plus rien : à 8 s il écrit seulement « ANOMALIE » dans le journal, avec les statuts et la dernière raison, pour retrouver la cause dans la trace.
2. **En ligne, la place tenue est celle où Kazuya menace** : la bande entre « juste au-delà du contact » (17 + un demi par frame de délai + 1,5 : 20,5 à 5 frames) et la portée de l'EWGF en dash moins 2 (23). Le supplément de distance par frame de délai est retiré en ligne. Une place voulue hors de sa portée (il attaque souvent d'ici, il bait, coin) : 3 de plus au maximum. Il y va en marchant, s'y tient debout, et sa place bouge de 1,5 de part et d'autre toutes les demi-secondes. Il ne recule pas devant un Terry qui vient ; il n'avance pas sur un Terry qui vient ou qui est en l'air.
3. **L'initiative est un tirage, pas une horloge** (en ligne). Les occasions d'engager reviennent toutes les 10 à 24 frames (au hasard, comme avant). À chacune, Kazuya la prend avec une chance qui suit ce que fait cet adversaire à cette distance : il y lance souvent quelque chose (part du temps où il lance un coup, une ruée ou un saut dans les 20 frames, mesurée) : 15 % (le laisser venir rapporte plus) ; il n'y fait rien : 80 %. Si ses engagements d'ici ont rapporté moins que ce qu'ils ont coûté (3 essais et plus) : moitié moins. Son bouclier tenu : toujours (grab). Test, Terry immobile à 34, 24 parties : premier coup de la frame 18 à la frame 340, médiane 33 ; Terry tenu à 22 : médiane 5 frames s'il est passif, 36 s'il lance souvent quelque chose.
4. **Le choix « bouclier » n'est jugé que s'il pouvait sortir** (Kazuya libre au sol, plus de frames avant son coup que le délai), et il est compté réussi dès qu'il a bloqué : ce qui se passe après le blocage n'est pas son échec. Les anciens comptes (faussés) repartent de zéro, une fois.
5. **La « question » (dash vers lui puis 22 frames de bouclier) n'est plus jouée en ligne** : f6884, suivie de 46 frames de bouclier gardé et d'une roulade arrière.

### Porté hors ligne (ce qui ne dépend pas du délai)

- Pas de punition lancée dans la préparation du Power Wave ; bouclier levé à temps (test : envoyé 3 frames avant la vague à 17, 4 frames avant à 40).
- Pas d'aerial dans les 4 dernières frames avant de se poser à côté de lui.
- Pas d'anti-air à l'EWGF s'il serait derrière Kazuya au contact (ils se croisent, l'EWGF sort dans le mauvais sens).
- Relevé du rebord : la distance comptée est celle qu'il aura à la fin du relevé s'il court vers le bord.
- Apprentissage des suites : une suite à 6 touches sur 12 ou moins ne pouvait plus descendre ; maintenant 3 ratés de suite la font descendre, 3 touches la remontent.

Restent en ligne seulement, parce qu'ils répondent au délai ou n'ont pas encore été vus en jeu : rester libre dans son rayon, choix bouclier / esquive au contact, bouclier incliné, bouclier d'avance ou punition d'atterrissage selon son habitude, pas de sortie hors scène, délais minimaux des roulades.

### Limites

- Rien de la v410 à la v414 n'a tourné sur la console. Tout repose sur la trace de la session 280 et sur les tests hôte (319 réussis, les 20 échecs connus).
- Les chances de l'initiative (15 % à 80 %) sont un choix de départ, pas une mesure : à régler sur la première trace en ligne (ligne « en ligne : initiative » du journal).
- L'EWGF en dash met 17 frames à toucher en ligne : contre un Terry qui lance un coup rapide au même moment il perd (2 cas dans la session 280). La seule réponse ici est le gain mesuré qui fait baisser l'initiative.

## v415

Demande : « comprends aussi par toi-même : souvent le mieux, c'est ce qui a le plus de reward ». La question était : après un blocage ou sur un bouclier tenu, grab (down throw et sa suite) ou Gates of Hell ? Au lieu de la poser, mesurée.

### Mesure

Tous les journaux du bot gardés sur le PC : 314 grabs réussis, suivis jusqu'à la fin de la conversion (dernière touche à moins de 75 frames de la précédente).

| % de l'adversaire au grab | Cas | Ce que rapporte le lancer et sa suite (médiane / moyenne) |
|---|---|---|
| moins de 40 % | 174 | +38 / +44 |
| 40 à 80 % | 105 | +10 / +17 |
| 80 % et plus | 35 | +13 / +19 |

Le Gates of Hell fait 24 % à lui seul, à tous les %. Dans l'étude des parties de haut niveau, il sert après un blocage ou sur un bouclier à tous les % (20 cas, 5 joueurs, +47 en médiane à bas %, avec une suite que le bot n'a pas).

Lecture : sous 40 %, le down throw du bot rapporte plus que le Gates of Hell sans suite (+38 à +44 contre +24 à +26) : la consigne « pas de Gates of Hell à 0 %, le down throw » est confirmée par les chiffres. De 40 à 80 %, le lancer ne rapporte plus que +10 en médiane (sa suite ne passe plus) : le Gates of Hell rapporte plus. Au-delà de 80 %, rien ne change (grab et Gates of Hell réservés au kill).

Dans les traces image par image (95 ouvertures du bot), par premier coup : EWGF 30 fois, +20 en médiane, +29 en moyenne, 4 kills ; grab 14 fois, +28 / +41 ; dftilt 5 fois, +34 / +49. Trop peu pour toucher aux autres valeurs à la main : c'est le bot qui les mesurera.

### Ce qui change

1. **Le bot mesure lui-même ce que rapporte chaque ouverture** : premier coup de la conversion, tranche de % adverse (0-39, 40-79, 80-119, 120 et plus), % infligés jusqu'à la dernière touche, +40 si le stock tombe dans les 5 s. Les 60 derniers essais comptent ; gardé d'un lancement à l'autre ; la mémoire en ligne a la sienne. Journal : « reward mesuré : ouverture par ... ».
2. **La valeur d'une ouverture (`reward_of`) suit cette mesure** : la valeur écrite à la main pèse 20 essais, la mesure jusqu'à 40. Valable pour tous les coups : un coup qui rapporte moins que prévu perd de la valeur dans le choix de l'engagement, un coup qui rapporte plus en gagne.
3. **Valeurs de départ du grab et du Gates of Hell tirées de la mesure** : grab 44 / 17 / 19 selon la tranche (avant : 30 / 14 / 25), Gates of Hell 26.
4. **Grab ou Gates of Hell : le reward décide.** Quand un grab est lancé debout (pas hors bouclier) et que le Gates of Hell rapporte nettement plus à ce % (3 de marge), le grab devient un Gates of Hell (même portée, même frame 7). Avec les valeurs de départ : lancer sous 40 %, Gates of Hell de 40 à 80 %. Si le bot mesure que ses Gates of Hell rapportent moins que prévu, il revient au lancer tout seul ; si son down throw à bas % cesse de rapporter, le Gates of Hell passe devant.

Tests `v415` (3) : la conversion est rangée sous son premier coup, kill compris ; le choix suit la mesure dans les deux sens ; sur un bouclier tenu : grab à 20 %, Gates of Hell à 55 %. Tests hôte : 322 réussis, les 20 échecs connus, aucun nouveau.

Outil : `live/outils/trace/reward.py` (local) : la même mesure sur les traces.

Limites : le bot n'a pas de suite après le Gates of Hell (+24 seulement, là où les joueurs de haut niveau en tirent +47 à bas %) ; la valeur de l'EWGF (60, « l'EWGF vaut la mort ») descendra vers sa mesure (+29 en moyenne dans les traces) à mesure que les essais s'accumulent : à surveiller dans le journal.

## v416

Demande : « et surtout, le plus important : qu'il soit aussi fort en ligne, qu'il ait les timings de tout ».

### D'abord : les trois corrections tirées de l'étude des parties de haut niveau ne tiennent pas pour le bot

Vérifié dans toutes les traces gardées (16 sessions) avant d'écrire quoi que ce soit :
- coup lancé sur un bouclier tenu : 13 fois en tout, 5 punies. Rare : la règle « bouclier tenu : prise » fait déjà le travail. Rien de changé.
- touché en plein crouch dash dans les 5 premières secondes d'une partie : 4 débuts sur 23 (dont 1 en ligne, déjà couvert depuis la v412). Trop peu pour une règle. Rien de changé.
- « sous un adversaire qui retombe : bouclier jusqu'à la pose » : retirée (c'est un pierre-feuille-ciseaux, et le bot voit l'option à la frame).
- après un blocage : hors ligne le bot inflige des dégâts 26 % du temps et se fait toucher 26 % ; en ligne (session 280) : 4 % et 20 %, et rien ne se passe 68 % du temps. C'est un problème de timing en ligne, traité ci-dessous.

### Mesure : où les frames se perdent en ligne (session 280, v409, 5 puis 6 frames de délai)

34 touches du bot en trois parties. Outils nouveaux : `live/outils/trace/liens.py` (ce qui suit chaque touche : le coup suivant sort-il avant la fin du hitstun adverse ?) et `retards.py` (chaque plan lancé : le coup sort-il à l'heure prévue ?).

1. **Le délai retenu était juste pendant tous ses combos** (5 puis 6 frames aux 28 touches vérifiées) : le défaut corrigé en v410 (délai qui retombait à 1 quand il était touché) n'explique donc PAS les combos ratés.
2. **Les plans du planificateur sortent à l'heure** : en ligne le début du coup est en retard de 5 ou 6 frames sur le « contact dans N f » affiché, hors ligne de 1 : c'est exactement le délai, que le planificateur compte déjà (il calcule depuis l'état où l'input agira).
3. **Deux chemins écrits à la main ne comptaient pas le délai** :
   - la suite de tes démos (« ta suite (démos) : EWGF 38 frames après dftilt ») : tsunami touché hors de la macro, f19784 : EWGF lancé à +24 comme hors ligne, lu à +35, sorti 5 frames trop tard, Terry sort de son hitstun une frame avant le contact. La macro du confirm, elle, part en avance du délai depuis la v364 (même trace, f5738 : EWGF sorti à +30, touché).
   - le nair du geste EWGF > nair : il part quand l'adversaire est dans la zone du pied ET qu'il lui reste du hitstun, avec des seuils (9 frames = 7 de montée + 2 de marge) qui ignoraient le délai. En ligne : appuyé à 12, 13 et 11 frames de hitstun pour un contact 12 à 13 frames plus tard : dernière frame (f5432), raté (f17352), touché une fois libre (f17461).
4. **Le compteur de hitstun du jeu n'est pas des frames** tant que l'éjection est accélérée : après un EWGF il descend de 4 par frame, puis de moins en moins. Mesuré sur 10 vols : compteur à 60, libre 43 frames plus tard. Erreur moyenne du compteur lu tel quel : 14 frames ; de « x 0,77 » : 2 ; du modèle du planificateur (`opp_now`) : moins de 1. Trois contrôles « est-ce true ? » lisaient le compteur tel quel :
   - l'up smash sur sa chute après l'EWGF (f5775, 109 % : compteur 57, libre 37 frames plus tard ; l'up smash touche le vide une frame après son double saut ; le contrôle ajoutait en plus le délai du mauvais côté) ;
   - le garde-fou « true » du lancement ;
   - le recalage du geste EWGF > nair (« x 0,77 » : libre 2 à 3 frames plus tard qu'en vrai).
5. **Ce qui n'est pas un problème de délai** : « EWGF > crouch jab » à 15-18 % (3 ratés sur 3) : le crouch jab sort bien à la frame voulue (+72, contact +77), mais Terry est encore 14 à 16 au-dessus du sol quand son hitstun finit (+78) : hors de portée, il saute. « Tsunami > EWGF » vers 100 % : hitstun 36 frames, contact au mieux à +37 : une frame de trop même à l'heure (6 touches sur 12 essais dans les comptes du bot).

### Corrigé (en ligne seulement ; hors ligne rien ne change)

1. La suite de tes démos part en avance du délai, comme la macro, et le A de l'EWGF est lu à la première frame libre après le tsunami. Test : A lu à +30 hors ligne, +32 à 6 frames de délai (+35 avant).
2. Le nair du geste garde ses 2 frames de marge délai compris (`nair_floor` : 9 hors ligne, 13 à 5 frames, 14 à 6).
3. Le recalage du geste (saut avancé quand le nair toucherait trop tard) compte ses vraies frames de hitstun et 2 frames de marge.
4. L'up smash sur sa chute : vraies frames de hitstun, dans le même temps que le contact, 2 frames de marge ; s'il n'est pas true, le saut > up B (règle existante). La frame de contact que suit Kazuya pour se placer dessous compte le délai (elle était annoncée 5 à 6 frames trop tôt).
5. Le garde-fou « true » du lancement : vraies frames de hitstun (`hs_plan`). Test : compteur 60 avec accélération 3,9 : 43 frames, comme mesuré.

Tests `v416` (3). Tests hôte : 325 réussis, les 20 échecs connus, aucun nouveau.

### Ce que le délai interdit, quoi qu'on fasse

Avec 5 à 6 frames entre l'envoi et l'effet : pas de bouclier ni d'esquive sur un coup de moins de 7 frames (jab, coup bas, grab sur place) ; pas de parry sur ces coups (0 tentative en trois parties : le bouclier doit être lâché avant que le coup ne se voie) ; toute punition coûte 5 à 6 frames de plus. Ce qui reste possible, c'est tout ce qui se décide à l'avance sur des frames connues : les liens de combo, les coups bufferisés, la réponse à ce qui se voit 7 frames avant de toucher.

### Pas fait

- Après un blocage en ligne (68 % sans suite) : pas encore regardé cas par cas.
- Rien de la v410 à la v416 n'a tourné sur la console.

## v417

Suite de la demande « qu'il soit aussi fort en ligne, qu'il ait les timings de tout » : ce qui se passe après un blocage, cas par cas.

### Les 38 blocages de la session en ligne (trace 280, v409), un par un

Nouvel outil : `live/outils/trace/punitions.py` (chaque punition lancée : le contact prévu tombe-t-il avant sa première frame libre ?).

Ce que les blocages ont donné, et pourquoi :
- **son coup bas ou son jab bloqué à bout de portée (10 à 19 de lui), 22 blocages** : il lui reste 9 à 10 frames de lag après le coup bas, rien de Kazuya n'arrive (bouclier lâché : 11 frames ; prise hors bouclier : 10 frames, hors de portée). Le bouclier gardé est le bon choix : s'il annule son coup en Power Dunk et que le bouclier le bloque, c'est lui qui se fait punir. Comparé à l'up smash hors bouclier tenté dans son annulation (une fois sur deux dans cette session) : le bouclier gardé rapporte plus. Rien de changé.
- **3 fois, la montée de son Power Dunk a touché Kazuya à travers son bouclier** (f1127, f5107, f10912) après une série coup bas, coup bas, jab, jab : bouclier entamé, tête découverte. Déjà traité par l'inclinaison du bouclier vers le haut de la v412 ; vérifié ici que le délai lui laisse le temps (l'inclinaison envoyée à la première frame du Power Dunk agit 8 frames avant le coup qui perçait).
- **jab annulé en Power Wave, punition lancée dedans** (f7249) : déjà traité en v412 (pas de punition dans la préparation de la vague).
- **attaque du rebord bloquée, utilt de punition arrivé sur son bouclier d'une frame** (f2346 à f2375) : c'est un défaut de timing, corrigé ci-dessous.
- le reste : attrapé derrière son bouclier tenu (traité en v410 à v413), aerials bloqués trop haut pour être punis.

### Le défaut : une punition qui passe par le bouclier lâché partait 2 frames trop tard, hors ligne comme en ligne

Mesuré sur toutes les traces gardées : après un bouclier lâché, la marche (stick tenu) sort 11 frames après le début du relâchement ; une action PLANIFIÉE (3 prises hors ligne, l'utilt de la trace 280) sort à 13. Le jeu libère Kazuya à la frame 11 du relâchement (son drapeau « peut agir » se lève à la frame 7 de l'animation, jouée à 7/11) ; le bot comptait jusqu'à la fin de l'ANIMATION (15 frames), ne s'en apercevait qu'au drapeau, et envoyait son input la frame d'après.

Dans la trace 280 : Kazuya libre f2365, utilt sorti f2367, contact f2375, la frame où Terry lève son bouclier. Deux frames plus tôt, il touchait.

Vérifié sur le relâchement de bouclier de Terry dans la même trace (son lag y est écrit) : 11, 10, 9 … 1, puis il agit : même animation, même vitesse lue.

### Corrigé (hors ligne et en ligne : c'est le même retard)

1. Pendant le relâchement du bouclier, le temps à attendre est compté jusqu'à sa frame 11 (frames écoulées = frame de l'animation / sa vitesse), et l'input du coup est envoyé pour être LU à cette frame.
2. Le contrôle d'état (« EWGF demande Kazuya debout ») laisse passer l'input envoyé à la dernière frame du relâchement : avant il annulait le plan.
3. Pendant le bouclier touché, le planificateur compte une frame de moins (l'input envoyé à sa dernière frame est lu à la première frame libre) ; la décision générale, elle, tient toujours le bouclier jusqu'à la dernière frame comprise.

### Regardé, pas changé

- « Punition acceptée quand elle tombe pile sur sa première frame libre » : 12 cas dans toutes les traces, 7 touchent quand même (l'adversaire ne lève pas toujours son bouclier), comme les punitions qui ont de la marge (les ratés viennent de la portée, pas du temps). Pas de règle ajoutée.
- L'up smash hors bouclier sous le % de kill : voir plus haut, le bouclier gardé rapporte plus contre ses annulations.
- Les tilts (utilt, coup bas) partent encore une frame après la première frame libre : la frame de pré-inclinaison du stick. À regarder à part.

### Tests

`v417` (3 tests) : le relâchement libère Kazuya à sa frame 11 (10 frames à attendre à sa frame 0, 0 à sa frame 10) ; bouclier lâché devant Terry dans son lag : la punition est décidée dès le relâchement et son premier input est lu à la frame 11, à 1, 5 et 6 frames de délai (avant : décidée à la frame 11, lue à 12 ou 13, EWGF sur son bouclier) ; depuis le bouclier touché (la séquence de la trace) : relâchement dès la fin du bouclier touché, premier input de l'utilt lu 11 frames après.

Banc : 328 réussis, les 20 échecs connus, aucun nouveau.

## v418

Retour : « non, ça doit quand même être true les combos, c'est juste que le bot n'adapte pas le timing : corrige et améliore pour qu'il y arrive tout le temps ».

J'avais écrit en v416 / v417 que deux suites étaient « interdites par le délai ». C'était faux : mes deux mesures étaient mal lues. Remesuré sur toutes les traces gardées, parties du bot et les tiennes, avec un nouvel outil (`live/outils/trace/lien2.py` : pour un lien A > B, à quelle frame B commence, touche, et quand l'adversaire sort de son hitstun).

### Tsunami > EWGF : true, 24 fois sur 24 quand l'EWGF part à la bonne frame

L'EWGF qui commence 30 frames après le contact du tsunami (la première frame libre de Kazuya) touche à +37 : 20 fois sur 20 pour le bot hors ligne, 3 fois sur 3 pour toi, 1 fois sur 1 en ligne (la macro). Le compteur de hitstun de l'adversaire tombe à 0 à +36, mais rien de ce qu'il peut faire en une frame n'évite le coup : j'avais conclu « une frame de trop » sur ce seul compteur. Le seul raté en ligne (f19784, v409) était l'EWGF parti à +35.

Vérifié dans la trace du tsunami > EWGF réussi en ligne (f5738, 5 frames de délai) : le A est envoyé à +25 et lu à +30. La garde « pas de A avant la fin du tsunami » (il sortirait son 2e coup) lisait une horloge qui se décale selon le hitlag compté : dans le test elle retardait le A de 2 frames. Elle lit maintenant la frame de l'animation du tsunami (figée pendant le hitlag, puis une par frame, libre au FAF), dans la suite de tes démos comme dans la macro en ligne. Test : A lu à +30 à 1, 3, 5 et 6 frames de délai (contact +37).

### EWGF > crouch jab : true, et ce n'était pas le délai

Ce qui se passe vraiment (trajectoires image par image) : après l'EWGF il monte à 36 de haut puis retombe ; le crouch jab qui touche le prend 2 frames avant la fin de son hitstun, quand il est redescendu vers 9 à 11. 5 réussites sur 5 : crouch jab parti à +65, contact +71, il lui restait 3 frames de hitstun la frame d'avant.

Pourquoi les 3 ratés de la session en ligne : le bouton suivait la MOYENNE de tes démos. Tes démos : 70, 73, 75, 75 frames… et une à 101 frames, enregistrée pendant une de tes parties : le crouch jab y avait touché son airdodge, 25 frames après la fin de son hitstun, et « il ne pouvait pas agir » suffisait à la noter « vraie ». La moyenne est passée de 74 à 81, le contact visé de +70 à +77 : crouch jab parti à +72, son hitstun fini à +74 ou +78, il saute. Le délai, lui, était bien compté. (Hors ligne le même défaut serait apparu : aucune partie hors ligne avec cette suite depuis cette démo.)

Corrigé :
1. Le contact du crouch jab est calé sur SON hitstun réel de CE coup (le bot le connaît à la frame près ; il varie de 68 à 78 frames selon la paralysie) : 2 frames avant qu'il soit libre, comme tes démos et comme toutes les réussites, délai des inputs compris. Plus de moyenne.
2. Sa hauteur à ce moment est prévue sur sa chute MESURÉE (sa vitesse verticale perd 0,05 par frame dans ce vol ; le chemin du planificateur le voyait 8 plus bas 26 frames à l'avance). S'il est encore au-dessus de la hitbox du crouch jab (cas mesuré : EWGF donné à 146 %, il monte à 43 et il est encore à 19 de haut 2 frames avant la fin de son hitstun), le crouch jab ne part pas dans le vide et le planificateur ne le relance pas par derrière : une autre suite est choisie.
3. L'abandon en ligne de cette suite après 3 ratés (v412) est retiré : c'était traiter le symptôme.
4. Une touche n'est plus notée « vraie » dans tes démos si l'adversaire a agi de lui-même depuis la touche d'avant (airdodge, esquive, roulade, saut, bouclier) ; la démo à 101 frames déjà enregistrée est corrigée au chargement.

Tests (`v418`), sur les vols réels des traces rejoués à 1, 5 et 6 frames de délai, avec la démo polluée chargée : vol de la réussite hors ligne (libre à +73) : A lu à +65, comme la trace ; vol raté en ligne (libre à +74) : A lu à +66, contact +72 (il est alors à 9 de haut avec 2 frames de hitstun) ; vol trop haut : aucun crouch jab.

### Les autres liens, hors ligne contre en ligne (session v409)

Départ du coup suivant après le contact, quand il touche : lancer > EWGF +20 (en ligne +20) ; nair > side B +16 (+16) ; side B > sature +54 (+54) ; sature > tsunami +28 (+28) ; crouch jab > EWGF +21 (+21, 3 sur 3) ; nair > EWGF +15 / +16 (+18). Ces liens passent par le planificateur ou la macro, qui comptent le délai : ils partaient déjà à la même frame. Le nair après l'EWGF partait 5 frames plus tard en ligne (+66 / +67 contre +60 / +62) : corrigé en v416.

### Pas vérifié

- Rien de la v410 à la v418 n'a tourné en jeu.
- L'infini (crouch jab > crouch jab, +28 hors ligne, 27 fois) n'a presque pas été essayé en ligne puisque son entrée ratait : il passe par le planificateur, à mesurer sur la première session en ligne.
- Quand il est trop haut pour le crouch jab, la suite de remplacement dépend du planificateur, dont la prévision de chute est trop basse sur ce vol : à corriger à part.

Banc : 330 réussis, les 20 échecs connus, aucun nouveau.

## v419

Suite de la v418 (« Oui, corrige ») : la prévision de la chute de l'adversaire par le planificateur.

### Mesure : il le voit retomber trop tôt

Nouvel outil : `live/outils/trace/prevision.py` (chaque plan lancé pendant le vol de l'adversaire : la position « prévu au contact » contre sa vraie position à cette frame, sur les vols restés balistiques).

- 56 plans hors ligne : à 28-40 frames d'horizon il est en médiane 5,5 PLUS HAUT que prévu (22 plans sur 27 à plus de 3 d'écart) ; à 21-27 frames : 0. L'écart horizontal est nul.
- L'up smash après l'EWGF (« sa chute suivie ») : prévu vers 17 de haut au contact, réel 22 à 25 : +5,6 à +8,2 sur les 8 plans mesurés.
- Journaux : 109 coups partis dans le vide alors qu'il était encore en hitstun : up smash +7,7 en médiane (13 cas), bair +2,8, up B +3,6.

### La cause : un décalage d'une frame dans le calage du modèle de vol

Quand l'éjection est forte, le jeu l'accélère au début (multiplicateur 3 à 4,4, qui décroît de 10 % par frame), et le compteur de hitstun descend du même multiplicateur.

Le modèle de vol (v48) a été calé sur les listes « accélération du jeu [...] » des journaux. Or ces listes commencent à la frame 1 du vol, pas à celle du décollage (la frame du décollage n'est pas encore reconnue quand la valeur est notée). Pour le modèle, le déplacement de la frame N va donc avec la valeur que le jeu donne à la frame N + 1.

- Avant le coup (trajectoire prévue d'un coup pas encore donné), le modèle utilise ses propres valeurs : il est cohérent, et juste (177 éjections d'EWGF des journaux rejouées : écart médian sous 1 unité jusqu'à 36 frames).
- En plein vol, il lisait la VRAIE valeur du jeu de la frame en cours, 10 % plus grande : éjection sous-estimée, chute accumulée trop vite. La montée prévue en 8 frames était 30 % trop courte (+11,6 pour +16,3 réels), d'où la « correction de montée x1,33 » réapprise à chaque session après l'EWGF (elle restait entre 1,32 et 1,40 : le signe que le modèle seul était faux). Elle rattrapait la montée sur 8 frames, puis laissait la chute partir trop tôt.
- Même décalage dans le compte des frames de hitstun pendant l'accélération : le bot le croyait libre 2 à 3 frames trop tôt en début de vol. Relevé image par image (compteur 56, 52, 49, 46, 43, 41, 39, 37, 35) : le compteur de la frame k + 1 vaut celui de la frame k moins la valeur du jeu de la frame k + 1.

Vérifié en rejouant trois vols réels d'EWGF (traces, à 18 %, 117 % et 132 %) dans le planificateur : avec les valeurs du jeu placées à la bonne frame, le banc reproduit les chiffres du jeu réel (montée prévue +11,6 sans la correction, +15,9 avec : les journaux disent « prévu +15,5, réel +16,5 »).

### Corrigé

1. En plein vol, la vitesse lue va avec la valeur du jeu de la frame suivante, la première frame prévue avec celle d'après ; la chute accumulée suit la même règle.
2. Le compte des frames de hitstun pendant l'accélération suit la règle relevée (valeur de la frame suivante).
3. La correction de départ « montée x1,33 après l'EWGF » est retirée : le modèle seul est juste.
4. L'up smash après l'EWGF visait « 6 sous le haut de sa zone » pour compenser cette erreur ; le contact réel tombait ainsi entre 22 et 25 de haut, là où il touche (22 up smash touchés dans les traces : 20 à 27 de haut, dont 3 des tiens). La prévision étant juste, il vise maintenant 23 au plus : même contact réel qu'avant, sans attendre qu'il redescende à 18 (il lui restait 2 à 9 frames de hitstun).

### Tests

`v419` (3 tests), sur les trois vols réels, prévision faite à chaque frame du début du vol :
- montée en 8 frames : +16,6 prévu pour +16,3 réel, sans correction apprise (avant : +11,6) ;
- hauteur 10 / 20 / 30 frames plus tard : pire écart 1,4 / 2,5 / 3,6 (avant, depuis les frames 1 à 3 du vol : jusqu'à 7,1 / 12,4 / 17,3) ;
- fin de son hitstun : à 1 frame près depuis les frames 0 à 11 du vol.

Les anciens tests du vol (v48) donnaient la liste des journaux au jeu simulé dès la frame 0 : valeurs replacées à la bonne frame ; le vol relevé en match (frame par frame) est suivi à 0,7 près à tous les délais.

Banc : 333 réussis, les 20 échecs connus, aucun nouveau.

### Pas vérifié

Rien de la v410 à la v419 n'a tourné en jeu. Ce changement vaut hors ligne comme en ligne : les suites choisies sur sa trajectoire (up smash, nair, up B après l'EWGF) partent maintenant sur sa vraie hauteur ; à regarder dans le premier journal : « COUP DANS LE VIDE » avec l'écart « lui +x / +y », et « vol de l'adversaire après EWGF … montée x » qui doit rester près de 1,00.

## v420

Question : « et pour les EWGF > crouch jab et les combos normaux, tu as corrigé ? Sachant que tous les adversaires n'auront pas le même délai. »

### Comment le bot connaît le délai

Il le mesure en continu : il compare le stick qu'il envoie à celui que le jeu reçoit. Le délai retenu change dès que 2 mesures de suite le contredisent (session en ligne : mesuré et mode en ligne engagé 20 frames après le GO ; le passage de 5 à 6 frames en cours de set suivi de la même façon). Un nouvel adversaire avec un autre délai est donc pris en compte dès les deux premiers mouvements de stick de la partie ; d'ici là le délai de la partie précédente sert.

### Vérifié à tous les délais de 1 à 8 frames

Les tests des suites corrigées (v416 à v419) ne tournaient qu'à 1, 5 et 6 frames. Étendus de 1 à 8 :
- EWGF > crouch jab : le A est lu à +65 (vol de la réussite) et +66 (vol raté en ligne) à tous les délais ; pas de crouch jab quand il est trop haut, à tous les délais.
- Punition par le bouclier lâché : premier input lu à la frame 11 du relâchement à tous les délais.
- Suite choisie par le planificateur (test nouveau, vol réel d'EWGF à 132 %, prévision faite pendant la montée accélérée) : le contact est prévu à la MÊME frame du jeu à tous les délais (l'input part simplement 1 à 8 frames plus tôt), à 0,5 unité de sa vraie position, 7 frames avant la fin de son hitstun.
- Tsunami > EWGF : lu à +30 à 1 frame et de 3 à 8… mais à +31 à 2 frames de délai.

### Le trou : à 2 frames de délai

Plusieurs calculs de timing ne comptaient le délai qu'en « mode en ligne » (3 frames et plus), un seuil fait pour les règles de JEU (marcher au lieu du crouch dash, bouclier d'avance…), pas pour l'arithmétique. À 2 frames de délai ils se comportaient comme hors ligne : une frame de retard.

Corrigé : ces calculs lisent maintenant le délai mesuré lui-même, quel qu'il soit (hors ligne il vaut 0 : rien ne change) :
- l'avance de la suite de tes démos et de la macro du confirm (tsunami > EWGF) ;
- le contrôle « est-ce true » du lancement et celui de l'up smash sur sa chute (ses vraies frames de hitstun) ;
- la frame de jeu du contact de l'up smash sous lui, le recalage du geste EWGF > nair, l'horizon de la punition d'atterrissage, la hauteur prévue de Kazuya en recovery.

Le « mode en ligne » (3 frames et plus) ne commande plus que les règles de jeu.

Test : tsunami > EWGF lu à +30 aux huit délais (envoyé de +29 à +22).

### Ce qui reste lié au délai

- Les suites à réaction (le nair du geste EWGF > nair, l'infini) ne sont pas rejouées dans ces tests : le geste a ses seuils décalés du délai depuis la v416, l'infini passe par le planificateur ; à mesurer sur une vraie session.
- La mémoire en ligne des suites (réussies / ratées) est tenue par personnage adverse, pas par délai : des ratés à un délai très instable pèsent sur les parties suivantes contre ce personnage.

Banc : 334 réussis, les 20 échecs connus, aucun nouveau.

## v421

Première session réelle d'une version récente : session 282, v419, hors ligne, le bot seul contre Terry CPU sur Town and City (deux parties gagnées, 3-2 puis 3-1 ; 285 % infligés pour 94 % reçus, puis 481 % pour 121 % ; parry 14/14 et 19/19 ; aucune ligne « ANOMALIE »).

### Ce que cette session confirme

- La prévision de vol de la v419, en jeu réel : après l'EWGF, « prévu +4,8 / +15,2, réel +5,1 / +14,9 en 8 f -> montée x1,00 » : le modèle seul est juste, plus de x1,33. Après le lancer : x1,00 à x1,03.
- L'up smash après l'EWGF à 168 % : hauteur prévue 22,3 au contact, réelle 24,7 : +2,4 (avant la v419 : +5,6 à +8,2).
- Le crouch jab après l'EWGF vise bien le bon moment : « contact 70 f après l'EWGF, 2 frames avant qu'il soit libre ; il sera à 3 de Kazuya, 13 au-dessus ».

### Ce qu'elle montre de faux, corrigé ici

1. **EWGF qui cueille l'adversaire en plein saut** (f2979 : Terry 15 au-dessus du sol au contact). Tout son vol est 15 plus haut : il est encore à 26 de haut 2 frames avant la fin de son hitstun. Le crouch jab a été refusé à juste titre (v418), mais 45 frames après le contact : plus le temps d'une autre suite, Kazuya a attendu son atterrissage, il a tech. La suite « EWGF > crouch jab » ne vaut que s'il était au sol au contact (3 unités de marge) : touché en l'air, c'est la suite normale (nair) qui part dès la paralysie.
2. **Demi-tour accroupi au moment du bouton** (f15381 : Terry retombe en passant de l'autre côté de Kazuya). Le contrôle d'état annulait le plan (« demande Kazuya accroupi, il est : demi-tour accroupi ») et relâchait le stick : Kazuya se relevait, les deux relances suivantes étaient annulées (« relevé d'accroupi »), la troisième partait en force et sortait un coup bas debout dans le vide. Maintenant : un coup prévu accroupi qui est annulé laisse le stick en bas (Kazuya reste accroupi), et le crouch jab attend la fin du demi-tour au lieu de lancer un plan qui sera annulé. (Pas de test au banc pour ce point : à vérifier dans le prochain journal.)

### Pas un défaut de ces versions

- Lancer > EWGF à 10 % sur Town and City : la route par la plateforme (Ferps) a été choisie, le nair est parti quand il était déjà posé.
- Les autres coups dans le vide de la session tombent sur ses airdodges, ses techs et ses relevés (13 sur 15).

Banc : 335 réussis, les 20 échecs connus, aucun nouveau.

## v422

Soirée du 02/12/2026 : parties contre des humains lues dans le journal en direct (rien n'est envoyé à la console pendant qu'elle joue). Ce ne sont pas des parties avec délai : l'EWGF touche 10 frames après la décision, comme hors ligne (15 dans la session en ligne 280). Cinq parties, quatre gagnées, parry 16/16, un infini de 19 coups. Deux défauts mesurés, qui valent aussi hors ligne.

### 1. EWGF sorti en WGF depuis l'accroupi : le lecteur de commandes du jeu

Deux « CDC > EWGF » de la même partie sont sortis en WGF : « input EWGF RATÉ (accroupi, variante 5) : le jeu n'a pas associé A à la commande (crouch dash parti, puis A) ». Sept autres dans les traces hors ligne (241, 244, 245, 273...), tous avec la même image : le crouch dash est affiché UNE frame après le premier « avant » de la commande (avant, bas, bas-avant + A), le A arrive 2 frames plus tard.

Mesuré sur 11 sessions hors ligne (71 500 frames) en rejouant tous les sticks envoyés : le jeu ne demande pas « avant, bas, bas-avant ». Il lui faut une direction avec une composante avant (6 ou 3), puis le bas pur commencé dans les 9 frames, puis de nouveau une direction avec une composante avant dans les 10 frames qui suivent la première frame de bas : la commande part sur cette frame-là. Ce modèle retrouve 1595 des 1603 départs (ou non-départs) de crouch dash observés quand Kazuya, libre au sol, reçoit un input vers l'avant. Détails mesurés : les directions se lisent dans le sens où Kazuya regarde (retourné, les mêmes sticks deviennent des « arrière ») ; le bas-arrière ne compte pas pour un bas ; le stick à 63 compte déjà pour un avant ; A sur l'input qui complète la commande donne l'EWGF, de 1 à 10 frames de bas tenu (110 sur 112).

Conséquence : accroupi depuis moins de 10 frames après un crouch dash annulé (bas-avant, neutre, bas-arrière, bas) ou après une marche avant, le jeu a déjà « avant, bas » en mémoire. Le premier avant de la commande la complète : crouch dash sans bouton, puis WGF.

Correction (`cmd::Reader623`, `play::reader_gate`) : le bot garde en mémoire ses 24 derniers sticks et les lit comme le jeu. Aux frames de stick d'un EWGF, Kazuya libre au sol, si l'input du plan a une composante avant sans bouton et que le jeu partirait dessus :

- le jeu sera encore armé à la frame prévue du bouton : le bas est gardé à la place, et le bas-avant + A du plan complète la commande à la frame prévue (même contact que prévu) ;
- sa mémoire s'éteint avant : bas-avant + A tout de suite (EWGF 1 à 4 frames plus tôt que prévu), le A tenu une frame de plus, pas rappuyé à la frame d'origine.

Rejouée sur les 208 EWGF des traces hors ligne : la porte aurait agi sur 5 essais, les 5 sortis en WGF, et sur aucun des 200 EWGF réussis. Trois WGF ont une autre cause (crouch dash déjà en cours 5 frames avant, atterrissage) : pas traités ici. Vaut à tous les délais d'inputs (le jeu lit les sticks dans l'ordre où ils partent) : tests de 1 à 8 frames, et sur l'input en ligne aux directions doublées.

À savoir pour la suite : ce même lecteur fait partir un crouch dash sur un simple « avant » (marche, dash) dans les 10 frames qui suivent un accroupi précédé d'un avant : environ 80 départs de crouch dash sur 911 dans les traces ne viennent pas d'une commande voulue. Pas corrigé ici (le déplacement n'a pas d'input de remplacement) : à mesurer.

### 2. Coups lancés dans un relevé intangible : le lag des relevés au sol était lu 0

Dans la même partie : uair, uair puis Devil Wings lancés sur un adversaire en plein relevé en roulade sur une plateforme, « INTANGIBLE » à chaque fois (« tech chase / statut 0x58 : 0 / 5 »), le dernier payé d'une vie.

Cause : les trois relevés au sol (sur place, en roulade, avec attaque) manquaient dans la liste des états engagés de `game_state`. Dans les traces : 17 relevés, 17 fois « lag 0 » pendant toute l'animation (techs : 26 et 40, lus correctement). Le bot croyait l'adversaire libre et immobile : engagement à l'aveugle (« il est sur la plateforme : j'engage, touche 62 % ») dans son intangibilité, et la punition « à la fin de son intangibilité », écrite pour les relevés aussi, ne partait jamais (elle demande un lag plus long que l'intangibilité restante).

Mesuré dans les traces : relevé sur place 30 frames, intangible jusqu'à la frame 21 ; en roulade 31 à 37 frames, intangible jusqu'à 18 à 23 selon le perso, 36 unités de déplacement ; avec attaque 55 frames, intangible jusqu'à 33, le jeu rend la main à la frame 45.

Correction : les trois relevés sont des états engagés (lag = fin de l'animation ; attaque de relevé : 9 frames de moins) ; fins d'intangibilité par défaut 22, 24 et 34 tant que le relevé n'a pas été vu dans la session (ensuite : la valeur apprise sur lui) ; la punition ne part pas tant que son attaque de relevé frappe encore (frame 26) à sa portée et à sa hauteur. Effets attendus : plus d'engagement à l'aveugle pendant un relevé ; relevé puni à la fin de son intangibilité, au sol comme sur une plateforme (banc : uair calé sur sa frame 26 pour un relevé sur place, 31 à 33 pour une roulade, EWGF à 25 / 27 au sol) ; le bouclier et le parry voient enfin son attaque de relevé (ils demandaient un lag non nul).

Pas traité : l'engagement sur un adversaire À TERRE sur une plateforme (il choisit quand se relever) reste une lecture (1 sur 6 dans cette partie) : à regarder sur la trace de la soirée.

Banc : 342 réussis (7 nouveaux), les 20 échecs connus, aucun nouveau.

## v423

Consigne : « faut pas faire deux bots différents : ce qu'il sait faire en off, il le transpose en on malgré le décalage » ; « tu gardes les règles du off, il calcule le délai en début de partie et il adapte avec une formule ».

Les versions v363 à v414 avaient ajouté des règles de jeu qui ne jouaient qu'avec 3 frames de délai et plus (22 branchements) : marche au lieu des crouch dashs à sa portée, choix bouclier / esquive au contact, bouclier incliné vers le haut, pas d'aerial à ras du sol, initiative tirée au sort, bande de distance à part, edgeguard hors scène retenu, annulations de la macro du confirm, commandes aux directions tenues 2 frames, et une mémoire apprise en ligne qui remplaçait la mémoire hors ligne.

### Ce qui change

- **Les règles de jeu** : en ligne comme hors ligne, les mêmes. Les règles propres au mode en ligne ne jouent plus (interrupteur `NET_RULES`, coupé ; leur code et leurs tests restent, inactifs).
- **Les inputs** : les commandes gardent leur forme hors ligne à tous les délais (EWGF : bas-avant, bas, bas-avant + A). Les ratés d'EWGF en ligne de la v363 venaient d'un verdict rendu trop tôt (v368), pas de frames perdues.
- **La mémoire** : en ligne, Kazuya joue avec ce qu'il sait hors ligne (liens réels, délais appris après le nair, infini, choix défensifs). Les comptes faits en ligne les fois d'avant ne remplacent plus les siens. Ce qui se passe en ligne n'entre toujours pas dans le fichier hors ligne.
- **Le délai en formules** (toutes valent 0 hors ligne) : le délai est mesuré dès les premiers mouvements de stick de la partie puis suivi en continu ; il décale l'envoi de chaque input pour qu'il soit lu à la même frame (v420), et il allonge ce qui dépend du temps de réaction : portée de menace adverse + 2 par frame de délai, lag adverse compté « sans danger » à partir de 17 + délai, esquive sur place à partir de 3 + délai / 2 frames avant son coup, roulade arrière 3 + délai, recul 4 + délai (délai borné à 4), grab hors bouclier après 2 + délai frames d'attente.
- La distance tenue : celle du hors ligne, sans supplément par frame de délai (c'est ce supplément qui posait Kazuya hors de portée de tous ses coups en ligne, v414).
- Gardé pour tous les délais parce que c'est un fait du jeu : un aerial qui touche le sol avant la fin de son animation n'a que son lag d'atterrissage (le bouclier n'est pas lâché devant lui).

### Ce qui n'est pas prouvé

Rien de ceci n'a tourné en jeu avec du délai. Les règles retirées venaient de pertes mesurées dans la session en ligne 280 (32 ouvertures subies, 521 %) : cette mesure est à refaire à la prochaine session en ligne. Les suites vérifiées à tous les délais de 1 à 8 frames restent celles des v417 à v422 (EWGF > crouch jab, tsunami > EWGF, punition après bouclier lâché, suite du planificateur sur un vol réel, EWGF depuis l'accroupi après un crouch dash annulé) ; l'infini et le geste EWGF > nair ne sont pas rejoués avec du délai au banc.

Banc : 343 réussis, les 20 échecs connus, aucun nouveau (9 tests des règles retirées sont inactifs).

## v424

« Tous les combos d'abord » : pour qu'un combo qui marche hors ligne marche avec le décalage, il faut pouvoir le rejouer dans le vrai jeu avec ce décalage, autant de fois qu'il faut, sans attendre une partie en ligne.

**Délai d'inputs simulé.** Les inputs du bot peuvent être retenus de 1 à 8 frames avant d'être donnés au jeu : c'est exactement ce que fait le jeu en ligne (les inputs locaux partent en retard, l'adversaire est vu sans retard). Le bot ne connaît pas la valeur d'avance : il la mesure comme un vrai délai, en début de partie, et ses formules s'y calent. Réglage par `./bot.sh delai 5` (fichier `delai_test.txt` sur la carte, relu à chaque début de match ; `./bot.sh delai 0` pour couper). Appliqué seulement contre le CPU et au labo : jamais contre un humain (une vraie partie en ligne a déjà son délai).

Usage prévu : sparring contre le CPU et banc du labo (routes de combo, infini) avec 5 puis 6 frames de délai ; la trace montre, lien par lien, la frame où chaque bouton est lu et la marge sur son hitstun (outils `lien2.py`, `liens.py`, `retards.py`), à comparer aux mêmes liens sans délai.

Ce que le code laisse voir avant toute mesure : deux boucles fermées de l'exécution sont coupées dès qu'il y a du délai (le bouton d'un coup accroupi qui attend que Kazuya soit complètement accroupi, le A de l'EWGF donné quand le crouch dash est vu) ; avec du délai elles ne peuvent pas réagir à l'écran, il faudra les remplacer par l'état prévu si la trace montre des coups accroupis sortis en dtilt.

Banc : 344 réussis (le délai simulé rend chaque input, bouton compris, `d` lectures plus tard, dans l'ordre), les 20 échecs connus, aucun nouveau.

## v425

Première session avec le délai simulé (session 284, v424, 6 frames mesurées par le bot, 4 parties contre le CPU) : 2 gagnées, 1129 % infligés pour 1234 % reçus (sans délai contre le même CPU : ratio 2,8). Retour du joueur : « ses combos ne sont pas true, Terry pouvait sortir, il n'a pas les CDC ».

### Les CDC

Ils sortent (136 réussis sur 144 lancés d'après le compteur du jeu), mais Kazuya en lance 40 % de moins que sans délai (232 contre 388) et n'enchaîne presque plus (15 relances contre 66). Cause : la portée de menace adverse grandissait de 2 unités par frame de délai (formule gardée en v423) : à 6 frames, Kazuya se croyait à sa portée 10 unités plus tôt, donc bouclier d'avance et placement d'attente au lieu de ses crouch dashs. Retirée, avec les marges de distance du bouclier gardé : l'état adverse sur lequel il décide est déjà avancé du délai. Le délai ne reste que dans des durées (quand un input sera lu), plus dans des distances.

### EWGF > nair

Mesuré dans les deux traces : sans délai (session 283) le nair part 61 à 66 frames après l'EWGF et touche quand il reste 2 à 7 frames de hitstun ; à 6 frames de délai il part à 66 / 68 et touche quand il en reste 0 à 3. Le bouton du nair se décidait sur ce que l'écran montre (sommet du saut, hauteur de l'adversaire) et n'était lu que 5 frames plus tard. La même règle s'applique maintenant à l'état où le bouton sera lu : Kazuya et l'adversaire avancés du délai (gravité, chute en hitstun, compteur de hitstun). Sans délai, rien ne change.

### Vu, pas encore corrigé

- EWGF lancé du mauvais côté quand l'adversaire traverse Kazuya en roulade pendant le délai (sorti en sature) : 5 fois.
- Le tsunami après le sature est appuyé deux fois (une fois trop tôt, perdue) et son verdict tombe avant la fin du sature : 8 faux « ratés » qui faussent les comptes de l'input.
- Parry : 0 tentative réussie sur 2 en 4 parties (19 sur 19 sans délai).
- Le reste de la trace (liens après le crouch jab, infini, side B, confirm) reste à lire.

Banc : 345 réussis, les 20 échecs connus, aucun nouveau.

## v426

Deuxième session au délai simulé (session 285, v425, 6 frames mesurées, 3 parties contre le CPU) : 3 gagnées, 1030 % infligés pour 779 % reçus (ratio 1,32 ; 0,92 en v424 ; 2,8 sans délai). Retour du joueur : « trop lent sur les EWGF après le nair, toujours pas comme hors ligne les CDC, il aurait pu avoir un infini, les Ferps il n'y arrive pas, les parry non plus ».

### Parry : 0 tenté en 7 parties avec délai (16 sur 16 sans)

Deux causes, toutes deux un délai non transposé. Le parry lisait un « délai courant » qui n'était jamais écrit (toujours 1 frame) : la relâche du bouclier était calculée comme hors ligne. Et il attendait de VOIR le bouclier levé à l'écran : avec 6 frames de délai, quand l'écran le montre, le coup adverse est déjà là. Maintenant : le délai mesuré est transmis au parry (la relâche part `délai` frames plus tôt pour tomber sur la même frame du coup), et le bouclier compte dès qu'il est envoyé depuis 2 frames.

### EWGF après le nair : 1 à 2 frames de retard

Mesuré : sans délai Kazuya est libre 9 frames après le nair, l'EWGF commence à +16 et touche quand il reste 3 à 5 frames de hitstun ; à 6 frames de délai il commence à +17 / +20 et touche quand il en reste 0 à 1. L'input, appris « 3 frames après l'atterrissage », ne pouvait pas partir avant que l'écran montre Kazuya posé. Il part maintenant sur l'atterrissage PRÉVU (hauteur au-dessus du sol sous lui, vitesse de chute), en avance du délai, pour être lu à la même frame que hors ligne.

### Pas corrigé

- Infini : le lien « crouch jab > crouch dash annulé > crouch jab » est prévu à 32 frames du contact avec délai (une vingtaine sans) et se casse au 3e coup : à mesurer sur la trace.
- Ferps : la séquence attend de lire sa DI à sa sortie de paralysie puis part ; avec du délai elle est lue 5 frames plus tard, il manque ces 5 frames. Il faudrait décider avant de voir sa DI.
- EWGF du mauvais côté quand il traverse Kazuya en roulade ; faux « ratés » du tsunami après le sature.

Banc : 345 réussis, les 20 échecs connus, aucun nouveau.

## v427

Infini et Ferps avec 6 frames de délai simulées (session 285), lus image par image.

### Infini : juste, rien à corriger dans son timing

Le cycle « crouch jab > crouch dash annulé > crouch jab » est identique avec et sans délai : 34 frames de touche à touche, crouch dash à +21, 6 frames accroupi, crouch jab à +28, 0 à 2 frames de hitstun restantes (sessions 283 et 241 sans délai : 40 cycles ; sessions 284 et 285 à 6 frames : 5 cycles, tous pareils). Les arrêts vus viennent d'ailleurs : l'adversaire poussé hors du rebord (l'EWGF de sortie part à l'heure mais passe au-dessus de lui, déjà sous le niveau de la scène), et sur DF l'infini pas lancé à 12 % parce que le labo l'a mesuré raté sous 10 % avant le premier crouch jab (0 sur 7) : la route du labo « crouch jab > crouch jab > EWGF » prend alors la main. C'est la même règle sans délai.

### Ferps : arrêtée avant le décollage

Les 2 Ferps de la session se terminent par « posé (y0) » 49 frames après le contact de l'EWGF, alors que Kazuya n'a pas encore décollé : l'écran le montre encore au sol (dash prolongé, puis jumpsquat), avec 5 frames de retard sur ce que le plan a envoyé. Le contrôle « Kazuya est posé, la suite prend la main » comptait « au sol, 48 frames après le contact » ; sans délai il est déjà en l'air à ce moment-là. Plus de double saut, plus de nair. Maintenant « posé » veut dire un vrai atterrissage (statut d'atterrissage), ou au sol bien plus tard (délai compris), jamais le départ.

Reste vrai : la Ferps attend de lire sa DI à sa sortie de paralysie avant le demi-tour ; avec du délai elle part donc 5 frames plus tard que sans. À juger sur la prochaine trace maintenant qu'elle va au bout.

Banc : 345 réussis, les 20 échecs connus, aucun nouveau.

## v428

Session 286 (v426, 6 frames de délai simulées, une partie sur Battlefield, gagnée 3-2, 479 % infligés pour 499 % reçus, parry 1/1). Retour du joueur : « les CDC ne sont pas encore là ; il a side B après le nair, DGF aurait été mieux car le fsmash après aurait tué ; il gère très mal l'adversaire sur la plateforme hors combo ; les Ferps ne sont pas là ».

- **DGF avant le side B près du bord.** f5329 : Terry à 84 % au rebord, side B et DGF tous deux true, le side B est parti parce qu'il passe en premier quand aucune plateforme ne tranche. Près du bord (moins de 35), de 55 à 125 % : le DGF d'abord (la macro enchaîne le fsmash au rebord), le side B seulement si le DGF n'est pas true.
- **Adversaire libre sur une plateforme.** Mesuré sur les sessions 283 à 286 : 52 engagements lancés d'en dessous (uair, nair, fair, Devil Wings), 15 touchent (29 %), 30 partent dans le vide ; le calcul leur donnait 60 % de chances. La valeur attendue est ramenée à ce qui est mesuré (la moitié) : les engagements faibles ne partent plus, Kazuya se place à côté de la plateforme.
- **CDC : cause mesurée, pas encore corrigée.** Sans délai le crouch dash est annulé à sa frame 4 et relancé toutes les 6 à 7 frames ; à 6 frames de délai il dure 6 à 7 frames et n'est relancé que toutes les 13 à 17 : le neutre et la direction d'annulation ne partent qu'une fois le crouch dash vu à l'écran. Les envoyer d'affilée sans attendre l'image casse 6 tests de la boucle des CDC (dont « un crouch dash qui ne part pas ne reçoit aucune annulation ») : à refaire avec ces cas-là couverts.
- **Ferps** : cette partie tournait en v426, sans la correction de la v427.

Banc : 345 réussis, les 20 échecs connus, aucun nouveau.

## v429

Les CDC avec du délai.

Mesuré (traces 283 sans délai, 285 et 286 à 6 frames) : sans délai le crouch dash est annulé à sa frame 4 et relancé toutes les 6 à 7 frames ; à 6 frames de délai il dure 6 à 7 frames et n'est relancé que toutes les 13 à 17. La direction d'annulation attendait de voir le crouch dash à l'écran : elle ne pouvait être lue qu'à sa frame 1 + délai. La prévision apprise, elle, ne tenait jamais : le crouch dash s'affiche tantôt 6, tantôt 8 frames après le début de la commande, selon que le jeu avait déjà « avant, bas » en mémoire (le lecteur de commandes de la v422).

Correction : à 5 frames de délai et plus, Kazuya libre, le départ du crouch dash se calcule (premier input de la commande si le jeu est armé, sinon le dernier) et tout part d'affilée sans attendre l'image : la commande (réduite à son premier input quand le jeu est armé), un neutre de plus qu'avant (le jeu peut rater le premier), puis la direction d'annulation, chacun envoyé pour être lu à la frame du crouch dash où il l'est hors ligne. Si le crouch dash ne s'affiche pas à la frame calculée, plus rien n'est envoyé et le CDC est abandonné au même moment qu'avant. En dessous de 5 frames de délai, rien ne change : la boucle fermée y arrive à temps.

Ce que ça coûte : une annulation déjà partie ne se rattrape pas. Si le crouch dash ne part pas, la direction envoyée sort telle quelle (un dash, un backdash ou un accroupi parasite) ; et le bouclier sur un projectile vu en plein crouch dash part 3 frames plus tard qu'avant (banc : à 40 de sa Power Wave, il arrive à la frame de la vague, plus avant).

Banc : 345 réussis, les 20 échecs connus, aucun nouveau (tests de la boucle des CDC de 1 à 6 frames de délai, crouch dash en retard de 0 à 2 frames, premier neutre perdu ; EWGF > crouch jab de 1 à 8 frames). Pas encore joué en jeu.

## v430

Session 287 (v429, 6 frames de délai mesurées, contre le CPU) : une partie perdue 1-3 (116 % donnés, 252 % reçus), une gagnée 3-1 (392 % / 87 %). Demande : « il ne punit pas après le bouclier, il sort en roll ; corrige ce qui n'est pas comme hors ligne ; vérifie que les combos étaient true ».

Les combos (trace image par image) : dans la partie gagnée, l'adversaire n'est jamais libre entre deux coups des deux séries (EWGF > 8 crouch jabs > EWGF > nair > side B > dbtilt > dftilt > EWGF > up smash : de 0 à la mort ; lancer > EWGF > nair > EWGF > nair > side B > ... > up smash), sauf après le nair : il tech sur place et le side B le touche à la fin de son intangibilité (tech couvert, pas un lien). Dans la partie perdue : un EWGF à 0 % resté sans suite (le crouch jab est jugé pas true 19 frames après le décollage, il sera 17 au-dessus à la fin de son hitstun ; il reste 22 frames, rien d'autre n'est trouvé). Ce cas existe aussi sans délai (4 fois dans la session 283) : ce n'est pas un écart dû au délai, il reste à traiter.

Le bouclier (journaux, issue de chaque « bouclier gardé » dans les 90 frames) : sans délai (session 283) 34 épisodes : 13 esquives, 6 parrys, 6 punitions, 4 rolls, 2 fois touché (12 %). Avec 6 frames de délai (sessions 284 à 287) 123 épisodes : 3 parrys, 17 punitions, 30 fois touché ou attrapé (269 %), 19 rolls, 38 fois rien. Les coups bloqués de la session 287 (10) : des jabs et coups bas à 11-16, 17 à 19 frames de lag à la fin du shieldstun : rien n'arrive à temps hors bouclier, avec ou sans délai (le planificateur compte déjà l'input envoyé pendant le shieldstun). La différence vient du parry : sans délai le deuxième coup est parry puis puni ; avec 6 frames de délai un coup qui sort en moins de 6 frames (jab 3, coup bas, grab) ne peut plus être parry ni esquivé à la réaction. Règle du bouclier gardé inchangée pour l'instant (aucune mesure d'une autre sortie).

Deux fautes dues au délai, corrigées :

- f3149 : parry RÉUSSI en jeu sur son ftilt (Kazuya intangible, coup figé) mais noté « bloqué normalement » : aucune punition, bouclier repris 31 frames. Avec du délai la relâche est lue juste avant le contact : la frame d'avant, le bouclier encore tenu a perdu sa décroissance normale (47,7 -> 47,6) et le test « bouclier intact » ne tolérait que 0,05. Il tolère maintenant la décroissance d'un bouclier tenu (0,3 ; un vrai blocage coûte 1 point et plus).
- f5902 (mort à 1 %) : Kazuya retombe à 0,4 du bord, le bouclier est envoyé 4 frames avant la pose (pour sortir à l'atterrissage malgré le délai) ; il glisse le long du coin sans se poser, le bouclier sort en airdodge hors de la scène, 50 frames de chute. Le bouclier d'avance ne part plus que s'il y a du sol à 6 de chaque côté du point de chute.

Mesuré aussi, pas corrigé : les CDC de la v429 : le crouch dash dure de nouveau 4 frames (24 sur 49, contre 1 sur 71 en v425), mais la relance reste lente (8 à 16 frames entre deux, 6 à 7 sans délai) : le CDC suivant attend encore de voir le crouch dash à l'écran, et aucun n'a été enchaîné. L'autre mort au bas de l'écran (f2703) est une Rage Drive partie hors de la scène à 121 % : un stock contre un stock (lui à 39 %).

Banc : 346 réussis, les 20 échecs connus, aucun nouveau (nouveau test : parry vu avec la décroissance du bouclier, blocage réel toujours vu comme un blocage).

## v431

Suite de la session 287 (6 frames de délai) : ce qui restait mesuré et pas corrigé en v430.

Bouclier lâché sans le vouloir (traces 285 f12214 et f14770) : le bouclier est envoyé (pour la pose, à la fin d'un roll), puis 3 à 4 frames sans bouclier parce que l'écran ne le montre pas encore et que rien d'autre n'est décidé, puis de nouveau le bouclier. En jeu : bouclier levé 3 frames, relâché, 11 frames à découvert bouton tenu (dtilt et dash attack pris de plein fouet). Coups pris pendant un relâchement de bouclier : 3 sur 144 sans délai (session 283), 10 sur 232 avec (sessions 284 et 285). Correction : un bouclier envoyé que l'écran ne montre pas encore n'est pas lâché par une frame où rien n'est demandé ; il reste tenu jusqu'à ce qu'il s'affiche (délai + 2 frames au plus). Une vraie décision (stick, bouton, parry) passe telle quelle ; sans délai rien ne change.

EWGF à 0 % resté sans suite (f4417, et 4 fois sans délai dans la session 283). Vol réel rejoué au banc. Deux erreurs dans la hauteur prévue à la fin de son hitstun (17 annoncé, 14,2 en vrai) : l'accélération de sa chute venait de la différence de vitesse d'une seule frame (-0,04 lu, -0,052 sur tout le vol), et la formule était décalée d'une frame. Corrigée : 13,9 à 14,2 prévu depuis n'importe quelle frame de la descente. Elle confirme que le crouch jab passait dessous de 0,2 : le refus était juste, mais connu 19 frames après le décollage, trop tard pour le nair (le planificateur n'accepte après un EWGF que le nair à son heure ou le crouch jab : rien d'autre n'était permis). Mesuré sur 40 vols d'EWGF au sol (traces 240 à 287) : sa hauteur à la 4e frame du vol donne celle de la fin du hitstun (34,4 et moins : 13,4 et moins, le crouch jab touche ; 34,6 et plus : il passe dessous). Le choix se fait maintenant aux frames 4 à 6 du vol (limites 34,3 / 36,2 / 37,3) ; trop haut : le crouch jab est écarté pour ce vol et le nair de la route part, au lieu d'attendre son atterrissage.

CDC : à 5 frames de délai et plus, parti en boucle ouverte, le CDC accroupi suivant est enchaîné à la deuxième frame de la direction sans attendre de voir le premier (un seul crouch dash pas encore vu à la fois ; s'il n'apparaît pas à la frame calculée, abandon). Banc : 7 à 8 frames entre deux crouch dashs de 5 à 8 frames de délai (7 sans délai). Mesuré aussi : en jeu la cadence des CDC enchaînés n'est pas ce qui manque le plus ; c'est leur nombre (4,6 pour 1000 frames dans la session 287 contre 8,2 sans délai), les raisons et les distances étant réparties pareil : Kazuya passait la partie perdue en bouclier ou touché.

Le bouclier gardé (269 % encaissés sur 123 épisodes avec délai) : règle inchangée ; la part due au bouclier lâché sans le vouloir est corrigée ci-dessus, la part due aux coups plus rapides que le délai (jab, coup bas, grab) reste.

Banc : 349 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : cadence des CDC enchaînés de 5 à 8 frames de délai, bouclier pas encore affiché tenu, hauteur prévue sur le vol réel et limites des frames 4 à 6). Pas encore joué en jeu.

## v432

La version publiée ne joue plus en ligne contre des joueurs. Un réglage (`config::ONLINE_PLAY`) que le script de publication pose à `false` dans la copie publiée (avec un garde-fou : rien n'est envoyé si la tête à publier l'a encore à `true`). Quand il est à `false` : contre un adversaire qui n'est pas un CPU, hors entraînement, avec 2 frames de délai d'inputs ou plus au-delà de la frame normale (le délai est mesuré pendant le décompte ; hors ligne il n'y en a pas), le bot n'envoie rien et le journal le dit. Hors ligne, contre le CPU (délai simulé compris) et en entraînement, rien ne change. Le README le dit.

Limite : le code est public, quelqu'un qui sait compiler peut remettre le réglage ; et les commits publiés avant celui-ci gardent l'ancienne version dans l'historique.

Banc : un test du verrou (coupé contre un joueur avec du délai ; jamais hors ligne, contre le CPU, en entraînement, ni quand le jeu en ligne est permis).

L'historique publié repart de la v432 : les versions d'avant, sans le verrou du jeu en ligne, ne sont plus publiées (le script de publication commence à ce commit). Le README prévient en tête que le bot ne marche pas en ligne.

## v433

Session 288 : deux parties en ligne en v432 contre un joueur (Terry), 5 à 6 frames de délai, gagnées toutes les deux (445 % donnés / 78 % reçus, puis 435 % / 241 %). Retours : « les CDC c'est pas encore trop ça, les punitions on shield non plus, il a loupé un infini ; il a du mal à viser avec le down B pour EWGF > down B ; il doit toujours DI in la down throw de Terry ; les Ferps il n'arrive pas ; même en off il prend trop de temps à lâcher le shield ; contre les persos qui ont un airdodge frame 2 il fait le confirm de base alors que tsunami > EWGF n'est pas true ; il prend trop de temps pour DGF après le nair, il faut le buffer ».

Corrigé :

- Punition après le bouclier (f2222, f4033, f10737 : dash attack bloqué 3 fois, 15 à 16 frames de lag à la fin du shieldstun, le grab hors bouclier en demande 10 : « PAS DE PUNITION à temps », puis roll). La recherche de punition attendait que sa hitbox soit finie à l'écran, ce qui tombait à la fin du shieldstun de Kazuya : elle partait sans les 5 frames d'avance du délai. Sa hitbox compte maintenant à la frame où l'input décidé sera lu.
- DGF après le nair (f521, f2582 : « 2 frames trop tard », side B à la place). Mesuré sur le DGF que le bot a sorti hors ligne (trace 244 : atterrissage 7 frames, accroupi 2, relevé 1, DGF) : il part 3 frames après la fin du lag, pas 5 ; et avec du délai rien n'était envoyé d'avance (trace 288 f12664 : accroupi 7 frames, DGF 9 frames après le lag). Le calcul compte 3 frames, le neutre dure 1 frame, et chaque input part en avance du délai.
- Down throw de Terry (f1142, f6129) : pendant le lancer Kazuya passe de l'autre côté de Terry ; la DI « vers lui » calculée sur les positions pointait vers l'extérieur pendant le hitlag, puis le stick revenait au neutre 3 frames avant le décollage : parti tout droit. La DI est maintenant à l'opposé du regard de Terry, tenue pendant tout le lancer.
- Confirm par perso : le tableau des 89 persos disait déjà « tsunami > EWGF : non » sur 13 des 16 persos à airdodge frame 2 (et 11 à sortie frame 1), mais la macro du confirm ne le lisait pas. Sur ces persos : après le sature, l'EWGF direct si le tableau le donne, sinon l'up tilt, sinon le tsunami ; après le tsunami, plus d'EWGF forcé.
- EWGF > saut > down B (f3776) : lancé avec Terry à 33 de Kazuya à l'horizontale ; Kazuya avance de 8 pendant l'élan du down B puis de 0,6 par frame : resté à 20, dans le vide. Il n'est plus tenté que si Kazuya peut y être (12, plus 0,8 par frame de dérive).
- CDC : le crouch dash dure bien 4 frames (60 sur 101) et il y en a autant qu'hors ligne (7,1 pour 1000 frames, 8,2 sans délai), mais 11 frames entre deux au lieu de 6 à 7, et aucun enchaîné : l'adversaire était en l'air ou à moins de 26 presque tout le temps, et chaque CDC était redécidé une fois l'accroupi affiché (7 frames accroupi au lieu de 2). À 3 frames de délai et plus, le CDC accroupi suivant est enchaîné aussi quand l'adversaire est en l'air, et jusqu'à 16 de lui.

Mesuré, pas corrigé :

- L'infini raté (f1764) : mêmes inputs aux mêmes frames que les cycles réussis, mais le crouch dash est resté 2 frames au lieu de 1 : le délai de la connexion venait de passer de 5 à 6 frames. Cycle de 35 frames au lieu de 34 ; à 31 % il n'y a qu'une frame de marge, il a bouclier.
- Ferps : 2 tentées, 1 réussie ; l'autre : au moment du nair il était déjà posé sur la plateforme (elle part trop tard avec du délai).
- « Trop de temps à lâcher le bouclier hors ligne » : pas encore mesuré sur une session sans délai.

Banc : 352 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : confirm selon le perso, DI du down throw, portée du down B). Pas encore joué en jeu.

## v434

La Ferps, après la partie en ligne 288 : « il a réussi 0 Ferps ; s'il touche avec le nair ça ne marche pas, ça doit être compté comme faux ; des fois il ne capte même pas qu'il doit Ferps ». (J'avais compté 1 réussie sur 2 parce que le nair avait touché : à tort.)

Mesuré dans la trace :

- f7120 : l'adversaire se pose sur la plateforme et tech sur place à f7166 ; le nair le touche à f7175, à la fin de son tech, du poing : il est éjecté loin de la plateforme et plus rien ne suit. Le journal disait « le nair a touché », rien n'était compté.
- f6630 : au moment du nair il est « déjà posé ». La Ferps avait été décidée pendant sa paralysie (les trois DI le posent sur la plateforme), mais toute la séquence était envoyée aux frames de la démo, donc lue 5 frames plus tard par le jeu.
- f9786 : pas tentée. Aucune des trois DI prévues ne le posait sur la plateforme (x-26 au mieux, la plateforme commence à -24) ; il s'y est posé à x-19.

Corrigé :

- Chaque Ferps lancée en match est comptée : RATÉE si le nair le touche sans le plaquer (poing) ou si rien de Kazuya ne le touche dans les 150 frames ; RÉUSSIE seulement si un coup de la suite le touche. Le résultat va dans le même tableau que le labo (par map, % et DI), qui interdit la Ferps là où elle rate (20 essais, moins de 20 %), et le journal le dit.
- Avec du délai, l'attente de 6 frames avant le demi-tour (qui sert à voir sa DI) est réduite du délai quand la Ferps part pendant sa paralysie : c'est que toutes les DI le posent dessus, il n'y a rien à attendre, et la séquence est lue par le jeu aux frames de la démo. Hors ligne rien ne change.
- À sa sortie de paralysie (2 frames), sa vraie trajectoire est lue : si elle le pose sur une plateforme alors que la prévision disait non, la Ferps part. Seulement sans délai (avec du délai elle arriverait après lui).

Banc : 352 réussis, les 20 échecs connus, aucun nouveau. Pas de test dédié à la Ferps (elle dépend du vrai jeu) : à vérifier en jeu, les lignes « Ferps en match : RÉUSSIE / RATÉE » du journal le diront.

## v435

La Ferps tech, reprise de zéro. Ce qu'elle est (wikis de la communauté, et ta remarque « s'il touche avec le nair, ça ne marche pas ») : RAR, double saut retardé, nair qui ANNULE le double saut (Kazuya garde peu de sa montée et retombe vite), pour se poser vite sur une plateforme et tech chase l'adversaire qu'un EWGF (ou un lancer bas) y envoie. Le nair n'a pas à le toucher : touché, il est éjecté loin de la plateforme.

Mesuré sur les 21 Ferps lancées dans les traces 241, 283, 285, 287, 288 (outil local `ferps2.py`) et sur tes démos :

- La v367 visait un spike : Kazuya dérivait jusqu'à 9,5 au-delà de lui, et le nair attendait qu'il entre dans sa hitbox. Résultat : 7 Ferps sur 13 retombées au SOL (Kazuya passé au-delà du bord de la plateforme), 6 nairs qui l'ont touché (éjecté).
- Le bot se posait à +74..+87 frames du contact, tes démos réussies à +69..+74 : il attendait 6 frames de plus sa DI avant le RAR, et prolongeait son dash tant qu'il était figé.
- Une fois posé, rien ne suivait : sur 6 techs ratés (il reste 25 frames à terre avant de se relever, mesuré 7 fois sur 7), Kazuya restait au neutre : son animation d'atterrissage du nair le comptait « pas libre » alors que le jeu le disait libre ; puis un side B partait dans son roll de relevé encore intangible (la fin de l'intangibilité n'était comptée que sur place).

Corrigé :

- La place visée est SUR la plateforme, à 10 de là où il se pose, du côté d'où Kazuya arrive (dans la plateforme, à 3 du bord). Le RAR tourne Kazuya dos à lui : son nair, qui frappe devant (206 touches d'aerial relevées : toutes avec l'adversaire devant), ne peut pas l'atteindre tant que Kazuya ne l'a pas dépassé. Le nair part au temps de ta démo ; la sécurité qui le retarde s'il le toucherait ne compte plus que l'adversaire devant Kazuya.
- Le stick de dérive n'est jamais penché sur l'appui du nair (penché, ce serait un fair ou un bair).
- Fastfall jusqu'à la plateforme dès que Kazuya redescend au-dessus d'elle (avant : seulement si le nair avait touché).
- Décidée pendant sa paralysie sur ses trois DI (toutes le posent sur la plateforme) : plus d'attente de sa DI ni de dash prolongé tant qu'il est figé ; le RAR part au temps de ta démo (la vérification sur sa vraie trajectoire reste, avant le double saut).
- Après la pose : Kazuya est libre dès que le jeu le dit. Sur un tech raté, le coup doit toucher AVANT son relevé (25 frames, délai des inputs compris) : DGF s'il y arrive, sinon crouch jab ou dftilt (les coups qui touchent un adversaire à terre). Sur un roll ou un relevé, la fin de son intangibilité est comptée aussi pour les rolls.

Banc : 354 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : la place visée sur la plateforme, la fenêtre du tech raté). Le mouvement lui-même dépend du vrai jeu : à vérifier en jeu (journal : « Ferps : je vise x… », « Ferps en match : RÉUSSIE / RATÉE »).

## v436

Sa Power Wave. Dans la partie en ligne 288, 10 des 21 ouvertures subies (43 %) sont des Power Waves. Relevé image par image (et 43 vagues reçues dans les traces 240 à 288) :

- 5 sur 10 étaient lancées EN L'AIR : la règle qui levait le bouclier d'avance ne voyait que celles lancées au sol.
- 7 sur 10 sont arrivées pendant que Kazuya avançait vers lui (dash, wavedash, crouch dash) : l'estimation de l'arrivée supposait Kazuya immobile (vague prévue plus tard qu'en vrai), et le bouclier décidé partait APRÈS le crouch dash ou le wavedash déjà envoyés (avec 5 frames de délai, ces inputs sortent d'abord).
- Une fois, Terry invulnérable après son respawn l'a lancée à 50 : le bloc « il est invulnérable » passait avant toute défense contre les projectiles ; Kazuya a attendu au neutre.
- La vague sort vers sa frame 11, à ~8 devant lui, puis avance de 0,5 à 1,9 unité par frame selon les cas (2,3 dans la trace 280).

Corrigé :

- Avant que la vague existe : son arrivée est estimée avec la vitesse la plus rapide mesurée (jamais de bouclier trop tard) et le mouvement de Kazuya vers lui ; dès qu'elle existe, l'objet suivi donne sa vraie position et sa vraie vitesse. Au sol comme lancée d'en l'air ; Kazuya à plus de 14 au-dessus du sol où elle roule n'est pas concerné.
- Le bouclier est décidé assez tôt pour être levé à l'arrivée : délai des inputs compris, et 8 frames de plus si un crouch dash ou un wavedash est déjà en route (il est annulé, rien de plus n'est envoyé). Un peu avant ce moment (14 frames), Kazuya ne lance plus de mouvement vers lui : il l'attend accroupi.
- Le contact de tout projectile est calculé avec le mouvement de Kazuya (vitesse relative), et le bouclier d'urgence est décidé plus tôt quand un mouvement est déjà envoyé.
- Pendant son invulnérabilité de respawn, la défense contre les projectiles et la vague passe d'abord.

Ce que ça coûte : contre une vague lente, Kazuya peut l'attendre accroupi puis en bouclier jusqu'à une vingtaine de frames de trop.

Banc : 355 réussis, les 20 échecs connus, aucun nouveau (nouveau test : l'arrivée prévue jamais plus tard qu'en vrai sur 8 vagues réelles de la partie 288 ; les tests du bouclier à temps sur la vague, en ligne et hors ligne, passent).

## v437

Première brique de l'apprentissage en jouant pour le neutral (« il faut une partie dont il apprend lui-même en jouant »).

Ce qui existait : les situations de jeu sont déjà classées et jugées (neutral par distance et par ce que fait l'adversaire, bouclier, juggle, rebord, recovery, tech chase), chaque option jouée y est notée avec son résultat (Kazuya touche le premier ou se fait toucher) et son gain (dégâts donnés moins reçus dans les 2,5 s qui suivent, ± 40 pour une vie). Mais un seul choix s'en servait (la sortie de juggle) ; dans le neutral, la façon d'approcher était tirée à poids fixes (contre Terry : CDC enchaînés 52 %, replacement en dansant 30 %, dash arrière 12 %, fair en atterrissage 6 %), quoi qu'il arrive.

Maintenant : ces poids ne sont plus que le point de départ. Chaque façon d'approcher est jugée sur ce qu'elle a donné dans cette micro-situation contre cet adversaire, et le choix se fait par tirage de Thompson : ce qui marche revient plus souvent, ce qu'il a appris à punir redescend, rien ne devient fixe. La partie en cours compte double : s'il commence à punir une approche, elle recule dès cette partie. Le journal dit à chaque choix ce qui a été appris (« approche : … (appris dans « neutral mi-distance / Terry au sol » : CDC 5/9, danse 2/6 (cette partie 1/3)…) »).

Les poids de départ viendront ensuite des VODs (les bases contre chaque type de perso) ; ils ne diront jamais « il fait ça, donc fais pareil », seulement par où commencer.

Banc : 356 réussis, les 20 échecs connus, aucun nouveau (nouveau test : sans résultat le choix suit les poids de départ ; quand ses CDC se font punir et que la danse marche, la danse passe devant, le CDC garde une chance ; une autre micro-situation n'est pas touchée).

## v438

Deux changements tirés de l'étude : 22 vidéos d'analyse de joueurs de haut niveau (neutral, désavantage, punitions) et 16 sets d'un joueur pro au Kazuya contre d'autres persos (Roy, Little Mac, Joker, Mario, Byleth, Wario, Sheik, Kazuya, Diddy Kong, Captain Falcon, King K. Rool, Ness, Cloud, Samus).

**1. Les bases de l'approche selon le type de perso en face.** Le choix d'approche appris (v437) partait, contre tout autre perso que Terry, de CDC 74 %, fair 14 %, dash arrière 12 % et danse 0 : la danse (replacement à la limite de sa portée) ne pouvait jamais sortir, donc jamais être apprise. Ce que disent les sets : contre les épées et coups longs, le joueur pro est touché 1,6 à 2,3 fois plus souvent qu'il ne touche, et ses ouvertures y viennent du bouclier puis de la punition (prise, Gates of Hell, pose punie), pas de l'entrée dans leur portée ; contre les persos de corps à corps sans portée (Captain Falcon, Little Mac), il touche autant ou plus qu'eux et y va franchement. Les types viennent des fiches déjà présentes (portée de menace, zoner) :

| Type | CDC | fair | danse | dash arrière |
|---|---|---|---|---|
| Épée / coups longs (portée de menace 27 et plus) | 30 % | 4 % (0 s'il est offensif) | 42 % | 24 % |
| Zoner | 45 % | 10 % | 30 % | 15 % |
| Corps à corps (les autres) | 60 % | 12 % | 16 % | 12 % |
| Terry, coin, adversaire défensif | inchangés | | | |

Ce ne sont que des points de départ : dans la partie, le tirage appris suit ce qui marche contre ce joueur (test : contre une épée, si ses CDC passent 7 fois sur 9 cette partie, le CDC repasse devant). Le journal le dit : « approche : … (base : épée / coups longs ; appris dans … ) ».

**2. Plus de nair en sortie de hitstun juste au-dessus de lui.** Mesuré dans les traces 280 à 288 (désavantage sur la scène) : airdodge 0 retouché sur 13, nair 3 retouchés sur 6. Les 3 retouchés au même endroit : Terry vient de lancer Kazuya en l'air, il est juste en dessous (4 à 11 unités de côté) et saute ; le nair bufferisé en fin de hitstun se fait battre par son up-air 6 frames plus tard. Quand il est juste en dessous (moins de 16 de côté, Kazuya plus de 6 au-dessus), le nair ne garde qu'un petit poids dans le mélange de sortie (0,1 au lieu de 0,8) ; l'airdodge, la dérive et le fastfall prennent sa place. Ailleurs, rien ne change.

Mesuré aussi et laissé tel quel : les retours qui commencent par le double saut sont retouchés 8 fois sur 20, mais ce sont tous des retours de très loin (x 100 à 209, sous le niveau du sol) où le double saut est obligatoire : c'est l'edgeguard au rebord, pas un mauvais choix.

Banc : 358 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : les bases suivent le type de perso, la danse peut sortir contre tous, l'apprentissage repasse devant les bases ; le nair de sortie sur les trois cas réels des traces 286 et 287).

## v439

Le bot lit ce que l'adversaire PRÉPARE dans le neutral, et apprend contre chaque intention.

D'où ça vient. Relecture d'échanges d'un joueur pro au Kazuya contre Terry, non plus en comptant les ouvertures mais en se demandant, avant chaque touche, ce que chacun cherchait à provoquer ; même lecture sur des parties contre le bot. Presque chaque action de Terry attend une réponse de Kazuya qu'il a déjà prévu de punir :
- Power Wave puis course (ou saut) derrière : il attend que Kazuya saute (il le cueille) ou se fige en bouclier (il arrive sur lui sans risque). Quand Kazuya saute, échange perdu ou nul ; quand il reste au sol en bouclier, l'aerial de Terry arrive sur un bouclier et Terry se pose devant lui : prise (Gates of Hell).
- Immobile ou accroupi à sa distance : il attend que Kazuya bouge dans sa portée pour taper le mouvement (crouch dash au contact, recul vers le bord : Burn Knuckle).
- Bouclier levé sans être frappé : il invite Kazuya à taper dedans ; deux coups sur ce bouclier, deux punitions hors bouclier.
- Sous pression ou après un combo, il sort par les airs : il devra se poser ; un pas de côté au moment de son aerial, et la pose se punit.
- Il vient sur un Kazuya qui retombe pour taper son atterrissage : trop près, c'est lui qui se fait prendre à la pose.
- Kazuya au bord à haut pourcentage : il vient finir ; un bouclier tenu se fait attraper ; un petit recul AU MOMENT où il s'engage le fait rater (reculer AVANT lui donne une cible).
Kazuya gagne l'échange quand il ne donne pas la réponse attendue ; ce refus ne rapporte rien tout seul, il oblige Terry à son plan B, un engagement, et c'est cet engagement qui se punit. Même chose contre le bot : une partie de l'utilisateur montre Terry qui sort d'une prise en sautant, monte sur une plateforme, voit Kazuya le suivre pour punir son atterrissage, et redescend en Burn Knuckle sur lui.

Ce que le bot savait déjà lire : les habitudes par situation (rebord, tech, atterrissage, réponse à l'approche...), un « mode » lent (offensif, défensif, bait) et s'il fait semblant de venir. Ce qui manquait : son intention du moment, au moment où Kazuya choisit comment approcher. L'apprentissage de l'approche (v437) rangeait chaque façon d'approcher sous la situation du DÉBUT de la phase de neutral (souvent juste après un reset) et la jugeait sur qui touche le premier, parfois des secondes et plusieurs décisions plus tard.

Maintenant :
- **Son intention est lue sur son dernier quart de seconde de mouvement**, comme un joueur la lit : il vient, il recule, il danse (allers-retours), il attend (immobile, à sa distance), il saute vers moi, il saute ailleurs, il attend au bouclier. Elle doit tenir quelques frames pour changer.
- **Chaque façon d'approcher est jugée sur ce qui la suit** (le premier coup qui tombe dans les 100 frames : réussie si Kazuya touche, ratée s'il est touché, rien sinon ; un nouveau choix remplace le précédent) et rangée sous « distance / ce qu'il faisait au moment du choix ». Le tirage apprend donc, contre ce joueur, ce qui marche quand il vient, quand il attend, quand il danse...
- **Les bases partent de cette lecture** (multipliées aux bases par type de perso de la v438, puis corrigées par l'apprentissage) : quand il vient, ne pas courir dans son coup (moins de CDC, plus de danse et de recul) ; quand il saute vers Kazuya, rester au sol et jamais de fair dans son aerial ; quand il attend au bouclier, pas d'aerial dessus ; quand il recule, prendre le terrain au sol. Le coin garde ses bases ; le CDC et la danse gardent toujours une chance.

Le journal le dit à chaque choix : « approche : replacement en dansant (il vient ; base : Terry ; appris dans « décision neutral mi-distance / il vient » : CDC enchaînés 0/3, replacement en dansant 2/2...) », et en fin de partie : « APPROCHES DE LA PARTIE, PAR CE QU'IL FAISAIT AU MOMENT DU CHOIX ». Les résultats d'approche rangés à l'ancienne restent dans le fichier appris mais ne servent plus à ce choix. Contre le CPU, rangé à part.

Pas encore fait (vu dans la même relecture) : au rebord, le bot attend en bouclier près du bord pendant que l'adversaire est pendu ; le lâcher de rebord + aerial tombe dans le relâchement du bouclier (session 283).

Banc : 362 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : chaque intention lue sur un mouvement simulé, une volte-face n'est pas une danse ; une décision jugée par le coup qui suit, rien hors de la fenêtre, le dernier choix seulement ; les bases selon l'intention ; un CDC puni quand il attend ne touche pas le choix quand il vient).

## v440

Retour de l'utilisateur (Terry) sur la lecture du Power Wave : « le Power Wave, c'est pour forcer une action, et après je la regarde pour la punir la fois d'après ». La vague n'est donc pas seulement une question posée maintenant : c'est une prise d'information, et la réponse de Kazuya est ce qu'il punit à la vague suivante.

Or le bot répondait toujours pareil depuis la v436 : accroupi, puis bouclier levé à l'arrivée. Une réponse fixe, vue une fois, se punit à chaque vague suivante (venir sur le bouclier).

Maintenant, une réponse par vague, tirée entre :
- le bouclier (comme avant, toujours calé sur l'arrivée) ;
- l'esquive sur place, décidée quand la vague arrive entre délai + 5 et délai + 10 frames : intangible à son passage, Kazuya est libre juste après, sans rien à lâcher.
La réponse jouée la dernière fois pèse 0,35 fois moins ; chaque réponse est jugée sur ce qui la suit (le premier coup qui tombe dans les 100 frames) et apprise contre ce joueur, près ou loin de lui : s'il punit les boucliers, l'esquive prend le dessus, et l'inverse. Le saut reste exclu (Crack Shoot, v243 / v371). Le journal le dit : « son Power Wave : vague : esquive sur place (la dernière fois : bouclier ; appris dans « décision vague / près » : 2/3) ».

Banc : 364 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : les deux réponses sortent, celle de la dernière fois recule, des boucliers punis font passer l'esquive devant sans retirer le bouclier ; l'esquive calée sur l'arrivée, avec ou sans délai).

## v441

Retour de l'utilisateur après des parties en ligne (v437) : « il se fait trop punir pour ses recos ».

Ce que montre le journal de la partie détaillée (en ligne, contre un Byleth) : quand Kazuya est envoyé loin, il revient toujours de la même façon. Il fait son double saut tôt, dérive, puis lance l'up B au premier endroit où il porte, à 53 du bord et 41 sous le rebord, stick à fond vers la scène. La « façon » tirée au début du retour (rebord bas, double saut tout de suite, up B au plus bas) ne change rien à ce trajet de loin. Il a été touché trois fois exactement là, par le même coup, et une fois de plus en arrivant au rebord par en dessous.

La lecture : celui qui garde le bord n'a pas besoin de réagir à l'up B de Kazuya, lent et en ligne droite. Il regarde où et quand Kazuya arrive, puis il se place et lance son coup à cet endroit la fois d'après. C'est la même chose que la vague (v440) : une réponse fixe se fait voir, puis punir.

Maintenant, à chaque retour, le moment de l'up B est tiré :
- « dès qu'il porte » : comme avant ;
- « au plus bas » : de loin, l'up B attend d'être à 80 % de sa montée sous le rebord ; près du bord, à 98 %. Kazuya arrive plus tard et plus près du mur.

Le moment joué la dernière fois pèse 0,35 fois moins. Chaque retour est appris contre ce joueur, de loin ou de près : il est réussi si Kazuya arrive au rebord ou se pose sans avoir été touché, raté s'il est touché ou meurt. Le verdict attend jusqu'à 400 frames, un retour de loin étant long. Le journal le dit : « recovery : retour : up B au plus bas (la dernière fois : dès qu'il porte ; appris dans « décision retour / loin » : 2/3, cette partie 1/1) ».

Ce qui n'est pas changé : le retour reste au rebord (pas d'arrivée haute sur la scène, demandé en v202 / v310). Les autres parties en ligne de la session (Joker, Link, Ken, Luigi, un second Byleth) n'ont pas de journal détaillé, celui de la session s'étant arrêté à sa taille limite.

Banc : 367 réussis, les 20 échecs connus, aucun nouveau (nouveaux tests : les deux moments sortent, celui de la dernière fois recule, un moment touché 3 fois sur 3 passe derrière sans disparaître ; de loin, l'up B « au plus bas » part plus bas ; un retour arrivé au rebord intact est réussi, touché en route il est raté).

## v442

Parties en ligne du 04/12 (flux en direct, v437) : Kazuya est touché hors de la scène pendant son retour, après avoir déjà utilisé son double saut. Il se retrouve à 108 du bord, à hauteur du rebord. L'up B « dernier recours » partait tout de suite : il montait dans le vide, finissait à 53 du bord, puis Kazuya tombait sous la scène et mourait à 98 %.

Maintenant, trop loin pour l'up B (55 du bord ou plus), Kazuya dérive vers la scène en tombant jusqu'à 85 % de la montée de l'up B sous le rebord. L'up B part ensuite : la distance gagnée pendant la chute s'ajoute à celle de l'up B.

Banc : 368 réussis, les 20 échecs connus, aucun nouveau (nouveau test : trop loin, l'up B attend le plus bas ; à portée, rien ne change).

## v443

Retour de l'utilisateur après des parties en ligne : « c'est n'importe quoi ». Trace de la session 291 (v437), contre Terry : de 68 à 147 %, Kazuya prend le Power Wave 17 fois de suite. Terry est immobile au même endroit et le relance toutes les ~48 frames.

Chaque fois, c'est le même échange :
- Terry commence sa vague (sa frame 1) ;
- le bot lance au même moment une « approche en crouch dash » vers lui, à environ 43 de distance ;
- la vague est vue 8 frames plus tard et le bouclier est demandé, mais le crouch dash a déjà emporté Kazuya vers lui pendant ~18 frames ;
- il rentre dans la vague avant que le bouclier ne sorte.

La règle « pas de mouvement vers lui avant la vague » (v436) ne valait que dans les 14 frames d'avant le bouclier. Or à la frame 1 de la vague, l'arrivée est estimée à ~25 frames : l'approche passait. Terry n'avait rien à lire de plus. Kazuya venait vers lui à chaque vague, et la vague répondait toute seule.

Maintenant, pendant toute la vague (arrivée estimée à moins de 60 frames), aucun mouvement vers lui ne part : Kazuya l'attend accroupi, puis bouclier ou esquive sur place à l'arrivée (v440). Plus tard dans la même partie, la vague était bien bloquée quand Kazuya n'avançait pas : c'est l'approche lancée au mauvais moment qui la rendait gratuite.

Banc : 369 réussis, les 20 échecs connus, aucun nouveau (nouveau test : le cas de la session 291, hors de l'ancienne fenêtre, est couvert ; vagues lancées de 43 à 90).

## v444

Demande de l'utilisateur : un bot « moins algorithmique, plus réseau de neurones ». Jusqu'ici, tout ce que le bot sait de l'adversaire est écrit à la main. Première étape : un vrai réseau de neurones qui apprend seul ce que l'adversaire va faire.

**Ce qu'il apprend.** À partir de la situation, il prédit l'action que l'adversaire lance dans les 20 frames qui suivent (ou « rien »). La situation, ce sont les positions, les vitesses, ce que chacun fait, le % de l'adversaire et les trois dernières actions de l'adversaire. Il y a 15 actions possibles : avance, recule, saut, bouclier, esquive, grab, attaque au sol, aérien, chacun des quatre spéciaux, action au rebord, s'accroupit. Rien n'y est écrit sur un perso : il apprend des parties.

**Comment.**
- `src/brain/reseau.rs` définit ce que le réseau voit (familles de statuts, actions, mémoire, 121 entrées) et fait le calcul : deux couches de 32 neurones, environ 5 000 multiplications toutes les 3 frames.
- L'outil qui fabrique les exemples (`export_reseau`, dans les tests de l'hôte) et le bot en partie appellent les mêmes fonctions : ce qui est appris est exactement ce qui sera vu.
- L'entraînement se fait sur le PC (`tools/reseau/entrainer.py`, numpy seul). Une session sur cinq est mise de côté pour l'examen.
- Les poids (`src/brain/reseau_poids.txt`) sont compilés dans le bot. Ils contiennent trois exemples de contrôle : le test vérifie que le bot retrouve les probabilités de l'entraînement.

**Premier entraînement.** 22 753 exemples tirés des traces gardées sur le PC (25 sessions, dont 7 000 exemples contre Terry). Sur les sessions jamais vues :
- ses probabilités sont meilleures que la référence sans réseau (l'action la plus fréquente selon ce que fait l'adversaire à cet instant) : perte 1,60 contre 1,75 en tout, 1,83 contre 2,02 contre Terry ;
- sa réponse la plus probable n'est juste qu'aussi souvent que la référence (51 % contre 50 % ; « rien » domine) ;
- il voit venir environ 10 % des actions lancées, la référence aucune.

C'est peu de données. Un réseau plus gros apprenait par cœur et faisait moins bien que la référence ; d'où le petit réseau très régularisé.

**Plus de données.** La trace ne garde que les ~12 dernières minutes des 2 dernières sessions. Le bot écrit maintenant en plus des « données » compactes : une frame sur 3, les deux combattants seulement, des parties entières, gardées pour les 40 dernières sessions (`donnees/d<session>_<n>.txt`, environ 8 Mo par heure). `./bot.sh donnees` les récupère.

**Pour l'instant, il observe.** Il prédit, puis se note sur ce que l'adversaire lance vraiment. La note s'affiche dans chaque bilan de partie, à côté de celle de la référence. Aucune décision ne s'en sert encore : il faut d'abord voir, en partie, s'il prédit juste. Ensuite :
- le réentraîner sur les parties entières contre l'utilisateur ;
- s'en servir pour décider : le risque de chaque option, et un deuxième réseau qui juge les choix de Kazuya.

## v445

Remarque de l'utilisateur : la prédiction doit dépendre de l'adversaire (ses habitudes), mais garder une forme d'universalité par matchup. Le réseau a maintenant trois niveaux :

1. **Universel** : le réseau de la v444, appris sur tous les adversaires. Ce que font les joueurs en général dans chaque situation.
2. **Perso (matchup)** : une correction de la dernière couche par perso, apprise sur tous les joueurs de ce perso. Sur PC pour les persos assez vus (Terry 7 016 exemples, Mythra 1 285, Lucina 374, Link 334), puis en partie, lentement (5 fois moins vite que le joueur), contre tout humain qui le joue. Elle est rappelée vers la couche du PC. Un perso jamais vu : réseau universel seul.
3. **Joueur** : une correction de la même forme, à zéro au départ. Elle apprend pendant la partie : chaque prédiction, une fois sa réponse connue (jusqu'à 20 frames plus tard), corrige la couche. Elle est gardée d'une partie à l'autre dans `learned/reseau_joueur_<perso>.txt` (`joueur_en_ligne_<perso>` en ligne, comme les fiches d'habitudes) et rappelée doucement vers zéro.

Contre le CPU, rien n'est appris : ce ne sont pas des habitudes de joueur.

**Mesure sur les sessions jamais vues, contre Terry** (perte, plus bas = mieux) :
- universel seul : 1,826 ;
- avec la couche Terry : 1,801 ;
- avec en plus la couche joueur apprise en partie : 1,731.

Chaque session de l'examen repart d'une couche joueur à zéro. D'une session à l'autre, elle reste ce qui a été appris.

Piège évité : une première mesure apprenait chaque exemple tout de suite. Elle donnait 1,26, mais c'était faux. Les exemples voisins (toutes les 3 frames) ont la même réponse : le réseau apprenait la réponse avant qu'elle soit connue. Avec le délai réel, c'est 1,73. Une vitesse d'apprentissage trop forte fait pire que sans couche joueur (2,19) ; la vitesse retenue (0,006) est la meilleure mesurée.

Le bilan de partie donne maintenant aussi la perte du réseau universel seul et celle avec les couches perso et joueur : on voit en partie si l'adaptation aide.

## v446

Précision de l'utilisateur : le but n'est pas de le battre lui, mais de battre tous les Terry. Il est le partenaire d'entraînement ; ce que le bot apprend contre lui doit servir contre les autres.

**Hors ligne, le partenaire.** Sa couche joueur est gardée d'une partie à l'autre. Elle absorbe ce qui est à lui. La couche Terry n'apprend de lui que lentement : 0,05 fois la vitesse de la couche joueur (0,2 en v445). Il est un Terry parmi d'autres.

**En ligne, un inconnu.** Sa couche joueur part de zéro. Elle s'adapte pendant le set (ce que font les pros d'un match à l'autre), mais n'est jamais gardée : le suivant est un autre joueur. Elle repart de zéro quand le perso d'en face change. La couche Terry apprend de chaque inconnu à 0,2 fois la vitesse : chaque Terry rencontré enrichit le matchup.

**Couche Terry sur PC.** Dans son apprentissage, chaque session pèse autant : une longue soirée contre le même joueur ne fait plus la couche à elle seule.

Mesure sur « un Terry jamais vu » : chaque session Terry est tour à tour mise de côté, et la couche Terry est apprise sur les autres. Résultat (perte) :
- universel : 1,513 ;
- avec la couche Terry apprise ailleurs : 1,483 ;
- avec en plus l'adaptation pendant la partie : 1,451.

La couche Terry se transfère donc à une session qu'elle n'a pas vue. Limite : presque toutes les sessions Terry sont probablement contre le partenaire. La vraie généralité viendra des parties en ligne contre d'autres Terry, désormais enregistrées en entier.

## v447

Demande : « corrige les Ferps ». Journal en direct de la partie en ligne en cours, f2833 : EWGF à 31 % sur une scène dont les plateformes sont à y29 (x62..97 et x-97..-62). La décision regarde où il retombe selon trois DI possibles :
- DI -0,6 : il croise la hauteur de la plateforme à x105, hors de la plateforme ;
- DI 0 et DI +0,6 : à x94 et x83, dessus.

La Ferps exige les trois DI dessus (v400), donc « combo normal ». Sa vraie DI, lue à sa sortie : in. Il s'est posé sur la plateforme, à x72. Kazuya est resté au sol dessous ; l'uair suivant frappait sous la plateforme.

La v433 avait prévu ce cas : à sa sortie de paralysie, sa vraie trajectoire est lue, et si elle le pose sur une plateforme, la Ferps part (quelques frames plus tard). Mais cette lecture était coupée dès qu'il y avait du délai (« elle arriverait après lui »). En ligne, il ne restait que la règle des trois DI. C'est une règle à part pour le jeu en ligne, ce qui va contre la consigne d'un seul bot.

Maintenant, la lecture à sa sortie vaut aussi avec du délai. Kazuya se pose quelques frames plus tard, sur son tech ou son relevé : c'est toujours la plateforme et le tech chase, au lieu de rester dessous. La séquence refuse toujours un départ de plus de 8 frames de retard.

Le deuxième EWGF de la partie (f3132) avait une vraie DI out : il est parti hors de la plateforme. Ce cas reste « pas de Ferps ».
