# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import json, os
d=json.load(open('crates/games/racer_launcher/tests/oracle/oracle_calib.json'))
c=d[list(d)[0]] if len(d)==1 else d
cs=c if isinstance(c,list) else c
maps=[];seen=set();frames=[]
for k in cs:
    for e in k['expected']['extra']:
        if e[0]=='resolve':
            m=e[3]; key=json.dumps(m)
            if key not in seen: seen.add(key); maps.append(m)
    for op in k['case']['ops']:
        if op[0]=='joy' and op[1] and op[3]: frames.append((op[3],op[4]))
print(len(maps),len(frames))
with open('cases.tsv','w') as f:
    for i,(ax,bt) in enumerate(frames):
        m=maps[i%len(maps)]
        f.write('\t'.join([','.join(repr(float(x)) for x in [m[0][0],m[0][1],m[0][2],m[1][0],m[1][1],m[1][2],m[2][0],m[2][1],m[2][2],m[3][0],m[3][1],m[3][2],m[4],m[5],m[6],m[11],m[12]]),
          ','.join(repr(float(x)) for x in ax), ','.join(str(int(x)) for x in bt)])+'\n')
