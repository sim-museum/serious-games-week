# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const SRC = get(ENV, "JR_SRC", "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")
include(joinpath(SRC, "drive_log.jl")); using .DriveLog
using .DriveLog.RefLog
const LDMN = first(n for n in names(DriveLog.RefLog; all = true) if n != :SetupText && n != :RefLog && getfield(DriveLog.RefLog, n) isa Module)
@eval using .DriveLog.RefLog.$LDMN
const LDM = getfield(DriveLog.RefLog, LDMN)
root = ARGS[1]; outp = ARGS[2]
hx(s) = "x" * bytes2hex(codeunits(String(s)))
bits(x::Float64) = string(reinterpret(UInt64, x), base = 16)
function fnv(v)
    h = 0xcbf29ce484222325
    for b in reinterpret(UInt8, v); h = (h ⊻ b) * 0x00000100000001b3; end
    h
end
files = String[]
for (d, _, fs) in walkdir(root), f in fs
    (endswith(f, ".ld") || endswith(f, ".ldx") || endswith(f, ".session.txt")) && push!(files, joinpath(d, f))
end
sort!(files)
open(outp, "w") do io
    for p in files
        println(io, "FILE ", relpath(p, root))
        try
            if endswith(p, ".ldx")
                x = read_ldx(p)
                println(io, "ldx ", join(bits.(x.beacons), " "))
                for (k, v) in x.details; println(io, "detail ", hx(k), " ", hx(v)); end
            elseif endswith(p, ".session.txt")
                for (s, es) in read_session_text(p)
                    println(io, "section ", hx(s))
                    for (k, v) in es; println(io, "entry ", hx(k), " ", hx(v)); end
                end
            else
                ld = read_ld(p); m = ld.meta
                println(io, "meta driver ", hx(m.driver), " vehicle ", hx(m.vehicle), " venue ", hx(m.venue), " date ", hx(m.date),
                    " time ", hx(m.time), " short_comment ", hx(m.short_comment), " event ", hx(m.event), " session ", hx(m.session),
                    " comment ", hx(m.comment), " vehicle_type ", hx(m.vehicle_type), " vehicle_comment ", hx(m.vehicle_comment),
                    " vehicle_weight ", m.vehicle_weight, " device_type ", hx(m.device_type), " device_serial ", m.device_serial,
                    " device_version ", m.device_version)
                for c in ld.channels
                    println(io, "chan ", hx(c.name), " ", hx(c.short), " ", hx(c.unit), " ", c.freq, " ", eltype(c.data), " ", c.shift, " ", c.mul, " ", c.scale, " ", c.dec,
                            " ", length(c.data), " ", string(fnv(c.data), base = 16), " ", string(fnv(ld_physical(c)), base = 16))
                end
            end
        catch e
            println(io, "ERR")
        end
    end
end
println("files: ", length(files))
