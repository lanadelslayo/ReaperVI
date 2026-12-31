#!/usr/bin/env python3
"""All-in-one setup, tool downloader, extractor, converter, builder, and installer for ReaperVI.

Rebuilds and installs the whole mod on a clean Windows PC from your own game installs; the
repository ships no game files:
  1. Ensures Python Pillow (PIL) is installed.
  2. Downloads & unpacks the open-source tools (VISE, OpenRAGE, vgmstream-cli). UE Viewer (umodel) is picked up from
     your Downloads folder: its author asks people to get it from the author's own page.
  3. Extracts Sovereign's mesh, BioWare animations and 4K textures, Harbinger's mesh, and the
     Destroyer's meshes, textures and animations, from Mass Effect 3 LE.
  4. Extracts & decodes the Reaper audio from Mass Effect 3 LE: the landing horn, 7 hunting
     horns (Tuchanka, London, Earth prologue), the capital ships' and the Destroyer's own sounds,
     Harbinger's laser and 7 growls, and the Destroyer's own set (Rannoch, Tuchanka).
  5. Extracts the stock GTA VI prop donors with OpenRAGE: Prop_Am_Camera_Action_01a.#dr and
     am_electronics.#typ (body parts), le_led_diode_02_red.#dr (self-lit beams and projector cores).
  6. Converts everything into standalone RAGE9 .zdr/.ztyp props for Sovereign (--height, 2,000 m),
     Harbinger (--harbinger-height, 2,000 m) and the Destroyer (--destroyer-height, 160 m): one per
     body part, plus a projector core and a beam. Also writes 16 runtime .dgtex textures,
     src/reaper_anims.bin and src/reaper_des_anims.bin, and src/parts_gen.rs, src/parts_har.rs
     and src/parts_des.rs (the part tables the plugin is compiled against).
  7. Builds plugins/ReaperVI.asi via Cargo + MSVC (if Rust & VS Build Tools are installed), or uses
     the prebuilt ReaperVI.asi that ships beside this script in a release (canon sizes only).
  8. Installs everything into the folder of your GTA VI launcher that has VISE in it (the one with
     vise_core.dll), whichever launcher that is, with zero base-game overrides.

Usage:
    python setup_reaper.py
    python setup_reaper.py --me3-dir "D:\\SteamLibrary\\steamapps\\common\\Mass Effect Legendary Edition\\Game\\ME3" --gta6-dir "D:\\Games\\GTA VI"
    python setup_reaper.py --help
"""
from __future__ import annotations

import argparse
import concurrent.futures
import ctypes
import io
import json
import os
import pathlib
import re
import shutil
import stat
import string
import subprocess
import sys
import time
import urllib.error
import urllib.request
import webbrowser
import zipfile

REPO_ROOT = pathlib.Path(__file__).resolve().parent
USER_AGENT = "ReaperVI-Setup/0.9 (+https://github.com/lanadelslayo/ReaperVI)"

# The version this was tested with
OPENRAGE_URL = (
    "https://github.com/Two-Play/openRAGE/releases/download/v0.9.0/openrage-v0.9.0-windows-x86_64.zip"
)
# UE Viewer's author asks people to link to this page and not to its downloads, and the site answers anything that
# goes straight for the file with "not found". So the user downloads this one, and `find_umodel` picks it up.
UMODEL_PAGE = "https://www.gildor.org/en/projects/umodel"
UMODEL_HOWTO = (f"UE Viewer (umodel) has to be downloaded by hand, once. On {UMODEL_PAGE} download the \"Win32 version\" "
                "(umodel_win32.zip), and leave it in your Downloads folder or put it beside setup_reaper.py.")
EXIT_NEEDS_UMODEL = 3  # the setup app opens the page when it gets this
FALLBACK_VGMSTREAM_URL = (
    "https://github.com/vgmstream/vgmstream-releases/releases/download/nightly/vgmstream-win64.zip"
)
# The VISE whose scripts the builders were tested with (v1.0.1), not whatever is newest that day
VISE_ZIP_URL = "https://github.com/letilav0/VISE/archive/7dfdc11b2123dc3cf6a613cf1873e6679faa2f30.zip"

DONOR_DR_RPF_PATH = "levels.rpf/levels/americas/props/electronics/am_electronics.rpf/Prop_Am_Camera_Action_01a.#dr"
DONOR_TYP_RPF_PATH = "levels.rpf/levels/americas/props/electronics/am_electronics_metadata.rpf/am_electronics.#typ"
# Self-lit (emissive) shader donor for the beam rods and projector cores
EMISSIVE_DONOR_RPF_PATH = "levels.rpf/levels/americas/props/lighting/am_lights_emitters.rpf/le_led_diode_02_red.#dr"
# The light of the helicopters' searchlights (LAMP_DONOR in tools/build_military.py)
LAMP_TYP_RPF_PATH = "levels.rpf/levels/americas/props/lighting/am_lights_misc_metadata.rpf/am_lights_misc.#typ"


def audio_pack_names() -> list[str]:
    """The WAV files tools/resolve_me3_audio.py produces (its REAPER_AUDIO_PACK)."""
    sys.path.insert(0, str(REPO_ROOT / "tools"))
    try:
        import resolve_me3_audio
        return [entry[0] for entry in resolve_me3_audio.REAPER_AUDIO_PACK]
    finally:
        sys.path.pop(0)


def military(what: str):
    """What tools/build_military.py makes, its "MODELS" or its "SOUNDS", and what it makes the sounds from: "GAME", "RECORDINGS"."""
    sys.path.insert(0, str(REPO_ROOT / "tools"))
    try:
        import build_military
        found = getattr(build_military, what)
        return found if isinstance(found, dict) else list(found)
    finally:
        sys.path.pop(0)


REAPER_CLASSES = {  # tools/build_reaper_props.py --class: (prop file prefix, generated part table)
    "sovereign": ("reaper_sov", "parts_gen.rs"),
    "harbinger": ("reaper_har", "parts_har.rs"),
    "destroyer": ("reaper_des", "parts_des.rs"),
}


def expected_model_count(cls: str | None = None) -> int:
    """Unique prop models the build produces for one Reaper: the body parts listed in its generated table
    (written by build_reaper_props.py) plus the core, the beam and, for the Destroyer, its charged shot's
    beam. Without a class: for all of them, and the military's."""
    if cls is None:
        return sum(expected_model_count(c) for c in REAPER_CLASSES) + len(military("MODELS"))
    text = (REPO_ROOT / "src" / REAPER_CLASSES[cls][1]).read_text(encoding="utf-8")
    return len(re.findall(r"BodyPart \{ name:", text)) + 2 + len(re.findall(r"charged_beam: Some", text))

# body/legs diffuse + normal, molten_diff, beam_red, beam_me3, har_eye, Destroyer shell/head/leg/foot diffuse + normal,
# the military's missile and rocket pods diffuse + normal
EXPECTED_DGTEX = 20


# ---- Console helpers -----------------------------------------------------------------------------

def banner(step: int, total: int, title: str):
    print(f"\n[{step}/{total}] {title}")
    print("-" * 72)


def fail(msg: str) -> None:
    print(f"\nERROR: {msg}", file=sys.stderr)
    sys.exit(1)


def run_checked(cmd: list[str], env: dict[str, str] | None = None, cwd: str | None = None, quiet: bool = False):
    print(f"  > {' '.join(cmd)}", flush=True)
    if quiet:
        res = subprocess.run(cmd, env=env, cwd=cwd, capture_output=True, text=True, errors="replace")
        if res.returncode != 0:
            if res.stdout:
                print(res.stdout)
            if res.stderr:
                print(res.stderr, file=sys.stderr)
            raise RuntimeError(f"Command failed (exit {res.returncode}): {cmd[0]}")
        return res
    res = subprocess.run(cmd, env=env, cwd=cwd)
    if res.returncode != 0:
        raise RuntimeError(f"Command failed (exit {res.returncode}): {cmd[0]}")
    return res


def plain_path(p: pathlib.Path, what: str) -> pathlib.Path:
    """`p` for UE Viewer, which only opens folders spelled in the alphabet Windows is set to: with others it says that
    all went well, and there are no files. Windows' short name for the folder (MODS~1) leads there too, on drives
    that have them."""
    def fits(path) -> bool:
        try:
            str(path).encode("mbcs", "strict")
            return True
        except UnicodeEncodeError:
            return False
        except LookupError:  # not Windows
            return True
    if fits(p):
        return p
    buf = ctypes.create_unicode_buffer(1024)
    if 0 < ctypes.windll.kernel32.GetShortPathNameW(str(p), buf, len(buf)) < len(buf) and fits(buf.value):
        return pathlib.Path(buf.value)
    fail(f"UE Viewer can't open {p}: the name has letters that this Windows isn't set to. Move {what} to a folder "
         "with a plain name and run the setup again.")


# ---- Windows game installation auto-detection ----------------------------------------------------

def get_windows_drives() -> list[str]:
    if os.name != "nt":
        return []
    mask = ctypes.windll.kernel32.GetLogicalDrives()
    return [f"{letter}:\\" for i, letter in enumerate(string.ascii_uppercase) if mask & (1 << i)]


def steam_library_roots() -> list[pathlib.Path]:
    roots: list[pathlib.Path] = []
    if os.name == "nt":
        try:
            import winreg

            for hive, sub in (
                (winreg.HKEY_CURRENT_USER, r"Software\Valve\Steam"),
                (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam"),
                (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam"),
            ):
                try:
                    with winreg.OpenKey(hive, sub) as k:
                        for val in ("SteamPath", "InstallPath"):
                            try:
                                p, _ = winreg.QueryValueEx(k, val)
                                if p:
                                    roots.append(pathlib.Path(p))
                            except OSError:
                                pass
                except OSError:
                    pass
        except ImportError:
            pass

    expanded: list[pathlib.Path] = []
    seen = set()
    for base in roots:
        if safe_is_dir(base):
            for p in [base]:
                k = str(p).lower()
                if k not in seen:
                    seen.add(k)
                    expanded.append(p)
            vdf = base / "steamapps" / "libraryfolders.vdf"
            if safe_is_file(vdf):
                text = vdf.read_text(encoding="utf-8", errors="ignore")
                for m in re.finditer(r'"path"\s+"([^"]+)"', text):
                    lp = pathlib.Path(m.group(1).replace("\\\\", "\\"))
                    k = str(lp).lower()
                    if safe_is_dir(lp) and k not in seen:
                        seen.add(k)
                        expanded.append(lp)
    return expanded


def safe_is_file(p: pathlib.Path) -> bool:
    try:
        return p.is_file()
    except OSError:
        return False


def safe_is_dir(p: pathlib.Path) -> bool:
    try:
        return p.is_dir()
    except OSError:
        return False


def is_valid_me3_dir(p: pathlib.Path) -> bool:
    cooked = p / "BioGame" / "CookedPCConsole"
    return safe_is_file(cooked / "BioD_Cat002_080Reapers.pcc")


def normalize_me3_dir(raw: str | pathlib.Path) -> pathlib.Path:
    p = pathlib.Path(raw).expanduser().resolve()
    for cand in (p, p / "Game" / "ME3", p.parent, p.parent.parent):
        if is_valid_me3_dir(cand):
            return cand
    return p


def detect_me3_dir() -> pathlib.Path | None:
    candidates: list[pathlib.Path] = []
    for lib in steam_library_roots():
        candidates.append(lib / "steamapps" / "common" / "Mass Effect Legendary Edition" / "Game" / "ME3")
        candidates.append(lib / "steamapps" / "common" / "Mass Effect 3")

    for drv in get_windows_drives():
        d = pathlib.Path(drv)
        for rel in (
            r"SteamLibrary\steamapps\common\Mass Effect Legendary Edition\Game\ME3",
            r"Program Files (x86)\Steam\steamapps\common\Mass Effect Legendary Edition\Game\ME3",
            r"Program Files\EA Games\Mass Effect Legendary Edition\Game\ME3",
            r"Program Files (x86)\Origin Games\Mass Effect Legendary Edition\Game\ME3",
            r"Games\Mass Effect Legendary Edition\Game\ME3",
            r"Mass Effect Legendary Edition\Game\ME3",
        ):
            candidates.append(d / rel)

    for c in candidates:
        if is_valid_me3_dir(c):
            return c
    return None


def is_valid_gta6_dir(p: pathlib.Path) -> bool:
    return safe_is_file(p / "data" / "ttdb" / "props" / "ttdb_props_1_3.ttpf") and safe_is_file(p / "levels.rpf")


# Never worth looking in: Windows' own folders, tool and package trees, and copies kept as backups
SCAN_SKIP = {"windows", "programdata", "$recycle.bin", "system volume information", "recovery", "perflogs", "msocache",
             "users", "node_modules", "windowsapps", "target", ".git", ".tools", ".work", "_tools"}


def scan_folders(budget_s: float = 40.0) -> tuple[list[pathlib.Path], list[pathlib.Path]]:
    """Looks through the drives, a few folders deep, for GTA VI and for every launcher that has VISE in it.

    Goes by what is in a folder, never by its name, so it works with any launcher wherever it was extracted."""
    home = pathlib.Path.home()
    roots = [(pathlib.Path(d), 3) for d in get_windows_drives()]
    roots += [(home / n, 3) for n in ("Desktop", "Downloads", "Documents", "Games")]
    roots += [(lib / "steamapps" / "common", 2) for lib in steam_library_roots()]
    if os.environ.get("LOCALAPPDATA"):
        local = pathlib.Path(os.environ["LOCALAPPDATA"])
        roots += [(local, 2), (local / "Programs", 2)]
    until = time.monotonic() + budget_s
    late: list[pathlib.Path] = []

    def look(root: pathlib.Path, depth: int) -> tuple[list[pathlib.Path], list[pathlib.Path]]:
        games: list[pathlib.Path] = []
        runners: list[pathlib.Path] = []
        # Every folder one level down before any two levels down, so a huge one can't use up the time
        level = [root]
        for left in range(depth, -1, -1):
            below: list[pathlib.Path] = []
            for d in level:
                if time.monotonic() > until:
                    late.append(root)
                    return games, runners
                if safe_is_file(d / "vise_core.dll") and is_used_runner(d):
                    runners.append(d)
                if safe_is_file(d / "levels.rpf") and is_valid_gta6_dir(d):
                    games.append(d)
                if left == 0:
                    continue
                try:
                    with os.scandir(d) as it:
                        for e in it:
                            low = e.name.lower()
                            # (Not through links: they lead back to folders it sees anyway)
                            if (low not in SCAN_SKIP and "backup" not in low and e.is_dir(follow_symlinks=False)
                                    and not e.stat(follow_symlinks=False).st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT):
                                below.append(pathlib.Path(e.path))
                except OSError:
                    pass
            level = below
        return games, runners

    # The drives side by side: a slow one doesn't hold up the others
    with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
        found = list(pool.map(lambda r: look(*r), roots))
    if late:
        print("  Note: there was no time to look through all of " + ", ".join(str(r) for r in late) +
              ". If a folder below is missing or wrong, give it yourself.", file=sys.stderr)
    return [g for f in found for g in f[0]], [r for f in found for r in f[1]]


def is_used_runner(d: pathlib.Path) -> bool:
    """A launcher's folder, not just an unpacked VISE download: VISE has run there, or there is a program beside it."""
    try:
        return safe_is_file(d / "vise.log") or any(d.glob("*.exe"))
    except OSError:
        return False


def last_used(runner: pathlib.Path) -> float:
    """When VISE last ran there (it writes vise.log each time), else when it was put there."""
    for name, bonus in (("vise.log", 0.0), ("vise_core.dll", -1e9)):
        try:
            return (runner / name).stat().st_mtime + bonus
        except OSError:
            pass
    return float("-inf")


def detect_gta6_dir(runner_hint: pathlib.Path | None = None, scanned: list[pathlib.Path] | None = None) -> pathlib.Path | None:
    candidates: list[pathlib.Path] = []
    if runner_hint:
        candidates.extend([runner_hint, runner_hint.parent, runner_hint.parent.parent])
    candidates.extend(scan_folders()[0] if scanned is None else scanned)
    for c in candidates:
        if is_valid_gta6_dir(c):
            return c
    return None


def is_valid_runner_dir(p: pathlib.Path) -> bool:
    return safe_is_file(p / "vise_core.dll")


def normalize_runner_dir(raw: str | pathlib.Path) -> pathlib.Path:
    """The folder with vise_core.dll, when given that one, the launcher's own folder above it, or one inside it."""
    p = pathlib.Path(raw).expanduser().resolve()
    if is_valid_runner_dir(p):
        return p
    try:
        inside = sorted((d for d in p.iterdir() if safe_is_dir(d) and is_valid_runner_dir(d)), key=last_used, reverse=True)
    except OSError:
        inside = []
    for c in [*inside, *list(p.parents)[:2]]:
        if is_valid_runner_dir(c):
            return c
    return p


def detect_runner_dirs(gta6_dir: pathlib.Path | None, scanned: list[pathlib.Path] | None = None) -> list[pathlib.Path]:
    """Every launcher folder with VISE in it, the one played with last first."""
    found = list(scan_folders()[1] if scanned is None else scanned)
    if gta6_dir:
        near = [gta6_dir]
        for base in (gta6_dir, gta6_dir.parent):
            try:
                near += [d for d in base.iterdir() if safe_is_dir(d) and "backup" not in d.name.lower()]
            except OSError:
                pass
        found += [d for d in near if is_valid_runner_dir(d)]
    unique = {os.path.normcase(str(d)): d for d in found if is_valid_runner_dir(d)}
    return sorted(unique.values(), key=last_used, reverse=True)


def is_in_use(runner: pathlib.Path) -> bool:
    """Whether the game is running from this folder: Windows doesn't let anyone write to a DLL that is loaded.
    Opens the file and closes it again; nothing is written."""
    if os.name != "nt":
        return False
    generic_write, share_all, open_existing, sharing_violation = 0x40000000, 7, 3, 32
    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateFileW.restype = ctypes.c_void_p
    k32.CreateFileW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p]
    k32.CloseHandle.argtypes = [ctypes.c_void_p]
    for dll in (runner / "vise_core.dll", runner / "plugins" / "ReaperVI.asi"):
        h = k32.CreateFileW(str(dll), generic_write, share_all, None, open_existing, 0, None)
        if h is None or h == ctypes.c_void_p(-1).value:
            if ctypes.get_last_error() == sharing_violation:
                return True
        else:
            k32.CloseHandle(h)
    return False


def check_not_running(runner: pathlib.Path):
    if is_in_use(runner):
        fail(f"GTA VI is running from {runner}. Close the game and try again: its files are locked while it runs.")


def prompt_path(label: str, validator, normalizer=None, optional: bool = False) -> pathlib.Path | None:
    while True:
        suffix = " (press Enter to skip)" if optional else ""
        val = input(f"Enter path to {label}{suffix}: ").strip().strip('"')
        if not val and optional:
            return None
        if not val:
            continue
        p = normalizer(val) if normalizer else pathlib.Path(val).expanduser().resolve()
        if validator(p):
            return p
        print(f"  Path did not look valid: {p}")


# ---- HTTP downloads & tool provisioning ----------------------------------------------------------

def http_get_bytes(url: str, timeout: int = 30) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read()


def http_download(url: str, dest: pathlib.Path) -> pathlib.Path:
    dest.parent.mkdir(parents=True, exist_ok=True)
    part = dest.with_suffix(dest.suffix + ".part")
    print(f"  Downloading {url}")
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=60) as resp, open(part, "wb") as out:
        total = int(resp.headers.get("Content-Length") or 0)
        done = 0
        chunk_sz = 1024 * 128
        last_pct = -1
        while True:
            chunk = resp.read(chunk_sz)
            if not chunk:
                break
            out.write(chunk)
            done += len(chunk)
            if total > 0:
                pct = int(done * 100 / total)
                if pct >= last_pct + 10 or pct == 100:
                    print(f"    ... {pct:3d}% ({done / (1024 * 1024):.1f} / {total / (1024 * 1024):.1f} MB)")
                    last_pct = pct
    part.replace(dest)
    return dest


def extract_zip(zip_path: pathlib.Path, out_dir: pathlib.Path):
    out_dir.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(zip_path, "r") as zf:
        zf.extractall(out_dir)


def resolve_github_asset_url(api_url: str, pattern: str, fallback: str) -> str:
    try:
        data = json.loads(http_get_bytes(api_url, timeout=20).decode("utf-8"))
        for asset in data.get("assets", []):
            name = asset.get("name", "")
            if re.search(pattern, name, re.IGNORECASE):
                return asset["browser_download_url"]
    except Exception as exc:
        print(f"  Note: GitHub API lookup failed ({exc}); using fallback URL.")
    return fallback


def ensure_pillow():
    try:
        import PIL  # noqa: F401

        print("  Pillow (PIL): already installed.")
        return
    except ImportError:
        pass
    print("  Pillow (PIL) not found; installing with pip...")
    run_checked([sys.executable, "-m", "pip", "install", "--user", "Pillow"])


def ensure_vise(tools_dir: pathlib.Path, force: bool = False) -> pathlib.Path:
    vise_dir = tools_dir / "VISE"
    marker_prop = vise_dir / "scripts" / "stream-prop" / "stream_prop.py"
    marker_tex = vise_dir / "scripts" / "stream-texture" / "dgtex.py"
    if not force and marker_prop.is_file() and marker_tex.is_file():
        print(f"  VISE scripts: ready ({vise_dir})")
        return vise_dir

    if vise_dir.exists():
        for p in vise_dir.rglob("*"):  # an earlier setup cloned it, and git's own files are read-only
            os.chmod(p, stat.S_IWRITE)
        shutil.rmtree(vise_dir)

    dl = tools_dir / "_downloads" / "vise-scripts.zip"
    http_download(VISE_ZIP_URL, dl)
    with zipfile.ZipFile(dl) as zf:  # its scripts are all that is needed
        for info in zf.infolist():
            top, _, rest = info.filename.partition("/")
            if rest.startswith("scripts/") and not info.is_dir():
                info.filename = rest
                zf.extract(info, vise_dir)

    if not (marker_prop.is_file() and marker_tex.is_file()):
        fail(f"VISE download succeeded but stream-prop/stream-texture scripts are missing under {vise_dir}")
    print(f"  VISE scripts: ready ({vise_dir})")
    return vise_dir


def find_file_recursive(root: pathlib.Path, filename: str) -> pathlib.Path | None:
    if not root.is_dir():
        return None
    low = filename.lower()
    for p in root.rglob("*"):
        if p.is_file() and p.name.lower() == low:
            return p
    return None


def ensure_openrage(tools_dir: pathlib.Path, force: bool = False) -> pathlib.Path:
    out_dir = tools_dir / "openrage"
    existing = None if force else find_file_recursive(out_dir, "openrage.exe")
    if existing:
        print(f"  OpenRAGE: ready ({existing})")
        return existing

    url = OPENRAGE_URL
    dl = tools_dir / "_downloads" / os.path.basename(url)
    if force or not dl.is_file():
        http_download(url, dl)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    extract_zip(dl, out_dir)
    exe = find_file_recursive(out_dir, "openrage.exe")
    if not exe:
        fail(f"openrage.exe not found after extracting {dl}")
    print(f"  OpenRAGE: ready ({exe})")
    return exe


def downloads_dir() -> pathlib.Path:
    """The user's Downloads folder, which may have been moved to another drive."""
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders") as k:
            return pathlib.Path(os.path.expandvars(winreg.QueryValueEx(k, "{374DE290-123F-4565-9164-39C4925E467B}")[0]))
    except (ImportError, OSError):
        return pathlib.Path.home() / "Downloads"


def find_umodel(tools_dir: pathlib.Path) -> pathlib.Path | None:
    """umodel_win32.zip as the user downloaded it (or "umodel_win32 (1).zip"), or its umodel_64.exe if they unpacked
    it. Looks among the setup's own downloads, beside this script and in the Downloads folder."""
    for d in (tools_dir / "_downloads", REPO_ROOT, downloads_dir()):
        try:
            found = sorted(d.glob("umodel*"), key=lambda p: p.stat().st_mtime, reverse=True)
        except OSError:
            continue
        for p in found:
            if p.is_dir():
                exe = find_file_recursive(p, "umodel_64.exe")
                if exe:
                    return exe
            elif p.suffix.lower() == ".zip":
                try:
                    with zipfile.ZipFile(p) as zf:
                        if any(n.lower().rsplit("/", 1)[-1] == "umodel_64.exe" for n in zf.namelist()):
                            return p
                except (OSError, zipfile.BadZipFile):  # cut short, or still downloading
                    continue
    return None


def ensure_umodel(tools_dir: pathlib.Path, ask: bool) -> pathlib.Path:
    """UE Viewer, from what the user downloaded. With `ask`, opens the page and waits for them to do it."""
    out_dir = tools_dir / "umodel"
    exe = find_file_recursive(out_dir, "umodel_64.exe") or find_file_recursive(out_dir, "umodel.exe")
    if not exe:
        got = find_umodel(tools_dir)
        if not got and ask:
            print(f"  {UMODEL_HOWTO}")
            webbrowser.open(UMODEL_PAGE)
            while not got:
                input("  Press Enter when it has downloaded (Ctrl+C to stop): ")
                got = find_umodel(tools_dir)
                if not got:
                    print(f"  There is no umodel_win32.zip in {downloads_dir()} or {REPO_ROOT} yet.")
        if not got:
            print(f"\nERROR: {UMODEL_HOWTO} Then run the setup again.", file=sys.stderr)
            sys.exit(EXIT_NEEDS_UMODEL)
        if got.suffix.lower() == ".zip":
            print(f"  Unpacking {got}")
            extract_zip(got, out_dir)
            got = find_file_recursive(out_dir, "umodel_64.exe")
        exe = got
    print(f"  UE Viewer (umodel): ready ({exe})")
    return exe


def ensure_vgmstream(tools_dir: pathlib.Path, force: bool = False) -> pathlib.Path:
    out_dir = tools_dir / "vgmstream"
    existing = None if force else find_file_recursive(out_dir, "vgmstream-cli.exe")
    if existing:
        print(f"  vgmstream-cli: ready ({existing})")
        return existing

    url = resolve_github_asset_url(
        "https://api.github.com/repos/vgmstream/vgmstream-releases/releases/tags/nightly",
        r"vgmstream-win64\.zip$",
        FALLBACK_VGMSTREAM_URL,
    )
    dl = tools_dir / "_downloads" / "vgmstream-win64.zip"
    if force or not dl.is_file():
        http_download(url, dl)
    if out_dir.exists():
        shutil.rmtree(out_dir)
    extract_zip(dl, out_dir)
    exe = find_file_recursive(out_dir, "vgmstream-cli.exe")
    if not exe:
        fail(f"vgmstream-cli.exe not found after extracting {dl}")
    print(f"  vgmstream-cli: ready ({exe})")
    return exe


# ---- Pipeline stages -----------------------------------------------------------------------------

def extract_me3_reaper_assets(umodel_exe: pathlib.Path, me3_dir: pathlib.Path, out_dir: pathlib.Path, force: bool):
    base = out_dir / "BioD_Cat002_080Reapers"
    expected = [
        base / "SkeletalMesh3" / "SovereignA_MDL.psk",
        base / "AnimSet" / "BioAnimSetData_0.psa",
        base / "Texture2D" / "SovereignA_Body_Diff.png",
        base / "Texture2D" / "SovereignA_Body_Norm.png",
        base / "Texture2D" / "SovereignA_Body_Spec.png",
        base / "Texture2D" / "SovereignA_Legs_Diff.png",
        base / "Texture2D" / "SovereignA_Legs_Norm.png",
        base / "Texture2D" / "SovereignA_Legs_Spec.png",
    ]
    if not force and all(p.is_file() for p in expected):
        print(f"  Sovereign mesh, animations, and 4K textures already extracted in {base}")
        return expected[0], expected[1], base / "Texture2D"

    out_dir.mkdir(parents=True, exist_ok=True)
    cooked = me3_dir / "BioGame" / "CookedPCConsole"
    is_le = (me3_dir / "Binaries" / "Win64" / "oo2core_8_win64.dll").is_file()
    game_tag = "massl" if is_le else "mass3"

    env = os.environ.copy()
    win64_bin = me3_dir / "Binaries" / "Win64"
    if win64_bin.is_dir():
        env["PATH"] = str(win64_bin) + os.pathsep + env.get("PATH", "")

    run_checked([
        str(umodel_exe),
        "-export",
        f"-game={game_tag}",
        f"-path={cooked}",
        f"-out={out_dir}",
        "-png",
        "-psk",
        "BioD_Cat002_080Reapers.pcc",
    ], env=env)

    missing = [str(p) for p in expected if not p.is_file()]
    if missing:
        fail("umodel export finished, but required Sovereign files are missing:\n  " + "\n  ".join(missing))
    print(f"  Extracted Sovereign mesh, BioWare animations, and 6 4K textures -> {base}")
    return expected[0], expected[1], base / "Texture2D"


def extract_me3_harbinger_mesh(umodel_exe: pathlib.Path, me3_dir: pathlib.Path, out_dir: pathlib.Path, force: bool):
    """Harbinger's mesh. It uses Sovereign's textures and animations, so nothing else is needed."""
    psk = out_dir / "BioD_End001_900Facility" / "SkeletalMesh3" / "HarbingerA_MDL.psk"
    if not force and psk.is_file():
        print(f"  Harbinger mesh already extracted: {psk}")
        return psk
    win64_bin = me3_dir / "Binaries" / "Win64"
    env = os.environ.copy()
    if win64_bin.is_dir():
        env["PATH"] = str(win64_bin) + os.pathsep + env.get("PATH", "")
    run_checked([
        str(umodel_exe),
        "-export",
        "-game=massl" if (win64_bin / "oo2core_8_win64.dll").is_file() else "-game=mass3",
        f"-path={me3_dir / 'BioGame' / 'CookedPCConsole'}",
        f"-out={out_dir}",
        "-png",
        "-psk",
        "BioD_End001_900Facility.pcc",
        "HarbingerA_MDL",
        "SkeletalMesh",
    ], env=env)
    if not psk.is_file():
        fail(f"umodel export finished, but Harbinger's mesh is missing: {psk}")
    print(f"  Extracted Harbinger mesh -> {psk}")
    return psk


def extract_me3_beam_textures(umodel_exe: pathlib.Path, me3_dir: pathlib.Path, out_dir: pathlib.Path, force: bool):
    """The two textures ME3's Reaper beam is drawn with (BioVFX_Crt_OCU.Particles.Reaper_Beam_Attack):
    fx_Fractal_05, the noise in its red body and hot core (material Rpr_Beam_01, in SFXGame.pcc), and
    Inky_Tile, the dark smoke through its core (Rpr_Beam_dark, in Startup.pcc). The builder bakes them
    into the beam rods' texture."""
    want = [("SFXGame.pcc", "fx_Fractal_05", out_dir / "SFXGame" / "Texture2D" / "fx_Fractal_05.png"),
            ("Startup.pcc", "Inky_Tile", out_dir / "Startup" / "Texture2D" / "Inky_Tile.png")]
    win64_bin = me3_dir / "Binaries" / "Win64"
    env = os.environ.copy()
    if win64_bin.is_dir():
        env["PATH"] = str(win64_bin) + os.pathsep + env.get("PATH", "")
    game = "-game=massl" if (win64_bin / "oo2core_8_win64.dll").is_file() else "-game=mass3"
    for pkg, name, png in want:
        if not force and png.is_file():
            print(f"  Beam texture already extracted: {png}")
            continue
        run_checked([str(umodel_exe), "-export", game, f"-path={me3_dir / 'BioGame' / 'CookedPCConsole'}",
                     f"-out={out_dir}", "-png", pkg, name, "Texture2D"], env=env)
        if not png.is_file():
            fail(f"umodel export finished, but the beam texture is missing: {png}")
        print(f"  Extracted beam texture -> {png}")


def me1_audio_names() -> list[str]:
    """The WAV files it makes from Mass Effect 1 LE, if that is installed beside ME3 (its ME1_AUDIO)."""
    sys.path.insert(0, str(REPO_ROOT / "tools"))
    try:
        import resolve_me3_audio
        return [entry[0] for entry in resolve_me3_audio.ME1_AUDIO]
    finally:
        sys.path.pop(0)


def extract_me3_audio(me3_dir: pathlib.Path, vgmstream_exe: pathlib.Path, out_final_dir: pathlib.Path, force: bool):
    expected = [out_final_dir / n for n in audio_pack_names()]
    if not force and all(p.is_file() and p.stat().st_size > 1000 for p in expected):
        print(f"  {len(expected)} spatial Reaper WAV clips already decoded in {out_final_dir}")
        if not all((out_final_dir / n).is_file() for n in me1_audio_names()):
            run_checked([
                sys.executable,
                str(REPO_ROOT / "tools" / "resolve_me3_audio.py"),
                "--me1-only",
                "--me3-dir", str(me3_dir),
                "--vgmstream", str(vgmstream_exe),
                "--out", str(out_final_dir),
            ])
        return out_final_dir

    run_checked([
        sys.executable,
        str(REPO_ROOT / "tools" / "resolve_me3_audio.py"),
        "--me3-dir", str(me3_dir),
        "--vgmstream", str(vgmstream_exe),
        "--out", str(out_final_dir),
    ])
    missing = [str(p) for p in expected if not p.is_file()]
    if missing:
        fail("Audio extraction missing expected WAVs:\n  " + "\n  ".join(missing))
    return out_final_dir


def extract_gta6_sounds(openrage_exe: pathlib.Path, gta6_dir: pathlib.Path, out_dir: pathlib.Path, force: bool) -> pathlib.Path | None:
    """The game's own recordings of the jet, the helicopter and explosions, as .wav. None if they can't be had: the sounds are then
    made up by tools/build_military.py."""
    wanted = military("RECORDINGS")
    if force or not all(any(out_dir.rglob(f"*{n}.wav")) for n in wanted):
        out_dir.mkdir(parents=True, exist_ok=True)
        for awc in military("GAME"):
            try:
                run_checked([str(openrage_exe), "--game", str(gta6_dir), "audio", awc, "-o", str(out_dir)], quiet=True)
            except (RuntimeError, OSError) as e:
                print(f"  {e}")
    if not all(any(out_dir.rglob(f"*{n}.wav")) for n in wanted):
        needs_attention("GTA VI's own jet, helicopter and explosion sounds could not be read from your copy of the game. The "
                        "military gets made-up sounds instead; everything else is as it should be.")
        return None
    print(f"  GTA VI's own jet, helicopter and explosion sounds: ready -> {out_dir}")
    return out_dir


def extract_gta6_donor(openrage_exe: pathlib.Path, gta6_dir: pathlib.Path, donor_dir: pathlib.Path, force: bool):
    names = ("Prop_Am_Camera_Action_01a.#dr", "am_electronics.#typ", "le_led_diode_02_red.#dr", "am_lights_misc.#typ")
    found = [None if force else find_file_recursive(donor_dir, n) for n in names]
    if all(found):
        print(f"  Stock GTA VI donors already extracted: {', '.join(p.name for p in found)}")
        return tuple(found)

    donor_dir.mkdir(parents=True, exist_ok=True)
    for rpf_path in (DONOR_DR_RPF_PATH, DONOR_TYP_RPF_PATH, EMISSIVE_DONOR_RPF_PATH, LAMP_TYP_RPF_PATH):
        run_checked([str(openrage_exe), "--game", str(gta6_dir), "extract", rpf_path, "-o", str(donor_dir)])

    found = [find_file_recursive(donor_dir, n) for n in names]
    if not all(found):
        fail(f"OpenRAGE extract did not produce {', '.join(names)} under {donor_dir}")
    print(f"  Extracted GTA VI donors -> {donor_dir}")
    return tuple(found)


def extract_me3_destroyer(umodel_exe: pathlib.Path, me3_dir: pathlib.Path, out_dir: pathlib.Path, force: bool):
    """The Destroyer without its back cannon ("NKDa"): 4 meshes and their textures from
    BioD_Gth002_999Reaper.pcc, its animation set from BioD_Kro002_875Reaper.pcc, Rannoch's set from
    BioD_Gth002_220ReaperAwakes.pcc (`Idle_In_Hole`, whose folded legs are its flight pose), and the
    three sets of Rannoch's end from BioD_Gth002_320ReaperDeath.pcc (hits, knock-down and death)."""
    mesh_dir = out_dir / "BioD_Gth002_999Reaper" / "SkeletalMesh3"
    meshes = ["RPR_BOS_NKDa_MDL", "RPR_BOS_Leg_F_NKDa_MDL", "RPR_BOS_Leg_R_NKDa_MDL", "RPR_BOS_Tubes_NKDa_MDL"]
    tex = out_dir / "BioD_Gth002_999Reaper" / "Texture2D"
    psa = out_dir / "BioD_Kro002_875Reaper" / "AnimSet" / "BioAnimSetData_5.psa"
    fold_psa = out_dir / "BioD_Gth002_220ReaperAwakes" / "AnimSet" / "RPR_BOS_Gth002.psa"
    end = out_dir / "BioD_Gth002_320ReaperDeath" / "AnimSet"
    end_psas = [end / f"{n}.psa" for n in ("BioAnimSetData_5", "RPR_BOS_Gth002", "ReaperBossA1")]
    expected = [mesh_dir / f"{m}.psk" for m in meshes] + [psa, fold_psa] + end_psas + [
        tex / f"RPR_BOS_{part}_{kind}.png" for part in ("Shell", "Head", "Leg", "Foot") for kind in ("Diff", "Norm", "Spec")
    ]
    if not force and all(p.is_file() for p in expected):
        print(f"  Destroyer meshes, textures and animations already extracted in {out_dir}")
        return out_dir
    win64_bin = me3_dir / "Binaries" / "Win64"
    env = os.environ.copy()
    if win64_bin.is_dir():
        env["PATH"] = str(win64_bin) + os.pathsep + env.get("PATH", "")
    game = "-game=massl" if (win64_bin / "oo2core_8_win64.dll").is_file() else "-game=mass3"
    cooked = me3_dir / "BioGame" / "CookedPCConsole"
    for m in meshes:
        run_checked([str(umodel_exe), "-export", game, f"-path={cooked}", f"-out={out_dir}", "-png", "-psk",
                     "BioD_Gth002_999Reaper.pcc", m, "SkeletalMesh"], env=env)
    # The animation sets: whole-package exports without meshes or textures
    for package in ("BioD_Kro002_875Reaper", "BioD_Gth002_220ReaperAwakes", "BioD_Gth002_320ReaperDeath"):
        run_checked([str(umodel_exe), "-export", game, f"-path={cooked}", f"-out={out_dir}", "-nomesh", "-notex",
                     f"{package}.pcc"], env=env)
    missing = [str(p) for p in expected if not p.is_file()]
    if missing:
        fail("umodel export finished, but required Destroyer files are missing:\n  " + "\n  ".join(missing))
    print(f"  Extracted the Destroyer's 4 meshes, 12 textures and animations -> {out_dir}")
    return out_dir


def extract_me3_takeoff(umodel_exe: pathlib.Path, me3_dir: pathlib.Path, out_dir: pathlib.Path, force: bool):
    """The big ones' take-off (`SOV_TakeOff`): the animation set of BioD_ProEar_140Invasion.pcc."""
    psa = out_dir / "BioD_ProEar_140Invasion" / "AnimSet" / "Sov_anims.psa"
    if not force and psa.is_file():
        print(f"  Take-off animation already extracted: {psa}")
        return psa
    win64_bin = me3_dir / "Binaries" / "Win64"
    env = os.environ.copy()
    if win64_bin.is_dir():
        env["PATH"] = str(win64_bin) + os.pathsep + env.get("PATH", "")
    game = "-game=massl" if (win64_bin / "oo2core_8_win64.dll").is_file() else "-game=mass3"
    run_checked([str(umodel_exe), "-export", game, f"-path={me3_dir / 'BioGame' / 'CookedPCConsole'}", f"-out={out_dir}",
                 "-nomesh", "-notex", "BioD_ProEar_140Invasion.pcc"], env=env)
    if not psa.is_file():
        fail(f"umodel export finished, but the take-off animation is missing: {psa}")
    print(f"  Extracted the take-off animation -> {psa}")
    return psa


def convert_reaper_assets(
    vise_dir: pathlib.Path,
    psk: pathlib.Path,
    psa: pathlib.Path,
    tex_dir: pathlib.Path,
    donor_dr: pathlib.Path,
    donor_typ: pathlib.Path,
    emissive_donor: pathlib.Path,
    lamp_typ: pathlib.Path,
    stock_pool: pathlib.Path,
    stream_out: pathlib.Path,
    dgtex_out: pathlib.Path,
    height_m: float,
    harbinger_psk: pathlib.Path,
    harbinger_height_m: float,
    destroyer_dir: pathlib.Path,
    destroyer_height_m: float,
    takeoff_psa: pathlib.Path,
):
    anims_bin = REPO_ROOT / "src" / "reaper_anims.bin"
    meta_json = REPO_ROOT / "reaper_rig_meta.json"
    for cls, mesh, height, meta in (
        ("sovereign", psk, height_m, meta_json),
        ("harbinger", harbinger_psk, harbinger_height_m, REPO_ROOT / "reaper_har_meta.json"),
        ("destroyer", None, destroyer_height_m, REPO_ROOT / "reaper_des_meta.json"),
        ("military", None, 0, meta_json),  # (no mesh, no height, and it writes no part table)
    ):
        run_checked([
            sys.executable,
            str(REPO_ROOT / "tools" / "build_reaper_props.py"),
            "--class", cls,
            "--vise-dir", str(vise_dir),
            "--psk", str(mesh or psk),
            "--psa", str(psa),
            "--tex-dir", str(tex_dir),
            "--donor-dr", str(donor_dr),
            "--donor-typ", str(donor_typ),
            "--emissive-donor", str(emissive_donor),
            "--lamp-typ", str(lamp_typ),
            "--stock-pool", str(stock_pool),
            "--height", str(height),
            "--out", str(stream_out),
            "--dgtex-out", str(dgtex_out),
            "--meta", str(meta),
            "--anims", str(anims_bin),
            "--destroyer-dir", str(destroyer_dir),
            "--takeoff-psa", str(takeoff_psa),
        ])

    addon_dir = stream_out / "addon"
    for cls, (prefix, table) in REAPER_CLASSES.items():
        n = expected_model_count(cls)
        zdrs = list(addon_dir.glob(f"{prefix}_*.zdr"))
        ztyps = list(addon_dir.glob(f"{prefix}_*.ztyp"))
        if len(zdrs) != n or len(ztyps) != n:
            fail(f"Conversion check failed for {cls}: {len(zdrs)} zdr, {len(ztyps)} ztyp (expected {n} each)")
        print(f"  Verified {cls}: {n} .zdr + {n} .ztyp + src/{table}")
    missing = [f for m in military("MODELS") for f in (f"{m}.zdr", f"{m}.ztyp") if not (addon_dir / f).is_file()]
    if missing:
        fail(f"Conversion check failed: {', '.join(missing)} not built")
    print(f"  Verified military: {', '.join(military('MODELS'))}")
    dgtexs = list(dgtex_out.glob("*.dgtex"))
    des_bin = REPO_ROOT / "src" / "reaper_des_anims.bin"
    no_shape = [n for n in SHAPES if not (REPO_ROOT / "src" / n).is_file()]
    if no_shape:
        fail(f"Conversion check failed: {', '.join(no_shape)} not built")
    if len(dgtexs) != EXPECTED_DGTEX or not anims_bin.is_file() or not des_bin.is_file():
        fail(f"Conversion check failed: {len(dgtexs)} dgtex (expected {EXPECTED_DGTEX}), anims={anims_bin.is_file()}, "
             f"destroyer anims={des_bin.is_file()}")
    print(f"  Verified {EXPECTED_DGTEX} .dgtex + {anims_bin.name} ({anims_bin.stat().st_size:,} B) + "
          f"{des_bin.name} ({des_bin.stat().st_size:,} B)")
    return addon_dir, dgtex_out


def find_cargo() -> pathlib.Path | None:
    p = shutil.which("cargo")
    if p:
        return pathlib.Path(p)
    home_cargo = pathlib.Path.home() / ".cargo" / "bin" / "cargo.exe"
    return home_cargo if home_cargo.is_file() else None


def find_vcvars64() -> pathlib.Path | None:
    # (Windows says where its program folders are: they needn't be on C:)
    programs = [pathlib.Path(os.environ[v]) for v in ("ProgramFiles", "ProgramFiles(x86)") if os.environ.get(v)]
    vswhere = next((v for v in (p / "Microsoft Visual Studio" / "Installer" / "vswhere.exe" for p in programs) if v.is_file()), None)
    if vswhere:
        res = subprocess.run(
            [str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath", "-utf8"],
            capture_output=True,
            encoding="utf-8",
            errors="replace",
        )
        if res.returncode == 0 and res.stdout.strip():
            cand = pathlib.Path(res.stdout.strip()) / "VC" / "Auxiliary" / "Build" / "vcvars64.bat"
            if cand.is_file():
                return cand
    for base in (p / "Microsoft Visual Studio" / year / edition for p in programs for year in ("2022", "18")
                 for edition in ("Community", "Professional", "Enterprise", "BuildTools")):
        cand = pathlib.Path(base) / "VC" / "Auxiliary" / "Build" / "vcvars64.bat"
        if cand.is_file():
            return cand
    return None


# A release ships ReaperVI.asi (code only, no game content) beside this script. Its part tables are the
# canon-size ones, so it is used only when the sizes are the defaults.
PREBUILT_ASI = REPO_ROOT / "ReaperVI.asi"
DEFAULT_HEIGHTS = (2000.0, 2000.0, 160.0)  # Sovereign, Harbinger, the Destroyer (canon sizes)
PART_TABLES = ("parts_gen.rs", "parts_har.rs", "parts_des.rs")
ANIM_BANKS = ("reaper_anims.bin", "reaper_des_anims.bin")
# The parts' shapes, for what hides a beam's glow (src/shape.rs)
SHAPES = ("reaper_sov_shape.bin", "reaper_har_shape.bin", "reaper_des_shape.bin")


def part_tables_digest() -> dict[str, str]:
    import hashlib
    out = {}
    for name in PART_TABLES:
        f = REPO_ROOT / "src" / name
        out[name] = hashlib.sha256(f.read_bytes().replace(b"\r\n", b"\n")).hexdigest() if f.is_file() else ""
    return out


def build_reaper_plugin() -> pathlib.Path | None:
    cargo = find_cargo()
    if not cargo:
        needs_attention("Rust (cargo) wasn't found, so ReaperVI.asi was not built.")
        print("           Install Rust (https://rustup.rs) and re-run with `python setup_reaper.py`.")
        return None
    vcvars = find_vcvars64()
    if not vcvars:
        needs_attention("The Visual Studio C++ Build Tools (vcvars64.bat) weren't found, so ReaperVI.asi was not built.")
        print("           Install 'Desktop development with C++' via Visual Studio Installer and re-run.")
        return None

    manifest = REPO_ROOT / "Cargo.toml"
    cmd_line = f'call "{vcvars}" >nul && "{cargo}" build --release --manifest-path "{manifest}"'
    print(f"  > {cmd_line}", flush=True)
    res = subprocess.run(cmd_line, cwd=str(REPO_ROOT), shell=True)
    if res.returncode != 0:
        fail("Cargo release build failed.")
    dll = REPO_ROOT / "target" / "release" / "reaper_vi.dll"
    if not dll.is_file():
        fail(f"Build succeeded but {dll} was not found.")
    print(f"  Built ReaperVI plugin -> {dll} ({dll.stat().st_size:,} B)")
    return dll


def is_folder_link(p: pathlib.Path) -> bool:
    """A junction or a symbolic link, not a real folder."""
    try:
        st = os.lstat(p)
    except OSError:
        return False
    return stat.S_ISLNK(st.st_mode) or getattr(st, "st_reparse_tag", 0) == stat.IO_REPARSE_TAG_MOUNT_POINT


def is_dead_link(p: pathlib.Path) -> bool:
    """A folder link to a folder that is gone or empty, as after moving GTA VI."""
    if not is_folder_link(p):
        return False
    try:
        return not any(os.scandir(p))
    except FileNotFoundError:
        return True
    except OSError as e:
        return getattr(e, "winerror", 0) in (3, 21, 53, 67)  # no such path, drive not ready, no such server or share


def ensure_vise_textures_junction(runner_dir: pathlib.Path, gta6_dir: pathlib.Path) -> str | None:
    """Ensure vise-textures.asi can find GTA VI's stock data/ttdb pool without editing base game files.
    Returns what the user has to do if it can't, else None."""
    if (runner_dir / "data" / "ttdb").is_dir():
        return None
    link = runner_dir.parent / "game" / "data"
    if (link / "ttdb").is_dir():
        return None
    black = "Until then the Reapers are black, because VISE can't find the game's textures."
    stock_data = gta6_dir / "data"
    if not (stock_data / "ttdb").is_dir():
        return f"There is no data\\ttdb in {gta6_dir}. Run the setup again with the right GTA VI folder. {black}"
    if is_dead_link(link):
        print(f"  Removing a link to a folder that is gone or empty: {link}")
        try:
            os.rmdir(link)  # takes away the link itself, never what it leads to
        except OSError as e:
            return f"Delete {link} (a link that leads nowhere) and run the setup again: Windows refused ({e.strerror}). {black}"
    elif os.path.lexists(link):
        what = "is a link to another folder" if is_folder_link(link) else "already exists"
        return f"{link} {what}, without the game's textures in it. Move it away and run the setup again. {black}"
    print(f"  Linking the game's data folder for vise-textures.asi: {link} -> {stock_data}")
    try:
        link.parent.mkdir(parents=True, exist_ok=True)
        res = subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(stock_data)], capture_output=True, text=True,
                             errors="replace")  # it answers in another code page than Python expects: a folder called Müller
        why = "" if res.returncode == 0 else (res.stderr.strip() or res.stdout.strip())
    except OSError as e:
        why = e.strerror or str(e)
    if (link / "ttdb").is_dir():
        return None
    return (f"The link from {link} to {stock_data} couldn't be made ({why or 'unknown reason'}). Set the environment "
            f"variable VISE_GAME_DIR to {gta6_dir}, then restart the launcher. {black}")


# What the user should know once the setup is done. Printed again at the very end, one to a line
# starting with "ATTENTION:", which the setup app shows in its closing message.
attention: list[str] = []


def needs_attention(msg: str):
    print(f"  WARNING: {msg}")
    attention.append(msg)


def verify_vise_runtime(runner_dir: pathlib.Path) -> list[str]:
    """Verify the VISE runtime files it needs."""
    warnings: list[str] = []
    required = [
        runner_dir / "vise_core.dll",
        runner_dir / "plugins" / "vise-vfs.asi",
        runner_dir / "plugins" / "vise-luau.asi",
        runner_dir / "plugins" / "vise-textures.asi",
    ]
    missing = [p.name for p in required if not safe_is_file(p)]
    if missing:
        warnings.append(
            f"Missing VISE runtime files in {runner_dir}: {', '.join(missing)}. "
            "Install VISE v0.9.8 or newer from https://github.com/letilav0/VISE/releases."
        )
    return warnings


def uninstall_from_runner(runner_dir: pathlib.Path):
    """Cleanly remove all ReaperVI mod files from the launcher's VISE folder (zero base-game files touched)."""
    check_not_running(runner_dir)
    targets = [
        runner_dir / "plugins" / "ReaperVI.asi",
        runner_dir / "plugins" / "ReaperVI.ini",
        runner_dir / "plugins" / "ReaperVI.log",
        runner_dir / "plugins" / "ReaperVI_assets",
        runner_dir / "mods" / "textures" / "reaper_vi",
        runner_dir / "scripts" / "reaper_vi_audio.luau",
        runner_dir / "scripts" / "reaper_vi_audio",
    ]
    removed = 0
    for t in targets:
        if t.is_dir():
            shutil.rmtree(t)
            print(f"  Removed directory: {t}")
            removed += 1
        elif t.is_file():
            try:
                t.unlink()
            except PermissionError:
                fail(f"Cannot remove {t} because GTA VI is currently running. Close the game and retry.")
            print(f"  Removed file     : {t}")
            removed += 1
    if removed == 0:
        print(f"  No ReaperVI files found in {runner_dir}.")
    else:
        print(f"\nUninstalled ReaperVI ({removed} item(s) removed). Base game untouched.")


def install_to_runner(
    runner_dir: pathlib.Path,
    gta6_dir: pathlib.Path,
    addon_dir: pathlib.Path,
    dgtex_out: pathlib.Path,
    audio_final_dir: pathlib.Path | None,
    built_dll: pathlib.Path | None,
    game_sounds: pathlib.Path | None,
):
    plugins_dir = runner_dir / "plugins"
    assets_dir = plugins_dir / "ReaperVI_assets"
    tex_dir = runner_dir / "mods" / "textures" / "reaper_vi"
    scripts_dir = runner_dir / "scripts"
    audio_dst = scripts_dir / "reaper_vi_audio"

    plugins_dir.mkdir(parents=True, exist_ok=True)
    assets_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)
    scripts_dir.mkdir(parents=True, exist_ok=True)

    # The ME3 animation banks and part shapes the plugin reads at load time
    for name in ANIM_BANKS + SHAPES:
        src = REPO_ROOT / "src" / name
        if not src.is_file():
            fail(f"{src} was not built. Re-run the setup.")
        shutil.copy2(src, assets_dir / name)
    print(f"  Installed {len(ANIM_BANKS)} animation banks and {len(SHAPES)} part shapes -> {assets_dir}")

    if built_dll and built_dll.is_file():
        dst_asi = plugins_dir / "ReaperVI.asi"
        try:
            shutil.copy2(built_dll, dst_asi)
        except PermissionError:
            fail(f"Cannot overwrite {dst_asi} — GTA VI is currently running. Close the game and re-run setup_reaper.py.")
        print(f"  Installed {dst_asi} ({dst_asi.stat().st_size:,} B)")

    # Remove stale ReaperVI add-on props/textures before copying fresh outputs
    for old in assets_dir.glob("reaper_*"):
        if old.is_file() and old.suffix.lower() in (".zdr", ".ztyp"):
            old.unlink()
    for old in tex_dir.glob("*.dgtex"):
        old.unlink()

    prop_cnt = 0
    for f in sorted(addon_dir.iterdir()):
        if f.suffix.lower() in (".zdr", ".ztyp"):
            shutil.copy2(f, assets_dir / f.name)
            prop_cnt += 1
    print(f"  Installed {prop_cnt} add-on prop files -> {assets_dir}")

    tex_cnt = 0
    for f in sorted(dgtex_out.glob("*.dgtex")):
        shutil.copy2(f, tex_dir / f.name)
        tex_cnt += 1
    print(f"  Installed {tex_cnt} runtime .dgtex textures -> {tex_dir}")

    shutil.copy2(REPO_ROOT / "scripts" / "reaper_vi_audio.luau", scripts_dir / "reaper_vi_audio.luau")
    print(f"  Installed {scripts_dir / 'reaper_vi_audio.luau'}")

    # The military's sounds are put together here and now
    run_checked([sys.executable, str(REPO_ROOT / "tools" / "build_military.py"), "--sounds", str(audio_dst)]
                + (["--game-sounds", str(game_sounds)] if game_sounds else []))

    wav_cnt = 0
    pack = audio_pack_names()
    if audio_final_dir and audio_final_dir.is_dir():
        audio_dst.mkdir(parents=True, exist_ok=True)
        # Clips from older versions (e.g. horn.wav) are no longer played
        extra = me1_audio_names()
        for old in audio_dst.glob("*.wav"):
            if old.name not in pack + extra + military("SOUNDS"):
                old.unlink()
                print(f"  Removed old clip {old.name}")
        for name in pack:
            f = audio_final_dir / name
            if f.is_file():
                shutil.copy2(f, audio_dst / name)
                wav_cnt += 1
        print(f"  Installed {wav_cnt} spatial WAV clips -> {audio_dst}")
        for name in extra:
            if (audio_final_dir / name).is_file():
                shutil.copy2(audio_final_dir / name, audio_dst / name)
                print(f"  Installed {name} (from Mass Effect 1)")

    told = os.environ.get("VISE_GAME_DIR")  # VISE goes by this before anything else
    if not (told and safe_is_dir(pathlib.Path(told) / "data" / "ttdb")):
        problem = ensure_vise_textures_junction(runner_dir, gta6_dir)
        if problem:
            needs_attention(problem)

    # Final post-install verification
    asi_ok = safe_is_file(plugins_dir / "ReaperVI.asi") and all(safe_is_file(assets_dir / n) for n in ANIM_BANKS + SHAPES)
    luau_ok = safe_is_file(scripts_dir / "reaper_vi_audio.luau")
    print(
        f"  Install check: ReaperVI.asi={'OK' if asi_ok else 'MISSING'}, "
        f"props={prop_cnt}/{2 * expected_model_count()}, textures={tex_cnt}/{EXPECTED_DGTEX}, "
        f"audio_bridge={'OK' if luau_ok else 'MISSING'}, wavs={wav_cnt}/{len(pack)}"
    )
    for warn in verify_vise_runtime(runner_dir):
        needs_attention(warn)


RUNNER_PROMPT = "your GTA VI launcher's folder (the one VISE is installed in, with vise_core.dll)"


# ---- Entry point ---------------------------------------------------------------------------------

def main():
    if sys.version_info < (3, 10):
        fail("Python 3.10 or newer is required.")

    ap = argparse.ArgumentParser(
        description="All-in-one tool downloader, ME3 extractor, RAGE9 converter, builder, and installer for ReaperVI."
    )
    ap.add_argument("--me3-dir", help="Path to Mass Effect Legendary Edition Game\\ME3 folder (auto-detected if omitted)")
    ap.add_argument("--gta6-dir", help="Path to GTA VI folder containing levels.rpf and data\\ttdb (auto-detected if omitted)")
    ap.add_argument("--runner-dir", "--vodka-dir", dest="runner_dir",
                    help="Your GTA VI launcher's folder, or the one in it with vise_core.dll. Any launcher that VISE runs on "
                         "(found by itself if omitted: the one played with last)")
    ap.add_argument("--tools-dir", default=str(REPO_ROOT / ".tools"), help="Directory where tools are downloaded/cached (default: .tools)")
    ap.add_argument("--work-dir", default=str(REPO_ROOT / ".work"), help="Directory for extracted intermediate assets (default: .work)")
    ap.add_argument("--height", type=float, default=DEFAULT_HEIGHTS[0], help="Target Sovereign height in meters (default: 2000.0, its canon size)")
    ap.add_argument("--harbinger-height", type=float, default=DEFAULT_HEIGHTS[1], help="Target Harbinger height in meters (default: 2000.0, its canon size)")
    ap.add_argument("--destroyer-height", type=float, default=DEFAULT_HEIGHTS[2], help="Target Destroyer height in meters (default: 160.0, its canon size)")
    ap.add_argument("--skip-audio", action="store_true", help="Skip extracting the ME3 Reaper audio clips (horns, voices, footsteps, servos, lasers)")
    ap.add_argument("--skip-build", action="store_true", help="Skip compiling ReaperVI.asi with Cargo")
    ap.add_argument("--skip-install", action="store_true", help="Skip copying the built assets and plugin into the launcher's folder")
    ap.add_argument("--force", action="store_true", help="Re-download tools and re-extract assets even if already present")
    ap.add_argument("--uninstall", action="store_true", help="Remove all ReaperVI files from the launcher's folder and exit")
    ap.add_argument("--non-interactive", action="store_true", help="Fail instead of prompting if game folders cannot be auto-detected")
    ap.add_argument("--dry-run", action="store_true", help="Detect game/tool paths and print plan without modifying files")
    ap.add_argument("--detect", action="store_true", help="Print the detected folders and build options as one JSON line and exit (used by the setup app)")
    ap.add_argument("--build-from-source", action="store_true", help="Build ReaperVI.asi with Cargo even if a prebuilt ReaperVI.asi is beside this script")
    args = ap.parse_args()

    # A path may have letters that a log file or an old console can't show: print a "?" then, and carry on. The tools
    # this starts do the same.
    os.environ.setdefault("PYTHONIOENCODING", ":replace")
    for stream in (sys.stdout, sys.stderr):
        if stream is not None:
            stream.reconfigure(errors="replace")

    if args.detect:
        games, launchers = scan_folders()
        g = detect_gta6_dir(None, games)
        runners = detect_runner_dirs(g, launchers)
        m = detect_me3_dir()
        def entry(path, valid):
            return {"path": str(path) if path else "", "valid": bool(path and valid(path))}
        print(json.dumps({
            "me3": entry(m, is_valid_me3_dir),
            "gta6": entry(g, is_valid_gta6_dir),
            "runner": entry(runners[0] if runners else None, is_valid_runner_dir),
            "other_runners": [str(d) for d in runners[1:]],
            "prebuilt_asi": PREBUILT_ASI.is_file(),
            "cargo": bool(find_cargo()),
            "python": sys.version.split()[0],
            "defaults": {"sovereign": DEFAULT_HEIGHTS[0], "harbinger": DEFAULT_HEIGHTS[1], "destroyer": DEFAULT_HEIGHTS[2]},
        }))
        return

    print("=== ReaperVI All-in-One Asset Extractor, Converter & Installer ===")

    runner_dir = normalize_runner_dir(args.runner_dir) if args.runner_dir else None
    if runner_dir and not is_valid_runner_dir(runner_dir):
        fail(f"There is no vise_core.dll in {runner_dir}. Give the folder of the GTA VI launcher you installed VISE in, "
             "or install VISE there first: https://github.com/letilav0/VISE/releases")
    gta6_dir = pathlib.Path(args.gta6_dir).expanduser().resolve() if args.gta6_dir else None
    want_runner = not runner_dir and (args.uninstall or not args.skip_install)
    games, launchers = scan_folders() if want_runner or not (gta6_dir or args.uninstall) else ([], [])
    if not gta6_dir:
        gta6_dir = detect_gta6_dir(runner_dir, games)
    if want_runner:
        runners = detect_runner_dirs(gta6_dir, launchers)
        if runners:
            runner_dir = runners[0]
        if len(runners) > 1:
            print(f"  VISE is in {len(runners)} launchers. Using the one played with last; pass --runner-dir for another:")
            for d in runners:
                print(f"    {'>' if d == runner_dir else ' '} {d}")
    if args.uninstall:
        if not runner_dir:
            if args.non_interactive:
                fail("Could not find a launcher with VISE in it to uninstall from. Pass --runner-dir.")
            runner_dir = prompt_path(RUNNER_PROMPT, is_valid_runner_dir, normalizer=normalize_runner_dir)
        uninstall_from_runner(runner_dir)
        return
    me3_dir = normalize_me3_dir(args.me3_dir) if args.me3_dir else detect_me3_dir()

    if not me3_dir or not is_valid_me3_dir(me3_dir):
        if args.non_interactive:
            fail("Could not locate Mass Effect 3 (BioD_Cat002_080Reapers.pcc). Pass --me3-dir.")
        me3_dir = prompt_path(
            "Mass Effect 3 folder (e.g. ...\\Mass Effect Legendary Edition\\Game\\ME3)",
            is_valid_me3_dir,
            normalizer=normalize_me3_dir,
        )

    if not gta6_dir or not is_valid_gta6_dir(gta6_dir):
        if args.non_interactive:
            fail("Could not locate GTA VI folder (levels.rpf + data\\ttdb\\props\\ttdb_props_1_3.ttpf). Pass --gta6-dir.")
        gta6_dir = prompt_path("GTA VI root folder (containing levels.rpf and data\\ttdb)", is_valid_gta6_dir)

    if not args.skip_install and not runner_dir:
        if args.non_interactive:
            print("  Note: no launcher with VISE in it was found; skipping the install step (pass --runner-dir to install).")
        else:
            runner_dir = prompt_path(RUNNER_PROMPT, is_valid_runner_dir, normalizer=normalize_runner_dir, optional=True)
    if args.skip_install:
        runner_dir = None

    tools_dir = pathlib.Path(args.tools_dir).expanduser().resolve()
    work_dir = pathlib.Path(args.work_dir).expanduser().resolve()
    stock_pool = gta6_dir / "data" / "ttdb" / "props" / "ttdb_props_1_3.ttpf"

    print(f"  Mass Effect 3 : {me3_dir}")
    print(f"  GTA VI        : {gta6_dir}")
    print(f"  Launcher      : {runner_dir or '(skip install)'}")
    print(f"  Tools cache   : {tools_dir}")
    print(f"  Work output   : {work_dir}")
    print(f"  Sovereign     : {args.height:.1f} m tall")
    print(f"  Harbinger     : {args.harbinger_height:.1f} m tall")
    print(f"  Destroyer     : {args.destroyer_height:.1f} m tall")

    if args.dry_run:
        print("\nDry run complete — no files were downloaded or modified.")
        return
    if runner_dir:
        check_not_running(runner_dir)

    total_steps = 7

    banner(1, total_steps, "Checking Python dependencies & downloading open-source tools")
    work_dir.mkdir(parents=True, exist_ok=True)
    work_dir = plain_path(work_dir, "the ReaperVI folder")
    me3_dir = plain_path(me3_dir, "Mass Effect 3")
    # Before the downloads: the user may have to fetch this one
    umodel_exe = ensure_umodel(tools_dir, ask=not args.non_interactive and sys.stdin is not None and sys.stdin.isatty())
    ensure_pillow()
    vise_dir = ensure_vise(tools_dir, force=args.force)
    openrage_exe = ensure_openrage(tools_dir, force=args.force)
    vgmstream_exe = None if args.skip_audio else ensure_vgmstream(tools_dir, force=args.force)

    banner(2, total_steps, "Extracting the Sovereign, Harbinger and Destroyer meshes, animations & textures from Mass Effect 3")
    psk, psa, tex_dir = extract_me3_reaper_assets(umodel_exe, me3_dir, work_dir / "umodel_out", force=args.force)
    harbinger_psk = extract_me3_harbinger_mesh(umodel_exe, me3_dir, work_dir / "umodel_out", force=args.force)
    extract_me3_beam_textures(umodel_exe, me3_dir, work_dir / "umodel_out", force=args.force)
    destroyer_dir = extract_me3_destroyer(umodel_exe, me3_dir, work_dir / "umodel_out", force=args.force)
    takeoff_psa = extract_me3_takeoff(umodel_exe, me3_dir, work_dir / "umodel_out", force=args.force)

    banner(3, total_steps, "Extracting & decoding the Reaper horns, voices, footsteps, servos and lasers from Mass Effect 3")
    audio_final_dir = None
    if args.skip_audio:
        print("  Skipped (--skip-audio).")
    else:
        audio_final_dir = extract_me3_audio(me3_dir, vgmstream_exe, work_dir / "audio" / "final", force=args.force)

    banner(4, total_steps, "Extracting stock GTA VI prop donors with OpenRAGE")
    donor_dr, donor_typ, emissive_donor, lamp_typ = extract_gta6_donor(openrage_exe, gta6_dir, work_dir / "donor", force=args.force)
    game_sounds = extract_gta6_sounds(openrage_exe, gta6_dir, work_dir / "game_sounds", force=args.force)

    tables_before = part_tables_digest()
    banner(5, total_steps, f"Converting Sovereign ({args.height:.0f} m), Harbinger ({args.harbinger_height:.0f} m) and the Destroyer ({args.destroyer_height:.0f} m) to RAGE9 props, .dgtex textures & animations")
    addon_dir, dgtex_out = convert_reaper_assets(
        vise_dir=vise_dir,
        psk=psk,
        psa=psa,
        tex_dir=tex_dir,
        donor_dr=donor_dr,
        donor_typ=donor_typ,
        emissive_donor=emissive_donor,
        lamp_typ=lamp_typ,
        stock_pool=stock_pool,
        stream_out=work_dir / "rage9_stream",
        dgtex_out=work_dir / "dgtex_out",
        height_m=args.height,
        harbinger_psk=harbinger_psk,
        harbinger_height_m=args.harbinger_height,
        destroyer_dir=destroyer_dir,
        destroyer_height_m=args.destroyer_height,
        takeoff_psa=takeoff_psa,
    )

    banner(6, total_steps, "Building ReaperVI.asi (Rust release)")
    built_dll = None
    default_sizes = (args.height, args.harbinger_height, args.destroyer_height) == DEFAULT_HEIGHTS
    if args.skip_build:
        print("  Skipped (--skip-build).")
    elif PREBUILT_ASI.is_file() and not args.build_from_source and default_sizes:
        built_dll = PREBUILT_ASI
        print(f"  Using the prebuilt {PREBUILT_ASI.name} ({PREBUILT_ASI.stat().st_size:,} B); no Rust needed.")
        changed = [n for n, h in part_tables_digest().items() if h != tables_before.get(n)]
        if changed:
            needs_attention(f"Your ME3 files gave different part tables ({', '.join(changed)}) than the ones the prebuilt "
                            "plugin was compiled with. If the Reapers look wrong in game, install Rust and run "
                            "setup_reaper.py --build-from-source.")
    elif PREBUILT_ASI.is_file() and not default_sizes and not find_cargo():
        fail("Custom sizes need ReaperVI.asi rebuilt from source: install Rust (https://rustup.rs) and the "
             "Visual Studio C++ Build Tools, or keep the default (canon) sizes.")
    else:
        built_dll = build_reaper_plugin()

    banner(7, total_steps, "Installing into your launcher's VISE folder (zero base-game overrides)")
    if args.skip_install or not runner_dir:
        print("  Skipped install. Generated files are ready under:")
        print(f"    Props   : {addon_dir}")
        print(f"    Textures: {dgtex_out}")
        if audio_final_dir:
            print(f"    Audio   : {audio_final_dir}")
        if built_dll:
            print(f"    Plugin  : {built_dll}")
    else:
        install_to_runner(runner_dir, gta6_dir, addon_dir, dgtex_out, audio_final_dir, built_dll, game_sounds)

    print("\n=== Done! Launch GTA VI with VISE (vise-textures.asi enabled) and press F8 to summon Sovereign (F3 Harbinger, F1 the Destroyer), "
          "or open VISE Plugins > ReaperVI in the pause menu. ===")
    for msg in attention:
        print("ATTENTION: " + " ".join(msg.split()))


if __name__ == "__main__":
    main()
