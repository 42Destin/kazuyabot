# kazuyabot

Un bot qui joue **Kazuya** dans *Super Smash Bros. Ultimate*, directement sur la Switch.

C'est un plugin [Skyline](https://github.com/skyline-dev/skyline) écrit en Rust. Il lit l'état du jeu à chaque frame
(positions, vitesses, animations, hitstun, % des deux joueurs) et répond par des **inputs de manette**, comme un joueur :
il ne modifie ni les coups, ni les dégâts, ni la physique du jeu.

> **Ce bot ne marche pas en ligne.** Si tu lances une partie en ligne contre un joueur, il le voit au délai des inputs
> (mesuré pendant le décompte) et il n'envoie plus rien : tu te retrouves avec la manette, à jouer toi-même. Inutile
> d'essayer, ce n'est pas un bug. Il joue seulement hors ligne, contre le CPU et en entraînement.

> **État du projet : expérimental.** Le bot est développé et mesuré surtout contre Terry. Il sait faire les combos de
> Kazuya au labo, mais il perd encore contre un bon joueur. Rien ici n'est un produit fini.

## Ce qu'il sait faire

- **Les inputs de Kazuya** : Electric Wind God Fist à la frame près, crouch dash, crouch dash cancel, wavedash, et tous
  les coups à commande. Chaque input envoyé est vérifié dans le jeu (« le coup prévu est-il sorti ? ») et sa fiabilité
  est mesurée.
- **Les combos** : EWGF > nair > EWGF, les 0 to death (down throw > EWGF > nair > EWGF > nair > side B > sature >
  tsunami > EWGF > up smash), l'infini au crouch jab, la Ferps tech et le Wind God Step sur plateforme. La suite d'un
  combo est choisie selon le hitstun réellement lu dans le jeu et la DI de l'adversaire, lue sur sa trajectoire.
- **89 personnages** : poids, vitesse de chute, frame d'échappement la plus rapide, et quelles suites marchent sur qui
  (données de la communauté Kazuya). Les coups de chaque adversaire (startup, frames actives, dégâts, angle) sont
  extraits des scripts du jeu.
- **La défense** : bouclier et parry à la frame, punitions hors bouclier, DI et SDI, tech, recovery variée, ledgetrap et
  edgeguard.
- **Un labo automatique** : en mode entraînement, le bot répète ses routes tout seul, à chaque %, range les résultats
  par DI de l'adversaire et garde ce qui marche.
- **Un journal et une « boîte noire »** : chaque décision est écrite avec sa raison, et une trace image par image
  (position, statut, inputs envoyés) permet de rejouer n'importe quelle séquence dans un test.

## Ce qu'il ne fait pas

- Il ne joue que Kazuya.
- Il ne lit pas la manette de l'adversaire : seulement ce qui est visible dans l'état du jeu.
- Il ne triche pas sur le jeu lui-même : tout passe par des inputs de manette, avec les mêmes contraintes qu'un joueur
  (délai des inputs en ligne compris).

## À propos du jeu en ligne

Faire jouer un bot contre des gens qui ne le savent pas, c'est de la triche. Ce projet est fait pour l'entraînement
et le labo.

La version publiée ici ne joue pas en ligne : contre un joueur, dès qu'elle mesure du délai d'inputs (une partie en
ligne), elle n'envoie plus rien et te laisse la manette. Hors ligne, contre le CPU et en entraînement, elle joue
normalement (y compris avec le délai simulé, qui sert à travailler les timings).

## Matériel et logiciels nécessaires

- Une Switch avec un custom firmware (Atmosphère) et *Super Smash Bros. Ultimate*.
- [Skyline](https://github.com/skyline-dev/skyline) et [ARCropolis](https://github.com/Raytwo/ARCropolis) installés.
- Un PC sous Linux avec [Rust](https://rustup.rs) et `cargo-skyline` pour compiler.
- Facultatif : `sys-ftpd-light` sur la Switch pour installer le bot et récupérer les journaux par le Wi-Fi.

## Compilation et installation

```bash
./build.sh
```

Le script installe Rust et `cargo-skyline` s'ils manquent, puis compile. Le plugin produit est
`target/aarch64-skyline-switch/release/libkazuyabot.nro`. Il se copie sur la carte SD dans :

```
atmosphere/contents/01006A800016E000/romfs/skyline/plugins/
```

`./bot.sh maj` compile et envoie le plugin en une commande (câble USB en MTP, ou FTP par le Wi-Fi). Les réglages
propres à ta console (adresse de la Switch, identifiants FTP) restent dans des fichiers locaux qui ne sont pas dans le
dépôt. Après une mise à jour, ferme complètement le jeu avant de le relancer : la version chargée s'affiche au démarrage.

## Utilisation

Le bot prend la manette du joueur qui choisit Kazuya.

| Raccourci | Effet |
|---|---|
| ZR + X tenus 0,5 s | bot allumé / éteint |
| ZR seul (appui court, en entraînement) | labo allumé / éteint |
| bouclier + croix gauche tenus | mode automatique (il enchaîne les parties) allumé / éteint |
| bouclier + saut + croix droite | labo allumé / éteint |
| bouclier + saut + croix haut (labo allumé) | change le travail du labo |

### Les travaux du labo

| Mode | Travail |
|---|---|
| COMBOS | toutes les routes, à plusieurs % |
| INFINI | l'infini au crouch jab (crouch jab > crouch dash cancel > crouch jab) |
| NAIR | toutes les routes du nair, visée du spike apprise |
| NUIT | tout, en boucle, pour une nuit entière |
| ROUTES PAR DI | les routes du nair à chaque %, résultats rangés par DI de l'adversaire |
| WIND GOD STEP | sur une plateforme : sature > crouch dash hors de la plateforme > nair en descendant |

## Comment ça marche

À chaque frame, le plugin lit l'état des deux combattants, puis le « cerveau » décide dans cet ordre :

1. **Survie et recovery** : hors de la scène, revenir passe avant tout.
2. **Combo en cours** : la suite prévue, recalée sur le hitstun et la trajectoire réels.
3. **Défense** : un coup arrive (frame connue par les scripts du jeu) : parry, bouclier, esquive, ou un coup plus rapide.
4. **Punition** : l'adversaire est dans son lag : le coup le plus rentable qui arrive à temps.
5. **Neutral** : placement, feintes, engagements, selon ce que l'adversaire a déjà montré.

Un **planificateur** simule la physique du jeu (knockback, hitstun, gravité, DI) pour choisir chaque coup, et le bot
**corrige ses propres prévisions** avec ce qu'il mesure : portée réelle des coups, enchaînements qui ratent en vrai,
habitudes de l'adversaire.

### Organisation du code

| Dossier | Contenu |
|---|---|
| `src/` | le plugin : lecture de l'état du jeu, envoi des inputs, journal, enchaînement des parties |
| `src/brain/` | le cerveau commun : physique, planificateur, parry, DI, modèle de l'adversaire, scènes, base des coups des 89 personnages |
| `src/brain/kz/` | Kazuya : ses coups, ses inputs, ses routes, la décision frame par frame, le labo |
| `matchups/` | une fiche par personnage adverse |
| `tools/` | générateurs (base des coups, fiches), banc de tests sur PC |

### Tests sur PC

La logique du bot se teste sans la console : des séquences relevées dans les traces sont rejouées frame par frame.

```bash
cd tools/sim_check/app && cargo test --release
```

Une vingtaine de tests anciens échouent encore et servent de référence connue ; un nouvel échec est une régression.

## Suivre le développement

- [JOURNAL.md](JOURNAL.md) : une section par version, avec ce qui a été mesuré et ce qui a changé.
- [MATCHUP_TERRY.md](MATCHUP_TERRY.md) : les points du matchup contre Terry et leur état.

## Sources et remerciements

- [Skyline](https://github.com/skyline-dev/skyline), [skyline-rs](https://github.com/ultimate-research/skyline-rs),
  [skyline-smash](https://github.com/ultimate-research/skyline-smash) et
  [smashline](https://github.com/HDR-Development/smashline).
- [Dragdown Wiki](https://dragdown.wiki/wiki/SSBU/Kazuya) pour les routes de combo de Kazuya.
- [kazuyamishima.com](https://kazuyamishima.com) pour les données par personnage.
- [Ultimate Frame Data](https://ultimateframedata.com) pour les statistiques des personnages.

## Licence

Aucune licence n'est encore choisie : tous droits réservés pour l'instant.

*Super Smash Bros. Ultimate* et Kazuya appartiennent à leurs ayants droit ; ce projet n'est affilié ni à Nintendo ni à
Bandai Namco.
