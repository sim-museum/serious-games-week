// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cars::{self, CarSpec};
use crate::view::Loaded;

pub fn set_specs(l: &Loaded) -> Result<Vec<(CarSpec, String)>, String> {
    if !cars::is_key55(&l.cfg.car) {
        return Ok(cars::ALL.iter().map(|(c, d)| (*c, d.to_string())).collect());
    }
    let ms = racer_data::carset::modset_specs(&l.cfg.data_root, "55", "classic55", &cars::cache_dir(), true)?;
    let leak = |s: &str| -> &'static str { Box::leak(s.to_string().into_boxed_str()) };
    let mut out = Vec::new();
    for v in 0..9 {
        let key = format!("55s{v}");
        let Some(r) = ms.rows.iter().find(|r| r.key == key) else { return Err(format!("the 1955 set has no car {key}")) };
        let name = ms.display.get(&r.key).map(|s| s.as_str()).unwrap_or(&r.key);
        out.push((CarSpec { name: leak(name), folder: leak(r.body.rsplit_once('.').map_or(&r.body, |x| x.0)), wrapper: leak(&r.wrap), lotus: false, view: Some(leak(&r.view)) }, r.driver.clone()));
    }
    Ok(out)
}

pub fn set_index(car: &str, set55: bool) -> Option<usize> {
    let l = car.trim().to_ascii_lowercase();
    if set55 { l.strip_prefix("55s").and_then(|d| d.parse::<usize>().ok()).filter(|v| *v < 9) } else { cars::ALL.iter().position(|(c, _)| c.name.to_ascii_lowercase() == l) }
}

pub fn field_of(set: &[(CarSpec, String)], field_car: Option<usize>, skip: &[usize], nai: usize, set55: bool) -> Vec<(CarSpec, String)> {
    let mut others: Vec<&(CarSpec, String)> = set.iter().enumerate().filter(|(i, _)| Some(*i) != field_car && !skip.contains(i)).map(|e| e.1).collect();
    if others.is_empty() && !set55 { others = set.iter().enumerate().filter(|(i, _)| Some(*i) != field_car).map(|e| e.1).collect(); }
    if set55 { others.into_iter().take(nai.min(8)).cloned().collect() } else { (0..nai).map(|i| others[i % others.len()].clone()).collect() }
}

pub fn extend(l: &mut Loaded, field_car: &str, skip: &[String], nai: usize, net_slots: usize, humans: usize, pose_of: &dyn Fn(u8, usize) -> usize) -> Result<usize, String> {
    let set55 = cars::is_key55(&l.cfg.car);
    let set = set_specs(l)?;
    let skip: Vec<usize> = skip.iter().filter_map(|c| set_index(c, set55)).collect();
    let field = field_of(&set, set_index(field_car, set55).or(Some(0)), &skip, nai, set55);
    extend_with(l, &set, &field, field_car, nai, net_slots, humans, pose_of)
}

pub fn extend_cars(l: &mut Loaded, field: &[String], nai: usize, net_slots: usize, humans: usize, pose_of: &dyn Fn(u8, usize) -> usize) -> Result<usize, String> {
    let set55 = cars::is_key55(&l.cfg.car);
    let set = set_specs(l)?;
    let field: Vec<(CarSpec, String)> = field.iter().map(|c| set_index(c, set55).map(|i| set[i].clone()).ok_or_else(|| format!("the replay's car {c} is not of the set"))).collect::<Result<_, _>>()?;
    extend_with(l, &set, &field, "the replay's field", nai, net_slots, humans, pose_of)
}

#[allow(clippy::too_many_arguments)]
fn extend_with(l: &mut Loaded, set: &[(CarSpec, String)], field: &[(CarSpec, String)], field_car: &str, nai: usize, net_slots: usize, humans: usize, pose_of: &dyn Fn(u8, usize) -> usize) -> Result<usize, String> {
    let t0 = std::time::Instant::now();
    let cache = cars::cache_dir();
    l.models.truncate(1);
    l.entrants.field = field.iter().map(|e| e.0).collect();
    l.entrants.drivers = field.iter().enumerate().map(|(i, e)| racer_data::names::standings_label(i + 1, &e.1, e.0.name)).collect();
    l.entrants.drivers.extend((1..=net_slots).map(|id| format!("Driver {id}")));
    let mut pose_ix = vec![usize::MAX];
    for (i, (spec, _)) in field.iter().enumerate() {
        l.models.push(cars::load_car(&l.cfg.data_root, &cache, spec).map_err(|e| format!("car {}: {e}", spec.name))?);
        pose_ix.push(i);
    }
    for id in 1..=humans as u8 {
        for (v, (spec, _)) in set.iter().enumerate() {
            l.models.push(cars::load_car(&l.cfg.data_root, &cache, spec).map_err(|e| format!("car {}: {e}", spec.name))?);
            pose_ix.push(pose_of(id, v));
        }
    }
    l.pose_ix = pose_ix;
    use crate::helmets::HelmetSrc;
    l.helmets = std::iter::once(HelmetSrc::Mine).chain(field.iter().map(|_| HelmetSrc::Ai))
        .chain((1..=humans).flat_map(|id| std::iter::repeat_n(HelmetSrc::Person(nai + id - 1), set.len()))).collect();
    eprintln!("racer_view: network race: {} AI cars around {field_car}, {} human cars x {} chassis ({:.1} s)", field.len(), humans, set.len(), t0.elapsed().as_secs_f32());
    Ok(set.len())
}

pub fn bodies(l: &mut Loaded, cars: &[String], names: &[String]) -> Result<(), String> {
    let set55 = cars::is_key55(&l.cfg.car);
    let set = set_specs(l)?;
    let cache = cars::cache_dir();
    l.models.truncate(1);
    let mut pose_ix = vec![usize::MAX];
    let mut field = Vec::new();
    for (k, c) in cars.iter().enumerate() {
        let i = set_index(c, set55).ok_or_else(|| format!("the replay's car {c} is not of the set"))?;
        let spec = set[i].0;
        l.models.push(cars::load_car(&l.cfg.data_root, &cache, &spec).map_err(|e| format!("car {}: {e}", spec.name))?);
        pose_ix.push(k);
        field.push(spec);
    }
    l.entrants.field = field;
    l.entrants.drivers = (0..cars.len()).map(|k| names.get(k).cloned().unwrap_or_else(|| format!("Car {}", k + 2))).collect();
    l.pose_ix = pose_ix;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_field_leaves_out_the_hosts_car_whoever_drives() {
        let set: Vec<(CarSpec, String)> = cars::ALL.iter().map(|(c, d)| (*c, d.to_string())).collect();
        let f = field_of(&set, set_index("eagle", false), &[], 7, false);
        let names: Vec<&str> = f.iter().map(|e| e.0.name).collect();
        assert_eq!(names, ["Lotus", "Ferrari", "Brabham", "Cooper", "Honda", "BRM", "Lotus"]);
        let f = field_of(&set, set_index("eagle", false), &[set_index("ferrari", false).unwrap()], 6, false);
        let names: Vec<&str> = f.iter().map(|e| e.0.name).collect();
        assert_eq!(names, ["Lotus", "Brabham", "Cooper", "Honda", "BRM", "Lotus"]);
        assert_eq!(set_index("55s5", true), Some(5));
        assert_eq!(set_index("55s9", true), None);
        assert_eq!(set_index("BRM", false), Some(6));
    }
}
