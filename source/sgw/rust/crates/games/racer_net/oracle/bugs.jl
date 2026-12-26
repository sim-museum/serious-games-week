# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include("/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/netplay.jl")
using .NetPlay, Sockets
const NP = NetPlay
h = NP.netopen(port = 48600)
raw = UDPSocket()
function feed(lport, id)
    l = NP.netopen(port = 0, peer = ("127.0.0.1", 48600)); l.port = lport
    NP.send_pose!(l, id, 1, 0, 0, 0, 0); NP.netclose(l); sleep(0.15); NP.poll!(h)
end
for k in 0:7; feed(49000 + k, 2); end
n0 = length(h.idof)
for _ in 1:3; feed(49100, 0); end
println("RESULT idof=", n0, " ninth_entry=", get(h.idof, (ip"127.0.0.1", 49100), :none))
feed(0, 3)
println("RESULT port0 peers_with_port0=", count(p -> p[2] == 0, h.peers))
exit(0)
