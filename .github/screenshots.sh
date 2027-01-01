#!/usr/bin/env bash
# Rifà gli screenshot del README: Camallo su un server X virtuale un po' più grande della sua finestra (900×640), nei modi
# dimostrativi della build di debug (CAMALLO_DEMO), con video inventati e senza yt-dlp né ffmpeg veri. Le immagini,
# ritagliate sulla cornice della finestra, finiscono in shots/, da controllare e copiare in docs/. Servono xdotool,
# imagemagick e python3-xlib.
set -euo pipefail
bin="$PWD/target/debug/camallo"
out="$PWD/shots"
mkdir -p "$out"

export HOME=/home/user XDG_CONFIG_HOME=/home/user/.config XDG_DATA_HOME=/home/user/.local/share
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/camallo" "$HOME/Videos"
# Camallo usa il font che fontconfig dà per "sans-serif": Noto Sans, come su Fedora, invece del DejaVu di Ubuntu.
mkdir -p "$XDG_CONFIG_HOME/fontconfig"
cat > "$XDG_CONFIG_HOME/fontconfig/fonts.conf" <<'XML'
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <alias><family>sans-serif</family><prefer><family>Noto Sans</family></prefer></alias>
</fontconfig>
XML
fc-match sans-serif

# La finestra si apre al centro: con 30 punti in più per lato la sua cornice comincia a 32,30.
Xvfb :99 -screen 0 960x700x24 -nolisten tcp -noreset &
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sleep 2
# Camallo disegna da sé la cornice solo dove un gestore di finestre dice di saperlo fare: qui non ce n'è uno, e lo si dichiara.
python3 - <<'PY'
from Xlib import Xatom, display

d = display.Display()
root = d.screen().root
root.change_property(d.intern_atom("_NET_SUPPORTED"), Xatom.ATOM, 32, [d.intern_atom("_GTK_FRAME_EXTENTS")])
root.change_property(d.intern_atom("_NET_SUPPORTING_WM_CHECK"), Xatom.WINDOW, 32, [root.id])
d.sync()
PY

# Prima di ogni scatto il puntatore va sulla barra del titolo, dove non evidenzia niente.
shot() { xdotool mousemove 480 45; sleep "${2:-1.5}"; import -window root -crop 900x640+32+30 +repage "$out/$1.png"; }
# $1: il modo dimostrativo. $2 e $3: aspetto e colore, scritti nelle impostazioni a finestra chiusa.
open_app() {
    pkill -x camallo && sleep 1 || true
    printf '{"mode":"%s","accent":"%s"}' "${2:-dark}" "${3:-violet}" > "$XDG_DATA_HOME/camallo/settings.json"
    CAMALLO_DEMO="$1" "$bin" &
    sleep 15
    pgrep -x camallo > /dev/null || { echo "Camallo non è partito" >&2; exit 1; }
    # Senza un window manager nessuno dà il fuoco alla finestra, e i tasti non arriverebbero.
    xdotool search --sync --name '^Camallo$' windowfocus --sync
}

# Il primo avvio segue il sistema, che qui è chiaro.
open_app full system
shot light-list
# In fondo alla lista: le schede finite, annullate e in rosso.
xdotool mousemove 480 400 click --repeat 30 --delay 30 5
shot light-list-end
# Il cestino toglie le finite, le annullate e le fallite.
xdotool mousemove 105 643 click 1
shot light-cleared
open_app settings light green
shot light-settings

open_app empty
shot empty
open_app full
shot window
# Il campo dell'indirizzo ha il fuoco all'avvio: Tab porta ad Add, che mostra l'anello della tastiera.
xdotool key Tab
shot focus
xdotool mousemove 480 400 click --repeat 30 --delay 30 5
shot list-end
open_app playlist
shot playlist
open_app settings
shot settings
open_app question
shot question
open_app setup-failed
shot setup-failed
pkill -x camallo || true
