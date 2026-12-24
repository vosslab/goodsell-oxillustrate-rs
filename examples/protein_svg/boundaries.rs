//! Projected chain boundaries. Resolve the underlying owner along each rim
//! before the next foreground fill hides it.
use oxillustrate::Sphere;
use std::collections::HashMap;
use std::f64::consts::{PI, TAU};
use std::fmt::Write;

pub(super) fn identity(s: &Sphere) -> (usize, usize) {
    (s.chain_id, s.assembly_instance)
}

/// Claim a covered part of the rim. Only the nearest disk underneath counts.
fn claim(
    open: &mut Vec<(f64, f64)>,
    start: f64,
    end: f64,
    different: bool,
    arcs: &mut Vec<(f64, f64)>,
) {
    let mut i = 0;
    while i < open.len() {
        let (a, b) = open[i];
        let lo = start.max(a);
        let hi = end.min(b);
        if lo >= hi {
            i += 1;
            continue;
        }
        if different {
            arcs.push((lo, hi));
        }
        open.swap_remove(i);
        if a < lo {
            open.push((a, lo));
        }
        if hi < b {
            open.push((hi, b));
        }
    }
}

fn cover(s: &Sphere, other: &Sphere, open: &mut Vec<(f64, f64)>, arcs: &mut Vec<(f64, f64)>) {
    let dx = other.center[1] - s.center[1];
    let dy = other.center[0] - s.center[0];
    let distance = (dx * dx + dy * dy).sqrt();
    let different = identity(s) != identity(other);
    if distance + s.radius <= other.radius {
        claim(open, 0.0, TAU, different, arcs);
    } else if distance < s.radius + other.radius && distance + other.radius > s.radius {
        // Law of cosines at the two circle intersections.
        let cosine = (s.radius * s.radius + distance * distance - other.radius * other.radius)
            / (2.0 * s.radius * distance);
        let half = cosine.clamp(-1.0, 1.0).acos();
        let start = (dy.atan2(dx) - half).rem_euclid(TAU);
        let end = start + 2.0 * half;
        claim(open, start, end, different, arcs);
        if end > TAU {
            claim(open, 0.0, end - TAU, different, arcs);
        }
    }
}

/// Build paths in painter order. A single chain needs no intersection work.
pub(super) fn paths(spheres: &[&Sphere], width: f64) -> Vec<String> {
    let mut result = vec![String::new(); spheres.len()];
    if spheres.iter().all(|s| identity(s) == identity(spheres[0])) {
        return result;
    }
    let span = 2.0 * spheres.iter().map(|s| s.radius).fold(0.0, f64::max);
    let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut neighbors = Vec::new();
    let mut open = Vec::new();
    let mut arcs = Vec::new();
    for (i, s) in spheres.iter().enumerate() {
        let [y, x, _] = s.center;
        let row = (y / span).floor() as i64;
        let col = (x / span).floor() as i64;
        neighbors.clear();
        for r in row.saturating_sub(1)..=row.saturating_add(1) {
            for c in col.saturating_sub(1)..=col.saturating_add(1) {
                if let Some(indices) = cells.get(&(r, c)) {
                    neighbors.extend(indices.iter().copied().filter(|&j| {
                        let other = spheres[j];
                        (other.center[0] - y).powi(2) + (other.center[1] - x).powi(2)
                            < (s.radius + other.radius).powi(2)
                    }));
                }
            }
        }
        cells.entry((row, col)).or_default().push(i);
        if neighbors
            .iter()
            .all(|&j| identity(spheres[j]) == identity(s))
        {
            continue;
        }
        neighbors.sort_unstable();
        open.clear();
        open.push((0.0, TAU));
        arcs.clear();
        for &j in neighbors.iter().rev() {
            cover(s, spheres[j], &mut open, &mut arcs);
            if open.is_empty() {
                break;
            }
        }
        let path = &mut result[i];
        if arcs.is_empty() {
            continue;
        }
        let radius = s.radius;
        write!(
            path,
            "    <path fill=\"none\" stroke=\"black\" stroke-width=\"{:.3}\" d=\"",
            2.0 * width
        )
        .unwrap();
        for &(mut start, end) in &arcs {
            // A complete circle needs at least two SVG arcs.
            while start < end {
                let stop = (start + PI).min(end);
                write!(
                    path,
                    "M{:.3} {:.3}A{radius:.3} {radius:.3} 0 0 1 {:.3} {:.3}",
                    x + radius * start.cos(),
                    y + radius * start.sin(),
                    x + radius * stop.cos(),
                    y + radius * stop.sin()
                )
                .unwrap();
                start = stop;
            }
        }
        path.push_str("\"/>\n");
    }
    result
}
