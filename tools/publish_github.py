#!/usr/bin/env python3
"""Publie le depot sur GitHub SANS les commentaires du code et sans ligne de co-auteur.

La branche locale `main` garde tout (commentaires compris). Chaque commit local est recopie, sans commentaires,
sur la branche locale `github`, qui est la seule envoyee (vers `main` du depot GitHub).

Usage : python3 tools/publish_github.py [--no-push]
"""
import os, subprocess, sys, tempfile, shutil

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
MAP = os.path.join(ROOT, ".git", "kz_publish_map")


def git(*a, env=None, inp=None):
    e = dict(os.environ)
    if env: e.update(env)
    r = subprocess.run(["git", "-C", ROOT, *a], capture_output=True, text=True, env=e, input=inp)
    if r.returncode != 0: raise SystemExit("git %s : %s" % (" ".join(a), r.stderr.strip()))
    return r.stdout


def strip_rust(s):
    out = []; i = 0; n = len(s)
    while i < n:
        c = s[i]
        two = s[i:i + 2]
        if two == "//":
            j = s.find("\n", i)
            i = n if j < 0 else j
            continue
        if two == "/*":
            depth = 1; i += 2
            while i < n and depth:
                if s[i:i + 2] == "/*": depth += 1; i += 2
                elif s[i:i + 2] == "*/": depth -= 1; i += 2
                else: i += 1
            continue
        if c == '"' or (c in "rb" and _raw_start(s, i)):
            j = _string_end(s, i)
            out.append(s[i:j]); i = j
            continue
        if c == "'":
            j = _char_end(s, i)
            out.append(s[i:j]); i = j
            continue
        out.append(c); i += 1
    lines = [l.rstrip() for l in "".join(out).split("\n")]
    res = []; blank = 0
    for l in lines:
        if l == "":
            blank += 1
            if blank > 1: continue
        else: blank = 0
        res.append(l)
    return "\n".join(res)


def _raw_start(s, i):
    j = i
    if s[j] == "b": j += 1
    if j < len(s) and s[j] == "r":
        j += 1
        while j < len(s) and s[j] == "#": j += 1
        return j < len(s) and s[j] == '"' and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == "_"))
    return s[i] == "b" and j < len(s) and s[j] == '"' and (i == 0 or not (s[i - 1].isalnum() or s[i - 1] == "_"))


def _string_end(s, i):
    j = i
    if s[j] == "b": j += 1
    if s[j] == "r":
        j += 1; h = 0
        while s[j] == "#": h += 1; j += 1
        end = s.find('"' + "#" * h, j + 1)
        return len(s) if end < 0 else end + 1 + h
    j += 1
    while j < len(s):
        if s[j] == "\\": j += 2; continue
        if s[j] == '"': return j + 1
        j += 1
    return len(s)


def _char_end(s, i):
    # 'x', '\n', '\u{..}' : un caractere ; sinon une duree de vie ('a, 'static) : juste l'apostrophe.
    if i + 1 < len(s) and s[i + 1] == "\\":
        j = s.find("'", i + 2)
        return i + 1 if j < 0 or j - i > 12 else j + 1
    if i + 2 < len(s) and s[i + 2] == "'": return i + 3
    return i + 1


def strip_hash(s, keep_first=False):
    res = []
    for k, l in enumerate(s.split("\n")):
        if l.lstrip().startswith("#") and not (keep_first and k == 0 and l.startswith("#!")): continue
        res.append(l)
    return "\n".join(res)


FIRST_PUBLIC = "d4c35618f045d6d0f6c29d076445a75d4a60f792"
ONLINE_ON = "pub const ONLINE_PLAY: bool = true;"
ONLINE_OFF = "pub const ONLINE_PLAY: bool = false;"

NAMES_FILE = os.path.join(ROOT, ".publish_names")
NAMES = [l.strip() for l in open(NAMES_FILE, encoding="utf-8") if l.strip()] if os.path.exists(NAMES_FILE) else []
NAMES.sort(key=len, reverse=True)


def strip_names(t, fname=""):
    """Aucun nom de personne dans la copie publiee (liste locale, non publiee : .publish_names)."""
    import re
    low = t.lower()
    for n in NAMES:
        if n.lower() not in low: continue
        if fname == ".gitignore":
            t = "\n".join(l for l in t.split("\n") if n.lower() not in l.lower()); low = t.lower(); continue
        e = re.escape(n)
        t = re.sub(r"(?i)\s+(de|par|selon)\s+" + e + r"(?![A-Za-z0-9])", "", t)
        t = re.sub(r"(?i)(?<![A-Za-z0-9])" + e + r"_", "notes_", t)
        t = re.sub(r"(?i)_" + e + r"(?![A-Za-z0-9])", "_notes", t)
        t = re.sub(r"(?i)(?<![A-Za-z0-9])" + e + r"(?![A-Za-z0-9])", "un joueur pro", t)
        low = t.lower()
    return t


def named_file(f):
    """Un fichier dont le NOM contient un nom de personne n'est pas publie du tout."""
    return any(n.lower() in f.lower() for n in NAMES)


def strip_tree(d):
    for base, _, files in os.walk(d):
        for f in files:
            p = os.path.join(base, f)
            if named_file(f): os.remove(p); continue
            try: s = open(p, encoding="utf-8").read()
            except (UnicodeDecodeError, OSError): continue
            if f.endswith(".py"): t = s.replace("./dumped/smashline", "./dumped/smashline")
            elif f.endswith(".rs"): t = strip_rust(s)
            elif f.endswith(".sh"): t = strip_hash(s, keep_first=True)
            elif f.endswith(".toml") and f != "Cargo.toml": t = strip_hash(s)
            else: t = s
            # La version publiee ne joue pas en ligne contre des joueurs (src/config.rs).
            if f == "config.rs": t = t.replace(ONLINE_ON, ONLINE_OFF)
            t = strip_names(t, f)
            if t != s: open(p, "w", encoding="utf-8").write(t)


def clean_message(m):
    keep = [l for l in m.split("\n") if not l.lower().startswith("co-authored-by:") and "generated with" not in l.lower()]
    return strip_names("\n".join(keep).strip()) + "\n"


def main():
    push = "--no-push" not in sys.argv
    done = {}
    if os.path.exists(MAP):
        for l in open(MAP):
            a, b = l.split()
            done[a] = b
    commits = git("rev-list", "--reverse", "main").split()
    # L'historique publie commence a la premiere version qui ne joue pas en ligne (v432) : les versions d'avant, sans ce
    # verrou, ne sont pas publiees.
    if FIRST_PUBLIC in commits: commits = commits[commits.index(FIRST_PUBLIC):]
    else: raise SystemExit("commit de depart de la publication introuvable")
    parent = None
    for c in commits:
        if c in done: parent = done[c]; continue
        tmp = tempfile.mkdtemp(prefix="kzpub_")
        idx = os.path.join(tmp, "index")
        work = os.path.join(tmp, "w")
        os.makedirs(work)
        try:
            env = {"GIT_INDEX_FILE": idx}
            git("read-tree", c, env=env)
            git("checkout-index", "-a", "--prefix=" + work + "/", env=env)
            strip_tree(work)
            env2 = {"GIT_INDEX_FILE": idx, "GIT_WORK_TREE": work}
            git("add", "-A", ".", env=env2)
            tree = git("write-tree", env=env).strip()
            meta = git("show", "-s", "--format=%an%n%ae%n%aI%n%cI", c).split("\n")
            msg = clean_message(git("show", "-s", "--format=%B", c))
            cenv = {"GIT_AUTHOR_NAME": meta[0], "GIT_AUTHOR_EMAIL": meta[1], "GIT_AUTHOR_DATE": meta[2],
                    "GIT_COMMITTER_NAME": meta[0], "GIT_COMMITTER_EMAIL": meta[1], "GIT_COMMITTER_DATE": meta[3]}
            args = ["commit-tree", tree] + (["-p", parent] if parent else [])
            new = git(*args, env=cenv, inp=msg).strip()
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
        done[c] = new; parent = new
        with open(MAP, "a") as f: f.write("%s %s\n" % (c, new))
    if parent is None: raise SystemExit("rien a publier")
    # Garde-fou : la tete publiee doit avoir le jeu en ligne coupe.
    cfg = subprocess.run(["git", "-C", ROOT, "show", parent + ":src/config.rs"], capture_output=True, text=True).stdout
    if "ONLINE_PLAY" in cfg and ONLINE_OFF not in cfg: raise SystemExit("la version a publier a le jeu en ligne permis : rien n'est envoye")
    git("update-ref", "refs/heads/github", parent)
    print("branche github : %s (%d commits)" % (parent[:7], len(commits)))
    if push:
        r = subprocess.run(["git", "-C", ROOT, "push", "--force-with-lease", "origin", "github:main"], capture_output=True, text=True)
        print((r.stdout + r.stderr).strip())
        if r.returncode != 0: raise SystemExit(1)


if __name__ == "__main__":
    main()
