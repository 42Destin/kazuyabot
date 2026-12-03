#!/usr/bin/env python3
"""Génère matchups/*.toml et src/brain/roster.rs.

Physique (poids, gravité, chute) : ultimateframedata.com/stats.
Style (portée, projectile, recovery) : valeurs générales par archétype, à affiner.
"""
import json
import os
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# fichier, nom affiché, FIGHTER_KIND_*, poids, gravité, chute
STATS = """mario,Mario,MARIO,98,0.087,1.5
donkey,Donkey Kong,DONKEY,127,0.085,1.63
link,Link,LINK,104,0.096,1.6
samus,Samus,SAMUS,108,0.075,1.33
samusd,Dark Samus,SAMUSD,108,0.075,1.33
yoshi,Yoshi,YOSHI,104,0.08,1.29
kirby,Kirby,KIRBY,79,0.064,1.23
fox,Fox,FOX,77,0.23,2.1
pikachu,Pikachu,PIKACHU,79,0.095,1.55
luigi,Luigi,LUIGI,97,0.083,1.32
ness,Ness,NESS,94,0.077,1.31
captain,Captain Falcon,CAPTAIN,104,0.12,1.865
purin,Jigglypuff,PURIN,68,0.053,0.98
peach,Peach,PEACH,89,0.07,1.19
daisy,Daisy,DAISY,89,0.07,1.19
bowser,Bowser,KOOPA,135,0.125,1.77
iceclimbers,Ice Climbers,POPO,92,0.082,1.3
sheik,Sheik,SHEIK,78,0.15,1.75
zelda,Zelda,ZELDA,85,0.071,1.35
mariod,Dr. Mario,MARIOD,98,0.087,1.5
pichu,Pichu,PICHU,62,0.14,1.9
falco,Falco,FALCO,82,0.13,1.8
marth,Marth,MARTH,90,0.075,1.58
lucina,Lucina,LUCINA,90,0.075,1.58
younglink,Young Link,YOUNGLINK,88,0.096,1.8
ganon,Ganondorf,GANON,118,0.108,1.65
mewtwo,Mewtwo,MEWTWO,79,0.082,1.55
roy,Roy,ROY,95,0.114,1.8
chrom,Chrom,CHROM,95,0.114,1.8
gamewatch,Mr. Game & Watch,GAMEWATCH,75,0.08,1.24
metaknight,Meta Knight,METAKNIGHT,80,0.11,1.66
pit,Pit,PIT,96,0.081,1.48
pitb,Dark Pit,PITB,96,0.081,1.48
szerosuit,Zero Suit Samus,SZEROSUIT,80,0.12,1.7
wario,Wario,WARIO,107,0.107,1.61
snake,Snake,SNAKE,106,0.08,1.73
ike,Ike,IKE,107,0.092,1.65
squirtle,Squirtle,PZENIGAME,75,0.128,1.35
ivysaur,Ivysaur,PFUSHIGISOU,96,0.082,1.38
charizard,Charizard,PLIZARDON,116,0.11,1.52
diddy,Diddy Kong,DIDDY,90,0.125,1.75
lucas,Lucas,LUCAS,94,0.09,1.37
sonic,Sonic,SONIC,86,0.09,1.65
dedede,King Dedede,DEDEDE,127,0.097,1.95
olimar,Olimar,PIKMIN,79,0.068,1.35
lucario,Lucario,LUCARIO,92,0.084,1.68
rob,R.O.B.,ROBOT,106,0.09,1.6
toonlink,Toon Link,TOONLINK,91,0.081,1.38
wolf,Wolf,WOLF,92,0.13,1.8
villager,Villager,MURABITO,92,0.078,1.32
megaman,Mega Man,ROCKMAN,102,0.107,1.8
wiifit,Wii Fit Trainer,WIIFIT,96,0.09,1.3
rosalina,Rosalina,ROSETTA,82,0.062,1.2
littlemac,Little Mac,LITTLEMAC,87,0.09,1.95
greninja,Greninja,GEKKOUGA,88,0.18,1.85
miibrawler,Mii Brawler,MIIFIGHTER,94,0.192,1.91
miisword,Mii Swordfighter,MIISWORDSMAN,100,0.106,1.55
miigunner,Mii Gunner,MIIGUNNER,104,0.098,1.45
palutena,Palutena,PALUTENA,91,0.12,1.55
pacman,Pac-Man,PACMAN,95,0.072,1.35
robin,Robin,REFLET,95,0.089,1.5
shulk,Shulk,SHULK,97,0.098,1.58
bowserjr,Bowser Jr.,KOOPAJR,108,0.092,1.65
duckhunt,Duck Hunt,DUCKHUNT,86,0.076,1.65
ryu,Ryu,RYU,103,0.12,1.6
ken,Ken,KEN,103,0.12,1.6
cloud,Cloud,CLOUD,100,0.098,1.68
corrin,Corrin,KAMUI,98,0.092,1.65
bayonetta,Bayonetta,BAYONETTA,81,0.12,1.77
inkling,Inkling,INKLING,94,0.087,1.58
ridley,Ridley,RIDLEY,107,0.09,1.78
simon,Simon,SIMON,107,0.085,1.85
richter,Richter,RICHTER,107,0.085,1.85
krool,King K. Rool,KROOL,133,0.105,1.7
isabelle,Isabelle,SHIZUE,88,0.07,1.3
incineroar,Incineroar,GAOGAEN,116,0.126,1.76
plant,Piranha Plant,PACKUN,112,0.14,1.95
joker,Joker,JACK,93,0.127,1.63
hero,Hero,BRAVE,101,0.094,1.57
banjo,Banjo & Kazooie,BUDDY,106,0.11,1.76
terry,Terry,DOLLY,108,0.09,1.48
byleth,Byleth,MASTER,97,0.089,1.6
minmin,Min Min,TANTAN,104,0.11,1.52
steve,Steve,PICKEL,92,0.07,1.42
sephiroth,Sephiroth,EDGE,79,0.108,1.84
pyra,Pyra,EFLAME,98,0.078,1.62
mythra,Mythra,ELIGHT,92,0.137,1.87
kazuya,Kazuya,DEMON,113,0.108,1.7
sora,Sora,TRAIL,85,0.064,1.44"""

PROJ = set("mario mariod luigi samus samusd link younglink toonlink pikachu pichu ness lucas fox falco wolf sheik zelda peach daisy bowserjr megaman villager isabelle olimar pacman robin duckhunt snake simon richter miigunner minmin hero banjo joker byleth greninja lucario mewtwo palutena pit pitb rosalina sora terry ryu ken cloud inkling ivysaur squirtle diddy krool dedede yoshi sephiroth plant ridley gamewatch wiifit szerosuit bayonetta corrin miisword".split())
SWORD = {"marth":30,"lucina":30,"roy":28,"chrom":29,"ike":32,"cloud":31,"shulk":34,"corrin":30,"byleth":36,"sephiroth":40,"pyra":31,"mythra":30,"hero":30,"link":30,"younglink":27,"toonlink":27,"miisword":29,"sora":28,"robin":28,"metaknight":26,"pit":26,"pitb":26,"minmin":45,"ridley":28,"krool":27,"simon":34,"richter":34,"kazuya":26}
# Vrais zoners : leur plan de jeu repose sur les projectiles / le camping.
ZONER = set("samus samusd link younglink toonlink simon richter snake villager isabelle megaman pacman duckhunt minmin miigunner hero robin olimar steve bowserjr palutena pit pitb peach daisy".split())
# Option hors bouclier la plus rapide (frame, option) : ultimateframedata.com, page de
# chaque perso (section Out of Shield). Echoes = perso de base. None = non vérifié.
OOS = {
 "mario": (3,"Up B"), "mariod": (3,"Up B"), "donkey": (7,"Up B (air)"), "link": (7,"Up B"), "samus": (4,"Up B"),
 "samusd": (4,"Up B"), "yoshi": (6,"Nair"), "kirby": (9,"Bair"), "fox": (6,"Down B (air)"), "pikachu": (6,"Nair"),
 "luigi": (6,"Nair"), "ness": (8,"Nair"), "captain": (10,"Nair/Uair"), "purin": (5,"Down B (air)"), "peach": (7,"Up B"),
 "daisy": (7,"Up B"), "bowser": (6,"Up B"), "sheik": (6,"Nair"), "zelda": (6,"Up B"), "pichu": (6,"Nair"),
 "falco": (6,"Nair"), "marth": (5,"Up B"), "lucina": (5,"Up B"), "younglink": (7,"Nair"), "ganon": (10,"Nair"),
 "mewtwo": (9,"Up smash"), "roy": (8,"Uair"), "chrom": (8,"Uair"), "gamewatch": (3,"Up B"), "metaknight": (7,"Dair"),
 "pit": (6,"Up smash"), "pitb": (6,"Up smash"), "szerosuit": (6,"Up B"), "wario": (6,"Up B"), "snake": (6,"Dair"),
 "ike": (10,"Bair"), "squirtle": (7,"Nair"), "ivysaur": (10,"Nair"), "charizard": (6,"Up smash"), "diddy": (4,"Z-drop banane"),
 "lucas": (10,"Nair/Uair"), "sonic": (4,"Up B (sans hitbox)"), "dedede": (10,"Nair"), "olimar": (10,"Nair/Fair"),
 "lucario": (7,"Dair"), "rob": (9,"Fair"), "toonlink": (6,"Up B"), "wolf": (9,"Down B (air)"), "villager": (6,"Nair"),
 "megaman": (7,"Bair"), "wiifit": (6,"Up B"), "rosalina": (8,"Up smash"), "littlemac": (3,"Up B"), "greninja": (8,"Bair"),
 "palutena": (8,"Nair"), "pacman": (4,"Up B"), "robin": (8,"Up B"), "shulk": (10,"Up B"), "bowserjr": (7,"Up smash"),
 "duckhunt": (9,"Nair/Uair"), "ryu": (6,"Up B"), "ken": (5,"Up B"), "cloud": (7,"Up B"), "corrin": (9,"Nair"),
 "bayonetta": (6,"Up B"), "inkling": (9,"Nair/Up smash"), "ridley": (11,"Nair"), "simon": (6,"Up B"), "richter": (6,"Up B"),
 "krool": (6,"Up smash"), "isabelle": (8,"Nair"), "incineroar": (8,"Nair"), "plant": (10,"Uair/Fair"), "joker": (8,"Uair"),
 "banjo": (9,"Up smash"), "terry": (7,"Nair"), "byleth": (9,"Nair/Up B"), "steve": (7,"Établi"), "sephiroth": (12,"Nair"),
 "mythra": (9,"Up smash"), "sora": (9,"Up B"), "iceclimbers": (9,"Nair"),
 # Calculés depuis les scripts du jeu (aerial + 3 de jump squat, usmash + 3, grab + 4).
 "hero": (9,"Uair (scripts du jeu ; up B non mesuré)"), "kazuya": (11,"Grab / uair (jumpsquat de 7 frames)"), "minmin": (10,"Uair (scripts du jeu ; up B non mesuré)"), "pyra": (14,"Nair/Fair (scripts du jeu ; up B non mesuré)"), "miibrawler": (6,"Nair (scripts du jeu ; up B non mesuré)"), "miisword": (13,"Nair/Bair (scripts du jeu ; up B non mesuré)"), "miigunner": (11,"Nair (scripts du jeu ; up B non mesuré)"),
}
# Contre : (spécial qui contre). Pages ultimateframedata + movesets connus.
COUNTER = {"peach":"n","daisy":"n","marth":"lw","lucina":"lw","roy":"lw","chrom":"lw","ike":"lw","greninja":"lw",
           "palutena":"lw","shulk":"lw","corrin":"lw","bayonetta":"lw","lucario":"lw","incineroar":"lw","joker":"lw",
           "krool":"lw","sora":"lw","littlemac":"lw"}
# Réflecteur / absorbeur (ice shot et blizzard reviennent ou sont absorbés).
REFLECT = set("mario mariod fox falco wolf ness lucas zelda mewtwo pit pitb gamewatch palutena rob krool joker villager isabelle".split())
# Command grab : rester en bouclier est puni.
CMD_GRAB = set("bowser ganon incineroar ridley kirby dedede yoshi wario isabelle".split())
# Encaisse les petits coups (Tough Guy de Bowser, ventre de K. Rool).
TOUGH = set("bowser krool".split())
TELEPORT = set("palutena zelda sheik mewtwo".split())
TETHER = set("samus samusd ivysaur olimar lucas joker byleth".split())
FLEX = set("peach daisy purin kirby metaknight rosalina pit pitb charizard rob diddy villager isabelle sora steve minmin inkling gamewatch pacman duckhunt snake hero bayonetta yoshi wario robin lucario greninja pikachu pichu dedede krool szerosuit ness wiifit miigunner banjo".split())
HITBOX_REC = set("mario mariod luigi marth lucina roy chrom ike cloud bowser donkey ryu ken terry kazuya pyra mythra link miibrawler incineroar littlemac ganon captain".split())
STRONG_JUGGLE = set("mario mariod luigi fox falco wolf sheik pikachu pichu palutena joker sephiroth cloud lucina marth roy chrom ken ryu terry kazuya zelda diddy megaman greninja".split())

rows = [l.split(",") for l in STATS.strip().splitlines()]
os.makedirs(os.path.join(ROOT, "matchups"), exist_ok=True)

# ---------------------------------------------------------------- kazuyamishima.com
DATA = os.path.join(ROOT, "tools", "data")
KM_IDS = """mario donkey_kong link samus dark_samus yoshi kirby fox pikachu luigi ness captain_falcon jigglypuff peach daisy bowser ice_climbers sheik zelda dr_mario pichu falco marth lucina young_link ganondorf mewtwo roy chrom gnw meta_knight pit dark_pit zss wario snake ike squirtle ivysaur charizard diddy_kong lucas sonic king_dedede olimar lucario rob toon_link wolf villager mega_man wii_fit_trainer rosalina little_mac greninja mii_brawler mii_sword mii_gunner palutena pac_man robin shulk bowser_jr duck_hunt ryu ken cloud corrin bayonetta inkling ridley simon richter king_k_rool isabelle incineroar piranha_plant joker hero banjo terry byleth min_min steve sephiroth pyra mythra kazuya sora""".split()
assert len(KM_IDS) == len(rows), (len(KM_IDS), len(rows))
KM_OF = {r[0]: k for r, k in zip(rows, KM_IDS)}

def num(v):
    v = v.strip()
    return -1 if v in ("-", "") else int(float(v))
def fnum(v):
    v = v.strip()
    return -1.0 if v in ("-", "") else float(v)

KM = {}
for line in open(os.path.join(DATA, "kazuyamishima.psv"), encoding="utf-8"):
    if line.startswith("#") or not line.strip():
        continue
    c = line.rstrip("\n").split("|")
    KM[c[0]] = dict(
        weight=float(c[1]), fall=float(c[2]), airdodge=num(c[3]), escape=num(c[4]), option=c[5].strip(), food=num(c[6]),
        dthrow=num(c[7]), nair=[num(x) for x in c[8].split(",")], trip=[num(x) for x in c[9].split(",")],
        cjab=num(c[10]), tsunami=num(c[11]), dgf=[num(x) for x in c[12].split(",")],
        enaird=[x.strip() for x in c[13].split(",")], block=[num(x) for x in c[14].split(",")],
        du=[num(x) for x in c[15].split(",")], rapid=[x.strip() for x in c[16].split(",")],
    )
FR = {}
for line in open(os.path.join(DATA, "kazuyamishima_notes_fr.txt"), encoding="utf-8"):
    if line.startswith("#") or "|||" not in line:
        continue
    en, fr = line.rstrip("\n").split("|||")
    FR[en.strip()] = fr.strip()
NOTES = {}
for line in open(os.path.join(DATA, "kazuyamishima_notes.txt"), encoding="utf-8"):
    if line.startswith("#") or ": " not in line:
        continue
    key, text = line.rstrip("\n").split(": ", 1)
    who, field = key.split(".", 1)
    NOTES.setdefault(who, []).append((field, FR.get(text.strip(), text.strip())))
missing = {t for v in NOTES.values() for _, t in v if t not in FR.values()}
assert not missing, missing

OPTION_FR = {"Airdodge": "airdodge", "D.Jump": "double saut (armure)", "Cyclone": "cyclone (down B)", "Rest": "repos (down B)",
             "Up-B": "up B", "Grenade": "grenade", "Change": "changement de Pokémon", "Whistle": "sifflet (down B)",
             "Lloid": "fusée Lloid", "Header": "header", "Feint Jump": "feint jump", "Trampoline": "trampoline", "Tome": "tome",
             "Can": "canette", "Focus": "focus (down B)", "Bats": "chauves-souris (esquive)", "PMLG": "PMLG", "Foresight": "Foresight (contre)"}
FIELD_FR = {"dthrow": "dthrow > EWGF", "nair": "nair > suite", "trip": "trip (dbtilt) > suite", "cjab": "crouch jab > EWGF",
            "tsunami": "tsunami kick > EWGF", "dgf": "DGF > fsmash", "dragonUpperOnLedge": "dragon uppercut au rebord",
            "rapidJabArmor": "rapid jab"}
def yn(v):
    return {1: "oui", 0: "NON", 2: "ça dépend"}.get(v, "pas de donnée")

# ---------------------------------------------------------------- plans de jeu
# Par perso : danger (ce qu'il faut respecter), neutral, edgeguard. Le reste de la fiche (punitions,
# combos, rebord) vient des données (kazuyamishima.com, ultimateframedata, archétype).
PLAN = {
 "mario": ("Combos très rapides (utilt, uair) et up B hors bouclier frame 3 ; la cape renvoie le Devil Blaster et retourne Kazuya au bord.", "Rester juste hors de son dash attack / fair et punir ses atterrissages : de près, il gagne les échanges de frames.", "Up B prévisible mais avec hitbox : couvrir le rebord ; le FLUDD peut te repousser hors scène."),
 "donkey": ("Grab cargo (cargo up throw qui tue), bair à longue portée, gros bouclier.", "Pas de gros commit sur son bouclier (cargo grab) ; whiff punish ses bairs au crouch dash > EWGF.", "Up B lent et horizontal, vulnérable par dessous : nair / dair hors scène."),
 "link": ("Bombes, boomerang et flèches ; nair et fair forts ; up B frame 7 hors bouclier.", "Crouch dash sous les flèches et le boomerang ; couper son camping en gagnant du terrain.", "Recovery courte (up B) : se placer au rebord ; ses bombes peuvent le faire remonter."),
 "samus": ("Zoning (charge shot, missiles), zair et nair pour garder la distance.", "Avancer par crouch dash (passe sous les missiles) ; punir un charge shot raté.", "Grappin et bombes pour gagner du temps : patience au rebord, punir sa remontée."),
 "samusd": ("Zoning (charge shot, missiles), zair et nair pour garder la distance.", "Avancer par crouch dash (passe sous les missiles) ; punir un charge shot raté.", "Grappin et bombes pour gagner du temps : patience au rebord, punir sa remontée."),
 "yoshi": ("Double saut avec armure, egg lay (prise), nair rapide ; dthrow > EWGF l'envoie sur la plateforme.", "Ne pas frapper dans son double saut armé : le punir à l'atterrissage.", "Pas d'up B pour remonter : un seul double saut ; s'il le grille, il est perdu."),
 "kirby": ("Petit et bas ; inhale (copie) ; plusieurs sauts.", "Ses coups ont peu de portée : rester juste hors de portée et whiff punish.", "Final Cutter (up B) prévisible : le couvrir au rebord."),
 "fox": ("Le plus rapide : dash attack, nair, uair qui tue, laser.", "Ne pas rester en bouclier contre ses multi-hits ; punir ses atterrissages et son dash attack.", "Fire Fox / Fox Illusion prévisibles : DU au rebord (2-frame), nair sous le rebord."),
 "pikachu": ("Petit et très rapide ; quick attack en mixup ; thunder jolt.", "Crouch dash sous les jolts ; il est petit : coups bas (EWGF).", "Quick attack dans deux directions : attendre au rebord plutôt que sortir."),
 "luigi": ("Grab tether (zair) et dthrow > up B qui tue ; cyclone hors bouclier.", "Ne pas se faire grab : il convertit tout depuis son grab ; il est lent horizontalement.", "Recovery courte et lente (cyclone, up B) : edgeguard agressif."),
 "ness": ("PK fire, bair qui tue, back throw qui tue près du bord.", "Ne pas se faire grab près du bord (back throw).", "PK thunder : frapper la boule ou Ness annule son retour."),
 "captain": ("Très rapide au sol, knee (fair) qui tue, combos au dthrow.", "Il approche vite : bouclier puis punir ses aerials mal espacés.", "Up B (grab) prévisible et lent : couvrir le rebord ; le DU au rebord fait souvent phantom (fiche)."),
 "purin": ("Repos (down B) qui tue tout de suite ; contrôle aérien, bair en mur.", "Ne pas sauter vers elle : elle gagne en l'air ; la punir au sol.", "Plusieurs sauts, recovery horizontale : très légère, un coup qui l'envoie loin suffit."),
 "peach": ("Flottement : aerials très sûres ; turnips ; Toad (contre sur son neutral B).", "Ne pas frapper son Toad ; crouch dash sous les turnips.", "Parapluie et flottement : difficile à edgeguarder, attendre au rebord."),
 "daisy": ("Flottement : aerials très sûres ; navets ; Toad (contre sur son neutral B).", "Ne pas frapper son Toad ; crouch dash sous les navets.", "Parapluie et flottement : difficile à edgeguarder, attendre au rebord."),
 "bowser": ("Encaisse les petits coups (Tough Guy) ; side B (prise) ; up B hors bouclier frame 6.", "Pas de jab ni de petits coups : EWGF et coups lourds ; l'EWGF au bouclier est -1 (fiche).", "Whirling Fortress (up B) horizontale : DU au rebord, coups par dessous."),
 "iceclimbers": ("Grabs et desyncs qui font très mal ; Nana séparée attaque à part.", "Séparer Nana de Popo : frapper Nana, punir Popo seul.", "Popo seul n'a presque plus de recovery : edgeguard."),
 "sheik": ("Frame data excellente, needles, bouncing fish, combos fair.", "Ne pas whiff près d'elle ; avancer sous les needles au crouch dash.", "Vanish (téléport) qui explose : couvrir le rebord sans rester juste au-dessus."),
 "zelda": ("Nayru's Love (réflecteur, hors bouclier), Phantom, smashs et lightning kick qui tuent tôt.", "Pas de Devil Blaster (réflecteur) ; la presser au sol.", "Farore's Wind (téléport) imprévisible : rester au centre du rebord."),
 "mariod": ("Comme Mario mais plus lourd et plus fort ; pilules ; up B hors bouclier frame 3.", "Rester juste hors de sa portée et punir ses atterrissages.", "Recovery plus courte que Mario : edgeguard agressif."),
 "pichu": ("Minuscule et très rapide ; ses coups électriques le blessent ; meurt très tôt.", "EWGF bas (il est petit) ; un seul coup fort le tue.", "Quick attack : se placer au rebord."),
 "falco": ("Laser qui arrête l'approche, dair qui spike, combos uair.", "Crouch dash sous les lasers ; punir ses atterrissages.", "Fire Bird lent et prévisible : DU au rebord, nair hors scène."),
 "marth": ("Tipper (bout de l'épée) qui tue ; contre (down B) ; up B frame 5 hors bouclier (frame 1 pour fuir un combo).", "Ne pas frapper son contre ; rester hors de son tipper et whiff punish au crouch dash.", "Up B vertical prévisible : couvrir le rebord, DU 2-frame possible."),
 "lucina": ("Épée aussi forte partout ; contre ; up B frame 5 hors bouclier (frame 1 pour fuir un combo).", "Ne pas frapper son contre ; rester hors de portée et whiff punish au crouch dash.", "Up B vertical prévisible : couvrir le rebord."),
 "younglink": ("Flèches enflammées, bombes, boomerang ; nair rapide.", "Crouch dash sous ses projectiles, ne pas sauter dedans.", "Up B court : edgeguard au rebord."),
 "ganon": ("Coups énormes mais lents ; side B (prise) ; up B (prise) hors bouclier.", "Le punir sur ses whiffs : il est lent ; ne pas lui donner de lecture gratuite.", "Recovery très faible : edgeguard agressif (nair, bair), DU au rebord."),
 "mewtwo": ("Shadow ball, Confusion (réflecteur) ; grande hurtbox mais légère.", "Grande hurtbox : combos faciles ; pas de Devil Blaster (Confusion).", "Téléport imprévisible : attendre au rebord."),
 "roy": ("Puissance à la base de l'épée ; contre ; très rapide.", "Ne pas rester collé à lui (base de l'épée) ; respecter le contre.", "Blazer (up B) prévisible : DU au rebord."),
 "chrom": ("Comme Roy ; contre ; up B (Soaring Slash) qui l'emmène vers le bas.", "Ne pas frapper son contre ; punir ses aerials au crouch dash.", "Recovery très exploitable : edgeguard bas, il meurt facilement."),
 "gamewatch": ("Petit et léger, up B frame 3 hors bouclier, seau (absorbe les projectiles).", "Pas de Devil Blaster (seau).", "Trampoline (up B) vertical et rapide : attendre au rebord."),
 "metaknight": ("Très rapide, plusieurs sauts, multi-hits.", "Rester hors de ses multi-hits, punir à l'atterrissage.", "Plusieurs sauts et recovery flexible : patience au rebord."),
 "pit": ("Flèches dirigées, aerials rapides, plusieurs sauts ; up B sans hitbox.", "Crouch dash sous les flèches.", "Up B sans hitbox : le frapper pendant (nair, bair)."),
 "pitb": ("Flèches plus fortes, aerials rapides, plusieurs sauts ; up B sans hitbox.", "Crouch dash sous les flèches.", "Up B sans hitbox : le frapper pendant (nair, bair)."),
 "szerosuit": ("Très mobile (flip jump), combos aériens, paralyseur.", "Ne pas rester en l'air face à elle ; la punir au sol.", "Grappin, flip et up B : plusieurs options, attendre au rebord."),
 "wario": ("Waft (pet) qui tue à tout moment ; moto ; très fort en l'air.", "Surveiller son waft (il brille quand il est chargé).", "Bonne recovery : ledge trap plutôt qu'edgeguard."),
 "snake": ("Explosifs (grenade, C4, Nikita), utilt et ftilt qui tuent ; lourd.", "Ne pas rester à distance : l'approcher par crouch dash.", "Cypher (up B) sans hitbox : le frapper dessous ; attention au C4."),
 "ike": ("Épée lourde, contre, nair et fair à longue portée.", "Rester hors de son nair ; punir ses aerials au crouch dash.", "Aether (up B) avec armure : le DU échange (fiche)."),
 "squirtle": ("Petit et très rapide ; withdraw (side B) ; change de Pokémon.", "EWGF bas ; ne pas rester en bouclier contre ses multi-hits.", "Recovery correcte : couvrir le rebord."),
 "ivysaur": ("Razor leaf, uair très puissant, bullet seed.", "Crouch dash sous les razor leaf.", "Grappin (up B) : le 2-frame au rebord (fiche)."),
 "charizard": ("Lourd et puissant ; Flare Blitz ; Rock Smash (armure).", "Grande hurtbox : combos faciles.", "Fly (up B) et Flare Blitz : couvrir le rebord."),
 "diddy": ("Bananes (font trébucher), monkey flip, combos rapides.", "Éviter ou récupérer la banane ; ne pas courir dessus.", "Jetpack (up B) prévisible : le frapper pendant la charge."),
 "lucas": ("PK Freeze, bair et usmash puissants, grappin.", "Ne pas se faire grab près du bord.", "PK Thunder : frapper la boule ou Lucas annule son retour."),
 "sonic": ("Très rapide, spin dash en mixup, difficile à toucher.", "Rester patient en bouclier, punir ses spin dash.", "Spring (up B) très haut : ledge trap."),
 "dedede": ("Lourd, Gordo (renvoyable), inhale, plusieurs sauts.", "Ne pas se faire inhale ; l'approcher entre deux Gordos.", "Plusieurs sauts et Super Dedede Jump : couvrir son atterrissage."),
 "olimar": ("Pikmin (zoning, grabs à très longue portée), petit.", "Ne pas rester à mi-distance (portée de ses grabs) : coller ou s'éloigner.", "Recovery faible avec peu de Pikmin : edgeguard."),
 "lucario": ("Aura : plus il a de %, plus il frappe fort ; Force Palm, Aura Sphere.", "Le tuer tôt : il devient dangereux à haut %.", "Extreme Speed (up B) longue : couvrir le rebord."),
 "rob": ("Lourd ; gyro, laser ; recovery très longue ; uair.", "Éviter ou récupérer le gyro.", "Recovery très longue : pas d'edgeguard loin, ledge trap."),
 "toonlink": ("Bombes, flèches, boomerang ; zair.", "Crouch dash sous les projectiles.", "Up B court : edgeguard au rebord."),
 "wolf": ("Laser puissant, bair qui tue, réflecteur.", "Pas de Devil Blaster (réflecteur) ; punir ses atterrissages.", "Fire Wolf prévisible : edgeguard."),
 "villager": ("Poche (vole le Devil Blaster), fusée Lloid, arbre.", "Pas de Devil Blaster (poche) ; le presser.", "Balloon Trip : frapper les ballons l'envoie vers le bas."),
 "megaman": ("Lemons partout, Metal Blade, Leaf Shield.", "Crouch dash sous ses lemons.", "Rush Coil : recovery haute, ledge trap."),
 "wiifit": ("Sun Salutation, header, aerials rapides.", "Approcher par crouch dash.", "Super Hoop (up B) : couvrir le rebord."),
 "rosalina": ("Luma (deux corps à la fois) ; gravité (absorbe les projectiles).", "Séparer ou tuer Luma, puis punir Rosalina seule.", "Launch Star sans hitbox : la frapper pendant."),
 "littlemac": ("Le meilleur au sol (armure sur les smashs), très mauvais en l'air.", "Le prendre en l'air et hors scène ; ne pas l'affronter au sol.", "Recovery terrible : edgeguard pour le tuer."),
 "greninja": ("Très mobile, Shadow Sneak, Substitute (contre).", "Ne pas frapper son Substitute.", "Hydro Pump : le repousser vers le bas."),
 "miibrawler": ("Spéciaux variables selon l'équipement ; très rapide.", "Repérer ses spéciaux dès le début.", "Selon son up B : couvrir le rebord."),
 "miisword": ("Spéciaux variables selon l'équipement ; épée.", "Repérer ses spéciaux dès le début.", "Selon son up B : couvrir le rebord."),
 "miigunner": ("Zoning (selon l'équipement), canon chargé.", "Approcher par crouch dash.", "Selon son up B : couvrir le rebord."),
 "palutena": ("Contre et réflecteur ; nair et dash attack ; très mobile.", "Ne pas frapper son contre ; pas de Devil Blaster.", "Téléport : attendre au rebord."),
 "pacman": ("Bouche d'incendie, fruits ; trampoline.", "Récupérer ou éviter la bouche d'incendie.", "Trampoline (up B) : le casser ou couvrir le rebord."),
 "robin": ("Levin Sword (plus forte, s'use), Thoron, sorts.", "Punir ses sorts lents ; il manque de vitesse.", "Elwind (up B) prévisible : edgeguard."),
 "shulk": ("Monado Arts : vitesse, saut, bouclier (encaisse), buster (dégâts), smash (éjecte loin) ; contre (Vision).", "S'adapter à l'art actif : prudence en Smash, combos plus courts en Bouclier ; ne pas frapper sa Vision.", "Air Slash (up B) : le DU passe à travers s'il ne s'accroche pas (fiche)."),
 "bowserjr": ("Mechakoopas, kart, canon ; les coups sur le kart font moins de dégâts.", "Viser Bowser Jr. lui-même ; éviter les Mechakoopas.", "Abandon Ship : il peut te frapper avec le kart, couvrir le rebord."),
 "duckhunt": ("Zoning (canette, frisbee, gunmen).", "Avancer par crouch dash et le presser.", "Duck Jump : edgeguard possible."),
 "ryu": ("Hadouken, Shoryuken frame 3 hors bouclier, combos manuels, focus.", "Respecter le Shoryuken ; crouch dash sous l'hadouken.", "Shoryuken / tatsumaki : couvrir le rebord, le DU échange (fiche)."),
 "ken": ("Shoryuken, combos manuels, focus ; très agressif.", "Respecter le Shoryuken ; crouch dash sous l'hadouken.", "Shoryuken / tatsumaki : couvrir le rebord, le DU échange (fiche)."),
 "cloud": ("Limit (up B et side B plus forts) ; épée longue ; uair.", "Surveiller sa jauge de Limit ; punir ses aerials.", "Climb Hazard (up B) sans Limit : faible, edgeguard."),
 "corrin": ("Portée, pin (side B), contre.", "Ne pas frapper son contre ; punir ses pins ratés.", "Recovery correcte : couvrir le rebord."),
 "bayonetta": ("Combos très longs (witch twist, afterburner kick), Witch Time (contre), chauves-souris.", "Ne pas frapper dans son Witch Time ; punir ses fins de combo.", "Plusieurs witch twists : recovery longue, ledge trap."),
 "inkling": ("Encre (plus de dégâts reçus), roller, splat bomb.", "Punir ses rechargements d'encre.", "Super Jump : couvrir le rebord."),
 "ridley": ("Grande portée, Skewer (side B) qui tue, plasma.", "Grande hurtbox : combos faciles.", "Wing Blitz (up B) en ligne droite : edgeguard."),
 "simon": ("Zoning (croix, hache, eau bénite), fouet à longue portée.", "Avancer par crouch dash ; il est faible de près.", "Up B (uppercut) court : edgeguard agressif."),
 "richter": ("Zoning (croix, hache, eau bénite), fouet à longue portée.", "Avancer par crouch dash ; il est faible de près.", "Up B (uppercut) court : edgeguard agressif."),
 "krool": ("Ventre (armure sur ses coups), couronne, blunderbuss (aspire et renvoie).", "Pas de petits coups dans son ventre ; pas de Devil Blaster (blunderbuss).", "Propellerpack lent : edgeguard possible."),
 "isabelle": ("Poche, canne à pêche (prise), fusée Lloid.", "Pas de Devil Blaster (poche).", "Balloon Trip : frapper les ballons."),
 "incineroar": ("Alolan Whip (side B, prise), Revenge (contre), lancers qui tuent.", "Ne pas frapper son Revenge ; ne pas rester en bouclier (prises).", "Recovery très mauvaise : edgeguard."),
 "plant": ("Ptooie, nuage de poison, longue portée.", "Avancer quand le Ptooie est parti.", "Piranhacopter (up B) sans hitbox : le frapper pendant."),
 "joker": ("Arsène (plus fort), pistolet, Rebel's Guard (contre).", "Ne pas frapper son contre ; respecter Arsène.", "Grappin ou up B avec Arsène : couvrir le rebord."),
 "hero": ("Sorts (Kazap, Thwack qui peut tuer d'un coup), Kamikaze ; sorts aléatoires.", "Le presser pendant son menu de sorts.", "Recovery bonne : ledge trap."),
 "banjo": ("Wonderwing (armure, 5 utilisations), œufs, grenades.", "Ne pas frapper dans son Wonderwing.", "Shock Spring Jump : couvrir le rebord."),
 "terry": ("Go! (Power Geyser, Buster Wolf) à 100 %, Burn Knuckle, Crack Shoot.", "Le tuer avant 100 % ; respecter le Power Geyser.", "Rising Tackle : couvrir le rebord."),
 "byleth": ("Armes très longues mais lentes (lance, arc, hache).", "Punir ses aerials lentes au crouch dash.", "Grappin (up B) : le 2-frame au rebord (fiche)."),
 "minmin": ("Bras à très longue portée, contrôle à distance.", "Approcher par crouch dash, punir quand ses bras sont sortis.", "Recovery faible : edgeguard."),
 "steve": ("Minage, blocs, TNT, enclume ; lent mais très fort.", "Le presser avant qu'il ne construise.", "Blocs : prudence au rebord."),
 "sephiroth": ("Épée très longue, Shadow Flare, aile à haut %.", "Rester hors de portée de son épée et punir ses aerials.", "Octaslash et up B : couvrir le rebord."),
 "pyra": ("Lente mais puissante (Flame Nova, Blazing End).", "Punir sa lenteur au crouch dash > EWGF.", "Recovery faible : edgeguard."),
 "mythra": ("Très rapide ; Foresight (esquive-contre) ; Photon Edge.", "Ne pas frapper dans son Foresight.", "Ray of Punishment : couvrir le rebord."),
 "kazuya": ("Miroir : EWGF, Heaven's Door, Rage Drive ; jumpsquat de 7 frames comme toi.", "Punir son crouch dash raté ; tes options hors bouclier sont aussi lentes que les siennes.", "Devil Wings prévisible : DU au rebord."),
 "sora": ("Léger, recovery excellente, combos aériens.", "Le prendre au sol ; il tue tard.", "Recovery très longue : ledge trap."),
}
missing_plan = [r[0] for r in rows if r[0] not in PLAN]
assert not missing_plan, missing_plan

def q(s):
    return json.dumps(s, ensure_ascii=False)
def arr(items):
    return "[\n" + "".join(f"    {q(x)},\n" for x in items) + "]"

for f, name, kind, w, g, fs in rows:
    rec = "Teleport" if f in TELEPORT else "Tether" if f in TETHER else "Flexible" if f in FLEX else "Linear"
    km = KM[KM_OF[f]]
    notes_km = NOTES.get(KM_OF[f], [])
    def nfor(field):
        return [t for fl, t in notes_km if fl == field]
    oos_f, oos_m = OOS.get(f, (8, "non vérifié"))
    nair = (km["nair"] + [-1, -1, -1])[:3]
    trip = (km["trip"] + [-1, -1])[:2]
    dgf = (km["dgf"] + [-1, -1])[:2]
    en = (km["enaird"] + ["-"] * 5)[:5]
    en4 = [fnum(x) for x in en[:4]]
    fh_low = en[4] == "1"
    block = (km["block"] + [2, 0])[:2]
    du = (km["du"] + [-1, -1])[:2]
    rapid_has = km["rapid"][0] == "1"
    rapid_until = fnum(km["rapid"][1]) if len(km["rapid"]) > 1 else -1.0
    opt = OPTION_FR.get(km["option"], km["option"])
    danger0, neutral0, edge0 = PLAN[f]
    # --- plan
    danger = [danger0, f"Hors bouclier : {oos_m} (frame {oos_f})."]
    if f in COUNTER: danger.append("Contre : on ne frappe pas dedans (le bot grab ou attend la fin).")
    if f in CMD_GRAB: danger.append("Prise spéciale : rester en bouclier est puni.")
    if f in TOUGH: danger.append("Encaisse les petits coups sans broncher : coups lourds seulement.")
    if f in STRONG_JUGGLE: danger.append("Juggle fort : se poser au rebord ou mixer l'atterrissage.")
    neutral = [neutral0]
    rng_ = float(SWORD.get(f, 22))
    if rng_ >= 28: neutral.append(f"Grande portée ({rng_:.0f} unités) : rester juste dehors, whiff punish au crouch dash > EWGF.")
    if f in ZONER: neutral.append("Zoner : avancer par crouch dash (hurtbox basse), ne pas sauter dans ses projectiles.")
    elif f in PROJ: neutral.append("Projectiles : crouch dash dessous ; LSK les renvoie.")
    if f in REFLECT: neutral.append("Réflecteur / absorbeur : jamais de Devil Blaster.")
    if float(w) >= 110: neutral.append(f"Lourd ({float(w):.0f}) : combos plus longs, kill plus tard.")
    elif float(w) <= 80: neutral.append(f"Léger ({float(w):.0f}) : il meurt tôt, EWGF > suite qui tue dès le milieu de %.")
    if float(fs) >= 1.8: neutral.append(f"Chute rapide ({float(fs)}) : retombe vite, suites au sol plus faciles, juggle plus court.")
    adv = block[0]
    punish = [f"EWGF sur son bouclier : {adv:+d} ({'sûr' if adv >= 0 else 'punissable par une option hors bouclier rapide'})" + (" ; peut le faire trébucher." if block[1] == 1 else ".")]
    punish.append(f"Fuite la plus rapide en hitstun : {opt} frame {km['escape']} (airdodge intangible frame {km['airdodge']}) : chaque suite doit toucher avant.")
    if rapid_has:
        punish.append("Rapid jab : l'armure de Kazuya le traverse" + (f" jusqu'à {rapid_until:.0f} %." if rapid_until >= 0 else " jamais.") + "".join(" " + t for t in nfor("rapidJabArmor")))
    combos = []
    combos.append("Suites classiques : " + ("toutes marchent comme prévu (kazuyamishima)." if km["food"] == 1 else "certaines ne marchent pas, voir dessous." if km["food"] == 0 else "pas d'avis global."))
    combos.append(f"Dthrow > EWGF : {yn(km['dthrow'])}." + "".join(" " + t for t in nfor("dthrow")))
    combos.append(f"Nair > EWGF : {yn(nair[0])} ; > utilt : {yn(nair[1])} ; > crouch jab : {yn(nair[2])}." + "".join(" " + t for t in nfor("nair")))
    combos.append(f"Trip (dbtilt) > EWGF : {yn(trip[0])} ; > utilt : {yn(trip[1])}." + "".join(" " + t for t in nfor("trip")))
    combos.append(f"Crouch jab > EWGF : {yn(km['cjab'])}." + "".join(" " + t for t in nfor("cjab")))
    combos.append(f"Tsunami kick (dftilt) > EWGF : {yn(km['tsunami'])}." + "".join(" " + t for t in nfor("tsunami")))
    combos.append(f"DGF > fsmash : {yn(dgf[0])} ; tipper : {yn(dgf[1])}." + "".join(" " + t for t in nfor("dgf")))
    if en4[0] >= 0 and max(en4[2], en4[3]) >= 0:
        combos.append(f"EWGF > nair (à la retombée) > DGF / EWGF : de {en4[0]:.0f} à {max(en4[2], en4[3]):.0f} % (régulier dès {en4[1]:.0f} % ; max {en4[2]:.0f} % en saut complet, {en4[3]:.0f} % en short hop)" + (", au plus bas % seulement en saut complet." if fh_low else "."))
    else:
        combos.append("EWGF > nair > DGF : pas de donnée.")
    edgeguard = [edge0]
    edgeguard.append(f"Dragon uppercut sur lui pendu au rebord : {yn(du[0])} ; 2-frame : {yn(du[1])}." + "".join(" " + t for t in nfor("dragonUpperOnLedge")))
    if rec == "Tether": edgeguard.append("Grappin : le 2-frame est facile quand il s'accroche par le grappin.")
    if rec == "Teleport": edgeguard.append("Téléport : il peut viser n'importe où, ne pas se mettre trop près du rebord.")
    if f in HITBOX_REC: edgeguard.append("Recovery avec hitbox : ne pas challenger de face, viser par dessous ou par derrière.")
    km_notes = [f"{FIELD_FR.get(fl, fl)} : {t}" for fl, t in notes_km]
    toml = f'''# Fiche matchup : Kazuya contre {name}
# Physique : ultimateframedata.com/stats. Combos, fuites, EWGF au bouclier, rebord : kazuyamishima.com
# (testé à la main par sa communauté). Plan de jeu : connaissances générales du perso.
name = "{name}"

weight = {float(w)}
gravity = {g}
fall_speed = {fs}
fastfaller = {"true" if float(fs) >= 1.8 else "false"}

threat_range = {rng_}
fastest_oos_frame = {oos_f}
fastest_oos_move = {q(oos_m)}
has_projectile = {"true" if f in PROJ else "false"}
zoner = {"true" if f in ZONER else "false"}

recovery = "{rec}"
recovery_has_hitbox = {"true" if f in HITBOX_REC else "false"}
strong_juggle = {"true" if f in STRONG_JUGGLE else "false"}
# Ses options qui changent notre façon de jouer.
counter = {"true" if f in COUNTER else "false"}
counter_on_neutral_b = {"true" if COUNTER.get(f) == "n" else "false"}
reflects_projectiles = {"true" if f in REFLECT else "false"}
command_grab = {"true" if f in CMD_GRAB else "false"}
weak_hit_armor = {"true" if f in TOUGH else "false"}
# Tech possible après un footstool : tout le monde sauf Jigglypuff et Yoshi.
can_tech_footstool = {"false" if f in ("purin", "yoshi") else "true"}

# kazuyamishima.com : frame où son airdodge devient intangible, et sa fuite la plus rapide en
# hitstun (le bot cale ses combos pour toucher avant).
airdodge_frame = {max(km['airdodge'], 1)}
escape_frame = {max(km['escape'], 1)}
escape_option = {q(opt)}
combo_food = {km['food']}

notes = {q("Respecter le up B OOS. La cape renvoie les ice shots." if f == "mario" else "")}

# Ce que kazuyamishima.com a testé sur ce perso : 1 = marche, 0 = ne marche pas, 2 = ça dépend,
# -1 = pas de donnée. Le planificateur ne tente jamais une suite marquée 0.
[kazuyamishima]
dthrow_ewgf = {km['dthrow']}
nair_ewgf = {nair[0]}
nair_utilt = {nair[1]}
nair_cjab = {nair[2]}
trip_ewgf = {trip[0]}
trip_utilt = {trip[1]}
cjab_ewgf = {km['cjab']}
tsunami_ewgf = {km['tsunami']}
dgf_fsmash = {dgf[0]}
dgf_tipper = {dgf[1]}
ewgf_nair_dgf = [{", ".join(f"{x:.1f}" for x in en4)}]
ewgf_nair_dgf_fh_low = {"true" if fh_low else "false"}
ewgf_block_adv = {block[0]}
ewgf_block_trip = {block[1]}
du_ledge_hits = {du[0]}
du_ledge_2frame = {du[1]}
rapid_jab = {"true" if rapid_has else "false"}
rapid_jab_armor_until = {rapid_until:.1f}
notes = {arr(km_notes)}

# Plan de jeu de Kazuya contre ce perso.
[plan]
danger = {arr(danger)}
neutral = {arr(neutral)}
punish = {arr(punish)}
combos = {arr(combos)}
edgeguard = {arr(edgeguard)}
'''
    if f == "byleth":
        toml = toml.replace("# Physique : ultimateframedata.com/stats.", "# Poids : ultimateframedata ; gravité et chute absentes de la source : estimations.")
    with open(os.path.join(ROOT, "matchups", f + ".toml"), "w", encoding="utf-8") as fh:
        fh.write(toml)

arms = "\n".join(f'        _ if k == *FIGHTER_KIND_{kind} => "{f}",' for f, _, kind, *_ in rows)
rs = f'''//! Correspondance FIGHTER_KIND_* -> fiche matchup (généré par tools/gen_matchups.py).
use smash::lib::lua_const::*;

pub fn file_name(k: i32) -> Option<&'static str> {{
    Some(match () {{
{arms}
        _ => return None,
    }})
}}
'''
with open(os.path.join(ROOT, "src", "brain", "roster.rs"), "w") as fh:
    fh.write(rs)
print(len(rows), "fiches")
