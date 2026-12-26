# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const N  = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native"
const SRC = "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src"
const DATA = "/home/user/sgw/SAT/jrpkg/data"
using Random
const OUT = ARGS[1]; mkpath(OUT)
include(joinpath(N, "classicdat.jl")); include(joinpath(N, "classictrack.jl"))
include(joinpath(SRC, "setup_text.jl")); using .SetupText
const ST = SetupText

fnv(bytes) = (h = 0xcbf29ce484222325; for b in bytes; h = (h ⊻ UInt64(b)) * 0x00000100000001b3; end; h)
hx(u) = string(u; base = 16, pad = 16)
bits(x::Float64) = hx(reinterpret(UInt64, x))
function fnvbits(v)
    h = 0xcbf29ce484222325
    for x in v, i in 0:7
        h = (h ⊻ ((reinterpret(UInt64, Float64(x)) >> (8i)) & 0xff)) * 0x00000100000001b3
    end
    hx(h)
end
function js(s::AbstractString)
    io = IOBuffer(); write(io, '"')
    for b in codeunits(s)
        if b == UInt8('"'); write(io, "\\\"")
        elseif b == UInt8('\\'); write(io, "\\\\")
        elseif b < 0x20; write(io, "\\u00", string(b; base = 16, pad = 2))
        else write(io, b) end
    end
    write(io, '"'); String(take!(io))
end
jb(x::Float64) = "\"" * bits(x) * "\""
firstline(e) = first(split(sprint(showerror, e), '\n'))

function allfiles(root)
    out = String[]
    for (r, ds, fs) in walkdir(root), f in fs; push!(out, relpath(joinpath(r, f), root)); end
    sort!(out)
end
rel = allfiles(DATA)

function cldump(pts)
    n = length(pts); flat = Float64[]; for p in pts; push!(flat, p[1], p[2]); end
    "{\"n\":$n,\"hash\":\"$(fnvbits(flat))\",\"first\":[$(jb(pts[1][1])),$(jb(pts[1][2]))],\"last\":[$(jb(pts[end][1])),$(jb(pts[end][2]))]}"
end
function trkdump(bytes::Vector{UInt8})
    tmp = tempname() * ".trk"; write(tmp, bytes)
    try
        parts = String[]
        for sd in (20, 5, 1)
            push!(parts, "\"cl$sd\":" * try cldump(CLASSICTrack.trk_centreline(tmp; subdiv = sd)) catch e; "{\"err\":true}" end)
        end
        push!(parts, "\"alt\":" * try
            ta = CLASSICTrack.trk_altitude(tmp)
            hs = Float64[]
            tot = ta.total
            for k in 0:299, lat in (-14.0, -9.5, -3.2, 0.0, 0.37, 4.9, 8.8, 14.0)
                s = tot * k / 299 + (k % 7) * 13.37 - 20.0
                push!(hs, CLASSICTrack.trk_height(ta, s, lat))
            end
            "{\"nsec\":$(length(ta.L)),\"ntr\":$(length(ta.lat)),\"S0\":\"$(fnvbits(ta.S0))\",\"L\":\"$(fnvbits(ta.L))\",\"lat\":\"$(fnvbits(ta.lat))\"," *
            "\"coef\":\"$(fnvbits(vec(ta.coef)))\",\"total\":$(jb(ta.total)),\"hsamp\":\"$(fnvbits(hs))\"}"
        catch e; "{\"err\":true}" end)
        return "{" * join(parts, ",") * "}"
    finally rm(tmp; force = true) end
end
function datdump(path)
    d = CLASSICDat.parse_dat(path)
    ks = sort!(collect(keys(d)))
    es = join(("[$(js(k)),$(length(d[k])),\"$(hx(fnv(d[k])))\"]" for k in ks), ",")
    trks = join(("$(js(k)):" * trkdump(d[k]) for k in ks if endswith(k, ".trk")), ",")
    "\"n\":$(length(ks)),\"entries\":[$es],\"trk\":{$trks}"
end
legacy = get(ENV, "JM_DAT_LEGACY", "0") != "0"
const EDGE_ONLY = get(ENV, "ONLY", "") == "edge"
EDGE_ONLY || open(joinpath(OUT, legacy ? "dat_legacy.jsonl" : "tracks.jsonl"), "w") do io
    for r in rel
        lr = lowercase(r)
        if endswith(lr, ".dat") && (!legacy || startswith(r, "gamedata/tracks/")) && !(legacy && r == "gamedata/tracks/spa67/spa67.dat")
            body = try datdump(joinpath(DATA, r)) catch e; "\"err\":$(js(firstline(e)))" end
            println(io, "{\"path\":$(js(r)),", body, "}")
        elseif endswith(lr, ".trk") && !legacy
            println(io, "{\"path\":$(js(r)),\"trk\":", trkdump(read(joinpath(DATA, r))), "}")
        end
    end
end
legacy && exit(0)

docjson(d::ST.SetupDoc) = "[" * join(("[$(js(s)),[" * join(("[$(js(k)),$(js(v)),$(js(u))]" for (k, v, u) in es), ",") * "]]" for (s, es) in d.sections), ",") * "]"
function valjson(v)
    v isa Float64 && return jb(v)
    v isa AbstractString && return js(v)
    v isa AbstractVector && return "[" * join(valjson.(v), ",") * "]"
    v isa Dict && return "[" * join((valjson(v[c]) for c in ST.CORNERS), ",") * "]"
    v isa Tuple && return "[" * join(valjson.(v), ",") * "]"
    error("valjson $(typeof(v))")
end
paramsjson(pp) = "[" * join(("[$(js(String(k))),$(valjson(v))]" for (k, v) in pairs(pp)), ",") * "]"
function textcase(text; source = "f", full = true)
    try
        doc = ST.parse_setup_text(text; source)
        s = "\"doc\":" * (full ? docjson(doc) : "\"$(hx(fnv(codeunits(docjson(doc)))))\"")
        s *= ",\"text1\":\"$(hx(fnv(codeunits(ST.setup_text_string(doc)))))\""
        try
            pp = ST.setup_params_of(doc)
            s *= ",\"params\":" * paramsjson(pp)
            s *= ",\"text2\":\"$(hx(fnv(codeunits(ST.setup_text_string(ST.setup_doc(pp))))))\""
        catch e
            s *= ",\"perr\":" * js(sprint(showerror, e))
        end
        s
    catch e
        "\"err\":" * js(sprint(showerror, e))
    end
end
EDGE_ONLY || open(joinpath(OUT, "setups_text.jsonl"), "w") do io
    for r in rel
        (endswith(r, ".txt") || endswith(r, ".setup.txt")) || continue
        b = read(joinpath(DATA, r)); (length(b) > 20 && String(b[1:min(end, 400)]) |> s -> occursin("format = julia-racer-setup", s)) || continue
        println(io, "{\"path\":$(js(r)),", textcase(String(b)), "}")
    end
    for sub in ("juliaRacer",)
        d = "/home/user/sgw/SAT/jrpkg/$sub/JuliaMotorMTK/src/setups"
        for f in sort(readdir(d))
            println(io, "{\"path\":$(js("@$sub/$f")),", textcase(read(joinpath(d, f), String)), "}")
        end
    end
end
EDGE_ONLY || open(joinpath(OUT, "setups_classic.jsonl"), "w") do io
    for r in rel
        p = joinpath(DATA, r)
        b = open(p) do f; read(f, 4) end
        b == codeunits("PGTS") || continue
        b = read(p)
        s = try
            doc = ST.classic_import(b)
            out = ST.classic_export(doc)
            t = ST.setup_text_string(doc)
            d2 = ST.parse_setup_text(t; source = "f")
            "\"doc\":\"$(hx(fnv(codeunits(docjson(doc)))))\",\"text\":\"$(hx(fnv(codeunits(t))))\",\"export\":\"$(hx(fnv(out)))\",\"same\":$(out == b),\"redoc\":\"$(hx(fnv(codeunits(docjson(d2)))))\",\"reexport\":\"$(hx(fnv(ST.classic_export(d2))))\""
        catch e
            "\"err\":" * js(sprint(showerror, e))
        end
        println(io, "{\"path\":$(js(r)),", s, "}")
    end
end

nums = ["1", "1.0", "-0", "+1", ".5", "5.", "1e5", "1E5", "1e-5", "1f5", "1d2", "1_0", "0x10", "0x1p3", "0x.8", "0x1.8p1", "inf", "Inf", "INF", "-inf", "infinity",
        "Infinity", "nan", "NaN", "-nan", "+nan", "1e400", "1e-400", "4.9e-324", "2.2250738585072014e-308", "17976931348623157e292", "0.1", "0.30000000000000004",
        "123456789012345678", "1.7976931348623157e308", "0", "00", "007", "1.", "-.5", "1e", "e5", "--1", "1 2", "", "abc", "0x", "0xg", "1e+5", "1e+", "9007199254740993",
        "3.4028235e38", "3.4028236e38", "1.17549435e-38", "1.4e-45", "7e-46", "0.1f0", "1e5f", "٣", "1,5", "0b11", "0o7", "1__0", "  1", "1  "]
function jf32(s)
    v = tryparse(Float32, s); v === nothing ? "null" : "\"" * string(reinterpret(UInt32, v); base = 16, pad = 8) * "\""
end
function jf64(s)
    v = tryparse(Float64, s); v === nothing ? "null" : jb(v)
end
vals = Float64[0.0, -0.0, 1.0, 0.1, 100000.0, 999999.0, 1e6, 1234567.0, 1e-4, 9.999e-5, 1e-5, 123456.789, 1e15, 1e16, 1e21, 1e22, 1e23, 5e-324, floatmax(Float64),
               floatmin(Float64), 0.3, 2/3, 1/3, 3.14159, 4.35, 16777216.0, 1e100, 123e-7, Inf, -Inf, NaN, 53.5, 0.375, 2.23]
f32vals = Float32[0.0f0, -0.0f0, 1.0f0, 0.1f0, 100000.0f0, 999999.0f0, 1f6, 1234567.0f0, 1f-4, 1f-5, 16777216.0f0, 3.4028235f38, 1.0f-45, 2/3f0, 33.3f0, Inf32, NaN32, 0.0001f0, 12.5f0]
open(joinpath(OUT, "edge.jsonl"), "w") do io
    for s in nums; println(io, "{\"k\":\"num\",\"s\":$(js(s)),\"f64\":$(jf64(s)),\"f32\":$(jf32(s))}"); end
    for v in vals; println(io, "{\"k\":\"fmt64\",\"bits\":\"$(bits(v))\",\"text\":$(js(string(v)))}"); end
    for v in f32vals; println(io, "{\"k\":\"fmt32\",\"bits\":\"$(string(reinterpret(UInt32, v); base = 16, pad = 8))\",\"text\":$(js(string(v)))}"); end
    let rng = MersenneTwister(1201)
        for _ in 1:1500
            e = rand(rng, 18:26); base = Float32(rand(rng, 2^e:2^(e+1)-1)) ; fr = rand(rng, (0.125f0, 0.25f0, 0.375f0, 0.5f0, 0.625f0, 0.75f0, 0.875f0, 0f0))
            v = base / 8f0 + (rand(rng, Bool) ? fr : 0f0); rand(rng, Bool) && (v = -v)
            println(io, "{\"k\":\"fmt32\",\"bits\":\"$(string(reinterpret(UInt32, v); base = 16, pad = 8))\",\"text\":$(js(string(v)))}")
        end
        for _ in 1:1500
            v = reinterpret(Float32, rand(rng, UInt32)); isfinite(v) || continue
            println(io, "{\"k\":\"fmt32\",\"bits\":\"$(string(reinterpret(UInt32, v); base = 16, pad = 8))\",\"text\":$(js(string(v)))}")
        end
        for _ in 1:1500
            e = rand(rng, 45:53); v = Float64(rand(rng, 2^e:2^(e+1)-1)) / 2.0^rand(rng, 0:5)
            println(io, "{\"k\":\"fmt64\",\"bits\":\"$(bits(v))\",\"text\":$(js(string(v)))}")
        end
        for _ in 1:1500
            v = reinterpret(Float64, rand(rng, UInt64)); isfinite(v) || continue
            println(io, "{\"k\":\"fmt64\",\"bits\":\"$(bits(v))\",\"text\":$(js(string(v)))}")
        end
    end
    good = read(joinpath(SRC, "setups", "default.txt"), String)
    cases = String[good,
        replace(good, "format = julia-racer-setup 1" => "format = julia-racer-setup 2"),
        replace(good, "\n[chassis]" => "\nx = 1\n[chassis]"),
        replace(good, "brake_bias" => "brake_biass"),
        replace(good, "# %" => "# in"),
        replace(good, "[chassis]" => "[chassiss]"),
        replace(good, "[chassis]" => "[chassis"),
        replace(good, "\r" => "") |> s -> replace(s, "\n" => "\r\n"),
        replace(good, "brake_bias" => "fuel", count = 1),
        replace(good, " = " => " 3 ", count = 1),
        replace(good, r"brake_bias(\s*)= [0-9.]*" => s"brake_bias\1= x1"),
        replace(good, r"brake_bias(\s*)= [0-9.]*" => s"brake_bias\1= "),
        replace(good, r"brake_bias(\s*)= [0-9.]*  # %" => s"brake_bias\1= 0x10"),
        replace(good, "fuel_density  = 0.75    # kg/L" => "fuel_density = 1e-7 # kg/L trailing words"),
        replace(good, "# kg/L" => "\t# kg/L"),
        replace(good, "[car]" => "[car]\n[car]"),
        "format = julia-racer-setup 1\n", "", "[car]\nidle_rpm = 1\n", "idle_rpm = 1\n", "format = julia-racer-setup 1\n[classic file]\nversion = 4\nratio_R = 0x7fc00001\n",
        "format = julia-racer-setup 1\n[classic file]\nversion = 4\nextra = zz  # hex\n", "  format  =  julia-racer-setup 1  # c\n [car] \n",
        good * "\n[corner LF]\nfoo = 1\n", "format = julia-racer-setup 1\n[car]\nidle_rpm = 1 # rpm x\n"]
    for (i, c) in enumerate(cases); println(io, "{\"k\":\"text\",\"i\":$i,\"text\":$(js(c)),", textcase(c; source = "src"), "}"); end
end
println("done")
