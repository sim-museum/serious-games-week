# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
from pathlib import Path
from typing import List, Optional

PROFILE_FILE = Path(os.environ.get("BIQ_EXTPROG_PROFILE",
                                   str(Path.home() / ".config" / "bridgeIQ" / "external_program.json")))
_PROFILE: Optional[dict] = None


def profile() -> dict:
    global _PROFILE
    if _PROFILE is None:
        try:
            _PROFILE = json.loads(PROFILE_FILE.read_text())
            if not isinstance(_PROFILE, dict):
                _PROFILE = {}
        except (OSError, ValueError):
            _PROFILE = {}
    return _PROFILE


def _wineprefix() -> Path:
    p = profile().get("wine_prefix")
    if p:
        return Path(os.path.expanduser(p))
    env = os.environ.get("WINEPREFIX")
    if env:
        return Path(env)
    return Path.home() / ".wine"


def wine_prefix() -> Path:
    return _wineprefix()


def refprog_install_dir() -> Optional[Path]:
    wp = _wineprefix()
    for name in profile().get("install_dirs", []) or []:
        candidate = wp / "drive_c" / name
        if candidate.is_dir():
            return candidate
    return None


def refprog_bdl_log_dir() -> Optional[Path]:
    install = refprog_install_dir()
    if install is None:
        return None
    log_dir = install / profile().get("log_subdir", "DATA/LOG")
    if log_dir.is_dir():
        return log_dir
    return install


def refprog_available() -> bool:
    return refprog_install_dir() is not None


def kill_patterns() -> List[str]:
    return [str(p) for p in (profile().get("kill_patterns", []) or []) if str(p).strip()]


def rival_names() -> List[str]:
    return [str(n).lower() for n in (profile().get("rival_names", ["rival"]) or []) if str(n).strip()]


def newest_bdl_path() -> Optional[Path]:
    log_dir = refprog_bdl_log_dir()
    if log_dir is None:
        return None
    candidates = sorted(
        (p for p in log_dir.glob("*.bdl") if p.is_file()),
        key=lambda p: p.stat().st_mtime,
        reverse=True,
    )
    return candidates[0] if candidates else None
