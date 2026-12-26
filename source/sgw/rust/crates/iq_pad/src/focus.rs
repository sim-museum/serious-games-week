// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::Rect;

#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub id: String,
    pub rect: Rect,
    pub label: String,
}

impl Point {
    pub fn new(id: &str, rect: Rect, label: &str) -> Point {
        Point { id: id.into(), rect, label: label.into() }
    }
    fn centre(&self) -> (i64, i64) {
        let (x, y) = self.rect.center();
        (x as i64, y as i64)
    }
}

pub fn reading_order(points: &[Point]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..points.len()).collect();
    idx.sort_by_key(|&i| {
        let r = points[i].rect;
        let (cx, cy) = points[i].centre();
        let band = (r.h.max(1) as i64) / 2;
        (cy / band.max(1), cx)
    });
    idx
}

pub fn nearest(points: &[Point], from: usize, dir: (i32, i32)) -> Option<usize> {
    let (fx, fy) = points.get(from)?.centre();
    let (dx, dy) = (dir.0 as i64, dir.1 as i64);
    points
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != from)
        .filter_map(|(i, p)| {
            let (px, py) = p.centre();
            let (vx, vy) = (px - fx, py - fy);
            let ahead = vx * dx + vy * dy;
            let side = (vx * dy - vy * dx).abs();
            (ahead > 0).then_some((ahead + 2 * side, i))
        })
        .min()
        .map(|(_, i)| i)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Focus {
    pub id: Option<String>,
}

impl Focus {
    fn index(&self, points: &[Point]) -> Option<usize> {
        self.id.as_ref().and_then(|id| points.iter().position(|p| p.id == *id))
    }
    pub fn current<'a>(&self, points: &'a [Point]) -> Option<&'a Point> {
        self.index(points).map(|i| &points[i])
    }
    pub fn step(&mut self, points: &[Point], dir: (i32, i32)) -> bool {
        let to = match self.index(points) {
            Some(i) => nearest(points, i, dir),
            None => reading_order(points).first().copied(),
        };
        self.go(points, to)
    }
    pub fn cycle(&mut self, points: &[Point], d: i32) -> bool {
        let order = reading_order(points);
        if order.is_empty() {
            return false;
        }
        let at = self.index(points).and_then(|i| order.iter().position(|&o| o == i));
        let n = order.len() as i32;
        let k = match at {
            Some(k) => (k as i32 + d.signum()).rem_euclid(n),
            None => if d >= 0 { 0 } else { n - 1 },
        };
        self.go(points, Some(order[k as usize]))
    }
    fn go(&mut self, points: &[Point], to: Option<usize>) -> bool {
        let Some(i) = to else { return false };
        let id = Some(points[i].id.clone());
        let moved = id != self.id;
        self.id = id;
        moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pts() -> Vec<Point> {
        vec![
            Point::new("fold", Rect::new(0, 0, 100, 40), "Fold"),
            Point::new("call", Rect::new(120, 0, 100, 40), "Call"),
            Point::new("raise", Rect::new(240, 0, 100, 40), "Raise"),
            Point::new("amount", Rect::new(0, 60, 340, 40), "Amount"),
        ]
    }

    #[test]
    fn directions_go_to_the_nearest_point_that_way() {
        let p = pts();
        let mut f = Focus::default();
        assert!(f.step(&p, (1, 0)));
        assert_eq!(f.id.as_deref(), Some("fold"));
        f.step(&p, (1, 0));
        assert_eq!(f.id.as_deref(), Some("call"));
        f.step(&p, (0, 1));
        assert_eq!(f.id.as_deref(), Some("amount"));
        assert!(!f.step(&p, (0, 1)));
        f.step(&p, (0, -1));
        assert_eq!(f.id.as_deref(), Some("call"));
    }

    #[test]
    fn lb_rb_cycle_in_reading_order() {
        let p = pts();
        let mut f = Focus::default();
        f.cycle(&p, -1);
        assert_eq!(f.id.as_deref(), Some("amount"));
        f.cycle(&p, 1);
        assert_eq!(f.id.as_deref(), Some("fold"));
        f.cycle(&p, 1);
        assert_eq!(f.id.as_deref(), Some("call"));
    }

    #[test]
    fn the_focus_is_kept_by_id_when_points_are_rebuilt() {
        let mut f = Focus { id: Some("raise".into()) };
        let mut p = pts();
        p.remove(0);
        assert_eq!(f.current(&p).map(|x| x.label.as_str()), Some("Raise"));
        f.id = Some("gone".into());
        assert_eq!(f.current(&p), None);
    }
}
