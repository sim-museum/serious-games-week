# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
import shutil

FORMER = "chessIQ"


def _move(old, new):
    if os.path.exists(old) and not os.path.exists(new):
        os.makedirs(os.path.dirname(new), exist_ok=True)
        shutil.move(old, new)


def migrate():
    home = os.path.expanduser("~")
    if not os.environ.get("KRAMNIK_HOME"):
        _move(os.path.join(home, ".local", "share", FORMER), os.path.join(home, ".local", "share", "kramnikChess"))
    _move(os.path.join(home, ".config", FORMER.lower(), "bookmem.json"),
          os.path.join(home, ".config", "kramnikChess", "bookmem.json"))
    from PyQt6.QtCore import QSettings
    old, new = QSettings("sim-museum", FORMER), QSettings("sim-museum", "kramnikChess")
    if old.allKeys() and not new.allKeys():
        for k in old.allKeys():
            new.setValue(k, old.value(k))
        new.sync()
