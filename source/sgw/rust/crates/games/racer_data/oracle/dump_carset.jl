# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
ENV["JM_CARSET"] = "55"
const N = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"
const SRC = "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src"
const OUT = ARGS[1]; mkpath(OUT)
ENV["JR_DATA"] = "/home/user/sgw/SAT/jrpkg/data"
ENV["JM_TEXCACHE_DIR"] = joinpath(OUT, "texcache"); rm(ENV["JM_TEXCACHE_DIR"]; recursive = true, force = true)
module EngineAudio; const EXTRA_WAV = Dict{String,String}(); end
module Render; include("/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/classicdat.jl"); end
include(joinpath(N, "classicroot.jl"))
let t = read(joinpath(N, "drive_native_mtk.jl"), String)
    a = findfirst("function classic_folder_view(src)", t); b = findnext("\nend\n", t, first(a))
    Base.include_string(Main, t[first(a):first(b)+3], "classic_folder_view")
end
include(joinpath(N, "carset_mod.jl"))
include(joinpath(SRC, "classic55_data.jl"))

function esc(s)
    io = IOBuffer(); write(io, '"')
    for b in codeunits(s)
        b == UInt8('"') ? write(io, "\\\"") : b == UInt8('\\') ? write(io, "\\\\") : b < 0x20 ? write(io, "\\u00", string(b; base = 16, pad = 2)) : write(io, b)
    end
    write(io, '"'); String(take!(io))
end
vj(x::Bool) = string(x)
vj(x::Integer) = string(x)
vj(x::Float64) = "\"f:" * string(reinterpret(UInt64, x); base = 16, pad = 16) * "\""
vj(x::Float32) = "\"g:" * string(reinterpret(UInt32, x); base = 16, pad = 8) * "\""
vj(x::AbstractString) = esc("s:" * x)
vj(x::Symbol) = esc("y:" * String(x))
vj(x::NamedTuple) = "{\"n\":[" * join(("[$(esc(String(k))),$(vj(v))]" for (k, v) in pairs(x)), ",") * "]}"
vj(x::Tuple) = "{\"t\":[" * join(vj.(x), ",") * "]}"
vj(x::AbstractVector) = "{\"a\":[" * join(vj.(x), ",") * "]}"
vj(x::AbstractDict) = "{\"d\":[" * join(("[$(esc(string(k))),$(vj(x[k]))]" for k in sort(collect(keys(x)); by = string)), ",") * "]}"
vj(x::AbstractSet) = "{\"set\":[" * join(vj.(sort(collect(x); by = string)), ",") * "]}"
vj(x::Nothing) = "null"
write(joinpath(OUT, "classic55.json"), vj(CLASSICMOD_CLASSIC55))

consts = Pair{String,Any}[]
for n in sort(String.(names(Main; all = true)))
    startswith(n, "CARSET_") || continue
    v = getfield(Main, Symbol(n))
    v isa Union{AbstractDict,AbstractSet,AbstractString,Tuple} || continue
    n in ("CARSET_DRIVER", "CARSET_DISPLAY") && continue
    push!(consts, n => v)
end
write(joinpath(OUT, "carset_consts.json"), "{\"n\":[" * join(("[$(esc(k)),$(vj(v))]" for (k, v) in consts), ",") * "]}")
println(stderr, "consts: ", first.(consts))

norm(p) = replace(replace(p, ENV["JM_TEXCACHE_DIR"] => "<cache>"), r"-[0-9a-f]{1,16}$" => "")
rows = modset_specs("55")
rowsj = "{\"a\":[" * join(("{\"t\":[" * join((vj(norm(r[1])), vj(norm(r[2])), vj(r[3]), vj(r[4]), vj(r[5]), vj(r[6])), ",") * "]}" for r in rows), ",") * "]}"
extra = "{\"n\":[[\"display\",$(vj(Dict(CAR_DISPLAY)))],[\"folder\",$(vj(Dict(k => norm(v) for (k, v) in CAR_FOLDER)))],[\"driver\",$(vj(Dict(CARSET_DRIVER)))],[\"wav\",$(vj(Dict(EngineAudio.EXTRA_WAV)))]]}"
paces = String[]
tr = joinpath(classic_root(), "tracks")
for d in sort(readdir(tr)), env in (nothing, "1.5", "x", "")
    env === nothing ? delete!(ENV, "JM_AI_SET_PACE") : (ENV["JM_AI_SET_PACE"] = env)
    push!(paces, "{\"t\":[$(vj(d)),$(vj(something(env, "-"))),$(vj(set_pace(joinpath(tr, d))))]}")
end
delete!(ENV, "JM_AI_SET_PACE")
write(joinpath(OUT, "carset_rows.json"), "{\"n\":[[\"rows\",$rowsj],[\"extra\",$extra],[\"pace\",{\"a\":[$(join(paces, ","))]}]]}")
println("done")
