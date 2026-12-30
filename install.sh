#!/usr/bin/env bash
set -euo pipefail
umask 077

INSTALL_DIR="${INSTALL_DIR:-$HOME/.local/share/HymnOS}"
INSTALL_DIR="${INSTALL_DIR%/}"
DESKTOP_FILE="$HOME/.local/share/applications/HymnOS.desktop"
SOURCE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

for arg in "$@"; do
    case "$arg" in
        --help|-h)
            echo "Usage: ./install.sh"
            echo "Builds the Rust HymnOS release binary and installs it to \$INSTALL_DIR (default: ~/.local/share/HymnOS)."
            exit 0
            ;;
        *)
            echo "Unknown argument: $arg" >&2
            exit 1
            ;;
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
validate_path_var "DESKTOP_FILE" "$DESKTOP_FILE"

if [[ "$INSTALL_DIR" == "$HOME" || "$INSTALL_DIR" == "/" ]]; then
    echo "Error: INSTALL_DIR must be a dedicated subdirectory, not $HOME or /." >&2
    exit 1
fi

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
    trap 'rm -f -- "$tmp"' RETURN
    cat > "$tmp"
    chmod "$mode" -- "$tmp"
    mv -f -- "$tmp" "$dest"
}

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

if ! command -v cargo >/dev/null 2>&1; then
    echo "Error: Rust toolchain (cargo) was not found." >&2
    echo "Install Rust via https://rustup.rs/ or your distro package manager, then rerun." >&2
    exit 1
fi

require_safe_path "$INSTALL_DIR"
require_safe_path "$DESKTOP_FILE"

echo "Building HymnOS (release)..."
(cd -- "$SOURCE_DIR" && cargo build --release --locked)

BINARY="$SOURCE_DIR/target/release/hymnos"
if [[ ! -f "$BINARY" ]]; then
    echo "Error: compiled binary not found at $BINARY" >&2
    exit 1
fi

echo "Installing HymnOS to $INSTALL_DIR ..."
mkdir -p -- "$INSTALL_DIR/resources" "$HOME/.local/share/applications"
require_safe_path "$INSTALL_DIR"
require_safe_path "$INSTALL_DIR/resources"
require_safe_path "$HOME/.local/share/applications"
chmod 700 -- "$INSTALL_DIR" "$INSTALL_DIR/resources"

write_atomic "$INSTALL_DIR/hymnos" 755 < "$BINARY"

for res in "$SOURCE_DIR"/resources/*; do
    if [[ -f "$res" && ! -L "$res" ]]; then
        install -m 644 -- "$res" "$INSTALL_DIR/resources/"
    fi
done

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
