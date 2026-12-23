#!/usr/bin/env bash
# Instala Esteno para tu usuario. Solo pide sudo para el permiso de los teclados.
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
if [ "$(id -u)" = 0 ]; then echo "Ejecútalo sin sudo: ./instalar.sh"; exit 1; fi
if [ "$(uname -m)" != x86_64 ]; then echo "Este paquete es para PC de 64 bits (x86_64). La tuya es $(uname -m)."; exit 1; fi

BIN="$HOME/.local/bin"; DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"; CONF="${XDG_CONFIG_HOME:-$HOME/.config}"

echo "Esteno necesita leer tus teclados y crear uno virtual."
echo "Ese permiso vale para tu usuario: cualquier programa que abras también podría leer el teclado."
read -r -p "¿Continuar? [s/N] " r
case "$r" in s|S|si|SI|sí|Sí) ;; *) echo "No cambié nada."; exit 0;; esac

[ -x "$BIN/esteno" ] && "$BIN/esteno" cerrar >/dev/null 2>&1 || true
mkdir -p "$BIN" "$DATOS/esteno/idiomas" "$DATOS/applications" "$CONF/autostart"
install -m755 esteno "$BIN/esteno"
rm -rf "$DATOS/esteno/simulador" # la versión 0.1 practicaba en el navegador

sudo install -Dm644 70-esteno.rules /etc/udev/rules.d/70-esteno.rules
echo uinput | sudo tee /etc/modules-load.d/esteno.conf >/dev/null
sudo modprobe uinput || true
sudo udevadm control --reload
sudo udevadm trigger --action=change --subsystem-match=input --subsystem-match=misc
sudo udevadm settle || true

entrada() { printf '[Desktop Entry]\nType=Application\nName=%s\nComment=Escribir en steno en cualquier programa\nExec="%s"%s\nIcon=input-keyboard\nTerminal=false\nCategories=Utility;\n' "$1" "$BIN/esteno" "$2"; }
entrada "Esteno" "" > "$CONF/autostart/esteno.desktop"
entrada "Esteno" "" > "$DATOS/applications/esteno.desktop"
entrada "Menú de Esteno" " menu" > "$DATOS/applications/esteno-menu.desktop"
entrada "Practicar steno" " practicar" > "$DATOS/applications/esteno-practicar.desktop"

echo; "$BIN/esteno" diagnostico; echo
if [ -w /dev/uinput ]; then
  nohup "$BIN/esteno" >/dev/null 2>&1 &
  echo "Listo. Meta+Ctrl+Shift abre el menú y Meta+Ctrl+Alt entra al steno."
else
  echo "Instalado. Cierra tu sesión y vuelve a entrar: Esteno se abrirá solo."
fi
echo "La primera vez abre el menú y presiona \"Activar ñ y acentos\" si aparece."
