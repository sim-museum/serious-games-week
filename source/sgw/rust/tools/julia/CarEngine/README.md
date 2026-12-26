# CarEngine: a generic car engine model (developer toolkit)

A small Julia package (standard library only) that models a racing car's engine as a few lumped elements: shaft power and
friction, fuel flow, the split of the fuel energy, and three thermal masses (metal, coolant, oil) with a thermostat,
a radiator and an oil cooler. Sim Racing uses it for the water and oil temperature gauges (ENGINETEMP-1219, PO 12-19).
The Rust racer carries the same model in `crates/games/racer_phys/src/enginetemp.rs`; this package is the reference.

The outputs are derived values. Nothing in the model feeds back into a car's motion, so lap times and recordings do not change.

## Inspiration and sources

* The structure follows the component approach of Michael Tiller's books *Introduction to Physical Modeling with
  Modelica* (Kluwer, 2001) and *Modelica by Example* (https://mbe.modelica.university). Their models are built from
  thermal capacitances (C dT/dt = sum of heat flows), conductances and convection elements joined at heat ports (temperature
  as the potential, heat flow as the flow), with the engine's power and its heat sources on the mechanical side.
  *Modelica by Example* has no engine chapter. Its thermal pages ("Cooling Revisited", the heat-transfer components and
  the thermal-control architecture) are the pattern used here.
* Licences, checked 2026-12-19:
  * *Modelica by Example* text: CC BY-NC-ND 3.0 Unported.
  * Its `ModelicaByExample` library: MIT, but "a license is NOT granted for redistribution of the source code or derived
    works" (the repository's LICENSE.md).
  * The 2001 book: commercial and copyrighted. Its examples are in github.com/mtiller/FirstBookExamples (MIT). Their
    README warns that they are old and unvalidated.
  * **No text, equations or code were copied from any of these.** Everything here is written from textbook physics:
    lumped capacitance, effectiveness-NTU heat exchange and a straight-line wax thermostat.
* The engine curves are the game's own measured reference engine: the full-throttle torque knots, the part-throttle
  maps and the closed-throttle drag law T0 + k·rpm, all from the Julia racer's `powertrain.jl`. Every car is that engine
  with its rpm axis stretched by kR and its torque scaled so that peak power is kP times the reference's (1967 set:
  `racer_build::carphys`; 1955 set: the rev limit / 9,400 and the fit of the car's BMEP curve, `racer_build::xply::car_kp55`).
* The fuel calibration is the game's own burn table (`racer_session::fuel`): 77.9 kg/h at full throttle and 8,000 rpm.
  An indicated efficiency of 0.31 meets it within 0.3 %.
* Energy split and period temperatures: the PO's brief (heat to coolant about 25-30 % of the fuel energy, to oil 5-8 %;
  water about 80-95 C and oil about 85-115 C at racing load) and textbook ranges for petrol engines at full load
  (brake 25-35 %, coolant 20-30 %, exhaust 30-45 %, oil and radiation the rest). The friction form T0 + k·rpm is the
  game's measured drag law. A Chen-Flynn FMEP (a + b·p_max + c·S + d·S², SAE 890836) would add a squared piston-speed term.
* Parameter values (masses, areas, conductances) are engineering estimates sized to those targets. They are not taken
  from period documents. No period source with measured Lotus 49 / DFV or 1955 GP water and oil temperatures was found.

## The model

Inputs per frame: crank speed rpm, throttle 0..1 (what the physics is given), road speed v [m/s], air temperature
Ta [C]. Car figures: kR, kP and the set (1955 or 1967).

Engine (r = rpm/kR on the reference axis, ω = rpm·π/30, k = kP/kR):

    T_fric = k (T0 + K r)                       friction and pumping [N m]
    T_ind  = k f(thr, r) (T_wot(r) + T0 + K r)  combustion (the measured torque is net of friction)
    P_f = T_fric ω,  P_i = max(T_ind ω, P_idle),  P_b = P_i − P_f
    Q_fuel = P_i / η_ind,  ṁ_fuel = Q_fuel / LHV  (LHV 43.5 MJ/kg)

P_idle is the friction power at idle speed: a running engine always burns at least its idle fuel. Below 300 rpm the
engine is stopped.

Heat sources: Q_wall = a_wall Q_fuel into the metal, Q_piston = a_piston Q_fuel into the oil, and the friction power
P_f split b_fric_oil to the oil and the rest to the metal. The exhaust carries what is left
(Q_fuel − P_i − Q_wall − Q_piston).

Thermal network:

    C_m dT_m/dt = Q_wall + (1−b) P_f − UA_mc (T_m − T_c) − UA_mo (T_m − T_o) − (UA_ma0 + UA_ma_v |v|)(T_m − Ta)
    C_c dT_c/dt = UA_mc (T_m − T_c) − x(T_c) G_rad(v) (T_c − Ta)
    C_o dT_o/dt = Q_piston + b P_f + UA_mo (T_m − T_o) − G_oc(v) (T_o − Ta)

Core conductance to air (radiator, oil cooler): the core air speed is v_a = hypot(k_ram v, v_nat). There is no fan, so
a standing car only gets a weak draught v_nat = 0.25 m/s. From that, C_air = ρ A v_a c_p and
UA = UA0 (v_a / 10 m/s)^0.6, giving G = C_air (1 − exp(−UA / C_air)).

Thermostat: the radiator's share of the coolant flow is x = x_min + (1 − x_min)·clamp((T_c − T_open)/(T_full − T_open), 0, 1).

Integration: explicit Euler. Each frame is cut into equal steps of at most 0.05 s, well inside the stability limit,
because the fastest mode's time constant is about 4 s.

## Parameters

| | 1967 (3.0 L, light alloy, mid-engined) | 1955 (2.5 L, front-engined) |
|---|---|---|
| indicated efficiency η_ind | 0.31 | 0.29 |
| a_wall / a_piston / b_fric_oil | 0.26 / 0.03 / 0.6 | 0.27 / 0.03 / 0.6 |
| C metal / coolant / oil [kJ/K] | 88 / 46 / 15.7 | 120 / 58.5 / 20.9 |
| UA metal-coolant / metal-oil [W/K] | 8000 / 1200 | 7000 / 1000 |
| radiator A [m²] / UA0 [W/K] / k_ram | 0.27 kP / 4000 kP / 0.30 | 0.22 kP/0.8 / 3200 kP/0.8 / 0.35 |
| oil cooler A / UA0 / k_ram | 0.06 kP / 830 kP / 0.30 | 0.06 kP/0.8 / 800 kP/0.8 / 0.30 |
| thermostat open / full [C] | 78 / 88 | 70 / 80 |
| race start (after a warm-up lap): water / oil / metal [C] | 75 / 70 / 78 | 72 / 65 / 75 |

A practice session starts cold, with everything at the air temperature (the game's 25.6 C).

Car figures (kR, kP):

* 1967: Lotus 1, 1; Eagle 1.056, 1; Ferrari 1.111, 0.975; Brabham 0.978, 0.825; Cooper 1, 0.8875; Honda 1.278, 1.035;
  BRM 1.167, 1.0125.
* 1955: 55s0 0.819, 0.688; 55s1 0.713, 0.568; 55s2 0.745, 0.652; 55s3 0.840, 0.681; 55s4 0.819, 0.723; 55s5 0.904, 0.694;
  55s6 and 55s7 0.989, 0.800; 55s8 0.819, 0.723.

## Validation (`test/runtests.jl`, 51 checks)

All figures are for 20 C air unless stated.

* Reference car, full throttle at 8,000 rpm: brake 253 kW, friction 38 kW, fuel 77.7 kg/h (the game's table: 77.9),
  BSFC 307 g/kWh. The fuel energy splits into brake 27 %, coolant 25 %, oil 5.4 %, and exhaust plus unburnt 40 %.
* Steady state, sustained full power at 60 m/s: 1967 water 91.5 C, oil 110 C (metal 121). 1955 (kP 0.8): water 88.5 C,
  oil 102.5 C.
* The energy balance at steady state closes to within 1e-4: fuel = shaft work + exhaust + radiator + oil cooler + skin.
* Warm-up from cold on the synthetic race (25.6 C air): the 1967 car reaches 70 C water after about 50 s. It settles
  near 86-88 C water and 97-101 C oil. The 1955 car settles near 78-80 C water and 88-92 C oil.
* Standing on the grid at idle, with no fan, the engine heats: the water goes from 75 C to 89 C in 10 minutes and the
  oil to 91 C. A stopped engine cools.
* The 1955 car (kR 0.99, kP 0.8) from cold reaches 70 C water after about 72 s.
* Faster air cools more. At a light load the thermostat holds the water in its band, where an open radiator would
  run 5 C or more cooler.
* The game's 1955 cars run with no thermostat (`EngineSpec::period55` in Rust: x_min = 1, SATFINAL-1220): the period teams
  ran without one and blanked the radiator for the weather. They reach 70 C water from cold after about 150 s and settle
  near 76.5 C water and 90 C oil on the synthetic race. This package's `spec55` keeps the thermostat (the cross-check).

The Rust model meets this package's reference run to the bit: `racer_phys/tests/enginetemp_julia.rs` reads
`racer_phys/tests/data/enginetemp_ref.csv` (three engines, 5 minutes at 60 Hz) and found a worst difference of 0 C.
The required limit is 0.5 C.

## Running

    julia --project=tools/julia/CarEngine -e 'push!(LOAD_PATH, "@stdlib"); include("tools/julia/CarEngine/test/runtests.jl")'
    julia --project=tools/julia/CarEngine tools/julia/CarEngine/scripts/reference_drive.jl   # rewrites the Rust test's CSV
