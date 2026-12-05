#!/usr/bin/env python3
"""v444 : entraîne le réseau qui prédit l'adversaire (src/brain/reseau.rs) sur les exemples fabriqués par export_reseau.

    python3 tools/reseau/entrainer.py <dossier des exemples> [src/brain/reseau_poids.txt]

Les exemples : X.f32 (entrées) et meta.tsv (session, frame, action à prédire, perso, cpu, famille de l'adversaire).
Une session sur cinq sert d'examen (jamais vue à l'entraînement) : le réseau n'est gardé que s'il fait mieux que la
référence sans réseau (l'action la plus fréquente selon ce que fait l'adversaire à cet instant). Seul numpy est nécessaire.
"""
import os
import sys
import numpy as np

N_ACT, N_CLS = 15, 18
HID = tuple(int(v) for v in os.environ.get("RESEAU_HID", "32,32").split(","))
WD = float(os.environ.get("RESEAU_WD", "1e-2"))
DROP = float(os.environ.get("RESEAU_DROP", "0.4"))
LAM_MU = float(os.environ.get("RESEAU_LAM_MU", "0.05"))
ETA_J = float(os.environ.get("RESEAU_ETA_J", "0.006"))
LAM_J = float(os.environ.get("RESEAU_LAM_J", "0.001"))


def load(d):
    meta = [l.rstrip('\n').split('\t') for l in open(f"{d}/meta.tsv", encoding="utf-8")]
    X = np.fromfile(f"{d}/X.f32", dtype="<f4")
    X = X.reshape(len(meta), -1)
    y = np.array([int(m[2]) for m in meta])
    sess = np.array([m[0] for m in meta])
    # Le perso (« terry, en ligne » : terry).
    who = np.array([m[3].split(',')[0].strip() for m in meta])
    ocls = np.array([int(m[5]) for m in meta])
    frm = np.array([int(m[1]) for m in meta])
    return X, y, sess, who, ocls, frm


def init(nin, rng):
    sizes = (nin,) + HID + (N_ACT,)
    return [(rng.normal(0, np.sqrt(2.0 / a), (a, b)).astype(np.float32), np.zeros(b, np.float32)) for a, b in zip(sizes, sizes[1:])]


def forward(P, X, drop=0.0, rng=None):
    acts, h = [X], X
    for i, (W, b) in enumerate(P):
        z = h @ W + b
        if i + 1 < len(P):
            h = np.maximum(z, 0)
            if drop > 0:
                h = h * (rng.random(h.shape) > drop) / (1 - drop)
        else:
            h = z
        acts.append(h)
    z = acts[-1] - acts[-1].max(1, keepdims=True)
    p = np.exp(z)
    return p / p.sum(1, keepdims=True), acts


def train(X, y, w, epochs, rng, Xv=None, yv=None, wd=None, lr=1e-3, drop=None):
    wd = WD if wd is None else wd
    drop = DROP if drop is None else drop
    P = init(X.shape[1], rng)
    m = [(np.zeros_like(W), np.zeros_like(b)) for W, b in P]
    v = [(np.zeros_like(W), np.zeros_like(b)) for W, b in P]
    t, hist = 0, []
    for ep in range(epochs):
        idx = rng.permutation(len(X))
        for s in range(0, len(X), 256):
            bi = idx[s:s + 256]
            p, acts = forward(P, X[bi], drop, rng)
            g = p.copy()
            g[np.arange(len(bi)), y[bi]] -= 1
            g *= w[bi, None] / w[bi].sum()
            t += 1
            for li in range(len(P) - 1, -1, -1):
                W, b = P[li]
                gW = acts[li].T @ g + wd * W
                gb = g.sum(0)
                if li > 0:
                    g = (g @ W.T) * (acts[li] > 0)
                for k, (gr, par) in enumerate(((gW, W), (gb, b))):
                    mm, vv = m[li][k], v[li][k]
                    mm *= 0.9; mm += 0.1 * gr
                    vv *= 0.999; vv += 0.001 * gr * gr
                    par -= lr * (mm / (1 - 0.9 ** t)) / (np.sqrt(vv / (1 - 0.999 ** t)) + 1e-8)
        if Xv is not None:
            pv, _ = forward(P, Xv)
            hist.append((-np.log(pv[np.arange(len(yv)), yv] + 1e-9).mean(), (pv.argmax(1) == yv).mean()))
    return P, hist


def markov_table(y, ocls):
    T = np.ones((N_CLS, N_ACT)) * 0.5
    for c, a in zip(ocls, y):
        T[c, a] += 1
    return T / T.sum(1, keepdims=True)


def report(name, mask, pv, yv, Tv):
    if mask.sum() == 0:
        return
    nn = (pv[mask].argmax(1) == yv[mask]).mean()
    mk = (Tv[mask].argmax(1) == yv[mask]).mean()
    ll = -np.log(pv[mask][np.arange(mask.sum()), yv[mask]] + 1e-9).mean()
    llm = -np.log(Tv[mask][np.arange(mask.sum()), yv[mask]] + 1e-9).mean()
    act = mask & (yv != 0)
    nna = (pv[act].argmax(1) == yv[act]).mean() if act.sum() else 0
    mka = (Tv[act].argmax(1) == yv[act]).mean() if act.sum() else 0
    print(f"  {name:<16} {mask.sum():6d} exemples | juste : réseau {nn:5.1%} / référence {mk:5.1%} | perte : réseau {ll:.3f} / référence {llm:.3f}"
          f" | actions lancées vues venir : réseau {nna:5.1%} / référence {mka:5.1%}")


def softmax(z):
    z = z - z.max(-1, keepdims=True)
    e = np.exp(z)
    return e / e.sum(-1, keepdims=True)


def fit_corr(Hh, base, y, lam, steps=300, lr=0.01, prior=None, sw=None):
    """v445 : la couche d'un perso (matchup) : une correction de la dernière couche, apprise sur ses seuls exemples,
    tirée vers 0 (ou vers `prior`) par lam : sans exemples, c'est le réseau universel."""
    Ha = np.hstack([Hh, np.ones((len(Hh), 1), np.float32)])
    V = np.zeros((Ha.shape[1], N_ACT)) if prior is None else prior.copy()
    P0 = np.zeros_like(V) if prior is None else prior
    m, v = np.zeros_like(V), np.zeros_like(V)
    sw = np.ones(len(y)) if sw is None else sw
    sw = sw / sw.sum()
    for t in range(1, steps + 1):
        g = softmax(base + Ha @ V)
        g[np.arange(len(y)), y] -= 1
        G = Ha.T @ (g * sw[:, None]) + lam * (V - P0)
        m = 0.9 * m + 0.1 * G
        v = 0.999 * v + 0.001 * G * G
        V -= lr * (m / (1 - 0.9 ** t)) / (np.sqrt(v / (1 - 0.999 ** t)) + 1e-8)
    return V


def online_loss(Hh, base, y, frm, eta, lam, V0=None, H=20):
    """v445 : la couche du joueur, apprise PENDANT la partie (comme dans le bot) : chaque exemple est d'abord prédit ; il
    n'est appris qu'une fois sa réponse connue, H frames plus tard (sinon on apprendrait la réponse des exemples voisins,
    qui est la même). Rend la perte moyenne de ces prédictions faites avant d'apprendre."""
    Ha = np.hstack([Hh, np.ones((len(Hh), 1), np.float32)])
    V = np.zeros((Ha.shape[1], N_ACT)) if V0 is None else V0.copy()
    tot, q = 0.0, 0
    for i in range(len(y)):
        while q < i and (frm[i] > frm[q] + H or frm[i] < frm[q]):
            p = softmax(base[q] + Ha[q] @ V)
            g = p.copy()
            g[y[q]] -= 1
            V -= eta * (np.outer(Ha[q], g) + lam * V)
            q += 1
        p = softmax(base[i] + Ha[i] @ V)
        tot -= np.log(p[y[i]] + 1e-9)
    return tot / max(1, len(y))


def balanced(sess):
    """v446 : chaque session (un joueur, une soirée) pèse autant dans la couche d'un perso : une longue session contre le
    même joueur ne fait pas la couche à elle seule (le but : tous les Terry, pas un seul)."""
    w = np.ones(len(sess))
    for s_ in set(sess):
        m = sess == s_
        w[m] = 1.0 / m.sum()
    return w


def hidden(P, Xn):
    _, acts = forward(P, Xn)
    return acts[-2], acts[-1]


def main():
    d = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else None
    X, y, sess, who, ocls, frm = load(d)
    print(f"{len(X)} exemples, {X.shape[1]} entrées, {len(set(sess))} sessions")
    us = sorted(set(sess))
    val_s = set(us[2::5])
    val = np.array([s in val_s for s in sess])
    mean, std = X[~val].mean(0), X[~val].std(0) + 1e-3
    N = lambda A: ((A - mean) / std).astype(np.float32)
    # Les parties contre des humains comptent double (c'est eux qu'il faut prédire).
    w = np.where(who == "cpu", 1.0, 2.0).astype(np.float32)
    rng = np.random.default_rng(444)
    P, hist = train(N(X[~val]), y[~val], w[~val], int(os.environ.get("RESEAU_EP", "80")), rng, N(X[val]), y[val])
    best = int(np.argmin([h[0] for h in hist])) + 1
    for i, (l, a) in enumerate(hist):
        if i + 1 in (1, 10, 20, 40, 60, 80) or i + 1 == best:
            print(f"  époque {i + 1:2d} : perte à l'examen {l:.3f}, juste {a:.1%}{'  <- la meilleure' if i + 1 == best else ''}")
    rng = np.random.default_rng(444)
    P, _ = train(N(X[~val]), y[~val], w[~val], best, rng)
    T = markov_table(y[~val], ocls[~val])
    pv, _ = forward(P, N(X[val]))
    Tv = T[ocls[val]]
    yv, wv = y[val], who[val]
    print(f"examen ({val.sum()} exemples de {len(val_s)} sessions jamais vues) :")
    report("tous", np.ones(len(yv), bool), pv, yv, Tv)
    report("humains", wv != "cpu", pv, yv, Tv)
    report("terry", wv == "terry", pv, yv, Tv)
    report("cpu", wv == "cpu", pv, yv, Tv)
    ll = -np.log(pv[np.arange(len(yv)), yv] + 1e-9).mean()
    llm = -np.log(Tv[np.arange(len(yv)), yv] + 1e-9).mean()
    # v445 : universel -> perso (matchup) -> joueur.
    Ht, Lt = hidden(P, N(X[~val]))
    Hv, Lv = hidden(P, N(X[val]))
    yt, wt = y[~val], who[~val]
    sv = sess[val]
    print("couches perso et joueur (perte à l'examen, plus bas = mieux) :")
    mus = {}
    for c in sorted(set(wt) - {"cpu", "?"}):
        mt, mv = wt == c, wv == c
        if mt.sum() < 300:
            continue
        V = fit_corr(Ht[mt], Lt[mt], yt[mt], LAM_MU, sw=balanced(sess[~val][mt]))
        mus[c] = V
        if mv.sum() == 0:
            print(f"  {c:<10} couche apprise sur {mt.sum()} exemples (pas d'examen : aucune session de côté)")
            continue
        Ha = np.hstack([Hv[mv], np.ones((mv.sum(), 1), np.float32)])
        l0 = -np.log(softmax(Lv[mv])[np.arange(mv.sum()), yv[mv]] + 1e-9).mean()
        l1 = -np.log(softmax(Lv[mv] + Ha @ V)[np.arange(mv.sum()), yv[mv]] + 1e-9).mean()
        # Le joueur, appris en partie, session par session (repart de zéro à chaque session de l'examen).
        lp, n = 0.0, 0
        for s_ in sorted(set(sv[mv])):
            ms = mv & (sv == s_)
            base = Lv[ms] + np.hstack([Hv[ms], np.ones((ms.sum(), 1), np.float32)]) @ V
            lp += online_loss(Hv[ms], base, yv[ms], frm[val][ms], ETA_J, LAM_J) * ms.sum(); n += ms.sum()
        print(f"  {c:<10} {mv.sum():5d} exemples : universel {l0:.3f} | + perso {l1:.3f} | + perso + joueur appris en partie {lp / n:.3f}")
    # v446 : un Terry jamais vu : la couche Terry apprise sur les AUTRES sessions, testée sur celle-ci (joueur à zéro).
    Hall, Lall = hidden(P, N(X))
    mt_all = who == "terry"
    ts = sorted(set(sess[mt_all]))
    if len(ts) >= 3:
        tot = np.zeros(3); n = 0
        for s_ in ts:
            te = mt_all & (sess == s_)
            tr = mt_all & (sess != s_)
            V = fit_corr(Hall[tr], Lall[tr], y[tr], LAM_MU, sw=balanced(sess[tr]))
            Ha_ = np.hstack([Hall[te], np.ones((te.sum(), 1), np.float32)])
            b = Lall[te] + Ha_ @ V
            l0 = -np.log(softmax(Lall[te])[np.arange(te.sum()), y[te]] + 1e-9).mean()
            l1 = -np.log(softmax(b)[np.arange(te.sum()), y[te]] + 1e-9).mean()
            l2 = online_loss(Hall[te], b, y[te], frm[te], ETA_J, LAM_J)
            tot += np.array([l0, l1, l2]) * te.sum(); n += te.sum()
        tot /= n
        print(f"  terry, chaque session à son tour mise de côté ({len(ts)} sessions, {n} exemples ; le réseau universel a pu voir certaines) :"
              f" universel {tot[0]:.3f} | + Terry appris sur les autres {tot[1]:.3f} | + adaptation en partie {tot[2]:.3f}")
    if out is None:
        return
    if ll >= llm:
        print("!! le réseau ne fait pas mieux que la référence : poids non écrits")
        sys.exit(1)
    # Les poids finaux : tout est appris (examen compris), même nombre d'époques.
    mean, std = X.mean(0), X.std(0) + 1e-3
    rng = np.random.default_rng(444)
    P, _ = train(N(X), y, w, best, rng)
    T = markov_table(y, ocls)
    with open(out, "w", encoding="utf-8") as f:
        f.write(f"# v444 / v445 : réseau qui prédit l'adversaire, entraîné par tools/reseau/entrainer.py sur {len(X)} exemples ({len(set(sess))} sessions)\n")
        f.write(f"# examen avant l'entraînement final : perte réseau {ll:.3f} / référence {llm:.3f}\n")
        f.write(f"reseau 1 {X.shape[1]} {N_ACT}\n")
        f.write("moyenne " + " ".join(f"{v:.6g}" for v in mean) + "\n")
        f.write("ecart " + " ".join(f"{v:.6g}" for v in std) + "\n")
        for W, b in P:
            f.write(f"couche {W.shape[0]} {W.shape[1]}\n")
            for j in range(W.shape[1]):
                f.write(f"{b[j]:.6g} " + " ".join(f"{v:.6g}" for v in W[:, j]) + "\n")
        for c in range(N_CLS):
            f.write("markov " + " ".join(f"{v:.6g}" for v in T[c]) + "\n")
        # v445 : la couche de chaque perso assez vu (tous les joueurs de ce perso).
        Ha, La = hidden(P, N(X))
        for c in sorted(set(who) - {"cpu", "?"}):
            mc = who == c
            if mc.sum() < 300:
                continue
            V = fit_corr(Ha[mc], La[mc], y[mc], LAM_MU, sw=balanced(sess[mc]))
            f.write(f"perso {c} " + " ".join(f"{v:.6g}" for v in V.ravel()) + "\n")
            print(f"  couche du perso {c} : {mc.sum()} exemples")
        f.write(f"apprentissage {ETA_J:.6g} {LAM_J:.6g}\n")
        # Trois exemples avec les probabilités calculées ici : le test du bot (reseau_parite) vérifie qu'il trouve les mêmes.
        pe, _ = forward(P, N(X[:3]))
        for i in range(3):
            f.write("essai " + " ".join(f"{v:.6g}" for v in X[i]) + " " + " ".join(f"{v:.6g}" for v in pe[i]) + "\n")
    print(f"poids écrits dans {out}")


if __name__ == "__main__":
    main()
