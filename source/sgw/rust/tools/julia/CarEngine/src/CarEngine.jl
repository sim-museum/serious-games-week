# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
"""
    CarEngine

A generic lumped-parameter car engine: shaft power and friction from the game's measured engine curves, fuel flow
from an indicated efficiency, the fuel energy split into shaft work, exhaust, the engine's metal and its oil, and
three thermal masses (metal, coolant, oil) cooled by a thermostat-controlled radiator and an oil cooler whose air
flow follows the car's speed. Its outputs (water and oil temperature, fuel flow) are derived values: nothing here
feeds back into a car's motion.

The Rust racer carries the same model, equation for equation (`racer_phys::enginetemp`); `scripts/reference_drive.jl`
writes the reference run the Rust test compares with. See README.md for the physics, the parameters and their sources.
"""
module CarEngine

export EngineSpec, ThermalState, Flows, spec67, spec55, engine_power, flows, step!, cold_state, warm_state,
       thermostat_open, air_conductance, air_speed, steady_state, drive_input, run_drive, wot_torque, throttle_map

"Lower heating value of petrol [J/kg]."
const LHV = 43.5e6
"Petrol density [kg/L]."
const FUEL_KG_PER_L = 0.75
"Air: density [kg/m^3] and specific heat [J/(kg K)]."
const RHO_AIR = 1.15
const CP_AIR = 1005.0
"Below this crank speed [rpm] the engine is not running: no combustion, no friction heat."
const RPM_RUNNING = 300.0
"The largest integration step [s]; a longer frame is cut into equal steps no longer than this."
const H_MAX = 0.05
"The air speed [m/s] the core conductances are quoted at, and the exponent of their speed law (UA ~ v^n)."
const V_REF = 10.0
const UA_EXP = 0.6

const WOT_KNOTS = ((1875.0, 219.0), (2125.0, 231.0), (2375.0, 235.5), (3500.0, 235.5), (4400.0, 236.5), (4900.0, 255.0),
    (5400.0, 273.5), (5900.0, 288.5), (6400.0, 302.5), (6850.0, 311.0), (7150.0, 312.0), (7650.0, 307.5), (8100.0, 300.5),
    (8650.0, 284.5), (8900.0, 278.5))
const THR_LOW = ((0.0, 0.0), (0.1, 0.02), (0.2, 0.13), (0.3, 0.235), (0.4, 0.363), (0.5, 0.514), (0.6, 0.63), (0.7, 0.76), (0.8, 0.88), (0.9, 0.965), (1.0, 1.0))
const THR_LO = ((0.0, 0.0), (0.1, 0.01), (0.2, 0.11), (0.3, 0.212), (0.4, 0.294), (0.5, 0.449), (0.6, 0.570), (0.7, 0.706), (0.8, 0.850), (0.9, 0.96), (1.0, 1.0))
const THR_HI = ((0.0, 0.0), (0.1, 0.005), (0.2, 0.055), (0.3, 0.110), (0.4, 0.235), (0.5, 0.361), (0.6, 0.530), (0.7, 0.690), (0.8, 0.840), (0.9, 0.95), (1.0, 1.0))
const EF_T0 = 14.24
const EF_K = 0.00389
const REDLINE = 9500.0

"Knots joined by straight lines as a sum of ramps (flat before the first knot, the last slope carried on)."
function ramps(x, k)
    t = k[1][2]; s0 = 0.0
    for i in 1:length(k)-1
        s = (k[i+1][2] - k[i][2]) / (k[i+1][1] - k[i][1])
        t += (s - s0) * max(0.0, x - k[i][1]); s0 = s
    end
    t
end
"Full-throttle crank torque [N m] at Lotus-axis rpm `r`."
wot_torque(r) = ramps(r, WOT_KNOTS)
"The part-throttle torque fraction at pedal `thr` (0..1) and Lotus-axis rpm `r`."
function throttle_map(thr, r)
    wr = clamp((r - 4750.0) / 2750.0, 0.0, 1.4); wl = clamp((4750.0 - r) / 1250.0, 0.0, 1.8)
    lo = ramps(thr, THR_LO)
    lo + wr * (ramps(thr, THR_HI) - lo) + wl * (ramps(thr, THR_LOW) - lo)
end

"""
One car's engine and cooling system. Heat capacities in J/K, conductances in W/K, areas in m^2, temperatures in C.
"""
Base.@kwdef struct EngineSpec
    kr::Float64 = 1.0
    kp::Float64 = 1.0
    eta_ind::Float64 = 0.31
    idle_r::Float64 = 2000.0
    a_wall::Float64 = 0.26
    a_piston::Float64 = 0.03
    b_fric_oil::Float64 = 0.6
    Cm::Float64 = 88e3
    Cc::Float64 = 46e3
    Co::Float64 = 15.7e3
    UA_mc::Float64 = 8000.0
    UA_mo::Float64 = 1200.0
    UAma0::Float64 = 15.0
    UAma_v::Float64 = 1.5
    rad_A::Float64 = 0.27
    rad_UA0::Float64 = 4000.0
    rad_kram::Float64 = 0.30
    oc_A::Float64 = 0.06
    oc_UA0::Float64 = 830.0
    oc_kram::Float64 = 0.30
    v_nat::Float64 = 0.25
    th_open::Float64 = 78.0
    th_full::Float64 = 88.0
    th_min::Float64 = 0.03
    warm_c::Float64 = 75.0
    warm_o::Float64 = 70.0
    warm_m::Float64 = 78.0
end

"""
    spec67(; kr = 1.0, kp = 1.0)

A 1967 3-litre racing engine (light-alloy V8/V12 class, mid-engined, radiator in the nose, dry sump with an oil
cooler), for the car with rev band `kr` and power `kp` against the reference engine (kp = 1: about 260 kW at the
crank). The cooling is sized with the engine: radiator and oil cooler areas and conductances scale with kp.
"""
spec67(; kr = 1.0, kp = 1.0) = EngineSpec(; kr, kp, rad_A = 0.27kp, rad_UA0 = 4000.0kp, oc_A = 0.06kp, oc_UA0 = 830.0kp)

"""
    spec55(; kr, kp)

A 1955 2.5-litre front-engined racing engine (iron or light-alloy straight-4/6/8 or V8, radiator in the nose directly
behind the grille, large dry-sump oil tank): heavier metal, more coolant and oil, a lower indicated efficiency, an
earlier wax thermostat.
"""
spec55(; kr = 0.8, kp = 0.8) = EngineSpec(; kr, kp, eta_ind = 0.29, a_wall = 0.27, Cm = 120e3, Cc = 58.5e3, Co = 20.9e3,
    UA_mc = 7000.0, UA_mo = 1000.0, rad_A = 0.22kp / 0.8, rad_UA0 = 3200.0kp / 0.8, rad_kram = 0.35,
    oc_A = 0.06kp / 0.8, oc_UA0 = 800.0kp / 0.8, oc_kram = 0.30, th_open = 70.0, th_full = 80.0, warm_c = 72.0, warm_o = 65.0, warm_m = 75.0)

"The three temperatures [C] and the fuel burnt [kg]."
mutable struct ThermalState
    Tm::Float64
    Tc::Float64
    To::Float64
    fuel::Float64
end
"Everything at the air temperature `Ta` (a cold engine)."
cold_state(Ta = 20.0) = ThermalState(Ta, Ta, Ta, 0.0)
"After a warm-up lap (the race start)."
warm_state(s::EngineSpec) = ThermalState(s.warm_m, s.warm_c, s.warm_o, 0.0)

"""
    engine_power(s, rpm, thr) -> (Pi, Pf, Pb, Qf)

Indicated power, friction power, brake (shaft) power and fuel energy rate [W] at crank speed `rpm` and pedal `thr`.
The combustion torque is the throttle fraction of the full-throttle torque plus the friction (the measured torque is
net); the friction is the closed-throttle drag law; a running engine burns at least what holds its idle.
"""
function engine_power(s::EngineSpec, rpm, thr)
    rpm > RPM_RUNNING || return (0.0, 0.0, 0.0, 0.0)
    r = rpm / s.kr; w = rpm * pi / 30.0; k = s.kp / s.kr
    tf = EF_T0 + EF_K * r
    f = clamp(throttle_map(clamp(thr, 0.0, 1.0), r), 0.0, 1.0)
    cut = 0.5 * (1.0 - tanh((r - REDLINE) / 200.0))
    pf = k * tf * w
    pidle = k * (EF_T0 + EF_K * s.idle_r) * (s.idle_r * s.kr * pi / 30.0)
    pi_ = max(k * f * (max(wot_torque(r), 0.0) + tf) * cut * w, pidle)
    (pi_, pf, pi_ - pf, pi_ / s.eta_ind)
end

"The air speed through a core [m/s]: the ram share of the road speed with the still-air draught under it."
air_speed(v, kram, vnat) = hypot(kram * abs(v), vnat)

"""
    air_conductance(A, UA0, va) -> W/K

A core of face area `A` with air at `va` through it: the air's capacity rate C = rho A va cp, the core's conductance
UA = UA0 (va / V_REF)^0.6, and the effectiveness 1 - exp(-UA/C) of a core whose liquid side holds its temperature.
"""
function air_conductance(A, UA0, va)
    c = RHO_AIR * A * va * CP_AIR
    ua = UA0 * (va / V_REF)^UA_EXP
    c * (1.0 - exp(-ua / c))
end

"The share of the coolant flow through the radiator: the bleed when shut, a straight ramp from open to full."
thermostat_open(s::EngineSpec, Tc) = s.th_min + (1.0 - s.th_min) * clamp((Tc - s.th_open) / (s.th_full - s.th_open), 0.0, 1.0)

"Every heat flow [W] of one instant, and the temperature rates [K/s]."
struct Flows
    Pi::Float64; Pf::Float64; Pb::Float64; Qf::Float64
    Qwall::Float64; Qpist::Float64; Qexh::Float64
    Qmc::Float64; Qmo::Float64; Qma::Float64; Qrad::Float64; Qoc::Float64
    dTm::Float64; dTc::Float64; dTo::Float64
end

function flows(s::EngineSpec, st::ThermalState, rpm, thr, v, Ta)
    Pi, Pf, Pb, Qf = engine_power(s, rpm, thr)
    Qwall = s.a_wall * Qf; Qpist = s.a_piston * Qf
    Qexh = Qf - Pi - Qwall - Qpist
    Qmc = s.UA_mc * (st.Tm - st.Tc)
    Qmo = s.UA_mo * (st.Tm - st.To)
    Qma = (s.UAma0 + s.UAma_v * abs(v)) * (st.Tm - Ta)
    Qrad = thermostat_open(s, st.Tc) * air_conductance(s.rad_A, s.rad_UA0, air_speed(v, s.rad_kram, s.v_nat)) * (st.Tc - Ta)
    Qoc = air_conductance(s.oc_A, s.oc_UA0, air_speed(v, s.oc_kram, s.v_nat)) * (st.To - Ta)
    dTm = (Qwall + (1.0 - s.b_fric_oil) * Pf - Qmc - Qmo - Qma) / s.Cm
    dTc = (Qmc - Qrad) / s.Cc
    dTo = (Qpist + s.b_fric_oil * Pf + Qmo - Qoc) / s.Co
    Flows(Pi, Pf, Pb, Qf, Qwall, Qpist, Qexh, Qmc, Qmo, Qma, Qrad, Qoc, dTm, dTc, dTo)
end

"""
    step!(st, s, rpm, thr, v, Ta, dt)

Advance `dt` seconds with the inputs held: explicit Euler in equal steps of at most H_MAX.
"""
function step!(st::ThermalState, s::EngineSpec, rpm, thr, v, Ta, dt)
    dt > 0.0 || return st
    n = max(1, ceil(Int, dt / H_MAX)); h = dt / n
    for _ in 1:n
        f = flows(s, st, rpm, thr, v, Ta)
        st.Tm += h * f.dTm; st.Tc += h * f.dTc; st.To += h * f.dTo
        st.fuel += h * f.Qf / LHV
    end
    st
end

"""
    steady_state(s, rpm, thr, v; Ta = 20.0) -> ThermalState

Hold the inputs until nothing changes: Euler steps of 0.5 s (well inside its stability limit, the fastest mode's
time constant being about 4 s) from the warm state, ten hours at most (a standing car's slowest mode is hours long).
"""
function steady_state(s::EngineSpec, rpm, thr, v; Ta = 20.0)
    st = warm_state(s)
    for _ in 1:72000
        f = flows(s, st, rpm, thr, v, Ta)
        max(abs(f.dTm), abs(f.dTc), abs(f.dTo)) < 1e-9 && break
        st.Tm += 0.5 * f.dTm; st.Tc += 0.5 * f.dTc; st.To += 0.5 * f.dTo
    end
    st
end

"""
    drive_input(t, kr) -> (rpm, thr, v)

The cross-check's synthetic race: 10 s idling on the grid, then 20 s blocks of a full-throttle run through the gears
(25 to 70 m/s, a shift every 3 s), a 3 s stop from 70 to 25 m/s and a 5 s corner at part throttle. Closed form, so
the Rust test computes the same inputs.
"""
function drive_input(t, kr)
    t < 10.0 && return (2000.0kr, 0.0, 0.0)
    tau = mod(t - 10.0, 20.0)
    if tau < 12.0
        (kr * (6000.0 + 2800.0 * mod(tau / 3.0, 1.0)), 1.0, 25.0 + 45.0 * tau / 12.0)
    elseif tau < 15.0
        (kr * (8500.0 - 3000.0 * (tau - 12.0) / 3.0), 0.0, 70.0 - 45.0 * (tau - 12.0) / 3.0)
    else
        (kr * 6000.0, 0.4, 25.0)
    end
end

"""
    run_drive(s, st; T = 300.0, dt = 1/60, Ta = 20.0, every = 1.0) -> Vector of (t, Tc, To, Tm, fuel)

Drive `drive_input` for `T` seconds in frames of `dt`, sampling every `every` seconds (the inputs at the frame's start).
"""
function run_drive(s::EngineSpec, st::ThermalState; T = 300.0, dt = 1 / 60, Ta = 20.0, every = 1.0)
    out = Tuple{Float64,Float64,Float64,Float64,Float64}[]
    n = round(Int, T / dt); k = round(Int, every / dt)
    push!(out, (0.0, st.Tc, st.To, st.Tm, st.fuel))
    for i in 0:n-1
        rpm, thr, v = drive_input(i * dt, s.kr)
        step!(st, s, rpm, thr, v, Ta, dt)
        (i + 1) % k == 0 && push!(out, ((i + 1) * dt, st.Tc, st.To, st.Tm, st.fuel))
    end
    out
end

end
