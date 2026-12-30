#!/usr/bin/env bash
set -euo pipefail
umask 077

INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/share/HymnOS}"
INSTALL_DIR="${INSTALL_DIR%/}"
VENV_DIR="${VENV_DIR:-$INSTALL_DIR/venv}"
VENV_DIR="${VENV_DIR%/}"
DESKTOP_FILE="$HOME/.local/share/applications/HymnOS.desktop"
SOURCE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

PKG_MANAGER=""
INSTALL_SYSTEM_DEPS=""

for arg in "$@"; do
    case "$arg" in
        --system-deps) INSTALL_SYSTEM_DEPS=1 ;;
        *) echo "Unknown argument: $arg" >&2; exit 1 ;;
    esac
done

validate_path_var() {
    local name="$1"
    local val="$2"
    if [[ -z "$val" ]]; then
        echo "Error: $name must not be empty." >&2
        exit 1
    fi
    if [[ "$val" == *$'\n'* || "$val" == *$'\r'* ]]; then
        echo "Error: $name must not contain newline characters." >&2
        exit 1
    fi
}

validate_path_var "INSTALL_DIR" "$INSTALL_DIR"
validate_path_var "VENV_DIR" "$VENV_DIR"
validate_path_var "DESKTOP_FILE" "$DESKTOP_FILE"

if [[ "$INSTALL_DIR" == "$HOME" || "$INSTALL_DIR" == "/" ]]; then
    echo "Error: INSTALL_DIR must be a dedicated subdirectory, not $HOME or /." >&2
    exit 1
fi

case "$VENV_DIR" in
    "$INSTALL_DIR"/*) ;;
    *)
        echo "Error: VENV_DIR must be inside INSTALL_DIR." >&2
        exit 1
        ;;
esac

require_safe_path() {
    local path="$1"
    if [[ -L "$path" ]]; then
        echo "Error: $path must not be a symlink." >&2
        exit 1
    fi
    if [[ -e "$path" && ! -O "$path" ]]; then
        echo "Error: $path is not owned by the current user." >&2
        exit 1
    fi
}

write_atomic() {
    # Replace files atomically without following symlinks at the destination.
    local dest="$1" mode="$2" tmp
    if [[ -L "$dest" ]]; then
        echo "Error: refusing to overwrite symlink: $dest" >&2
        return 1
    fi
    if [[ -d "$dest" ]]; then
        echo "Error: $dest is a directory." >&2
        return 1
    fi
    if [[ -e "$dest" && ! -O "$dest" ]]; then
        echo "Error: $dest is not owned by the current user." >&2
        return 1
    fi
    tmp="$(mktemp "${dest}.tmp.XXXXXX")"
    cat > "$tmp"
    chmod "$mode" -- "$tmp"
    ln -f -- "$tmp" "$dest"
    rm -f -- "$tmp"
}

require_safe_path "$INSTALL_DIR"
require_safe_path "$VENV_DIR"
require_safe_path "$DESKTOP_FILE"

escape_desktop_exec_arg() {
    # Per the Freedesktop Desktop Entry Spec, double-quote Exec arguments
    # and escape \, ", `, $, and % (%%).
    local s="$1"
    s="${s//\\/\\\\}"
    s="${s//\"/\\\"}"
    s="${s//\`/\\\`}"
    s="${s//\$/\\\$}"
    s="${s//%/%%}"
    printf '"%s"' "$s"
}

detect_python() {
    if command -v python3 >/dev/null 2>&1; then
        command -v python3
    elif command -v python >/dev/null 2>&1; then
        command -v python
    else
        echo ""
    fi
}

detect_pkg_manager() {
    if command -v apt-get >/dev/null 2>&1; then
        PKG_MANAGER="apt"
    elif command -v dnf >/dev/null 2>&1; then
        PKG_MANAGER="dnf"
    elif command -v zypper >/dev/null 2>&1; then
        PKG_MANAGER="zypper"
    elif command -v pacman >/dev/null 2>&1; then
        PKG_MANAGER="pacman"
    elif command -v apk >/dev/null 2>&1; then
        PKG_MANAGER="apk"
    elif command -v xbps-install >/dev/null 2>&1; then
        PKG_MANAGER="xbps"
    elif command -v emerge >/dev/null 2>&1; then
        PKG_MANAGER="emerge"
    fi
}

install_system_deps() {
    detect_pkg_manager
    if [[ -z "$PKG_MANAGER" ]]; then
        echo "Could not detect a supported package manager." >&2
        echo "Install manually: Python 3, pip/venv support, and the PyQt6 runtime libraries." >&2
        exit 1
    fi
    echo "Installing system dependencies with $PKG_MANAGER ..."
    local status=0
    case "$PKG_MANAGER" in
        apt)
            sudo apt-get update && sudo apt-get install -y --no-install-recommends \
                python3 python3-venv python3-pip libxcb-cursor0 libegl1 libgl1 libxkbcommon-x11-0 fontconfig libdbus-1-3 || status=$?
            ;;
        dnf)
            sudo dnf install -y \
                python3 python3-pip python3-virtualenv libxcb-cursor mesa-libEGL mesa-libGL libxkbcommon-x11 fontconfig dbus-libs || status=$?
            ;;
        zypper)
            sudo zypper install -y \
                python3 python3-pip python3-virtualenv libxcb-cursor0 Mesa-libEGL1 Mesa-libGL1 libxkbcommon-x11-0 fontconfig libdbus-1-3 || status=$?
            ;;
        pacman)
            sudo pacman -S --noconfirm --needed \
                python python-pip xcb-cursor mesa libxkbcommon-x11 fontconfig || status=$?
            ;;
        apk)
            sudo apk add \
                python3 py3-pip py3-virtualenv libxcb-util-cursor mesa-gl libxkbcommon-x11 fontconfig || status=$?
            ;;
        xbps)
            sudo xbps-install -y \
                python3 python3-pip libxcb-cursor mesa libxkbcommon-x11-util fontconfig || status=$?
            ;;
        emerge)
            sudo emerge --ask=n --quiet \
                dev-lang/python dev-python/pip dev-python/virtualenv x11-libs/libxcb media-libs/mesa x11-libs/libxkbcommon media-libs/fontconfig || status=$?
            ;;
    esac

    if [[ "$status" -ne 0 ]]; then
        echo "Warning: system package installation reported errors." >&2
        echo "Install the missing Python/Qt packages for your distro manually, then rerun without --system-deps." >&2
        exit 1
    fi
}

ensure_python_venv() {
    local tmpdir
    tmpdir="$(mktemp -d)"
    trap 'rm -rf -- "$tmpdir"' RETURN
    if ! "$PYTHON" -m venv "$tmpdir/venv" >/dev/null 2>&1; then
        echo "Error: '$PYTHON' cannot create virtual environments." >&2
        echo "Install Python with venv support (e.g. python3-venv / python3-virtualenv) for your distro, then rerun." >&2
        exit 1
    fi
}

check_qt_libraries() {
    local missing=()
    local lib
    for lib in libxcb-cursor.so.0 libEGL.so.1 libGL.so.1 libxkbcommon-x11.so.0; do
        if ! ldconfig -p 2>/dev/null | grep -qF "$lib"; then
            missing+=("$lib")
        fi
    done

    if [[ ${#missing[@]} -gt 0 ]]; then
        echo "Note: PyQt6 needs these libraries to display the window:" >&2
        printf '  - %s\n' "${missing[@]}" >&2
        echo "Rerun with './install.sh --system-deps' to install them for your distro, or install them manually." >&2
    fi
}

PYTHON="${PYTHON:-$(detect_python)}"

if [[ -n "$INSTALL_SYSTEM_DEPS" ]]; then
    install_system_deps
    PYTHON="${PYTHON:-$(detect_python)}"
fi

if [[ -z "$PYTHON" ]]; then
    echo "Error: Python 3 was not found." >&2
    if [[ -z "$INSTALL_SYSTEM_DEPS" ]]; then
        echo "Rerun with './install.sh --system-deps' to install Python for your distro." >&2
    fi
    exit 1
fi

ensure_python_venv
check_qt_libraries

echo "Installing HymnOS to $INSTALL_DIR ..."
mkdir -p -- "$INSTALL_DIR/resources" "$HOME/.local/share/applications"
require_safe_path "$INSTALL_DIR"
require_safe_path "$INSTALL_DIR/resources"
chmod 700 -- "$INSTALL_DIR" "$INSTALL_DIR/resources"

install -m 644 -- \
    "$SOURCE_DIR/main.py" \
    "$SOURCE_DIR/slideShow.py" \
    "$SOURCE_DIR/SettingsWindow.py" \
    "$SOURCE_DIR/settingsModal.py" \
    "$SOURCE_DIR/requirements.txt" \
    "$INSTALL_DIR/"

for res in "$SOURCE_DIR"/resources/*; do
    if [[ -f "$res" ]]; then
        install -m 644 -- "$res" "$INSTALL_DIR/resources/"
    fi
done

echo "Creating virtual environment..."
require_safe_path "$VENV_DIR"
"$PYTHON" -m venv "$VENV_DIR"
"$VENV_DIR/bin/pip" install -r "$INSTALL_DIR/requirements.txt"

ESCAPED_INSTALL_DIR="$(printf '%q' "$INSTALL_DIR")"
ESCAPED_VENV_PYTHON="$(printf '%q' "$VENV_DIR/bin/python")"
write_atomic "$INSTALL_DIR/hymnos" 755 <<EOF
#!/usr/bin/env bash
set -euo pipefail
cd -- $ESCAPED_INSTALL_DIR
exec $ESCAPED_VENV_PYTHON main.py "\$@"
EOF

ESCAPED_EXEC="$(escape_desktop_exec_arg "$INSTALL_DIR/hymnos")"
write_atomic "$DESKTOP_FILE" 644 <<EOF
[Desktop Entry]
Name=HymnOS
Comment=A PowerPoint type program for displaying hymns
Exec=$ESCAPED_EXEC
Icon=$INSTALL_DIR/resources/gospel.png
Terminal=false
Type=Application
Categories=Utility;AudioVideo;
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$HOME/.local/share/applications" >/dev/null 2>&1 || true
fi

echo "Installation complete."
echo "Launch it from the application menu (HymnOS) or run: $INSTALL_DIR/hymnos"
echo "Uninstall by removing: $INSTALL_DIR, $DESKTOP_FILE"
