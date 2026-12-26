#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

import subprocess
import sys
from pathlib import Path

HEADER = """\
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""

root = Path(__file__).resolve().parents[1]
files = subprocess.run(["git", "ls-files", "*.gd", "*.py", "*.sh"], cwd=root,
                       capture_output=True, text=True, check=True).stdout.split()
added = 0
for name in files:
    path = root / name
    text = path.read_text(encoding="utf-8")
    if "SPDX-License-Identifier" in "\n".join(text.splitlines()[:10]):
        continue
    if text.startswith("#!"):
        first, _, rest = text.partition("\n")
        text = first + "\n" + HEADER + "\n" + rest
    else:
        text = HEADER + "\n" + text
    path.write_text(text, encoding="utf-8")
    added += 1
    print("header:", name)
print(f"{added} file(s) given the header", file=sys.stderr)
