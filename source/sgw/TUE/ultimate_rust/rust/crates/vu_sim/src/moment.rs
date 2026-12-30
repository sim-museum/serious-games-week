// SPDX-License-Identifier: MPL-2.0

use crate::match_::Match;
use crate::var::{Arr, Dict, PId};
use crate::{arr, dict, field};
use vu_gd::*;

pub const OPEN_SEP: f64 = 2.5;
pub const TIGHT_SEP: f64 = 1.2;
pub const WINDUP: f64 = 0.3;

pub const TEAM_LINES: [(&str, &str); 31] = [
    ("p_defence_drill", "Defence 1: a thrower and a receiver"),
    ("p_mark_drill", "Mark: keep the thrower to the open side"),
    ("p_leg_cut", "Cuts: throw the leg that is open"),
    ("p_you_cut", "You cut: deep, under, across; get open"),
    ("p_deep_time", "You cut: time the deep cut to her catch"),
    ("p_walk_def", "Walking, defence: see the thrower and your receiver"),
    ("p_moving_recv", "You receive: walk to where the mark is not"),
    ("p_breakaway", "Breakaway: three on three, throw on the catch"),
    ("p_swings", "Swings: forehands out, backhands back"),
    ("p_cup_pop", "Against the cup: get it to the popper"),
    ("p_cup_def", "In the cup: keep it from the popper"),
    ("p_wall", "The wall: how far apart, and still stop it"),
    ("p_wall_throw", "Through the wall: find the gap"),
    ("p_deep_def", "Deep defence: play off her, still make the play"),
    ("p_deep_cut", "Deep cut: beat the defender playing off you"),
    ("p_trap", "Sideline trap: hold it on the line"),
    ("p_trap_o", "Out of the trap: off the line and across"),
    ("p_lanes", "In the lanes: keep the disc behind you"),
    ("p_lanes_o", "Up the line: gain ground past the lanes"),
    ("p_pepper", "Peppermill: back under, or away"),
    ("p_triangle", "Triangle cuts: three cutters, hit the open one"),
    ("p_gates", "Gates: two against three, hold till the third"),
    ("p_gates_o", "Through the gates: beat the two before the third"),
    ("p_box3", "Three boxes: held to your box, slow them as one"),
    ("p_box3_o", "Past the boxes: a defender in each box"),
    ("p_game4", "Beginners' game: four a side, a small pitch"),
    ("p_cupmove", "Cup movement: across with it, trap it again"),
    ("p_cupmove_o", "Out of the trap: off the line, keep it moving"),
    ("p_wzone", "Whole zone game: seven a side, wait for the zone"),
    ("p_defence", "Defence 2: two whole teams"),
    ("p_offence", "Offence: two whole teams"),
];

fn int_f(x: f64) -> i64 {
    int(x)
}

pub fn read(sim: &mut Match, t: i64) -> Dict {
    let o = sim.offence;
    let d = 1 - o;
    let dirx = sim.dir[t as usize] as f64;
    let info = dict! {
        "team" => t, "on_offence" => o == t,
        "score" => arr![sim.score[t as usize], sim.score[(1 - t) as usize]],
        "names" => arr![sim.names[t as usize].as_str(), sim.names[(1 - t) as usize].as_str()],
        "stall" => sim.stall_called, "phase" => sim.phase,
        "defence" => sim.defence[d as usize].as_str(), "force" => sim.force[d as usize].as_str(),
        "play" => sim.play[o as usize].as_str(), "pickup" => sim.pickup,
        "dir" => dirx, "players" => arr![], "options" => arr![], "holder" => -1i64, "wind" => "", "zone" => "",
    };
    let players = info.at("players").arr();
    for tt in 0..2usize {
        for q in sim.teams[tt].clone() {
            let p = &sim.pl[q];
            if p.benched {
                continue;
            }
            players.push(arr![
                tt as i64, p.number, p.pos.x as f64, p.pos.z as f64, sim.holder == Some(q), p.role.as_str(), p.gaze.x as f64,
                p.gaze.z as f64, p.mark.is_none() || p.mark_unseen <= 0.0
            ]);
        }
    }
    info.set("blind", arr![]);
    let blind = info.at("blind").arr();
    for q in sim.teams[d as usize].clone() {
        {
            let p = &sim.pl[q];
            if p.benched || p.mark.is_none() || p.role == "mark" || sim.defence[d as usize] == "zone" {
                continue;
            }
        }
        let back_to_disc = match sim.holder {
            Some(h) => {
                let at = sim.pl[h].pos;
                !sim.in_view(Some(q), at)
            }
            None => false,
        };
        if sim.pl[q].mark_unseen > 0.0 || back_to_disc {
            let m = sim.pl[q].mark.unwrap();
            blind.push(arr![sim.pl[m].number, back_to_disc]);
        }
    }
    if let Some(h) = sim.holder {
        let hp = &sim.pl[h];
        info.set("holder", hp.number);
        info.set("holder_team", hp.team);
        info.set("holder_at", Vec2::new(hp.pos.x as f64, hp.pos.z as f64));
        info.set("to_goal", field::GOAL_LINE - hp.pos.x as f64 * sim.dir[hp.team as usize] as f64);
        info.set("sideline", field::HALF_W - absf(hp.pos.z as f64));
        let opts = options(sim, h);
        info.set("options", opts);
    }
    info.set("wind", wind_word(sim.wind, sim.dir[o as usize] as f64));
    let opts = info.at("options").arr();
    info.set("moves", moves(sim, t, &opts));
    info.set("ideas", ideas(&info));
    info.set("drills", drills(&info));
    info
}

pub fn moves(sim: &mut Match, t: i64, opts: &Arr) -> Arr {
    let out = Arr::new();
    let dirx = sim.dir[sim.offence as usize] as f64;
    let h = sim.holder;
    let by_num = Dict::new();
    for op in opts.items() {
        let op = op.dict();
        by_num.set(op.at("number").i(), op.clone());
    }
    if sim.offence == t {
        for q in sim.teams[t as usize].clone() {
            if sim.pl[q].benched {
                continue;
            }
            let (qnum, qidx) = (sim.pl[q].number, sim.pl[q].idx);
            if Some(q) == h {
                if opts.is_empty() {
                    out.push(dict! {"number" => qnum, "idx" => qidx, "text" => "Hold on: pivot and look again", "value" => 1.0});
                } else {
                    let b = opts.at(0).dict();
                    out.push(dict! {
                        "number" => qnum, "idx" => qidx, "value" => maxf(b.at("value").f(), 1.0),
                        "text" => format!(
                            "Throw to #{}: {}, {:+} m, {:.0} m clear{}", b.at("number").i(), b.at("kind").s(),
                            int_f(b.at("gain").f()), b.at("sep").f(), if b.at("brk").b() { ", a break" } else { "" }
                        )
                    });
                }
                continue;
            }
            let h = match h {
                Some(h) => h,
                None => continue,
            };
            let hpos = sim.pl[h].pos;
            let qpos = sim.pl[q].pos;
            let mut mine = 99.0;
            for r in sim.teams[(1 - t) as usize].clone() {
                if !sim.pl[r].benched && sim.pl[r].pos.distance_to(qpos) < mine {
                    mine = sim.pl[r].pos.distance_to(qpos);
                }
            }
            let open_z = if absf(sim.mark_side().z as f64) > 0.1 {
                -signf(sim.mark_side().z as f64)
            } else {
                signf(-(qpos.z as f64))
            };
            let cuts: [(&str, Vec3); 3] = [
                ("deep", Vec3::new(dirx * 14.0, 0.0, 0.0)),
                ("under", Vec3::new(-dirx * 8.0, 0.0, open_z * 2.0)),
                ("across", Vec3::new(dirx * 3.0, 0.0, open_z * 9.0)),
            ];
            let mut best_c = "";
            let mut best_v = -1e9;
            let mut best_room = 0.0;
            for (c, cv) in cuts {
                let at = qpos + cv;
                if absf(at.z as f64) > field::pitch_w() - 1.5 || absf(at.x as f64) > field::pitch_l() - 1.0 {
                    continue;
                }
                let mut room = 99.0;
                for r in sim.teams[(1 - t) as usize].clone() {
                    if !sim.pl[r].benched {
                        room = minf(room, sim.pl[r].pos.distance_to(at));
                    }
                }
                let gain = (at.x as f64 - hpos.x as f64) * dirx;
                let v = minf(room, 10.0) * 1.5 + clampf(gain, -10.0, 30.0) * 0.3;
                if v > best_v {
                    best_v = v;
                    best_c = c;
                    best_room = room;
                }
            }
            let op = by_num.get(qnum, Dict::new()).dict();
            if !op.is_empty() && &*op.at("kind").s() == "open" {
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => op.at("value").f() * 0.9,
                    "text" => format!("She is open now ({:+} m): be ready for it, then go on", int_f(op.at("gain").f()))
                });
            } else if best_c != "" {
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => best_v,
                    "text" => format!("Cut {}: {:.0} m of room there, her defender {:.0} m off now", best_c, best_room, mine)
                });
            }
        }
    } else {
        for q in sim.teams[t as usize].clone() {
            if sim.pl[q].benched {
                continue;
            }
            let (qnum, qidx) = (sim.pl[q].number, sim.pl[q].idx);
            if sim.pl[q].role == "mark" && h.is_some() {
                let hn = sim.pl[h.unwrap()].number;
                let bonus = if !opts.is_empty() && &*opts.at(0).dict().at("kind").s() == "open" { 2.0 } else { 0.0 };
                let fnow = sim.force_now(t);
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => 4.0 + bonus,
                    "text" => format!("Mark the thrower #{}: force {}, a hand on the break", hn, fnow)
                });
                continue;
            }
            let a: Option<PId> = sim.pl[q].mark;
            if sim.defence[t as usize] == "zone" || a.is_none() {
                let zr = if sim.pl[q].zone_role != "" { sim.pl[q].zone_role.clone() } else { "zone".to_string() };
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => 2.0,
                    "text" => format!("Hold your zone spot ({}): close on whoever comes into it", zr)
                });
                continue;
            }
            let a = a.unwrap();
            let anum = sim.pl[a].number;
            let op = by_num.get(anum, Dict::new()).dict();
            let off_d = sim.pl[q].pos.distance_to(sim.pl[a].pos);
            if !op.is_empty() && &*op.at("kind").s() != "covered" {
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => op.at("value").f() + off_d,
                    "text" => format!(
                        "Close down #{}: {} for the thrower ({:+} m), you {:.0} m off", anum, op.at("kind").s(),
                        int_f(op.at("gain").f()), off_d
                    )
                });
            } else {
                out.push(dict! {
                    "number" => qnum, "idx" => qidx, "value" => off_d * 0.5,
                    "text" => format!("Stay goal side of #{} ({:.0} m off)", anum, off_d)
                });
            }
        }
    }
    out.sort_custom(|x, y| x.dict().at("value").f() > y.dict().at("value").f());
    out
}

pub fn options(sim: &mut Match, h: PId) -> Arr {
    let out = Arr::new();
    let hteam = sim.pl[h].team;
    let dirx = sim.dir[hteam as usize] as f64;
    for q in sim.teams[hteam as usize].clone() {
        if q == h || sim.pl[q].benched {
            continue;
        }
        let (hpos, qpos) = (sim.pl[h].pos, sim.pl[q].pos);
        let mut sep = 99.0;
        for r in sim.teams[(1 - hteam) as usize].clone() {
            if !sim.pl[r].benched {
                sep = minf(sep, sim.pl[r].pos.distance_to(qpos));
            }
        }
        let gain = (qpos.x as f64 - hpos.x as f64) * dirx;
        let dist = Vec2::new(qpos.x as f64 - hpos.x as f64, qpos.z as f64 - hpos.z as f64).length();
        let lane = sim.lane_open(hpos, qpos, WINDUP, false);
        let brk = sim.is_break(hpos, qpos);
        let mut kind = "covered";
        if lane && sep >= OPEN_SEP {
            kind = "open";
        } else if lane || sep >= TIGHT_SEP * 2.0 {
            kind = "tight";
        }
        let value = clampf(gain, -12.0, 40.0) * 0.6 + minf(sep, 6.0) * 2.0 + (if lane { 6.0 } else { -6.0 })
            - maxf(dist - 30.0, 0.0) * 0.4
            - (if brk { 3.0 } else { 0.0 });
        out.push(dict! {
            "number" => sim.pl[q].number, "x" => qpos.x as f64, "z" => qpos.z as f64, "gain" => gain, "dist" => dist,
            "sep" => sep, "lane" => lane, "brk" => brk, "kind" => kind, "value" => value
        });
    }
    out.sort_custom(|a, b| a.dict().at("value").f() > b.dict().at("value").f());
    out
}

pub fn wind_word(w: Vec3, dirx: f64) -> String {
    let s = Vec2::new(w.x as f64, w.z as f64).length();
    if s < 1.5 {
        return String::new();
    }
    let along = w.x as f64 * dirx;
    let how = if s >= 6.0 { "strong " } else if s < 3.0 { "light " } else { "" };
    if absf(along) >= absf(w.z as f64) {
        return format!("{how}{}", if along > 0.0 { "downwind" } else { "upwind" });
    }
    format!("{how}crosswind")
}

pub fn ideas(info: &Dict) -> Arr {
    let out = Arr::new();
    let off = info.at("on_offence").b();
    let defence = info.at("defence").s();
    let zone = &*defence == "zone";
    let blind = info.get("blind", Arr::new()).arr();
    if off && !zone {
        let nums: Vec<String> = blind.items().iter().map(|b| format!("#{}", b.arr().at(0).i())).collect();
        out.push(arr![
            if nums.is_empty() { "Watch the defenders' heads".to_string() } else { format!("Lost: {}", nums.join(", ")) },
            if nums.is_empty() {
                "A defender sees in front of her, not behind. When she looks at the disc, her cutter behind her is out of sight: cut then, into the side her back is to. When she looks round for her cutter, the thrower is out of sight: throw into the space."
            } else {
                "These cutters' defenders cannot see them (lines on the field show where each defender looks): cut now, into the side her back is to; the thrower leads them into the space."
            }
        ]);
    } else if !off && !zone {
        out.push(arr!["See both: the disc and your attacker", "Stand off the line between them, side on, so your eyes take in the thrower and your attacker together. Turn your back on either and she walks behind you, or the throw goes into the space."]);
    }
    let sideline_near = info.has("sideline") && info.at("sideline").f() < 5.0;
    if off {
        let stall = info.at("stall").i();
        if stall >= 6 {
            out.push(arr![format!("Stall {}: reset", stall), "Late in the count, take the safe throw: the dump steps behind or across the mark, the thrower pivots to her. Do not force the long one."]);
        }
        if zone {
            out.push(arr!["Against the zone: move it side to side", "Each swing makes the cup run. Swing early and often; the popper in the gap behind the cup opens as the cup shifts, and a hammer over it is the last resort."]);
            out.push(arr!["Hit the popper", "Look through the cup first: a quick inside throw to the popper gains more than any swing, before the cup can close."]);
        } else {
            let play = info.at("play").s();
            if &*play == "vertical" {
                out.push(arr!["Cut from the stack, one at a time", "The front of the stack cuts into the open lane, then clears out of the way so the next cutter has room. Fake one way, cut the other."]);
            } else if &*play == "horizontal" {
                out.push(arr!["Ho stack: attack the space in front", "Cutters go under and away from the handlers; the handlers swing to change the angle and keep the cutters' lanes open."]);
            }
            out.push(arr![
                "Throw to the open side",
                format!(
                    "The mark forces {}: the open side is the easy one. A break throw (around the mark) is for when the open side is shut.",
                    info.at("force").s()
                )
            ]);
        }
        if sideline_near {
            out.push(arr!["On the sideline", "Trapped against the line, swing back to the middle at once, or go up the line before the trap closes."]);
        }
        if info.has("to_goal") && info.at("to_goal").f() < 15.0 && info.at("to_goal").f() > 0.0 {
            out.push(arr!["Near the end zone", "Short and patient: an isolation or a side stack, one cutter at a time into a cleared space; no hucks."]);
        }
    } else {
        if zone {
            out.push(arr!["In the cup: keep it from the popper", "Close the gap the popper wants as the disc swings; the wings shut the sideline throw, the deep takes anything long."]);
        } else {
            out.push(arr!["Mark: hold the force", "Stay on the force side, a step off, arms wide and low to stop the break; count steadily. Let the open-side throw go, not the break."]);
            out.push(arr!["Deep defence: stay between her and the goal", "Play a step off your cutter on the goal side; give the short cut, take the deep one away, and still make the play on the disc."]);
        }
        if sideline_near {
            out.push(arr!["Trap them on the line", "The disc is near the sideline: force it there and the field is half as wide; the cutters can only come back toward the middle."]);
        }
    }
    let wind = info.at("wind").s();
    if &*wind != "" {
        if wind.ends_with("upwind") {
            out.push(arr!["Upwind", "Low, flat, short throws; fewer hucks. The disc rises into the wind: aim lower."]);
        } else if wind.ends_with("downwind") {
            out.push(arr!["Downwind", "The disc floats and carries: a huck goes far, so lead the receiver less and do not over-throw."]);
        } else {
            out.push(arr!["Crosswind", "Throw so the wind carries the disc back to the receiver, not away from her."]);
        }
    }
    out
}

pub fn drills(info: &Dict) -> Arr {
    let mut ids: Vec<&str> = Vec::new();
    let off = info.at("on_offence").b();
    let stall = info.at("stall").i();
    let play = info.at("play").s();
    if &*info.at("defence").s() == "zone" {
        if off {
            ids.extend(["p_cup_pop", "p_swings", "p_wall_throw", "p_cupmove_o"]);
        } else {
            ids.extend(["p_cup_def", "p_wall", "p_cupmove"]);
        }
    } else if off {
        if &*play != "horizontal" {
            ids.extend(["p_leg_cut", "p_you_cut", "p_triangle"]);
        } else {
            ids.extend(["p_triangle", "p_moving_recv"]);
        }
        if stall >= 6 {
            ids.insert(0, "p_moving_recv");
        }
    } else {
        ids.extend(["p_walk_def", "p_mark_drill", "p_deep_def", "p_defence_drill"]);
    }
    if info.has("sideline") && info.at("sideline").f() < 5.0 {
        ids.insert(0, if off { "p_trap_o" } else { "p_trap" });
    }
    if info.has("to_goal") && info.at("to_goal").f() > 40.0 && off {
        ids.push("p_deep_cut");
    }
    let out = Arr::new();
    for id in ids {
        if out.len() >= 3 {
            break;
        }
        let mut name = "";
        for row in TEAM_LINES.iter() {
            if row.0 == id {
                name = row.1;
            }
        }
        if name != "" && !out.items().iter().any(|r| &*r.arr().at(0).s() == id) {
            out.push(arr![id, name]);
        }
    }
    out
}
