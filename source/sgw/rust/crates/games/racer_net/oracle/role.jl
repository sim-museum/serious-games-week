# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include(get(ENV, "NETPLAY_JL", "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/netplay.jl"))
using .NetPlay, Sockets, Printf
const NP = NetPlay
e(k, d = "") = get(ENV, k, d)
role = e("ROLE"); port = parse(Int, e("PORT")); peerp = parse(Int, e("PEER", "0"))
id = parse(Int, e("ID", "2")); car = parse(UInt8, e("CAR", "255")); dur = parse(Float64, e("DUR", "3"))
l = role == "host" ? NP.netopen(port = port) : NP.netopen(port = port, peer = ("127.0.0.1", peerp))
l.car = car
w = NP.netopen(port = 0, peer = ("127.0.0.1", 9)); NP.send_pose!(w, 2, 1, 0, 0, 0, 0); NP.status_text(w); NP.poll!(w); NP.netclose(w)
println("READY"); flush(stdout)
readline(stdin)
t0 = time(); tk = -1.0; ts = -1.0; tick = 0
while time() - t0 < dur
    global tk, ts, tick
    NP.poll!(l)
    if role == "host"
        if time() - ts >= 0.1
            ts = time(); tick += 100
            NP.send_pose!(l, 1, tick, 100.0, 1.0, 2.0, 0.5, 30.0, 0.1; car = car)
            NP.send_pose!(l, NP.AI_ID0, tick, 200.0, 1.0, 2.0, 0.5, 30.0, 0.1; car = 0x01)
            NP.send_pose!(l, NP.AI_ID0 + 1, tick, 300.0, 1.0, 2.0, 0.5, 30.0, 0.1; car = 0x02)
        end
    elseif time() - t0 < 1.5
        if time() - tk >= 0.5
            tk = time(); NP.send_pose!(l, NP.myid(l, id), NP.KNOCK_TICK, 0, 0, 0, 0; car = car)
        end
    elseif time() - ts >= 0.1
        ts = time(); tick += 100
        NP.send_pose!(l, NP.myid(l, id), tick, 10.0 * id, 1.0, 2.0, 0.5, 20.0, 0.2; car = car)
    end
    sleep(0.02)
end
NP.poll!(l)
f3(x) = @sprintf("%.3f", x)
println("SUMMARY role=", role, " asked=", id)
println("myid=", Int(l.myid))
println("rx_any=", l.rx > 0, " dropped_any=", l.dropped > 0, " skew_any=", l.skew > 0, " pwbad_any=", l.pwbad > 0, " relayed_any=", l.relayed > 0)
println("refused=", l.refused)
println("status=", NP.status_text(l))
for (k, v) in sort(collect(l.idof), by = x -> x[1][2])
    println("idof port=", k[2], " id=", Int(v))
end
for (rid, p) in NP.remote_poses(l)
    println("remote id=", Int(rid), " car=", Int(p.car), " knock=", p.tick == NP.KNOCK_TICK, " pose=", join(f3.((p.x, p.y, p.z, p.yaw, p.v, p.steer)), ","))
end
println("peers=", join(sort(["$(h):$(p)" for (h, p) in l.peers]), ","))
NP.netclose(l)
exit(0)
