from PyQt6.QtCore import *
from PyQt6.QtGui import *
from PyQt6.QtWidgets import *
import inspect
import json
import logging
import os
import stat
import sys
import tempfile
import traceback
from screeninfo import get_monitors

logger = logging.getLogger("HymnOS")

MAX_SETTINGS_BYTES = 64 * 1024  # 64 KiB cap to prevent memory exhaustion
MAX_SETTINGS_PATH_CHARS = 4096
MAX_IMAGE_BYTES = 20 * 1024 * 1024  # 20 MB cap for background images
MAX_IMAGE_DIM = 8192  # cap decoded image dimensions (decompression bombs)
ALLOWED_IMAGE_FORMATS = {b"png", b"jpg", b"jpeg", b"bmp"}


def safe(func):
    def wrapper(*args, **kwargs):
        try:
            params = list(inspect.signature(func).parameters.values())
            has_varargs = any(p.kind == p.VAR_POSITIONAL for p in params)
            if not has_varargs:
                max_pos = sum(
                    1
                    for p in params
                    if p.kind
                    in (p.POSITIONAL_ONLY, p.POSITIONAL_OR_KEYWORD)
                )
                if len(args) > max_pos:
                    args = args[:max_pos]
            return func(*args, **kwargs)
        except Exception:
            traceback.print_exc()

    return wrapper


def excepthook(exc_type, exc_value, exc_tb):
    traceback.print_exception(exc_type, exc_value, exc_tb)


def get_app_dir():
    """Return the application directory without relying on os.getcwd()."""
    if getattr(sys, "frozen", False):
        return os.path.dirname(os.path.abspath(sys.executable))
    return os.path.dirname(os.path.abspath(__file__))


def get_config_dir():
    """Return a per-user writable configuration directory for HymnOS."""
    if sys.platform == "win32":
        base = os.environ.get("APPDATA") or os.path.expanduser("~")
        return os.path.join(base, "HymnOS")
    if sys.platform == "darwin":
        return os.path.expanduser("~/Library/Application Support/HymnOS")
    base = os.environ.get("XDG_CONFIG_HOME") or os.path.expanduser("~/.config")
    return os.path.join(base, "HymnOS")


def get_available_monitors():
    """Safely enumerate connected monitor names."""
    try:
        return [m.name for m in get_monitors() if getattr(m, "name", None)]
    except Exception:
        return []


APP_DIR = get_app_dir()
newPath = APP_DIR.replace("\\", "/")

CONFIG_DIR = get_config_dir()
dir_backend = CONFIG_DIR.replace("\\", "/")
legacy_json_file = os.path.join(APP_DIR, "backend", "Setting.json")

default_pic = os.path.join(APP_DIR, "resources", "1000014238.png").replace("\\", "/")
default_csv = os.path.join(APP_DIR, "resources", "hymnlist.csv").replace("\\", "/")
default_powerpoint = os.path.join(
    APP_DIR, "resources", "church slides.pptx"
).replace("\\", "/")
jsonFile = os.path.join(CONFIG_DIR, "Setting.json")

monitors = get_available_monitors()
default_monitor = monitors[-1] if monitors else ""

defaultDictionary = {
    "background": default_pic,
    "monitor": default_monitor,
    "csvFile": default_csv,
    "powerpoint": default_powerpoint,
    "darkmode": False,
}


def _validate_settings(raw):
    """Merge raw parsed JSON with defaults, enforcing expected value types."""
    merged = dict(defaultDictionary)
    if not isinstance(raw, dict):
        return merged

    for key in ("background", "monitor", "csvFile", "powerpoint"):
        val = raw.get(key)
        if (
            isinstance(val, str)
            and "\x00" not in val
            and len(val) <= MAX_SETTINGS_PATH_CHARS
        ):
            merged[key] = val

    dark = raw.get("darkmode")
    if isinstance(dark, bool):
        merged["darkmode"] = dark

    return merged


def _is_regular_file(path, max_bytes, allow_symlinks=True):
    """Return True for a regular file within max_bytes, optionally rejecting symlinks."""
    try:
        st = os.stat(path) if allow_symlinks else os.lstat(path)
    except OSError:
        return False
    return stat.S_ISREG(st.st_mode) and st.st_size <= max_bytes


def _read_bounded_json(path):
    """Read and parse settings JSON with a strict size cap and no symlink following."""
    try:
        st = os.lstat(path)
    except FileNotFoundError:
        raise
    except OSError as exc:
        raise ValueError(f"Unreadable settings file: {path}") from exc
    if not stat.S_ISREG(st.st_mode) or st.st_size > MAX_SETTINGS_BYTES:
        raise ValueError(f"Unsafe or oversized settings file: {path}")
    with open(path, "r", encoding="utf-8") as f:
        content = f.read(MAX_SETTINGS_BYTES + 1)
    if len(content) > MAX_SETTINGS_BYTES:
        raise ValueError(f"Settings file exceeds maximum allowed size: {path}")
    return json.loads(content)


def _ensure_safe_config_dir():
    """Refuse to use a symlinked or foreign-owned configuration directory."""
    if os.path.islink(CONFIG_DIR):
        raise OSError(f"Configuration directory must not be a symlink: {CONFIG_DIR}")
    if os.name == "posix" and os.path.isdir(CONFIG_DIR):
        if os.stat(CONFIG_DIR).st_uid != os.getuid():
            raise OSError(
                f"Configuration directory is not owned by this user: {CONFIG_DIR}"
            )


def write_json_file(data, filepath=None):
    """Atomically write validated settings JSON with restrictive permissions."""
    target = filepath or jsonFile
    validated = _validate_settings(data)
    target_dir = os.path.dirname(os.path.abspath(target))
    if target == jsonFile:
        _ensure_safe_config_dir()
    os.makedirs(target_dir, exist_ok=True)
    if target == jsonFile and os.name == "posix":
        try:
            os.chmod(target_dir, 0o700)
        except OSError:
            pass

    fd, tmp_path = tempfile.mkstemp(
        prefix=".Setting.", suffix=".tmp", dir=target_dir
    )
    try:
        if os.path.islink(target):
            raise OSError(f"Refusing to overwrite symlink: {target}")
        if os.name == "posix":
            try:
                os.fchmod(fd, 0o600)
            except OSError:
                pass
        with os.fdopen(fd, "w", encoding="utf-8") as outfile:
            json.dump(validated, outfile, indent=4)
            outfile.flush()
            os.fsync(outfile.fileno())
        os.replace(tmp_path, target)
    except Exception:
        try:
            os.unlink(tmp_path)
        except OSError:
            pass
        raise

    return validated


def load_pixmap(path):
    """Load an image with file-size, dimension, and format restrictions."""
    if not path or not isinstance(path, str):
        return QPixmap()
    if not _is_regular_file(path, MAX_IMAGE_BYTES):
        return QPixmap()
    reader = QImageReader(path)
    size = reader.size()
    if (
        not size.isValid()
        or size.width() <= 0
        or size.height() <= 0
        or size.width() > MAX_IMAGE_DIM
        or size.height() > MAX_IMAGE_DIM
    ):
        return QPixmap()
    if bytes(reader.format()).lower() not in ALLOWED_IMAGE_FORMATS:
        return QPixmap()
    image = reader.read()
    if image.isNull():
        return QPixmap()
    return QPixmap.fromImage(image)


def style_line_edits(enabled):
    if enabled:
        style = (
            "QLineEdit { color: white; } "
            "QLineEdit::placeholder { color: white; }"
        )
    else:
        style = ""
    app = QApplication.instance()
    if app is None:
        return
    for widget in QApplication.allWidgets():
        if isinstance(widget, QLineEdit):
            widget.setStyleSheet(style)


def apply_dark_mode(enabled):
    app = QApplication.instance()
    if app is None:
        return
    if enabled:
        app.setStyle("Fusion")
        palette = QPalette()
        palette.setColor(QPalette.ColorRole.Window, QColor(45, 45, 45))
        palette.setColor(QPalette.ColorRole.WindowText, Qt.GlobalColor.white)
        palette.setColor(QPalette.ColorRole.Base, QColor(30, 30, 30))
        palette.setColor(QPalette.ColorRole.AlternateBase, QColor(45, 45, 45))
        palette.setColor(QPalette.ColorRole.ToolTipBase, QColor(45, 45, 45))
        palette.setColor(QPalette.ColorRole.ToolTipText, Qt.GlobalColor.white)
        palette.setColor(QPalette.ColorRole.Text, Qt.GlobalColor.white)
        palette.setColor(QPalette.ColorRole.Button, QColor(45, 45, 45))
        palette.setColor(QPalette.ColorRole.ButtonText, Qt.GlobalColor.white)
        palette.setColor(QPalette.ColorRole.BrightText, Qt.GlobalColor.red)
        palette.setColor(QPalette.ColorRole.Highlight, QColor(42, 130, 218))
        palette.setColor(QPalette.ColorRole.HighlightedText, Qt.GlobalColor.black)
        app.setPalette(palette)
    else:
        app.setPalette(app.style().standardPalette())

    style_line_edits(enabled)


def _read_legacy_settings():
    """Recover settings from the legacy in-app file, keeping paths inside APP_DIR."""
    initial = dict(defaultDictionary)
    try:
        merged = _validate_settings(_read_bounded_json(legacy_json_file))
    except (OSError, json.JSONDecodeError, ValueError, TypeError):
        return initial
    app_root = os.path.realpath(APP_DIR).rstrip(os.sep) + os.sep
    for key in ("background", "csvFile", "powerpoint"):
        val = merged[key]
        if os.path.isabs(val) and not os.path.realpath(val).startswith(app_root):
            merged[key] = defaultDictionary[key]
    return merged


def read_json_file(filepath=None):
    target = filepath or jsonFile
    try:
        return _validate_settings(_read_bounded_json(target))
    except FileNotFoundError:
        initial = (
            _read_legacy_settings()
            if target == jsonFile
            else dict(defaultDictionary)
        )
        try:
            return write_json_file(initial, target)
        except OSError as exc:
            logger.warning("Could not write settings file %s: %s", target, exc)
            return initial
    except (OSError, json.JSONDecodeError, ValueError, TypeError) as exc:
        logger.warning(
            "Invalid or unreadable settings file %s (%s); using defaults.",
            target,
            exc,
        )
        return dict(defaultDictionary)


def gettingHymnName():
    data1 = read_json_file(jsonFile)
    bg = data1["background"]
    if not os.path.isabs(bg):
        bg = os.path.join(APP_DIR, bg)
    return bg.replace("\\", "/")


def gettingMonitor():
    data2 = read_json_file(jsonFile)
    return data2["monitor"]


def gettingCSVFile():
    data3 = read_json_file(jsonFile)
    csv_path = data3["csvFile"]
    if not os.path.isabs(csv_path):
        csv_path = os.path.join(APP_DIR, csv_path)
    return csv_path.replace("\\", "/")


def gettingPowerpoint():
    data4 = read_json_file(jsonFile)
    ppt_path = data4["powerpoint"]
    if not os.path.isabs(ppt_path):
        ppt_path = os.path.join(APP_DIR, ppt_path)
    return ppt_path.replace("\\", "/")


def gettingDarkMode():
    data5 = read_json_file(jsonFile)
    return bool(data5.get("darkmode", False))
