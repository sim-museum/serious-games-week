# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const N = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"
const DATA = "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks"
const OUT = ARGS[1]; mkpath(OUT)
include(joinpath(N, "classicdat.jl")); include(joinpath(N, "classic3do.jl")); include(joinpath(N, "classictrack.jl"))
hx(u) = string(u; base = 16, pad = 16)
fnv(bytes) = (h = 0xcbf29ce484222325; for b in bytes; h = (h ⊻ UInt64(b)) * 0x00000100000001b3; end; hx(h))
f64b(v) = reinterpret(UInt8, Float64.(collect(v)))
i64b(x) = reinterpret(UInt8, [Int64(x)])
open(joinpath(OUT, "objs.jsonl"), "w") do io
    for tr in ["zandvort", "watglen", "monza", "rouen", "nurburg", "spa67"]
        dir = joinpath(DATA, tr); datp = joinpath(dir, first(f for f in readdir(dir) if lowercase(f) == tr * ".dat"))
        d = CLASSICDat.parse_dat(datp)
        tmp = mktempdir(); p3 = joinpath(tmp, tr * ".3do"); write(p3, d[tr * ".3do"])
        names = Set(splitext(k)[1] for k in keys(d) if endswith(k, ".3do"))
        sub = Set(sort(collect(names))[1:2:end])
        for (cn, c36) in (("a", false),)
            segs, vis = CLASSICTrack.segment_visibility(p3)
            bands = CLASSICTrack.SEGBANDS[]
            cells = CLASSICTrack.object_cells(p3)
            sb = UInt8[]; append!(sb, f64b(segs))
            vb = UInt8[]; for k in sort(collect(keys(vis))); append!(vb, i64b(k)); append!(vb, UInt8.(vis[k])); end
            bb = UInt8[]; for k in sort(collect(keys(bands))); append!(bb, i64b(k)); append!(bb, UInt8.(vec(bands[k]))); end
            cb = UInt8[]; np = 0
            for k in sort(collect(keys(cells)))
                z, L = cells[k]; append!(cb, i64b(k)); append!(cb, f64b([z])); append!(cb, i64b(length(L))); np += length(L)
                for pl in L, q in pl; append!(cb, f64b(q)); end
            end
            lines = String[]
            for (on, nm) in (("all", names), ("sub", sub))
                objs = CLASSICTrack.trackside_objects(p3; objnames = nm)
                ob = UInt8[]
                for o in objs; append!(ob, codeunits(o.name)); push!(ob, 0); append!(ob, f64b([o.x, o.y, o.z, o.yaw, o.scale, o.pitch, o.roll])); append!(ob, i64b(o.node)); end
                push!(lines, "\"obj_$on\":{\"n\":$(length(objs)),\"h\":\"$(fnv(ob))\"}")
            end
            plc = CLASSIC3DO.classic_placements(p3)
            pb = UInt8[]; for (nm, t) in plc; append!(pb, codeunits(nm)); push!(pb, 0); append!(pb, f64b(collect(t))); end
            println(io, "{\"track\":\"$tr\",\"segs\":{\"n\":$(length(segs)),\"h\":\"$(fnv(sb))\"},\"vis\":{\"n\":$(length(vis)),\"h\":\"$(fnv(vb))\"},\"bands\":{\"n\":$(length(bands)),\"h\":\"$(fnv(bb))\"},\"cells\":{\"n\":$(length(cells)),\"planes\":$np,\"h\":\"$(fnv(cb))\"},$(join(lines, ",")),\"plc\":{\"n\":$(length(plc)),\"h\":\"$(fnv(pb))\"}}")
        end
        rm(tmp; recursive = true)
    end
end
println("done")
