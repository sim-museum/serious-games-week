# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
using Random, TOML
const SRC = "/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src"
const DATA = "/home/user/sgw/SAT/jrpkg/data"
const UROOT = "/home/user/sgw/SAT/jrpkg/userstate/config/juliaRacer/garage"
const OUT = ARGS[1]; mkpath(OUT)
include(joinpath(SRC, "setup_text.jl")); using .SetupText
const ST = SetupText
function LUX(A0, b0)
    n = size(A0, 1); A = copy(A0); b = copy(b0); piv = zeros(Int, n)
    for k in 1:n
        p = k; m = abs(A[k, k])
        for i in k+1:n; abs(A[i, k]) > m && (m = abs(A[i, k]); p = i); end
        A[p, k] == 0 && error("singular")
        piv[k] = p
        if p != k; for j in 1:n; t = A[k, j]; A[k, j] = A[p, j]; A[p, j] = t; end; end
        r = 1 / A[k, k]
        for i in k+1:n; A[i, k] *= r; end
        for j in k+1:n, i in k+1:n; A[i, j] -= A[i, k] * A[k, j]; end
    end
    for k in 1:n; p = piv[k]; if p != k; t = b[k]; b[k] = b[p]; b[p] = t; end; end
    for k in 1:n, i in k+1:n; b[i] -= A[i, k] * b[k]; end
    for k in n:-1:1
        b[k] /= A[k, k]
        for i in 1:k-1; b[i] -= A[i, k] * b[k]; end
    end
    b
end
const GSRC = read(joinpath(SRC, "garage.jl"), String)
const PATCHED = replace(replace(GSRC, "module Garage" => "module GarageX"), "dv = try J \\ r catch" => "dv = try Main.LUX(J, r) catch")
@assert PATCHED != replace(GSRC, "module Garage" => "module GarageX")
Base.include_string(Main, GSRC, joinpath(SRC, "garage.jl"))
Base.include_string(Main, PATCHED, joinpath(SRC, "garage.jl"))
const GJ = Main.Garage; const GP = Main.GarageX

hx(u) = string(u; base = 16, pad = 16)
jb(x::Float64) = "\"" * hx(reinterpret(UInt64, x)) * "\""
function js(s::AbstractString)
    io = IOBuffer(); write(io, '"')
    for b in codeunits(s)
        if b == UInt8('"'); write(io, "\\\""); elseif b == UInt8('\\'); write(io, "\\\\")
        elseif b < 0x20; write(io, "\\u00", string(b; base = 16, pad = 2)); else write(io, b) end
    end
    write(io, '"'); String(take!(io))
end
jl(v) = "[" * join(v, ",") * "]"
jf(v) = jl(jb.(Float64.(collect(v))))
knobsjson(K) = jl([jf(K.perch), jf(K.spring), jf(K.packer), jf(K.camber), jf(K.pressure), jl(string.(K.bump)), jl(string.(K.rebound)),
    jb(K.toe_front), jb(K.toe_rear), jb(K.farb_dia), js(K.farb_arm), jb(K.rarb_dia), js(K.rarb_arm), jb(K.fuel), jb(K.brake_bias),
    jb(K.steering_ratio), jb(K.final_drive), jf(K.gears), string(K.diff_plates), jb(K.diff_preload), jb(K.diff_drive), jb(K.diff_coast)])
derjson(D) = "{\"cw\":$(jf(D.cw)),\"rh\":$(jf(D.rh)),\"shock\":$(jf(D.shock)),\"smax\":$(jf(D.shock_max)),\"cam\":$(jf(D.camber)),\"cross\":$(jb(D.cross)),\"toe\":$(jb(D.toe_front)),\"z\":$(jf(D.z)),\"roll\":$(jb(D.roll_deg)),\"ok\":$(D.ok)}"
function valjson(v)
    v isa Float64 && return jb(v); v isa AbstractString && return js(v)
    v isa AbstractVector && return jl(valjson.(v)); v isa Dict && return jl([valjson(v[c]) for c in ST.CORNERS])
    v isa Tuple && return jl(valjson.(v)); error("valjson")
end
paramsjson(pp) = jl(["[$(js(String(k))),$(valjson(v))]" for (k, v) in pairs(pp)])
function variant(G, sp, K; warp = 0.0)
    try
        K = G.Knobs(; (f => getfield(K, f) for f in fieldnames(typeof(K)))...)
        D = G.solve_static(K, G.PARAMS[]; warp)
        s = "\"D\":" * derjson(D)
        if sp !== nothing
            Kc = G.calibrate_session(sp); s *= ",\"Kc\":" * knobsjson(Kc)
            s *= ",\"A\":" * paramsjson(G.apply_garage(sp, K))
            s *= ",\"desc\":" * js(G.describe_derived(D)) * ",\"descpp\":" * js(G.describe_derived_pp(G.apply_garage(sp, K)))
        else
            s *= ",\"desc\":" * js(G.describe_derived(D))
        end
        s
    catch e
        "\"err\":true"
    end
end
function classicjson(c)
    c === nothing && return "null"
    f(x) = x === nothing ? "null" : jf(x)
    "{\"arb\":$(f(c.arb)),\"rate\":$(f(c.rate)),\"bump\":$(f(c.bump)),\"rebound\":$(f(c.rebound)),\"camber\":$(f(c.camber)),\"toe\":$(f(c.toe)),\"ride\":$(f(c.ride)),\"rubber\":$(f(c.rubber))}"
end
open(joinpath(OUT, "garage.jsonl"), "w") do io
    pp = GJ.PARAMS[]
    println(io, "{\"k\":\"params\",\"v\":", jl(["[$(js(String(f))),$(getfield(pp, f) isa Tuple ? jf(getfield(pp, f)) : jb(getfield(pp, f)))]" for f in fieldnames(typeof(pp))]), "}")
    println(io, "{\"k\":\"julia_setup\",\"v\":", jl(["[$(js(key)),$(knobsjson(GJ.julia_setup(GJ.Knobs(), key)))]" for key in ("default", "ww103", "none")]), "}")
    for r in sort(String[relpath(joinpath(d, f), DATA) for (d, _, fs) in walkdir(DATA) for f in fs if endswith(f, ".txt")])
        b = read(joinpath(DATA, r)); occursin("format = julia-racer-setup", String(b[1:min(end, 400)])) || continue
        sp = try ST.setup_params_of(ST.parse_setup_text(String(b); source = "f")) catch; continue end
        K = try GJ.knobs_from_setup(sp) catch; nothing end
        K === nothing && (println(io, "{\"path\":$(js(r)),\"kerr\":true}"); continue)
        println(io, "{\"path\":$(js(r)),\"K\":$(knobsjson(K)),\"p\":{$(variant(GP, sp, GP.knobs_from_setup(sp)))},\"j\":{$(variant(GJ, sp, K))}}")
    end
    fs = String[]; for (d, _, f) in walkdir(UROOT), n in f; endswith(n, ".toml") && push!(fs, relpath(joinpath(d, n), UROOT)); end
    for r in sort(fs)
        fn = joinpath(UROOT, r)
        s = try
            base, K = GJ.read_garage_file(fn, GJ.Knobs())
            tmp = tempname() * ".toml"; GJ.write_garage_file(tmp, K; base); b2, K2 = GJ.read_garage_file(tmp, GJ.Knobs()); rm(tmp)
            "\"base\":$(js(base)),\"K\":$(knobsjson(K)),\"rt\":$(knobsjson(K2) == knobsjson(K) && b2 == base),\"cl\":$(classicjson(GJ.read_garage_classic(fn))),\"p\":{$(variant(GP, nothing, K))},\"j\":{$(variant(GJ, nothing, K))}"
        catch e
            "\"err\":true"
        end
        println(io, "{\"path\":$(js(r)),$s}")
    end
    rng = MersenneTwister(20261201)
    u(a, b) = a + (b - a) * rand(rng)
    for i in 1:400
        wide = i > 200
        arms = ["soft", "firm", "1", "2", "3", "4", "5", "6", "7", " Soft ", "FIRM"]
        K = GJ.Knobs(; perch = ntuple(_ -> u(wide ? 20.0 : 90.0, wide ? 320.0 : 180.0), 4), spring = ntuple(_ -> u(wide ? 0.0 : 15.0, wide ? 80.0 : 55.0), 4),
            packer = ntuple(_ -> rand(rng) < 0.3 ? u(0.0, wide ? 40.0 : 8.0) : 0.0, 4), camber = ntuple(_ -> u(-4.0, 1.0), 4), pressure = ntuple(_ -> u(100.0, 200.0), 4),
            bump = ntuple(_ -> rand(rng, 0:8), 4), rebound = ntuple(_ -> rand(rng, 0:10), 4), toe_front = u(-8.0, 6.0), toe_rear = u(-4.0, 6.0),
            farb_dia = rand(rng) < 0.2 ? 0.0 : u(0.25, 1.0), farb_arm = rand(rng, arms), rarb_dia = rand(rng) < 0.2 ? 0.0 : u(0.25, 1.0), rarb_arm = rand(rng, arms),
            fuel = u(0.0, wide ? 220.0 : 100.0), brake_bias = u(45.0, 65.0), steering_ratio = u(8.0, 18.0), final_drive = u(3.0, 5.0),
            gears = [u(1.5, 3.0), u(1.2, 2.0), u(1.0, 1.6), u(0.8, 1.2), u(0.6, 1.0)][1:rand(rng, 4:5)], diff_plates = rand(rng, 1:6),
            diff_preload = u(0.0, 100.0), diff_drive = u(20.0, 80.0), diff_coast = u(20.0, 80.0))
        warp = i % 4 == 0 ? u(-20.0, 20.0) : 0.0
        println(io, "{\"k\":\"syn\",\"i\":$i,\"K\":$(knobsjson(K)),\"warp\":$(jb(warp)),\"p\":{$(variant(GP, nothing, K; warp))},\"j\":{$(variant(GJ, nothing, K; warp))},\"gs\":$(jf(GJ.gear_speeds_kmh(K)))}")
    end
    for dia in (0.0, -1.0, 0.25, 0.375, 0.5, 0.6875, 1.0), arm in ("soft", "firm", "1", "4", "7", " 3 ", "SOFT", "9", "x", "")
        r = try jb(GJ.arb_rate(GJ.PARAMS[], 1, dia, arm)) * "," * jb(GJ.arb_rate(GJ.PARAMS[], 2, dia, arm)) catch; "\"err\"" end
        println(io, "{\"k\":\"arb\",\"dia\":$(jb(dia)),\"arm\":$(js(arm)),\"v\":[$r]}")
    end
    for _ in 1:3000
        x = rand(rng) < 0.5 ? u(-5000.0, 5000.0) : round(u(-900.0, 900.0) * 20) / 20 + (rand(rng) < 0.5 ? 0.0 : 1e-12 * u(-1.0, 1.0))
        println(io, "{\"k\":\"round1\",\"x\":$(jb(x)),\"s\":$(js(string(round(x, digits = 1)))),\"i\":$(js(string(round(Int, x))))}")
    end
end
println("done")
