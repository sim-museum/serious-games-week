# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const N = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"
const OUT = ARGS[1]; mkpath(OUT)
const LODALL = length(ARGS) > 1 && ARGS[2] == "lodall"
LODALL && (ENV["JM_LOD_ALL"] = "1")
ENV["JR_DATA"] = "/home/user/sgw/SAT/jrpkg/data"
ENV["JM_TEXCACHE_DIR"] = joinpath(OUT, "views_julia" * (LODALL ? "_lodall" : ""))
module Render; include("/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/classicdat.jl"); end
include(joinpath(N, "classic3do.jl"))
let t = read(joinpath(N, "drive_native_mtk.jl"), String)
    a = findfirst("function classic_folder_view(src)", t); b = findnext("\nend\n", t, first(a))
    Base.include_string(Main, t[first(a):first(b)+3], "classic_folder_view")
end
using .CLASSIC3DO
const GD = "/home/user/sgw/SAT/jrpkg/data/gamedata"
hx(u) = string(u; base = 16, pad = 16)
fnv(bytes) = (h = 0xcbf29ce484222325; for b in bytes; h = (h ⊻ UInt64(b)) * 0x00000100000001b3; end; hx(h))
f32bytes(v) = reinterpret(UInt8, Float32.(v))
function js(s::AbstractString)
    io = IOBuffer(); write(io, '"')
    for b in codeunits(s)
        b == UInt8('"') ? write(io, "\\\"") : b == UInt8('\\') ? write(io, "\\\\") : b < 0x20 ? write(io, "\\u00", string(b; base = 16, pad = 2)) : write(io, b)
    end
    write(io, '"'); String(take!(io))
end
function dumpmesh(m)
    T = m.tris
    p = Float32[]; n = Float32[]; uv = Float32[]; col = Float32[]; flat = UInt8[]; pt = UInt32[]
    for t in T
        for i in 1:3; append!(p, t.p[i]); append!(n, t.n[i]); append!(uv, t.uv[i]); end
        append!(col, t.col); push!(flat, t.flat); push!(pt, t.ptype)
    end
    texs = join((js(t.tex) for t in T[1:min(end, 0)]), ",")
    tex_h = fnv(codeunits(join((t.tex for t in T), "\0")))
    "\"n\":$(length(T)),\"textures\":[$(join(js.(m.textures), ","))],\"p\":\"$(fnv(f32bytes(p)))\",\"nn\":\"$(fnv(f32bytes(n)))\",\"uv\":\"$(fnv(f32bytes(uv)))\",\"col\":\"$(fnv(f32bytes(col)))\",\"flat\":\"$(fnv(flat))\",\"pt\":\"$(fnv(reinterpret(UInt8, pt)))\",\"tex\":\"$tex_h\",\"g\":\"$(fnv(reinterpret(UInt8, Int64.(m.groups))))\""
end
function bandump()
    isempty(CLASSIC3DO.BANDTAG) && return "null"
    ks = sort(collect(CLASSIC3DO.BANDTAG))
    flat = Int32[]; for (k, v) in ks; append!(flat, k); push!(flat, v); end
    s = CLASSIC3DO.BANDSTAT[]
    "{\"h\":\"$(fnv(reinterpret(UInt8, flat)))\",\"stat\":[$(s.trees),$(s.tris),$(s.keys),$(s.shared),$(s.untagged)]}"
end
ENVS = ["JM_SWITCH_VARS", "JM_HIDE_PARKED", "JM_PARK_IDENT", "JM_LOD_PICK", "JM_LOD_NULLS", "JM_LOD_LAPPOS", "JM_TRACK_SLOTS", "JM_HIDE_GROUP"]
variants = [("default", Dict{String,String}(), (;)),
    ("sw14=0", Dict("JM_SWITCH_VARS" => "14=0"), (;)), ("swv", Dict("JM_SWITCH_VARS" => "14,15"), (;)),
    ("hidepark", Dict("JM_HIDE_PARKED" => "1"), (;)), ("parkident", Dict("JM_PARK_IDENT" => "1"), (;)),
    ("lodmax", Dict("JM_LOD_PICK" => "max"), (;)), ("lodnulls", Dict("JM_LOD_NULLS" => "1"), (;)),
    ("eye", Dict{String,String}(), (; eye = (0.1, 0.5, 0.0))), ("eye2", Dict{String,String}(), (; eye = (-30.0, 2.0, 500.0))),
    ("lap", Dict{String,String}(), (; lappos = 2.5e6, laplen = 5.0e6)), ("lap0", Dict("JM_LOD_LAPPOS" => "0"), (; lappos = 1.0e6)),
    ("slots", Dict("JM_TRACK_SLOTS" => "1,2,3,4"), (;)), ("hidegroup", Dict("JM_HIDE_GROUP" => "0,3560,6600"), (;))]
function parsevar(path, env, kw)
    for k in ENVS; delete!(ENV, k); end
    for (k, v) in env; ENV[k] = v; end
    empty!(CLASSIC3DO.BANDTAG); CLASSIC3DO.PLANECULL[] = 0
    m = parse_3do(path; kw...)
    m, CLASSIC3DO.PLANECULL[]
end
folders = String[]
for t in sort(readdir(joinpath(GD, "tracks"))); push!(folders, "tracks/" * t); end
for g in ("1967-X", "cars55", "cars67"), c in sort(readdir(joinpath(GD, "cars", g))); isdir(joinpath(GD, "cars", g, c)) && push!(folders, "cars/$g/$c"); end
open(joinpath(OUT, LODALL ? "mesh_lodall.jsonl" : "mesh.jsonl"), "w") do io
    for f in folders
        view = classic_folder_view(joinpath(GD, f))
        files = sort(filter(x -> endswith(lowercase(x), ".3do"), readdir(view)))
        big = Set(sort(files; by = x -> (-filesize(joinpath(view, x)), x))[1:min(end, 3)])
        istrack = startswith(f, "tracks/")
        istrack && (big = Set(filter(x -> lowercase(x) == lowercase(basename(f)) * ".3do", files)))
        for fn in files
            path = joinpath(view, fn)
            for (vn, env, kw) in variants
                vn == "default" || (fn in big) || continue
                (LODALL && vn != "default") && continue
                body = try
                    m, pc = parsevar(path, env, kw)
                    "$(dumpmesh(m)),\"pc\":$pc,\"bt\":$(bandump())"
                catch e
                    "\"err\":true"
                end
                println(io, "{\"f\":$(js(f * "/" * fn)),\"v\":\"$vn\",$body}")
            end
        end
        println(stderr, "done ", f, " ", length(files))
    end
end
println("done")
