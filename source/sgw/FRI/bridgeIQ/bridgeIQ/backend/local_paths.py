# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os
from pathlib import Path

_BASE = Path.home() / "bridge_data"
TOOLS = Path(os.environ.get("BIQ_TOOLS_DIR", str(_BASE / "tools")))
LIVE_RUNS = Path(os.environ.get("BIQ_LIVE_RUNS_DIR", str(_BASE / "live_runs")))
PACKS = TOOLS / "runs" / "mine"
