# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
include(get(ENV, "NETPLAY_JL", "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/netplay.jl"))
using .NetPlay, Sockets
const NP = NetPlay
hx(b) = isempty(b) ? "-" : bytes2hex(b)
bits(f) = string(reinterpret(UInt64, Float64(f)), base = 16)
build = strip(get(ENV, "SGW_BUILD", ""))
RP = 48101
function capture(f)
    rs = UDPSocket(); bind(rs, ip"127.0.0.1", RP)
    f()
    (_, buf) = recvfrom(rs); close(rs); buf
end
ids   = UInt8[0, 1, 2, 9, 10, 255]
ticks = UInt32[0, 1, 65535, 123456, typemax(UInt32)]
cars  = UInt8[0, 6, 255, 3]
ports = [0, 48100, 65535, 47700]
pws   = ["", "secret", "  padded  ", "pässword"]
fl = [0.0, -0.0, 1.0, -1.5, 0.1, 1234.5678, -98765.4321, 3.14159265358979, 1e-45, 1e39, -1e39, Inf, -Inf, 16777217.0, 1e-10, 255.99999]
k = 0
for (i, id) in enumerate(ids), (j, tick) in enumerate(ticks)
    global k += 1
    car = cars[mod1(k, length(cars))]; port = ports[mod1(k, length(ports))]; pw = pws[mod1(k, length(pws))]
    v = ntuple(m -> fl[mod1(k * 7 + m * 3, length(fl))], 6)
    l = NP.netopen(port = 0, peer = ("127.0.0.1", RP), password = pw); l.port = port
    buf = capture(() -> NP.send_pose!(l, id, tick, v...; car = car)); NP.netclose(l)
    println("POSE|", build, "|", pw, "|", id, "|", tick, "|", port, "|", join(bits.(v), ","), "|", car, "|", hx(buf))
end
l = NP.netopen(port = 0, peer = ("127.0.0.1", RP)); l.port = 48100
buf = capture(() -> NP.send_pose!(l, 3, 77, 1.5, 2.5, 3.5, 0.5)); NP.netclose(l)
println("POSEDEF|", build, "|", hx(buf))
texts = ["", "abc123", "1.2.3-build", "pässword", repeat("x", 255), repeat("y", 300), "5"]
for (i, text) in enumerate(texts), reason in UInt8[1, 2, 3, 4, 5, 200]
    h = NP.netopen(port = 0)
    buf = capture(() -> NP.refuse!(h, ip"127.0.0.1", RP, reason; text = text)); NP.netclose(h)
    println("REFUSE|", build, "|", reason, "|", hx(Vector{UInt8}(codeunits(text))), "|", hx(buf))
end
for reason in 0:6, hv in ["", build, "other-build", "päss"]
    println("REFTEXT|", build, "|", reason, "|", hx(Vector{UInt8}(codeunits(hv))), "|", hx(Vector{UInt8}(codeunits(NP.refusal_text(reason, hv)))))
end
for (ishost, refused, rx, dt, np) in [(true, "", 0, 50.0, 1), (false, "boom", 0, 50.0, 1), (false, "", 0, 5.0, 1), (false, "", 0, 10.5, 1),
                                      (false, "", 3, 50.0, 1), (false, "", 0, 50.0, 0)]
    l = NP.netopen(port = 0, peer = np == 1 ? ("127.0.0.1", 48555) : nothing)
    l.ishost = ishost; l.refused = refused; l.rx = rx; l.t0 = 100.0
    println("STATUS|", build, "|", ishost, "|", hx(Vector{UInt8}(codeunits(refused))), "|", rx, "|", dt, "|", np, "|", hx(Vector{UInt8}(codeunits(NP.status_text(l, 100.0 + dt)))))
    NP.netclose(l)
end
for s in ["", "secret", "  padded  ", "pässword", "a", "build-1"]
    println("TAG|", hx(Vector{UInt8}(codeunits(s))), "|", NP.passwordtag(s))
end
for id in (0, 1, 2, 9, 10, 11, 14, 100, 255), nm in (-1, 0, 1, 3, 5)
    println("CHASSIS|", id, "|", nm, "|", NP.chassis_slot(id, nm))
end
for a in (0.0, 1.9999, 2.0, 2.0001, 5.0)
    println("STALE|", bits(a), "|", NP.is_stale(a))
end
for (yaw, v, dt) in [(0.0, 10.0, 0.1), (1.0, 55.5, 0.25), (-2.5, 80.0, 0.05), (3.0, -3.0, 0.2), (0.7, 20.0, 0.0), (0.7, 20.0, -1.0), (6.1, 33.3, 0.123)]
    p = (tick = 5, x = 12.5, y = 1.25, z = -40.0, yaw = yaw, v = v, steer = 0.3, car = 0x02)
    q = NP.predict(p, dt)
    println("PRED|", bits(yaw), "|", bits(v), "|", bits(dt), "|", join(bits.((q.x, q.y, q.z, q.yaw, q.v, q.steer)), ","), "|", q.tick, "|", q.car)
end
