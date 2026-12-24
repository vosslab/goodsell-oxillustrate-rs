//! Local occlusion in projected sphere coordinates, independent of SVG markup.

use crate::Sphere;
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_4;

/// Quantize only after selecting the strongest contact. Eight directions, three
/// strengths and three edge positions bound the number of paints per color.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Contact {
    pub direction: u8,
    pub level: u8,
    pub edge: i8,
}

impl Contact {
    pub fn center(self) -> [f64; 2] {
        let angle = f64::from(self.direction) * FRAC_PI_4;
        [0.5 + 0.5 * angle.cos(), 0.5 + 0.5 * angle.sin()]
    }
}

#[derive(Default)]
struct Candidate {
    strength: f64,
    edge: f64,
    dx: f64,
    dy: f64,
}

impl Candidate {
    fn consider(&mut self, receiver: &Sphere, caster: &Sphere) {
        let [y, x, z] = receiver.center;
        let dx = caster.center[1] - x;
        let dy = caster.center[0] - y;
        let dz = caster.center[2] - z;
        let radius = receiver.radius;
        let reach = radius + caster.radius;
        let projected = dx * dx + dy * dy;
        let spatial = projected + dz * dz;
        // Require projected overlap. Fade out over one receiver radius of
        // surface separation so a distant layer cannot cast a contact shadow.
        if dz <= 0.0 || projected >= reach * reach || spatial >= (reach + radius).powi(2) {
            return;
        }
        // Signed position of the near edge across the receiver diameter.
        // A grazing or fully covering disk leaves little visible contact.
        let edge = (projected.sqrt() - caster.radius) / radius;
        if edge <= -1.0 {
            return;
        }
        let gap = (spatial.sqrt() - reach).max(0.0);
        let strength = (dz / radius).min(1.0) * (1.0 - gap / radius) * (1.0 - edge.abs()).sqrt();
        if strength > self.strength {
            *self = Self {
                strength,
                edge,
                dx,
                dy,
            };
        }
    }

    fn contact(self) -> Contact {
        let level = (self.strength * 3.0).round() as u8;
        if level == 0 {
            return Contact::default();
        }
        let direction = (self.dy.atan2(self.dx) / FRAC_PI_4).round() as i32;
        Contact {
            direction: direction.rem_euclid(8) as u8,
            level,
            edge: (self.edge * 2.0).round().clamp(-1.0, 1.0) as i8,
        }
    }
}

#[cfg(test)]
pub(super) fn contacts(spheres: &[&Sphere]) -> Vec<Contact> {
    contacts_for(spheres, &vec![true; spheres.len()])
}

/// Input is sorted back to front. Visit the front first so the spatial
/// index only contains potential casters. The longest possible interaction
/// is two radii plus one radius of falloff, so adjacent cells suffice.
pub(super) fn contacts_for(spheres: &[&Sphere], visible: &[bool]) -> Vec<Contact> {
    let mut result = vec![Contact::default(); spheres.len()];
    let mut cells: HashMap<[i64; 3], Vec<&Sphere>> = HashMap::new();
    let span = spheres.iter().map(|s| s.radius).fold(0.0, f64::max) * 3.0;
    for (i, &sphere) in spheres.iter().enumerate().rev() {
        let cell = sphere.center.map(|v| (v / span).floor() as i64);
        if !visible[i] {
            cells.entry(cell).or_default().push(sphere);
            continue;
        }
        let [row, col, z] = cell;
        let mut best = Candidate::default();
        for r in row.saturating_sub(1)..=row.saturating_add(1) {
            for c in col.saturating_sub(1)..=col.saturating_add(1) {
                for depth in z..=z.saturating_add(1) {
                    if let Some(neighbors) = cells.get(&[r, c, depth]) {
                        for caster in neighbors {
                            best.consider(sphere, caster);
                        }
                    }
                }
            }
        }
        result[i] = best.contact();
        cells.entry(cell).or_default().push(sphere);
    }
    result
}
