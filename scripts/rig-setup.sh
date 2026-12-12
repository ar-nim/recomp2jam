#!/usr/bin/env bash
# rig-setup.sh — configure the local exe rig on a fresh host (2026-12-12).
#
# Usage:
#   scripts/rig-setup.sh [all|memoryer|wine-prefix|exe-copy|injectors|probe]
#
# The rig prerequisites named in docs/audio-open-items-statics.md (Wave 3):
# a Memoryer server, a Korean-locale Wine prefix, and the 7.55 exe copy
# under ~/scratch/run-full. This script builds all three idempotently and
# keeps every byte outside the repo: game bytes land only in the run-full
# copy and the slot-backed install-root, server and font downloads land in
# ~/memoryer-local / ~/scratch caches, and only hashes are ever printed.
#
# Phases:
#   memoryer     Download the pinned Memoryer 7.2.0 linux-x64 release
#                (SirusDoma/Mozart.Encore v7.2.0, sha256 pinned below) into
#                ~/memoryer-local, point its relay endpoints at 127.0.0.1
#                with the relay itself disabled (the rig preflight requires
#                the relay ports free; see scripts/lib/rig-preflight.sh),
#                import client metadata from install-root/O2Jam, migrate the
#                Sqlite DB, and register + authorize the three documented
#                rig accounts (1 tester, 2 tester2, 3 t207probe) when their
#                rows are absent. tester is set to level 2, matching the
#                mint shape recorded in docs/wine-boot.md Attempt 4.
#                Authorize output carries the session token: it is
#                redirected to a local log in the server dir, never printed.
#                DB-changing steps are skipped while a server already
#                listens on the Memoryer port.
#   wine-prefix  Build the Korean-locale prefix (docs/wine-boot.md
#                Attempt 5): a user-local ko_KR.UTF-8 locale under
#                ~/.local/share/wine-locales, `wineboot -i` with the
#                wine-mono overlay disabled (docs/rig-runbook.md
#                "Wine component prompt"), Baekmuk fonts (pinned Debian
#                fonts-baekmuk deb) plus the host Noto CJK face in the
#                prefix Fonts dir, and the FontLink\SystemLink fallback
#                (Tahoma / Microsoft Sans Serif / MS Shell Dlg ->
#                gulim.ttf,Baekmuk Gulim + Noto Sans CJK KR) written for
#                both registry views, written with `reg add` multi-sz:
#                on Wine 11.23 `regedit /s` cannot open that key
#                (measured 2026-12-12), while `reg add` stores the
#                same multi-sz directly. The Attempt 5 single-byte
#                hex(7) payload was a regedit-import workaround and
#                is not needed on this path.
#   exe-copy     Copy install-root/O2Jam to ~/scratch/run-full when no
#                copy is there, and verify the pinned 7.55 exe sha256. An
#                existing copy is never overwritten: a later lane may have
#                swapped records in it (e.g. Tutorial.ojm entry swaps).
#   injectors    Build the SendInput helper and the relay-fastfail
#                interposer (scripts/rig-wine.sh) into the injector dir.
#   probe        Read-only checks: Memoryer TCP answer + listener identity,
#                DB account/token presence (token hashes only), exe sha256,
#                Wine prefix smoke + codepages, injector artifacts.
#
# `all` (the default) runs every phase, starts Memoryer through
# scripts/memoryer-start.sh when its port is free, then probes.
#
# Environment overrides (defaults shown):
#   MEMORYER_DIR            ~/memoryer-local
#   MEMORYER_CACHE_DIR      ~/scratch/memoryer-7.2.0
#   MEMORYER_RIG_PASSWORD   riglocal1   (synthetic local test password)
#   RIG_RUN_FULL_DIR        ~/scratch/run-full
#   RIG_SETUP_PREFIX        ~/scratch/wine-prefix-ko
#   RIG_WINE_INJECTOR_DIR   ~/scratch/240-fix/injector
#   RIG_SETUP_CLIENT_DIR    <repo>/install-root/O2Jam (hermetic test seam)
#   RIG_MEMORYER_PORT       15010
#
# Exit codes follow scripts/lib/rig-preflight.sh where one fits (13 =
# Memoryer down, 14 = install-root unreadable, 15 = prefix problem);
# other failures exit 1, usage exits 2.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
# shellcheck source=lib/rig-preflight.sh
. "$SCRIPT_DIR/lib/rig-preflight.sh"

MEMORYER_DIR="${MEMORYER_DIR:-$HOME/memoryer-local}"
MEMORYER_CACHE_DIR="${MEMORYER_CACHE_DIR:-$HOME/scratch/memoryer-7.2.0}"
MEMORYER_ZIP_NAME="Memoryer.Encore-linux-x64-7.2.0.zip"
MEMORYER_ZIP_URL="https://github.com/SirusDoma/Mozart.Encore/releases/download/v7.2.0/$MEMORYER_ZIP_NAME"
MEMORYER_ZIP_SHA256="500eb64e0a8826f01fe8352bd7dcc05d239677b5fc604b8b5523f1b56edec3ee"
MEMORYER_RIG_PASSWORD="${MEMORYER_RIG_PASSWORD:-riglocal1}"
MEMORYER_PORT="${RIG_MEMORYER_PORT:-15010}"
RUN_FULL_DIR="${RIG_RUN_FULL_DIR:-$HOME/scratch/run-full}"
EXE_SHA256="83a045418b6219ba340681766b33de2bfbb5ff51b813ef4e2e9dd1def72c823b"
PREFIX_DIR="${RIG_SETUP_PREFIX:-$HOME/scratch/wine-prefix-ko}"
INJECTOR_DIR="${RIG_WINE_INJECTOR_DIR:-$HOME/scratch/240-fix/injector}"
export RIG_WINE_INJECTOR_DIR="$INJECTOR_DIR"
LOCALE_DIR="$HOME/.local/share/wine-locales"
BAEKMUK_CACHE_DIR="${RIG_SETUP_BAEKMUK_CACHE:-$HOME/scratch/fonts-baekmuk}"
BAEKMUK_DEB="fonts-baekmuk_2.2-16_all.deb"
BAEKMUK_DEB_URL="https://deb.debian.org/debian/pool/main/f/fonts-baekmuk/$BAEKMUK_DEB"
BAEKMUK_DEB_SHA256="3809d4739c575ef0c0769cd81fee27b36aaea9de59d186ab5dc2fb326d60c9f6"
CLIENT_DIR="${RIG_SETUP_CLIENT_DIR:-$REPO_ROOT/install-root/O2Jam}"

note() { echo "rig-setup: $*"; }
die() { echo "rig-setup: $*" >&2; exit 1; }

sha256_of() { sha256sum "$1" | awk '{print $1}'; }

download_pinned() {
  # download_pinned URL DEST SHA256 — fetch into DEST.tmp, verify, move.
  local url="$1" dest="$2" want="$3" tmp
  if [ -f "$dest" ] && [ "$(sha256_of "$dest")" = "$want" ]; then
    note "cached $dest (sha256 verified)"
    return 0
  fi
  mkdir -p "$(dirname "$dest")"
  tmp="$dest.tmp"
  note "downloading $url"
  curl -fsSL --retry 2 -o "$tmp" "$url" || die "download failed: $url"
  local got
  got="$(sha256_of "$tmp")"
  [ "$got" = "$want" ] || die "sha256 mismatch for $url (got $got, want $want)"
  mv "$tmp" "$dest"
  note "pinned $dest sha256 $got"
}

# ---------------------------------------------------------------- memoryer

memoryer_python() {
  # memoryer_python PROGRAM [ARGS...] — read/write the local server DB.
  python3 - "$MEMORYER_DIR/O2JAM.db" "$@" <<'PYEOF'
import sqlite3, sys
path, prog, args = sys.argv[1], sys.argv[2], sys.argv[3:]
db = sqlite3.connect(path)
if prog == "accounts":
    logins = {r[0]: (r[1] or "") for r in db.execute(
        "select USER_INDEX_ID, TUSER_ID from t_o2jam_login")}
    members = {r[0] for r in db.execute("select userid from member")}
    chars = {r[0]: r[1] for r in db.execute(
        "select USER_INDEX_ID, Level from t_o2jam_charinfo")}
    for uid, name in ((1, "tester"), (2, "tester2"), (3, "t207probe")):
        print(f"{uid}\t{name}\t{int(name in members)}\t{int(uid in chars)}\t"
              f"{chars.get(uid, '')}\t{int(bool(logins.get(uid)))}")
elif prog == "tester_level2":
    db.execute("update t_o2jam_charinfo set Level = 2 where USER_INDEX_ID = 1")
    db.execute(
        "update t_o2jam_user_ranking set Level = 2, User_ID = 'tester', "
        "User_NickName = 'tester' where User_Index_ID = 1")
    db.commit()
elif prog == "token_hashes":
    import hashlib
    for uid, name, token in db.execute(
            "select l.USER_INDEX_ID, c.USER_NICKNAME, l.TUSER_ID "
            "from t_o2jam_login l join t_o2jam_charinfo c "
            "on c.USER_INDEX_ID = l.USER_INDEX_ID order by l.USER_INDEX_ID"):
        digest = hashlib.sha256((token or "").encode()).hexdigest()[:12]
        print(f"login uid={uid} name={name} token_len={len(token or '')} "
              f"token_sha256_12={digest}")
else:
    sys.exit(f"unknown program {prog}")
PYEOF
}

phase_memoryer() {
  note "phase memoryer ($MEMORYER_DIR)"
  local bin="$MEMORYER_DIR/Memoryer.Encore"
  mkdir -p "$MEMORYER_DIR"
  if [ ! -x "$bin" ] && [ ! -f "$MEMORYER_DIR/bin/Memoryer.Encore.dll" ]; then
    local zip="$MEMORYER_CACHE_DIR/$MEMORYER_ZIP_NAME"
    download_pinned "$MEMORYER_ZIP_URL" "$zip" "$MEMORYER_ZIP_SHA256"
    python3 - "$zip" "$MEMORYER_DIR" <<'PYEOF'
import sys, zipfile
zip_path, dest = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(zip_path) as zf:
    for name in ("Memoryer.Encore", "README.md"):
        zf.extract(name, dest)
PYEOF
    chmod +x "$bin"
    note "extracted Memoryer.Encore (self-contained linux-x64, v7.2.0)"
  fi
  if [ ! -f "$MEMORYER_DIR/config.ini" ]; then
    python3 - "$MEMORYER_CACHE_DIR/$MEMORYER_ZIP_NAME" "$MEMORYER_DIR/config.ini" <<'PYEOF'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as zf:
    open(sys.argv[2], "wb").write(zf.read("config.ini"))
PYEOF
  fi
  # Local-rig config: relay endpoints at 127.0.0.1, relay itself disabled
  # so the rig preflight relay-port check passes (ports stay free).
  python3 - "$MEMORYER_DIR/config.ini" <<'PYEOF'
import pathlib, re, sys
p = pathlib.Path(sys.argv[1])
section = ""
out = []
for line in p.read_text().splitlines():
    m = re.match(r"\s*\[([^\]]+)\]", line)
    if m:
        section = m.group(1).strip()
    line = re.sub(r'^(\s*Address=)203\.238\.136\.\d+', r'\g<1>127.0.0.1', line)
    if section == "Relay" and re.match(r"\s*Enabled\s*=", line):
        line = re.sub(r"(Enabled\s*=\s*).*", r"\g<1>false", line)
    out.append(line)
p.write_text("\n".join(out) + "\n")
PYEOF
  note "config.ini: relay endpoints 127.0.0.1, [Relay] Enabled=false"

  if rig_port_in_use "$MEMORYER_PORT"; then
    note "port $MEMORYER_PORT already answers; skipping DB import/migrate/account steps while the server runs"
    return 0
  fi
  [ -x "$bin" ] || die "no server binary at $bin (the legacy bin/ layout is started, not built, by this script)"
  [ -d "$CLIENT_DIR" ] || {
    echo "rig-setup: client dir $CLIENT_DIR unreadable — run scripts/worktree-setup.sh first" >&2
    exit "$RIG_E_DATA"
  }
  if [ ! -f "$MEMORYER_DIR/OJNList.dat" ]; then
    (cd "$MEMORYER_DIR" && timeout 120 ./Memoryer.Encore metadata:import "$CLIENT_DIR") \
      || die "metadata:import failed"
    note "metadata imported from $CLIENT_DIR"
  fi
  if [ ! -f "$MEMORYER_DIR/O2JAM.db" ]; then
    (cd "$MEMORYER_DIR" && timeout 120 ./Memoryer.Encore db:migrate) \
      || die "db:migrate failed"
    note "database migrated ($MEMORYER_DIR/O2JAM.db)"
  fi
  # Accounts: register missing users, authorize missing login rows, then
  # pin tester to level 2 (docs/wine-boot.md Attempt 4 mint shape).
  local uid name member char level login
  while IFS=$'\t' read -r uid name member char level login; do
    if [ "$member" != "1" ]; then
      (cd "$MEMORYER_DIR" && timeout 60 ./Memoryer.Encore user:register "$name" "$MEMORYER_RIG_PASSWORD" >/dev/null) \
        || die "user:register $name failed"
      note "registered $name (uid $uid)"
    fi
    if [ "$login" != "1" ]; then
      # Authorize prints the session token; keep it in a local log only.
      (cd "$MEMORYER_DIR" && timeout 60 ./Memoryer.Encore user:authorize "$name" "$MEMORYER_RIG_PASSWORD" \
        >"authorize-$name.log" 2>&1) || die "user:authorize $name failed (see $MEMORYER_DIR/authorize-$name.log)"
      note "authorized $name (uid $uid); token kept in $MEMORYER_DIR/authorize-$name.log"
    fi
  done < <(memoryer_python accounts)
  memoryer_python tester_level2
  note "accounts ready: 1=tester(level 2) 2=tester2(level 1) 3=t207probe(level 1)"
}

start_memoryer() {
  if rig_port_in_use "$MEMORYER_PORT"; then
    note "Memoryer already answers on :$MEMORYER_PORT ($(rig_server_identity "$MEMORYER_PORT" 2>/dev/null || echo identity-unavailable))"
    return 0
  fi
  bash "$SCRIPT_DIR/memoryer-start.sh" || die "memoryer-start.sh failed"
  local tries=0
  while [ "$tries" -lt 25 ]; do
    rig_port_in_use "$MEMORYER_PORT" && return 0
    sleep 0.4
    tries=$((tries + 1))
  done
  die "Memoryer did not answer on :$MEMORYER_PORT after start (see $MEMORYER_DIR/server.log)"
}

# ---------------------------------------------------------------- exe copy

phase_exe_copy() {
  note "phase exe-copy ($RUN_FULL_DIR)"
  [ -d "$CLIENT_DIR" ] || {
    echo "rig-setup: client dir $CLIENT_DIR unreadable — run scripts/worktree-setup.sh first" >&2
    exit "$RIG_E_DATA"
  }
  local exe="$RUN_FULL_DIR/OTwo.exe"
  if [ -f "$exe" ]; then
    local got
    got="$(sha256_of "$exe")"
    [ "$got" = "$EXE_SHA256" ] || die "$exe sha256 $got is not the pinned 7.55 hash; refusing to overwrite an existing copy"
    note "exe copy present, sha256 verified; leaving the tree untouched (record swaps live here)"
    return 0
  fi
  mkdir -p "$RUN_FULL_DIR"
  note "copying $CLIENT_DIR -> $RUN_FULL_DIR (first copy only)"
  cp -a --reflink=auto "$CLIENT_DIR/." "$RUN_FULL_DIR/" || die "exe copy failed"
  local got2
  got2="$(sha256_of "$exe")"
  [ "$got2" = "$EXE_SHA256" ] || die "copied exe sha256 $got2 is not the pinned 7.55 hash"
  note "exe copy ready: $exe sha256 $got2"
}

phase_wine_prefix() {
  note "phase wine-prefix ($PREFIX_DIR)"
  command -v wineboot >/dev/null || die "wineboot not found (install wine)"
  command -v localedef >/dev/null || die "localedef not found"

  # User-local ko_KR.UTF-8 locale (docs/wine-boot.md Attempt 5 step 1).
  if ! locale -a 2>/dev/null | grep -qE '^ko_KR\.utf-?8$' && [ ! -d "$LOCALE_DIR/ko_KR.UTF-8" ]; then
    mkdir -p "$LOCALE_DIR"
    localedef -i ko_KR -f UTF-8 "$LOCALE_DIR/ko_KR.UTF-8" || die "localedef failed"
    note "built user-local ko_KR.UTF-8 under $LOCALE_DIR"
  fi

  local xvfb_pid="" display=""
  cleanup_display() {
    [ -n "$xvfb_pid" ] && kill "$xvfb_pid" 2>/dev/null || true
  }

  if [ ! -f "$PREFIX_DIR/system.reg" ]; then
    # wineboot needs an X display; borrow a free private one and stop it
    # by its recorded PID afterwards (never a pattern kill).
    local n
    for n in 155 156 157 158 159; do
      [ -e "/tmp/.X11-unix/X$n" ] || { display=":$n"; break; }
    done
    [ -n "$display" ] || die "no free display in :155-:159 for wineboot"
    Xvfb "$display" -screen 0 800x600x24 >/dev/null 2>&1 &
    xvfb_pid=$!
    local tries=0
    while [ ! -e "/tmp/.X11-unix/X${display#:}" ] && [ "$tries" -lt 50 ]; do
      sleep 0.2
      tries=$((tries + 1))
    done
    mkdir -p "$PREFIX_DIR"
    note "wineboot -i on $display (fresh prefix; this is the slow step)"
    if ! env -u WAYLAND_DISPLAY -u XDG_SESSION_TYPE -u WAYLAND_SOCKET \
        DISPLAY="$display" LANG=ko_KR.UTF-8 LOCPATH="$LOCALE_DIR" \
        WINEDLLOVERRIDES="mscoree,mshtml=" WINEPREFIX="$PREFIX_DIR" \
        timeout 1200 wineboot -i >"$PREFIX_DIR.wineboot.log" 2>&1; then
      cleanup_display
      die "wineboot failed (see $PREFIX_DIR.wineboot.log)"
    fi
    cleanup_display
    xvfb_pid=""
    note "wineboot done (log $PREFIX_DIR.wineboot.log)"
  else
    note "prefix registry present; skipping wineboot"
  fi

  wine_prefix_env() {
    env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET \
      LANG=ko_KR.UTF-8 LOCPATH="$LOCALE_DIR" \
      WINEDLLOVERRIDES="mscoree,mshtml=" WINEPREFIX="$PREFIX_DIR" "$@"
  }

  # Fonts: Baekmuk (pinned deb) + host Noto CJK, into the prefix Fonts dir.
  local fonts_dir="$PREFIX_DIR/drive_c/windows/Fonts"
  mkdir -p "$fonts_dir"
  local baekmuk_dir="$BAEKMUK_CACHE_DIR/fonts"
  if [ ! -f "$baekmuk_dir/gulim.ttf" ]; then
    local deb="$BAEKMUK_CACHE_DIR/$BAEKMUK_DEB"
    download_pinned "$BAEKMUK_DEB_URL" "$deb" "$BAEKMUK_DEB_SHA256"
    python3 - "$deb" "$baekmuk_dir" <<'PYEOF'
import pathlib, sys, tarfile
deb = pathlib.Path(sys.argv[1]).read_bytes()
assert deb[:8] == b"!<arch>\n", "not a deb archive"
off, members = 8, {}
while off < len(deb):
    hdr = deb[off:off + 60]
    name = hdr[0:16].decode().strip().removesuffix("/")
    size = int(hdr[48:58].decode().strip())
    members[name] = deb[off + 60:off + 60 + size]
    off += 60 + size + (size % 2)
data = members[[k for k in members if k.startswith("data.tar")][0]]
out = pathlib.Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
import io
with tarfile.open(fileobj=io.BytesIO(data)) as tf:
    for member in tf.getmembers():
        if member.name.endswith((".ttf", ".otf")):
            src = tf.extractfile(member)
            if src is not None:
                (out / pathlib.Path(member.name).name).write_bytes(src.read())
PYEOF
    note "extracted Baekmuk fonts to $baekmuk_dir"
  fi
  local f
  for f in gulim.ttf batang.ttf dotum.ttf; do
    [ -f "$baekmuk_dir/$f" ] && cp -f "$baekmuk_dir/$f" "$fonts_dir/$f"
  done
  local noto_entries="gulim.ttf,Baekmuk Gulim"
  if [ -f /usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc ]; then
    cp -f /usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc "$fonts_dir/NotoSansCJK-Regular.ttc"
    noto_entries="$noto_entries|NotoSansCJK-Regular.ttc,Noto Sans CJK KR"
  fi

  # FontLink\SystemLink in both registry views via `reg add` multi-sz
  # (entries joined by a literal \0). Wine 11.23 regedit cannot open
  # this key; reg add stores the same value (verified by re-query in
  # the 2026-12-12 setup run, docs/rig-runbook.md rig-setup section).
  local entries_d="${noto_entries//|/\\0}"
  local hive font_name
  for hive in 'HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\FontLink\SystemLink' \
              'HKLM\SOFTWARE\Wow6432Node\Microsoft\Windows NT\CurrentVersion\FontLink\SystemLink'; do
    for font_name in Tahoma "Microsoft Sans Serif" "MS Shell Dlg"; do
      wine_prefix_env timeout 60 wine reg add "$hive" /v "$font_name" \
        /t REG_MULTI_SZ /d "$entries_d" /f >/dev/null 2>&1 \
        || die "wine reg add FontLink $font_name failed (see docs/wine-boot.md Attempt 5)"
    done
  done
  note "FontLink written: Tahoma/Microsoft Sans Serif/MS Shell Dlg -> $noto_entries"

  # Smoke: prefix answers under the Korean locale and reports CP949.
  local smoke
  smoke="$(wine_prefix_env timeout 120 wine cmd /c echo RIG_SETUP_WINE_OK 2>/dev/null)" \
    || die "wine smoke failed in $PREFIX_DIR"
  case "$smoke" in *RIG_SETUP_WINE_OK*) ;; *) die "wine smoke unexpected output: $smoke" ;; esac
  local codepages
  codepages="$(wine_prefix_env timeout 60 wine reg query 'HKCU\Software\Wine\Fonts' /v Codepages 2>/dev/null || true)"
  case "$codepages" in
    *949*) note "wine smoke OK; HKCU\\Software\\Wine\\Fonts Codepages reports 949" ;;
    *) note "wine smoke OK; codepages query did not report 949 (output: $(printf '%s' "$codepages" | tr '\n' ' '))" ;;
  esac
  wine_prefix_env wineserver -k 2>/dev/null || true
}

# ---------------------------------------------------------------- injectors

phase_injectors() {
  note "phase injectors ($INJECTOR_DIR)"
  bash "$SCRIPT_DIR/rig-wine.sh" build-injector "$INJECTOR_DIR"
  bash "$SCRIPT_DIR/rig-wine.sh" build-relay-fastfail "$INJECTOR_DIR"
}

# ---------------------------------------------------------------- probe

probe_failures=0
probe_check() {
  # probe_check LABEL COMMAND...
  local label="$1"; shift
  if "$@" >/dev/null 2>&1; then
    note "probe PASS $label"
  else
    note "probe FAIL $label"
    probe_failures=$((probe_failures + 1))
  fi
}

check_memoryer_answers() {
  rig_port_in_use "$MEMORYER_PORT" || return 1
  rig_server_identity "$MEMORYER_PORT" >/dev/null 2>&1 || return 1
}

check_db_accounts() {
  [ -f "$MEMORYER_DIR/O2JAM.db" ] || return 1
  memoryer_python token_hashes >/dev/null 2>&1 || return 1
  local count
  count="$(memoryer_python token_hashes | wc -l)"
  [ "$count" -eq 3 ]
}

check_exe_sha() {
  [ -f "$RUN_FULL_DIR/OTwo.exe" ] || return 1
  [ "$(sha256_of "$RUN_FULL_DIR/OTwo.exe")" = "$EXE_SHA256" ]
}

check_wine_prefix() {
  [ -f "$PREFIX_DIR/system.reg" ] || return 1
  [ -f "$PREFIX_DIR/drive_c/windows/Fonts/gulim.ttf" ] || return 1
  local out
  out="$(env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET LANG=ko_KR.UTF-8 \
    LOCPATH="$LOCALE_DIR" WINEDLLOVERRIDES="mscoree,mshtml=" \
    WINEPREFIX="$PREFIX_DIR" timeout 120 wine cmd /c echo RIG_SETUP_WINE_OK 2>/dev/null)" || return 1
  case "$out" in *RIG_SETUP_WINE_OK*) ;; *) return 1 ;; esac
  env -u WAYLAND_DISPLAY -u WAYLAND_SOCKET LANG=ko_KR.UTF-8 \
    LOCPATH="$LOCALE_DIR" WINEDLLOVERRIDES="mscoree,mshtml=" \
    WINEPREFIX="$PREFIX_DIR" wineserver -k >/dev/null 2>&1 || true
}

check_injectors() {
  [ -f "$INJECTOR_DIR/sendinput-helper.exe.so" ] && [ -f "$INJECTOR_DIR/relay-fastfail.so" ]
}

phase_probe() {
  note "phase probe"
  probe_check "wine-version ($(wine --version 2>/dev/null || echo missing))" wine --version
  probe_check "memoryer-answers :$MEMORYER_PORT ($(rig_server_identity "$MEMORYER_PORT" 2>/dev/null || echo no-identity))" check_memoryer_answers
  probe_check "memoryer-accounts (3 login rows)" check_db_accounts
  if [ -f "$MEMORYER_DIR/O2JAM.db" ]; then
    memoryer_python token_hashes | while IFS= read -r line; do note "  $line"; done
  fi
  probe_check "exe-copy sha256 $EXE_SHA256 at $RUN_FULL_DIR/OTwo.exe" check_exe_sha
  probe_check "wine-prefix smoke at $PREFIX_DIR" check_wine_prefix
  probe_check "injectors at $INJECTOR_DIR" check_injectors
  if [ "$probe_failures" -gt 0 ]; then
    note "probe FAILED ($probe_failures check(s))"
    return 1
  fi
  note "probe PASS (all checks)"
}

# ---------------------------------------------------------------- main

usage() {
  echo "usage: rig-setup.sh [all|memoryer|wine-prefix|exe-copy|injectors|probe]" >&2
}

main() {
  local phase="${1:-all}"
  case "$phase" in
    all)
      phase_memoryer
      phase_exe_copy
      phase_wine_prefix
      phase_injectors
      start_memoryer
      phase_probe
      ;;
    memoryer) phase_memoryer ;;
    wine-prefix) phase_wine_prefix ;;
    exe-copy) phase_exe_copy ;;
    injectors) phase_injectors ;;
    probe) phase_probe ;;
    *) usage; exit "$RIG_E_USAGE" ;;
  esac
}

main "$@"
