#!/bin/sh
# Instala o ModMator a partir do pacote .tar.gz deste diretório.
#   ./install.sh                     instala só para o usuário (~/.local)
#   ./install.sh --system            instala para todos (/usr/local, usa sudo se preciso)
#   ./install.sh --uninstall [--system]
set -eu

APP=modmator
HERE=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
SYSTEM=0
UNINSTALL=0

for arg in "$@"; do
  case "$arg" in
    --system) SYSTEM=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help) sed -n '2,5p' "$0"; exit 0 ;;
    *) echo "opção desconhecida: $arg" >&2; exit 2 ;;
  esac
done

if [ "$SYSTEM" = 1 ]; then
  BIN_DIR=/usr/local/bin
  SHARE_DIR=/usr/local/share
  RUN=""
  [ "$(id -u)" -ne 0 ] && RUN=sudo
else
  BIN_DIR="$HOME/.local/bin"
  SHARE_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
  RUN=""
fi

APP_DIR="$SHARE_DIR/applications"
ICON_DIR="$SHARE_DIR/icons/hicolor/256x256/apps"
DOC_DIR="$SHARE_DIR/doc/$APP"

run() {
  if [ -n "$RUN" ]; then "$RUN" "$@"; else "$@"; fi
}

if [ "$UNINSTALL" = 1 ]; then
  run rm -f "$BIN_DIR/$APP" "$APP_DIR/$APP.desktop" "$ICON_DIR/$APP.png" \
    "$DOC_DIR/README.md" "$DOC_DIR/GUIA.md" "$DOC_DIR/LICENSE"
  run rm -rf "$DOC_DIR/docs"
  run rmdir "$DOC_DIR" 2>/dev/null || true
  echo "ModMator removido de $SHARE_DIR e $BIN_DIR."
  exit 0
fi

for file in "$APP" "$APP.desktop" "$APP.png" README.md GUIA.md LICENSE; do
  if [ ! -f "$HERE/$file" ]; then
    echo "arquivo ausente no pacote: $HERE/$file" >&2
    exit 1
  fi
done

run install -Dm755 "$HERE/$APP" "$BIN_DIR/$APP"
run install -Dm644 "$HERE/$APP.desktop" "$APP_DIR/$APP.desktop"
run install -Dm644 "$HERE/$APP.png" "$ICON_DIR/$APP.png"
run install -Dm644 "$HERE/README.md" "$DOC_DIR/README.md"
run install -Dm644 "$HERE/GUIA.md" "$DOC_DIR/GUIA.md"
run install -Dm644 "$HERE/LICENSE" "$DOC_DIR/LICENSE"
if [ -d "$HERE/docs" ]; then
  for image in "$HERE"/docs/*.png; do
    [ -f "$image" ] || continue
    run install -Dm644 "$image" "$DOC_DIR/docs/$(basename "$image")"
  done
fi

command -v update-desktop-database >/dev/null 2>&1 && run update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  run gtk-update-icon-cache -q -t "$SHARE_DIR/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "ModMator instalado:"
echo "  programa: $BIN_DIR/$APP"
echo "  atalho:   $APP_DIR/$APP.desktop"
echo "  ícone:    $ICON_DIR/$APP.png"
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *) echo "Aviso: $BIN_DIR não está no PATH; adicione essa pasta ao PATH para rodar 'modmator' direto." ;;
esac
