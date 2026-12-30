# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import os,sys,re,subprocess
r=sys.argv[1];out=[]
for d,_,fs in os.walk(r):
  for f in fs:
    p=os.path.join(d,f)
    if os.path.islink(p): continue
    with open(p,'rb') as h:
      if h.read(4)!=b'\x7fELF': continue
    t=subprocess.run(['readelf','-VW',p],capture_output=True,text=True,errors='replace').stdout
    need=t.split('.gnu.version_r',1)[-1] if '.gnu.version_r' in t else ''
    def mx(k):
      v=[tuple(map(int,x.split('.'))) for x in re.findall(r'Name: '+k+r'_(\d+(?:\.\d+)+)',need)]
      return max(v,default=())
    out.append((mx('GLIBC'),mx('GLIBCXX'),mx('CXXABI'),os.path.relpath(p,r)))
out.sort(reverse=True)
s=lambda v:'.'.join(map(str,v)) or '-'
for g,x,c,p in out: print(s(g),s(x),s(c),p,sep='\t')
