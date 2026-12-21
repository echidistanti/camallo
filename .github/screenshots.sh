#!/usr/bin/env bash
# Rifà gli screenshot del README: Camallo su un server X virtuale grande quanto la sua finestra (900×640), nei modi
# dimostrativi della build di debug (CAMALLO_DEMO), con video inventati e senza yt-dlp né ffmpeg veri. Le immagini
# finiscono in shots/, da controllare e copiare in docs/.
set -euo pipefail
bin="$PWD/target/debug/camallo"
out="$PWD/shots"
mkdir -p "$out"

export HOME=/home/user XDG_CONFIG_HOME=/home/user/.config XDG_DATA_HOME=/home/user/.local/share
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME" "$HOME/Videos"

Xvfb :99 -screen 0 900x640x24 -nolisten tcp &
export DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1
sleep 2

# Prima di ogni scatto il puntatore va in un angolo vuoto, così niente resta evidenziato.
shot() { xdotool mousemove 890 330; sleep "${2:-1.5}"; import -window root "$out/$1.png"; }
# $1: il modo dimostrativo.
open_app() {
    pkill -x camallo && sleep 1 || true
    CAMALLO_DEMO="$1" "$bin" &
    sleep 15
    pgrep -x camallo > /dev/null || { echo "Camallo non è partito" >&2; exit 1; }
    # Senza un window manager nessuno dà il fuoco alla finestra, e i tasti non arriverebbero.
    xdotool search --sync --name '^Camallo$' windowfocus --sync
}

open_app empty
shot empty

open_app full
shot list
# Il campo dell'indirizzo ha il fuoco all'avvio: Tab porta ad Add, che mostra l'anello della tastiera.
xdotool key Tab
shot focus 1

open_app playlist
shot playlist

open_app setup-failed
shot setup-failed
pkill -x camallo || true
