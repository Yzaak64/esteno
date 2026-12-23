#!/usr/bin/env bash
# Quita Esteno y sus permisos. Conserva tus palabras en ~/.config/esteno
set -uo pipefail
BIN="$HOME/.local/bin"; DATOS="${XDG_DATA_HOME:-$HOME/.local/share}"; CONF="${XDG_CONFIG_HOME:-$HOME/.config}"
[ -x "$BIN/esteno" ] && "$BIN/esteno" cerrar >/dev/null 2>&1
rm -f "$BIN/esteno" "$CONF/autostart/esteno.desktop" "$DATOS/applications/esteno.desktop" "$DATOS/applications/esteno-menu.desktop" "$DATOS/applications/esteno-practicar.desktop"
rm -rf "$DATOS/esteno/simulador"
sudo rm -f /etc/udev/rules.d/70-esteno.rules /etc/modules-load.d/esteno.conf
sudo udevadm control --reload
echo "Esteno se quitó. Tus idiomas siguen en $DATOS/esteno y tus palabras en $CONF/esteno."
echo "Si activaste la ñ, tu teclado sigue en inglés internacional; cámbialo en los ajustes de teclado si quieres."
