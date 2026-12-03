# Revue des règles du bot (v249)

## Ordre des décisions (à chaque frame, play.rs `decide`)

1. Suite du Gates of Hell (laser), puis la **macro du confirm** (DGF / Devil Fist > sature >
   tsunami > EWGF > up smash ou up B) : elle passe avant TOUT le reste, même la survie.
2. Survie (DI, SDI, tech, respawn), recovery, prise tenue, défense contre les grappins et les
   projectiles urgents.
3. Bouclier tenu tant que son coup est actif. Il tombe dès qu'il est posé et n'attaque plus (v241).
4. Ferps en cours (sa DI vérifiée avant le double saut), tech raté > crouch jab > EWGF.
5. Mouvements en cours (crouch dash, wavedash), plan en cours revérifié.
6. Paralysie de l'EWGF : la suite est préparée pendant sa paralysie :
   - EWGF d'ouverture de 0 à 13 % : crouch jab > infini ;
   - EWGF qui l'envoie sur une plateforme : la Ferps (avant toute suite qui ne tue pas) ;
   - sinon, les routes maîtrisées puis la recherche.
7. Lui en hitstun : up smash qui tue, macro du confirm, infini après un crouch jab, routes
   maîtrisées, suite à l'atterrissage, recherche à 3 coups. Ensuite seulement, les solutions de
   secours (corrigées en v249, voir plus bas).
8. Punitions (fin de lag, relevés, techs, airdodges), anti-air, ledgetrap, edgeguard, neutral.

## Règles corrigées

| Règle | Problème | Correction |
|---|---|---|
| Footstool de secours (v73, v210) | EWGF à 0 % : rien de « true » à la fin de la paralysie (lui 36 plus haut), donc footstool au lieu du crouch jab | v249 : EWGF à bas % : Kazuya passe sous lui et crouch jab à l'atterrissage, puis infini. Footstool seulement dès 50 % |
| Crouch jab après l'EWGF (v210, v213) | « dans les 16 frames » et « lui au sol » : jamais vrai à 0 % | gardées pour la recherche, mais le secours ci-dessus prend le relais |
| Heaven's Door (v241) | le filtre était après la branche des prises : jamais appliqué | v247 : dans la branche des prises |
| EWGF > jab (route bonus) | jab prévu 33 frames plus tard sur lui en l'air | v247 : interdit après l'EWGF sauf kill |
| Ferps seulement sans autre suite | Town and City : pas de Ferps | v247 : la Ferps passe avant toute suite qui ne tue pas |
| EWGF en marche fait accroupi | sorti en sature 5 fois (match 183) | v249 : input accroupi si Kazuya est accroupi, attente pendant le relevé d'accroupi |
| Bair, dsmash, jab après l'EWGF | combos perdus | v241-v247 : interdits sauf kill |

## Règles vérifiées et gardées

- Nair après l'EWGF : en descendant, le poing (spike), en dash + saut complet (ton geste).
- Up smash après l'EWGF : sur sa chute (DI comprise), depuis un dash si besoin. Sur une plateforme
  ou s'il part dehors : saut > up B.
- Dragon uppercut, up B, Heaven's Door : seulement s'ils tuent.
- Suites hors des routes des bons joueurs : seulement si elles tuent.

## Macros : état

- Confirm (matchs 180 et 181) : Devil Fist > sature > tsunami > EWGF enchaînés. Le tsunami sort
  à la première frame libre (input vérifié relancé toutes les 3 frames).
- Ferps : ta démo frame par frame. Hauteur du double saut par map, DI vérifiée avant le double
  saut, couverture du tech / roll en side B direct.

## Passe v327 : contradictions corrigées

| Règle | Contradiction | Correction |
|---|---|---|
| Fair au rebord après dthrow > EWGF (v318) | demandé au planificateur, refusé par les routes (EWGF > fair interdit) puis par le verrou « pas d'aerial après l'EWGF » (v206) : Kazuya ne faisait RIEN | autorisé près du rebord (routes), et le verrou le laisse passer |
| Side B > sature (macro du confirm) | la macro le joue, mais le planificateur l'interdisait (Devil Fist > seulement nair / fair) dès qu'il reprenait la main | Devil Fist > sature / DGF / EWGF permis sur lui au sol |
| Après la Ferps : side B sous 80 %, utilt au-dessus (v217, v222) | contraire à « toujours instant DGF » | bonus au DGF à tous les % ; roll vers Kazuya : DGF puis side B |
| Tech raté : crouch jab ou attente une fois sur deux (v292) | contraire à « sur no tech, instant DGF » | DGF instant partout ; crouch jab seulement si le DGF ne passe pas |
| Footstool au labo (v326) | au labo dès qu'il « valait plus » qu'un combo, en match seulement sans combo | même règle partout : seulement sans combo |
| Up smash après l'EWGF (v325) | macro (suivi de DI) contre up smash calculé d'avance par les routes | toujours la macro |
