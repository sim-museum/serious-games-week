# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const SRC = get(ENV, "JR_SRC", "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")
include(joinpath(SRC, "drive_log.jl")); using .DriveLog
using .DriveLog.RefLog
function fnv(v)
    h = 0xcbf29ce484222325
    for b in reinterpret(UInt8, v); h = (h ⊻ b) * 0x00000100000001b3; end
    h
end
files = String[]
for (d, _, fs) in walkdir(ARGS[1]), f in fs; endswith(f, ".ld") && push!(files, joinpath(d, f)); end
sort!(files); files = files[1:19:end]
open(ARGS[2], "w") do io
    for p in files
        println(io, "FILE ", relpath(p, ARGS[1]))
        f = reflog_open(p)
        println(io, f.tickRate, " ", f.nrows)
        st = DriveLog.RefLog.SetupText
        println(io, "setup ", string(fnv(codeunits(st.setup_text_string(st.setup_doc(setup(f)); title = "t"))), base = 16))
        secs = RefLog.read_session_text(replace(p, r"\.ld$" => ".session.txt"))
        for (sn, es) in sort(collect(session(f)); by = first)
            println(io, "sec ", bytes2hex(codeunits(sn)), " ", join([bytes2hex(codeunits(k)) * "=" * string(fnv(codeunits(v)), base = 16) for (k, v) in sort(collect(es); by = first)], " "))
        end
        probes = Vector{Tuple{Vector{String},Any}}()
        allkeys = [(s, k) for (s, es) in secs for (k, _) in es]
        for (s, k) in allkeys[1:max(1, length(allkeys) ÷ 7):end]
            c = String.(split(k, '.'))
            push!(probes, (c[max(1, end - 1):end], nothing)); push!(probes, ([c[end]], s)); push!(probes, (c, nothing))
        end
        push!(probes, (["left_front", "spring_rate"], nothing)); push!(probes, (["nothing_like_this"], nothing)); push!(probes, (["car_idx"], nothing))
        for (parts, sec) in probes
            v = session_find(f, parts...; section = sec)
            println(io, "probe ", join(bytes2hex.(codeunits.(parts)), ","), " ", sec === nothing ? "-" : bytes2hex(codeunits(sec)), " ", v === nothing ? "none" : string(fnv(codeunits(v)), base = 16))
        end
        for n in channels(f)
            s = fnv(channel_samples(f, n)); r = channel_rate(f, n)
            c1 = try fnv(channel(f, n)) catch; 0 end
            c2 = try fnv(channel(f, n; idx = 2)) catch; 0 end
            println(io, n, " ", r, " ", string(s, base = 16), " ", string(c1, base = 16), " ", string(c2, base = 16))
        end
    end
end
