"""Génère src/brain/movedb.rs : coups de tous les persos depuis les scripts dumpés du jeu."""
import sys, os, re, glob, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from acmd_parse import scripts

# Usage : git clone https://github.com/WuBoytH/SSBU-Dumped-Scripts puis
#   python3 tools/gen_movedb.py <chemin>/SSBU-Dumped-Scripts/smashline
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = sys.argv[1] if len(sys.argv) > 1 else './dumped/smashline'
ROSTER = os.path.join(HERE, '..', 'src', 'brain', 'roster.rs')
OUT = os.path.join(HERE, '..', 'src', 'brain', 'movedb.rs')

def hash40(s): return zlib.crc32(s.encode()) | (len(s) << 32)
def snake(camel):
    out = ''
    for i, ch in enumerate(camel):
        if ch.isupper() and i > 0: out += '_'
        out += ch.lower()
    # Attack11 -> attack_11, Attack100 -> attack_100 (chiffres en tête de segment)
    out = re.sub(r'([a-z])(\d{2,})', r'\1_\2', out)
    return out

def kb(d, bkb, kbg, w=92.0, p=100.0):
    d *= 1.2; p += d
    return ((((p/10 + p*d/20) * 200/(w+100) * 1.4) + 18) * kbg/100) + bkb

roster = dict(re.findall(r'FIGHTER_KIND_([A-Z_]+) => "(\w+)"', open(ROSTER).read()))
internal_to_fiche = {k.lower(): v for k, v in roster.items()}
keep = re.compile(r'^(Attack|Special|CliffAttack|DownAttack|SlipAttack)')
db = {}
for folder in sorted(glob.glob(ROOT + '/lua2cpp_*')):
    internal = folder.split('lua2cpp_')[1]
    fiche = internal_to_fiche.get(internal)
    if not fiche or fiche == 'iceclimbers': continue
    main = f'{folder}/{internal}'
    entries = {}
    for path in sorted(glob.glob(main + '/*.txt')):
        base = os.path.basename(path)[:-4]
        if not keep.match(base) or base.endswith('Nana'): continue
        try: sc = scripts(path)
        except Exception: continue
        fn = 'game_' + base.lower()
        ev = sc.get(fn)
        if ev is None: continue
        atk = [(a, d) for (a, g, k, d) in ev if k == 'ATTACK' and isinstance(d[3], float)]
        if not atk: continue
        first = min(a for a, _ in atk)
        clears = [a for (a, g, k, d) in ev if k in ('clear_all', 'clear')]
        last_atk = max(a for a, _ in atk)
        after = [c for c in clears if c > last_atk]
        last = (min(after) - 1) if after else last_atk + 1
        best = None
        for a, d in atk:
            dmg, ang, kbg, fkb, bkb = d[3], d[4], d[5], d[6], d[7]
            if not all(isinstance(x, float) for x in (dmg, ang, kbg, fkb, bkb)): continue
            k = bkb + fkb * kbg / 100 if fkb > 0 else kb(dmg, bkb, kbg)
            if best is None or k > best[0]: best = (k, dmg, ang, bkb, kbg, fkb)
        if best is None: continue
        name = snake(base)
        # Nom de script -> nom d'animation (motion_list) : le ftilt et le fsmash "droits"
        # s'appellent attack_s3_s / attack_s4_s côté animation ; on garde les deux.
        names = [name] + ([name + '_s'] if name in ('attack_s3', 'attack_s4') else [])
        for nm in names:
            entries[hash40(nm)] = (nm, int(first), int(max(last, first)), best[1:])
    if entries: db[fiche] = entries

lines = ['//! Coups de TOUS les persos (généré par tools/gen_movedb.py depuis les scripts ACMD du',
         '//! jeu, dump vanilla SSBU-Dumped-Scripts). Pour chaque animation d\'attaque : frame',
         '//! d\'animation où la première hitbox sort, fin de la dernière, et la hitbox la plus',
         '//! forte (dégâts, angle, BKB, KBG, set knockback). Indexé par hash40 du nom d\'animation',
         '//! (MotionModule::motion_kind). Ne pas modifier à la main.',
         '', 'use crate::brain::moves::Hit;', '',
         '#[derive(Clone, Copy, Debug)]',
         '/// `charged` : version chargée au max (shield breaker max...) : menace seulement sur un read.',
         'pub struct OppMove { pub motion: u64, pub first: u16, pub last: u16, pub hit: Hit, pub fkb: u16, pub charged: bool }', '',
         'const fn m(motion: u64, first: u16, last: u16, damage: f32, angle: f32, bkb: f32, kbg: f32, fkb: u16, charged: bool) -> OppMove {',
         '    OppMove { motion, first, last, hit: Hit { damage, angle, bkb, kbg }, fkb, charged }', '}', '']
# v369 : les VRAIS noms d'animation de Terry (mesurés en match, codes relevés dans les journaux). Ses scripts s'appellent
# SpecialSFAttack, SpecialSBAttack, SpecialAirLw..., mais le jeu joue les animations special_f_attack, special_b_attack,
# special_lw_attack... : sous les noms des scripts, le bot ne reconnaissait ni le Burn Knuckle, ni le Crack Shoot, ni le
# Power Dunk parti du sol (213 % encaissés sur 426 dans une partie en ligne). (nom d'animation, première frame, dernière,
# script dont on reprend la hitbox ou hitbox donnée (dégâts, angle, BKB, KBG, set knockback)).
TERRY_FIX = [
    ('special_f_attack', 0, 16, 'special_s_f_attack'), ('special_air_f_attack', 0, 16, 'special_s_f_attack'),
    ('special_b_attack', 2, 15, (10.0, 45.0, 50.0, 70.0, 0.0)), ('special_b_attack_w', 2, 15, (8.0, 45.0, 50.0, 70.0, 0.0)),
    ('special_lw', 0, 8, 'special_air_lw_rise'), ('special_lw_w', 0, 8, 'special_air_lw_rise_w'),
    ('special_lw_attack', 2, 34, 'special_air_lw'), ('special_lw_attack_w', 2, 34, 'special_air_lw'),
    ('special_hi', 0, 16, 'special_hi1'), ('special_air_hi', 10, 25, 'special_hi1'),
    ('escape_attack', 5, 9, (11.0, 45.0, 60.0, 70.0, 0.0)), ('super_special', 20, 29, (26.0, 80.0, 70.0, 75.0, 0.0)),
]
TERRY_LAST = {'special_hi_command': 34, 'special_air_hi_command': 34}
# v370 : Buster Wolf : la recherche (qui déclenche la suite) part frame 14 et finit frame 24 (ultimateframedata) ; le script
# ne donne que la hitbox d'après (20-29).
TERRY_SPAN = {'super_special2_start': (14, 24)}
if 'terry' in db:
    ent = db['terry']
    by_name = {v[0]: v for v in ent.values()}
    for nm, first, last, src in TERRY_FIX:
        hit = by_name[src][3] if isinstance(src, str) and src in by_name else src
        if isinstance(hit, tuple): ent[hash40(nm)] = (nm, first, last, hit)
    for h, v in list(ent.items()):
        if v[0] in TERRY_LAST: ent[h] = (v[0], v[1], TERRY_LAST[v[0]], v[3])
        if v[0] in TERRY_SPAN: ent[h] = (v[0], TERRY_SPAN[v[0]][0], TERRY_SPAN[v[0]][1], v[3])

total = 0
for fiche, entries in sorted(db.items()):
    lines.append(f'static {fiche.upper()}: &[OppMove] = &[')
    for h in sorted(entries):
        name, first, last, (dmg, ang, bkb, kbg, fkb) = entries[h]
        charged = 'true' if ('max' in name or 'charge' in name) else 'false'
        lines.append(f'    m(0x{h:x}, {first}, {last}, {dmg:.2f}, {ang:.0f}.0, {bkb:.0f}.0, {kbg:.1f}, {int(fkb)}, {charged}), // {name}')
        total += 1
    lines.append('];')
lines.append('')
lines.append('/// Coups du perso (nom de fiche), triés par hash d\'animation.')
lines.append('pub fn moves_of(fiche: &str) -> &\'static [OppMove] {')
lines.append('    match fiche {')
for fiche in sorted(db): lines.append(f'        "{fiche}" => {fiche.upper()},')
lines.append('        _ => &[],')
lines.append('    }')
lines.append('}')
lines.append('')
lines.append('pub fn lookup(list: &\'static [OppMove], motion: u64) -> Option<&\'static OppMove> {')
lines.append('    list.binary_search_by_key(&motion, |m| m.motion).ok().map(|i| &list[i])')
lines.append('}')
open(OUT, 'w').write('\n'.join(lines) + '\n')
print('persos', len(db), 'coups', total)
missing = sorted(set(internal_to_fiche.values()) - set(db) - {'iceclimbers'})
print('sans données:', missing)
