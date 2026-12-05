#!/usr/bin/env bash
cd "$(dirname "$0")"
IP=$(cat .switch_ip 2>/dev/null)
FTP="ftp://$IP:5000"
FTPAUTH=(); [ -f .switch_ftp ] && FTPAUTH=(--user "$(cat .switch_ftp)")
FTPPL="$FTP/atmosphere/contents/01006A800016E000/romfs/skyline/plugins"
SD="mtp://$(cat .switch_mtp 2>/dev/null)/SD Card"
PL="$SD/atmosphere/contents/01006A800016E000/romfs/skyline/plugins"
OFF="$SD/ultimate/plugins_off"
case "$1" in
  maj)
    source "$HOME/.cargo/env" 2>/dev/null
    V=$(sed -n 's/^const VERSION: &str = "\(.*\)";/\1/p' src/lib.rs)
    echo "== compilation de kazuyabot $V"
    cargo skyline build --release || { echo "!! La compilation a échoué : RIEN n'a été installé, la Switch garde l'ancienne version."; exit 1; }
    NRO=target/aarch64-skyline-switch/release/libkazuyabot.nro
    if [ ! -f "$NRO" ]; then
      NRO=$(find target -name 'libkazuyabot.nro' -path '*release*' -printf '%T@ %p\n' 2>/dev/null | sort -rn | head -1 | cut -d' ' -f2-)
    fi
    [ -n "$NRO" ] && [ -f "$NRO" ] || { echo "!! libkazuyabot.nro introuvable après la compilation : rien n'a été installé."; exit 1; }
    if [ -n "$WIFI" ] || ! gio info "$PL/" >/dev/null 2>&1; then
      [ -n "$IP" ] || { echo "!! Switch introuvable en MTP, et pas d'adresse IP notée (./bot.sh ip <adresse>) : rien n'a été installé."; exit 1; }
      echo "== pas de câble : envoi par le Wi-Fi ($IP, FTP)"
      ok=""
      for i in 1 2 3 4 5; do
        if curl -sS --connect-timeout 8 "${FTPAUTH[@]}" -T "$NRO" "$FTPPL/libkazuyabot.nro"; then ok=1; break; fi
        echo "   (FTP occupé, nouvel essai dans 15 s)"; sleep 15
      done
      [ -n "$ok" ] || { echo "!! Envoi FTP raté 5 fois (sys-ftpd allumé ? même Wi-Fi ?) : la Switch garde l'ancien fichier."; exit 1; }
      sleep 3
      S1=$(stat -c %s "$NRO")
      S2=$(curl -sI "${FTPAUTH[@]}" "$FTPPL/libkazuyabot.nro" | sed -n 's/^Content-Length: *\([0-9]*\).*/\1/p')
      if [ "$S1" != "$S2" ]; then echo "!! Sur la Switch le fichier fait ${S2:-?} octets au lieu de $S1 : relance ./bot.sh maj"; exit 1; fi
      echo "== Bot $V installé sur la Switch par le Wi-Fi ($S1 octets, vérifié)."
      echo "== Ferme COMPLÈTEMENT Smash (HOME, puis X sur le jeu) avant de le relancer. Le journal doit commencer par « chargement de la version $V »."
      exit 0
    fi
    gio remove "$PL/libkazuyabot.nro" 2>/dev/null
    gio remove "$PL/libicie_bot.nro" 2>/dev/null && echo "== ancien plugin icie_bot supprimé"
    gio copy "$NRO" "$PL/" || { echo "!! La copie sur la Switch a échoué : relance ./bot.sh maj"; exit 1; }
    S1=$(stat -c %s "$NRO")
    S2=$(gio info -a standard::size "$PL/libkazuyabot.nro" 2>/dev/null | sed -n 's/.*standard::size: *//p')
    if [ "$S1" != "$S2" ]; then echo "!! Sur la Switch le fichier fait ${S2:-0} octets au lieu de $S1 : relance ./bot.sh maj"; exit 1; fi
    echo "== Bot $V installé sur la Switch ($S1 octets, vérifié)."
    echo "== Ferme COMPLÈTEMENT Smash (HOME, puis X sur le jeu) avant de le relancer : un jeu resté en"
    echo "   pause garde l'ancienne version. Le journal doit commencer par « chargement de la version $V »." ;;
  off)
    gio mkdir "$OFF" 2>/dev/null
    for f in "lib$2.nro" "lib$2.nro.off"; do
      if gio info "$PL/$f" >/dev/null 2>&1; then
        gio move "$PL/$f" "$OFF/lib$2.nro" && echo "== $2 désactivé (sorti du dossier plugins)"
        exit 0
      fi
    done
    echo "== $2 introuvable dans le dossier plugins" ;;
  on)
    gio move "$OFF/lib$2.nro" "$PL/lib$2.nro" && echo "== $2 réactivé" ;;
  liste)
    echo "== Actifs (tout fichier du dossier plugins est chargé) :"; gio list "$PL/"
    echo "== Désactivés :"; gio list "$OFF/" 2>/dev/null ;;
  delai)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    case "$2" in [0-8]) ;; *) echo "usage : ./bot.sh delai 5   (0 à 8 frames ; 0 = coupé)"; exit 1 ;; esac
    T=$(mktemp); echo "$2" > "$T"
    if curl -s --connect-timeout 8 "${FTPAUTH[@]}" -T "$T" "$FTP/ultimate/kazuyabot/delai_test.txt"; then echo "== délai simulé : $2 frame(s) (contre le CPU et au labo ; pris en compte au prochain début de match)"; else echo "!! envoi raté (Switch injoignable ?)"; fi
    rm -f "$T" ;;
  ip)
    [ -n "$2" ] || { echo "usage : ./bot.sh ip 192.168.1.42"; exit 1; }
    echo "$2" > .switch_ip; echo "== adresse de la Switch notée : $2" ;;
  direct)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    mkdir -p live
    OUT="live/direct_$(date +%Y%m%d_%H%M%S).txt"
    echo "== journal en direct de $IP dans $OUT (Ctrl+C pour arrêter)"
    while true; do nc "$IP" 6970 >> "$OUT" 2>/dev/null; sleep 3; done ;;
  chemin)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    curl -s --connect-timeout 8 "${FTPAUTH[@]}" -Q "DELE /ultimate/kazuyabot/labo_chemin.txt" "$FTP/ultimate/kazuyabot/" -o /dev/null \
      && echo "== chemin effacé : au prochain lancement, va toi-même jusqu'à un match Versus, il s'enregistre" \
      || echo "!! pas pu effacer (déjà effacé ? FTP occupé ?)" ;;
  journaux)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    mkdir -p live/sd/logs live/sd/labo
    B="$FTP/ultimate/kazuyabot"
    for f in $(curl -s "${FTPAUTH[@]}" -l "$B/logs/" | sed 's#.*/##' | tr -d '\r' | grep '^session' | sort -V | tail -4); do curl -s "${FTPAUTH[@]}" -o "live/sd/logs/$f" "$B/logs/$f"; done
    curl -s "${FTPAUTH[@]}" -o live/sd/ferps_demos.txt "$B/ferps_demos.txt"
    echo "== journaux récupérés dans live/sd/ :"; ls -la live/sd/logs | tail -4 ;;
  traces)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    mkdir -p live/sd/trace
    B="$FTP/ultimate/kazuyabot"
    S="${2:-$(curl -s --connect-timeout 8 "${FTPAUTH[@]}" -l "$B/logs/" | sed 's#.*/##' | tr -d '\r' | sed -n 's/^session_\([0-9]*\).*/\1/p' | sort -n | tail -1)}"
    [ -n "$S" ] || { echo "!! numéro de session introuvable : ./bot.sh traces <session>"; exit 1; }
    N=0; MISS=0
    for k in $(seq 1 140); do
      f=$(printf "t%s_%03d.txt" "$S" "$k")
      OK=0
      if [ -s "live/sd/trace/$f" ]; then OK=1; else
        for try in 1 2 3 4 5 6; do
          curl -s --connect-timeout 8 --max-time 40 "${FTPAUTH[@]}" -o "live/sd/trace/$f.part" "$B/trace/$f"; RC=$?
          if [ $RC -eq 0 ] && [ -s "live/sd/trace/$f.part" ]; then OK=1; break; fi
          rm -f "live/sd/trace/$f.part"; [ $RC -eq 78 ] && break; sleep 2
        done
      fi
      if [ $OK -eq 1 ]; then
        [ -f "live/sd/trace/$f.part" ] && mv "live/sd/trace/$f.part" "live/sd/trace/$f"; N=$((N+1)); MISS=0
      else
        rm -f "live/sd/trace/$f.part"; MISS=$((MISS+1)); [ "$N" -gt 0 ] && [ "$MISS" -ge 2 ] && break; [ "$MISS" -ge 30 ] && break
      fi
    done
    echo "== trace de la session $S : $N morceaux dans live/sd/trace/" ;;
  donnees)
    [ -n "$IP" ] || { echo "!! ./bot.sh ip <adresse> d'abord"; exit 1; }
    mkdir -p live/sd/donnees
    B="$FTP/ultimate/kazuyabot"
    SESS=$(curl -s --connect-timeout 8 "${FTPAUTH[@]}" -l "$B/logs/" | sed 's#.*/##' | tr -d '\r' | sed -n 's/^session_\([0-9]*\).*/\1/p' | sort -n | uniq | tail -40)
    [ -n "$SESS" ] || { echo "!! liste des sessions introuvable (Switch allumée ? sys-ftpd ?)"; exit 1; }
    LAST=$(echo "$SESS" | tail -1); TOT=0
    for S in $SESS; do
      N=0
      if [ "$S" = "$LAST" ]; then H=$(ls live/sd/donnees/ 2>/dev/null | sed -n "s/^d${S}_\([0-9]*\)\.txt$/\1/p" | sort -n | tail -1); [ -n "$H" ] && rm -f "live/sd/donnees/d${S}_${H}.txt"; fi
      for k in $(seq 1 300); do
        f=$(printf "d%s_%03d.txt" "$S" "$k")
        if [ -s "live/sd/donnees/$f" ]; then N=$((N+1)); continue; fi
        OK=0
        for try in 1 2 3 4 5 6; do
          curl -s --connect-timeout 8 --max-time 60 "${FTPAUTH[@]}" -o "live/sd/donnees/$f.part" "$B/donnees/$f"; RC=$?
          if [ $RC -eq 0 ] && [ -s "live/sd/donnees/$f.part" ]; then OK=1; break; fi
          rm -f "live/sd/donnees/$f.part"; [ $RC -eq 78 ] && break; sleep 2
        done
        [ $OK -eq 1 ] || break
        mv "live/sd/donnees/$f.part" "live/sd/donnees/$f"; N=$((N+1)); TOT=$((TOT+1))
      done
      [ $N -gt 0 ] && echo "   session $S : $N morceaux"
    done
    echo "== données du réseau : $TOT morceaux nouveaux dans live/sd/donnees/ ($(du -sh live/sd/donnees | cut -f1) en tout)" ;;
  *) sed -n 2,16p "$0" ;;
esac
