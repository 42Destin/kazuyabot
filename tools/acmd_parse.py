"""Mini-interpréteur des scripts ACMD dumpés (format smashline) : extrait la timeline des hitboxes."""
import re, sys, json

def split_args(s):
    out, depth, cur = [], 0, ''
    for ch in s:
        if ch in '([': depth += 1
        if ch in ')]': depth -= 1
        if ch == ',' and depth == 0:
            out.append(cur.strip()); cur = ''
        else: cur += ch
    if cur.strip(): out.append(cur.strip())
    return out

def val(a):
    a = a.strip()
    m = re.match(r'Hash40::new\("([^"]*)"\)', a)
    if m: return m.group(1)
    if a.startswith('*'): return a[1:]
    if a == 'None': return None
    m = re.match(r'Some\((.*)\)$', a)
    if m: return val(m.group(1))
    if a in ('true', 'false'): return a == 'true'
    try: return float(a)
    except: return a

def parse_block(lines, i):
    """Renvoie (liste de noeuds, index). Noeud = ('stmt', txt) | ('for', n, body) | ('if', cond, body, elsebody)"""
    nodes = []
    while i < len(lines):
        l = lines[i].strip()
        if not l: i += 1; continue
        if l.startswith('}'):
            return nodes, i
        m = re.match(r'for _ in 0\.\.(\d+) \{$', l)
        if m:
            body, i = parse_block(lines, i + 1)
            nodes.append(('for', int(m.group(1)), body)); i += 1; continue
        m = re.match(r'(?:if|while) (.*) \{$', l)
        if m:
            body, i = parse_block(lines, i + 1)
            els = []
            if i >= len(lines): nodes.append(('if', m.group(1), body, els)); return nodes, i
            closing = lines[i].strip()
            if closing.startswith('} else'):
                els, i = parse_block(lines, i + 1)
            # un "else {" seul sur la ligne suivante
            elif i + 1 < len(lines) and lines[i + 1].strip() == 'else {':
                els, i = parse_block(lines, i + 2)
            nodes.append(('if', m.group(1), body, els)); i += 1; continue
        if l == 'else {':
            body, i = parse_block(lines, i + 1); i += 1; continue  # else orphelin : ignoré
        if l.endswith('{'):
            body, i = parse_block(lines, i + 1)
            nodes.extend(body); i += 1; continue
        nodes.append(('stmt', l)); i += 1
    return nodes, i

class Run:
    def __init__(self):
        self.anim = 0.0; self.game = 0.0; self.rate = 1.0
        self.events = []
    def to(self, f):
        if f > self.anim:
            self.game += (f - self.anim) * self.rate; self.anim = f
    def ev(self, kind, data):
        self.events.append((round(self.anim, 3), round(self.game, 3), kind, data))

def exec_nodes(nodes, r, take_else=False):
    for n in nodes:
        if n[0] == 'for':
            for _ in range(n[1]): exec_nodes(n[2], r)
        elif n[0] == 'if':
            cond = n[1]
            if 'is_excute' in cond: exec_nodes(n[2], r)
            else:
                r.ev('cond', cond)
                exec_nodes(n[2], r)   # première branche seulement
        else:
            s = n[1]
            m = re.match(r'frame\(agent\.lua_state_agent, ([\d.]+)\)', s)
            if m: r.to(float(m.group(1))); continue
            m = re.match(r'wait\(agent\.lua_state_agent, ([\d.]+)\)', s)
            if m: r.to(r.anim + float(m.group(1))); continue
            m = re.match(r'macros::FT_MOTION_RATE\(agent, ([\d.]+)\)', s)
            if m: r.rate = float(m.group(1)); r.ev('rate', r.rate); continue
            m = re.match(r'macros::(ATTACK|CATCH|ATTACK_ABS|ATK_HIT_ABS)\(agent, (.*)\);?$', s)
            if m:
                r.ev(m.group(1), [val(a) for a in split_args(m.group(2))]); continue
            if s.startswith('AttackModule::clear_all'): r.ev('clear_all', None); continue
            m = re.match(r'AttackModule::clear\(agent\.module_accessor, (\d+)', s)
            if m: r.ev('clear', int(m.group(1))); continue
            if 'GRAB_CLEAR_ALL' in s or 'grab!' in s: r.ev('grab_clear', s); continue
            m = re.match(r'WorkModule::(on|off)_flag\(agent\.module_accessor, \*([A-Z_0-9]+)\)', s)
            if m: r.ev('flag_' + m.group(1), m.group(2)); continue
            m = re.match(r'macros::SET_SPEED_EX\(agent, (.*)\)', s)
            if m: r.ev('speed', [val(a) for a in split_args(m.group(1))]); continue
            if 'set_attack_height_all' in s or 'set_add_reaction_frame' in s or 'set_catch_only' in s:
                r.ev('mod', s[:90]); continue

def scripts(path):
    txt = open(path).read()
    out = {}
    for m in re.finditer(r'unsafe extern "C" fn (game_\w+)\(agent: &mut L2CAgentBase\) \{\n(.*?)\n\}\n', txt, re.S):
        nodes, _ = parse_block(m.group(2).split('\n'), 0)
        r = Run(); exec_nodes(nodes, r)
        out[m.group(1)] = r.events
    return out

def summarize(events):
    lines = []
    for anim, game, kind, data in events:
        if kind == 'ATTACK':
            # id, part, bone, dmg, angle, kbg, fkb, bkb, size, x, y, z, x2, y2, z2, hitlag, sdi, ...
            d = data
            lines.append(f"  f{game:g} (anim {anim:g}) ATK id{d[0]:g} {d[2]} dmg={d[3]:g} ang={d[4]:g} kbg={d[5]:g} fkb={d[6]:g} bkb={d[7]:g} size={d[8]:g} off=({d[9]:g},{d[10]:g},{d[11]:g})"
                         + (f" to=({d[12]},{d[13]},{d[14]})" if d[12] is not None else "") + f" hitlag={d[15]:g} sdi={d[16]:g} lr={d[18]} sit={d[30] if len(d)>30 else ''}")
        elif kind == 'CATCH':
            lines.append(f"  f{game:g} (anim {anim:g}) CATCH {data}")
        elif kind in ('ATTACK_ABS', 'ATK_HIT_ABS'):
            lines.append(f"  f{game:g} (anim {anim:g}) {kind} {data[:12]}")
        elif kind in ('clear_all', 'clear', 'grab_clear'):
            lines.append(f"  f{game:g} (anim {anim:g}) {kind} {data if data is not None else ''}")
        else:
            lines.append(f"  f{game:g} (anim {anim:g}) {kind} {data}")
    return '\n'.join(lines)

if __name__ == '__main__':
    for p in sys.argv[1:]:
        for name, ev in scripts(p).items():
            print(f"== {p.split('/')[-1]} :: {name}")
            print(summarize(ev))
