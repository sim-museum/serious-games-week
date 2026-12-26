# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, "/home/user/sgw/THU/katrain-fork")
import importlib.util

spec = importlib.util.spec_from_file_location("go_concepts", "/home/user/sgw/THU/katrain-fork/katrain/core/go_concepts.py")
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
out = os.path.join(HERE, "..", "..", "crates", "games", "go", "data", "go_concepts.json")
with open(out, "w", encoding="utf-8") as f:
    json.dump({"CONCEPTS": {k: list(v) for k, v in m.CONCEPTS.items()}, "PAGE_CONCEPTS": m.PAGE_CONCEPTS}, f, ensure_ascii=False, indent=0)
print(len(m.CONCEPTS), "concepts,", len(m.SHAPE_KEYS), "shape keys")
