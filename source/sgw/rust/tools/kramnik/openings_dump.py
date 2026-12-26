# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os, random, sys
ROOT = "/home/user/sgw/WED/kramnikChess"
sys.dont_write_bytecode = True
sys.path.insert(0, ROOT); sys.path.insert(0, os.path.join(ROOT, "tools"))
import uci_match as U
rnd = random.Random(7)
print(json.dumps([U.opening(rnd) for _ in range(int(sys.argv[1]))]))
