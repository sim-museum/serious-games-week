// SPDX-License-Identifier: MPL-2.0
#![cfg(feature = "match")]

use vu_gd::GdRng;
use vu_sim::match_::consts::DT;
use vu_sim::match_::pickup_mix::*;
use vu_sim::match_::{Match, Phase};
use vu_sim::var::PId;

fn people(n: usize, base: usize) -> Vec<(PId, String)> {
    (0..n).map(|i| (base + i, (if i % 2 == 0 { "f" } else { "m" }).to_string())).collect()
}

#[test]
fn random_pairs_cover_everyone_once_same_gender_and_repeat_by_seed() {
    let (ds, atts) = (people(5, 0), people(5, 7));
    let mut seen_first = std::collections::BTreeSet::new();
    for seed in 0..400u64 {
        let mut r1 = GdRng::with_seed(seed);
        let mut r2 = GdRng::with_seed(seed);
        let p = pk_pair_random(&mut r1, &ds, &atts);
        assert_eq!(p, pk_pair_random(&mut r2, &ds, &atts), "seed {seed}: the same seed, the same pairs (host, replay)");
        assert_eq!(p.len(), 5);
        let mut d: Vec<_> = p.iter().map(|x| x.0).collect();
        let mut a: Vec<_> = p.iter().map(|x| x.1).collect();
        d.sort();
        d.dedup();
        a.sort();
        a.dedup();
        assert_eq!((d.len(), a.len()), (5, 5), "seed {seed}: nobody twice: {p:?}");
        for (x, y) in &p {
            assert_eq!(ds[*x].1, atts[*y - 7].1, "seed {seed}: women with women, men with men");
        }
        seen_first.insert(p.iter().find(|x| x.0 == 0).unwrap().1);
    }
    assert_eq!(seen_first.len(), 3, "defender 0 (a woman) gets each of the three women: {seen_first:?}");
}

#[test]
fn uneven_genders_still_pair_everyone() {
    let ds = people(5, 0);
    let atts: Vec<(PId, String)> = (0..5).map(|i| (10 + i, "f".to_string())).collect();
    let mut r = GdRng::with_seed(3);
    let p = pk_pair_random(&mut r, &ds, &atts);
    assert_eq!(p.len(), 5, "{p:?}");
}

#[test]
fn nearest_pairs_take_the_closest_first() {
    let ds = vec![(0, "f".to_string()), (1, "f".to_string())];
    let atts = vec![(2, "f".to_string()), (3, "f".to_string())];
    let pos = [0.0f64, 10.0, 9.0, 1.0];
    let p = pk_pair_nearest(&ds, &atts, &|d, a| (pos[d] - pos[a]).abs());
    assert_eq!(p, vec![(0, 3), (1, 2)]);
}

#[test]
fn roles_two_handlers_two_cutters_and_a_deep_in_five() {
    let h = pk_handlers(5);
    let r: Vec<&str> = (0..5).map(|k| pk_role(k, 5, h)).collect();
    assert_eq!(r, ["handler", "handler", "cutter", "cutter", "deep"]);
    assert_eq!(pk_handlers(7), vu_sim::match_::consts::HANDLERS);
}

fn lines(seed: i64, n: usize) -> (Vec<PkPoint>, Vec<Vec<Option<PId>>>) {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    m.own_want = true;
    m.own_slot = 0;
    m.pk_mix = true;
    m.start_pickup(false);
    let mut marks = Vec::new();
    for k in 0..n {
        m.start_point((k % 2) as i64);
        marks.push(m.pl.iter().map(|p| p.mark).collect());
    }
    (m.pk_points.clone(), marks)
}

#[test]
fn your_role_and_your_matchup_are_spread_like_the_field() {
    let mut you = std::collections::BTreeMap::<String, usize>::new();
    let mut opp = std::collections::BTreeMap::<String, usize>::new();
    let mut n = 0;
    for seed in 1..=8 {
        let (pts, _) = lines(seed, 60);
        for p in pts {
            if p.you_role.is_empty() {
                continue;
            }
            n += 1;
            *you.entry(p.you_role).or_default() += 1;
            *opp.entry(p.you_mark_role).or_default() += 1;
        }
    }
    let share = |m: &std::collections::BTreeMap<String, usize>, k: &str| *m.get(k).unwrap_or(&0) as f64 / n as f64;
    eprintln!("[pickup] {n} lines: you {you:?} | your matchup {opp:?}");
    assert!(n >= 400, "{n} lines with you on the field");
    for (what, m) in [("your role", &you), ("your matchup's role", &opp)] {
        let h = share(m, "handler");
        assert!(h > 0.3 && h < 0.5, "{what}: a handler {:.0} % (two of five: 40 %)", h * 100.0);
        assert!(share(m, "cutter") > 0.3, "{what}: a cutter {:.0} %", share(m, "cutter") * 100.0);
        assert!(share(m, "deep") > 0.12, "{what}: the deep {:.0} %", share(m, "deep") * 100.0);
    }
}

#[test]
fn the_same_seed_draws_the_same_lines() {
    let a = lines(42, 20);
    let b = lines(42, 20);
    assert_eq!(a.0, b.0);
    assert_eq!(a.1, b.1, "every mark the same on both");
    let c = lines(43, 20);
    assert_ne!(a.1, c.1, "another seed, other matchups");
}

#[test]
fn a_line_marks_each_player_once_both_ways() {
    let mut m = Match::new(5, 0);
    m.async_ai = false;
    m.pk_mix = true;
    m.start_pickup(false);
    for k in 0..30 {
        m.start_point(k % 2);
        for t in 0..2usize {
            let on: Vec<PId> = m.teams[t].iter().copied().filter(|&q| !m.pl[q].benched).collect();
            let mut marked: Vec<PId> = on.iter().map(|&q| m.pl[q].mark.expect("a mark")).collect();
            for (&q, &a) in on.iter().zip(&marked) {
                assert_eq!(m.pl[a].team as usize, 1 - t);
                assert!(!m.pl[a].benched);
                assert_eq!(m.pl[a].mark, Some(q), "pickup's line: you mark her, she marks you");
                assert_eq!(m.pl[a].gender, m.pl[q].gender);
            }
            marked.sort();
            marked.dedup();
            assert_eq!(marked.len(), on.len(), "nobody marked twice");
        }
    }
}

#[test]
fn a_match_and_the_beginners_game_keep_slot_order() {
    let mut m = Match::new(5, 0);
    m.async_ai = false;
    m.pk_mix = true;
    for k in 0..5 {
        m.start_point(k % 2);
        for i in 0..7 {
            assert_eq!(m.pl[m.teams[0][i]].mark, Some(m.teams[1][i]), "a match: defender i on attacker i");
        }
    }
    assert!(m.pk_points.is_empty());
    assert!(!m.handler_slot_(m.teams[0][3]) && m.handler_slot_(m.teams[0][0]));
    let mut g = Match::new(5, 0);
    g.async_ai = false;
    g.pk_mix = true;
    g.start_pickup(true);
    assert!(!g.pk_mix_on(), "the beginners' four a side: a lesson, as before");
    for i in 0..g.pickup_on as usize {
        assert_eq!(g.pl[g.teams[0][i]].mark, Some(g.teams[1][i]));
    }
    let mut o = Match::new(5, 0);
    o.async_ai = false;
    o.start_pickup(false);
    assert!(!o.pk_mix_on(), "the flag off (the Godot port's corpus): pickup as before");
    for i in 0..o.pickup_on as usize {
        assert_eq!(o.pl[o.teams[0][i]].mark, Some(o.teams[1][i]));
    }
}

#[derive(Default)]
struct Tally {
    points: usize,
    swaps: [i64; 2],
    picked: [i64; 2],
    switches: Vec<i64>,
}

fn run(seed: i64, secs: f64) -> Tally {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.pk_mix = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.set_qualities(true);
    m.set_real_pace(true);
    m.start_pickup(false);
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        m.step(DT);
    }
    let mut t = Tally::default();
    let done = m.pk_points.len().saturating_sub(1);
    for p in &m.pk_points[..done] {
        t.points += 1;
        for k in 0..2 {
            t.swaps[k] += p.swaps[k];
            t.picked[k] += p.picked[k];
            if p.defended[k] {
                t.switches.push(p.switches(k));
            }
        }
    }
    t
}

#[test]
fn pickup_points_have_several_switches_per_team() {
    let mut all = Tally::default();
    let runs: Vec<Tally> = std::thread::scope(|sc| {
        let h: Vec<_> = [11, 12, 13, 14, 15, 16].into_iter().map(|seed| sc.spawn(move || run(seed, 480.0))).collect();
        h.into_iter().map(|x| x.join().unwrap()).collect()
    });
    for t in runs {
        all.points += t.points;
        for k in 0..2 {
            all.swaps[k] += t.swaps[k];
            all.picked[k] += t.picked[k];
        }
        all.switches.extend(t.switches);
    }
    let n = all.switches.len().max(1) as f64;
    let mean = all.switches.iter().sum::<i64>() as f64 / n;
    let mut s = all.switches.clone();
    s.sort();
    let med = s.get(s.len() / 2).copied().unwrap_or(0);
    let none = s.iter().filter(|&&x| x == 0).count() as f64 / n;
    eprintln!(
        "[pickup] {} points, {} team-points on defence: switch calls {:.2} / team / point defended, pick-up changes {:.2}; switch events {mean:.2} (median {med}, none in {:.0} %); spread {:?}",
        all.points,
        all.switches.len(),
        (all.swaps[0] + all.swaps[1]) as f64 / n,
        (all.picked[0] + all.picked[1]) as f64 / n,
        none * 100.0,
        {
            let mut h = std::collections::BTreeMap::<i64, usize>::new();
            for x in &s {
                *h.entry(*x).or_default() += 1;
            }
            h
        }
    );
    assert!(all.points >= 6, "{} points played", all.points);
    assert!((2.0..=6.0).contains(&mean), "switch events {mean:.2} per team per point defended (want 2..6)");
}
