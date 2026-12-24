//! Bounded local ambient occlusion for the SVG sphere renderer.
//!
//! Rays leave the visible front pole of each atom. A ray loses light when it
//! intersects a nearby atom, including a separated atom that does not overlap
//! the receiver. This is a geometry approximation, independent of SVG output.

use std::collections::HashMap;

use crate::Sphere;

/// Directions in `[row, column, depth]` order across the visible hemisphere.
/// The center is sampled once and the ring samples cover local cavities without
/// making the SVG depend on output-pixel resolution.
const RAYS: [[f64; 3]; 17] = [
    [0.0, 0.0, 1.0],
    [0.5, 0.0, 0.866_025_4],
    [-0.5, 0.0, 0.866_025_4],
    [0.0, 0.5, 0.866_025_4],
    [0.0, -0.5, 0.866_025_4],
    [0.38, 0.38, 0.84],
    [0.38, -0.38, 0.84],
    [-0.38, 0.38, 0.84],
    [-0.38, -0.38, 0.84],
    [0.75, 0.0, 0.661_437_8],
    [-0.75, 0.0, 0.661_437_8],
    [0.0, 0.75, 0.661_437_8],
    [0.0, -0.75, 0.661_437_8],
    [0.62, 0.62, 0.48],
    [0.62, -0.62, 0.48],
    [-0.62, 0.62, 0.48],
    [-0.62, -0.62, 0.48],
];

/// A light vector from above-left in image coordinates.
const LIGHT: [f64; 3] = [-0.39, -0.39, 0.83];
const AMBIENT_WEIGHT: f64 = 0.22;
const POLE_OFFSET: f64 = 0.01;

/// Return locally exposed light for every sphere, from zero to one.
///
/// A global maximum-radius grid avoids an all-pairs search. Rays reach four
/// receiver radii, which admits separated but local occluders. The one-cell
/// neighborhood is sufficient because cells span five maximum radii.
pub(super) fn exposure_for(spheres: &[&Sphere], visible: &[bool]) -> Vec<f64> {
    if spheres.is_empty() {
        return Vec::new();
    }
    let maximum_radius = spheres
        .iter()
        .map(|sphere| sphere.radius)
        .fold(0.0_f64, f64::max);
    let cell_span = maximum_radius * 5.0;
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for (index, sphere) in spheres.iter().enumerate() {
        cells
            .entry(cell(sphere.center, cell_span))
            .or_default()
            .push(index);
    }

    spheres
        .iter()
        .enumerate()
        .map(|(receiver_index, receiver)| {
            if !visible[receiver_index] {
                return 1.0;
            }
            let mut origin = receiver.center;
            origin[2] += receiver.radius * (1.0 + POLE_OFFSET);
            let reach = 4.0 * receiver.radius;
            let [row, column, depth] = cell(origin, cell_span);
            let mut candidates = Vec::new();
            for nearby_row in row.saturating_sub(1)..=row.saturating_add(1) {
                for nearby_column in column.saturating_sub(1)..=column.saturating_add(1) {
                    for nearby_depth in depth.saturating_sub(1)..=depth.saturating_add(1) {
                        if let Some(indices) = cells.get(&[nearby_row, nearby_column, nearby_depth])
                        {
                            candidates.extend(indices.iter().copied().filter(|&index| {
                                let other = spheres[index];
                                let delta =
                                    std::array::from_fn(|axis| other.center[axis] - origin[axis]);
                                index != receiver_index
                                    && delta[2] > -other.radius
                                    && dot(delta, delta) < (reach + other.radius).powi(2)
                            }));
                        }
                    }
                }
            }
            ray_exposure(origin, reach, &candidates, spheres)
        })
        .collect()
}

fn cell(center: [f64; 3], span: f64) -> [i64; 3] {
    center.map(|value| {
        (value / span)
            .floor()
            .clamp(i64::MIN as f64, i64::MAX as f64) as i64
    })
}

fn ray_exposure(
    origin: [f64; 3],
    maximum_distance: f64,
    candidates: &[usize],
    spheres: &[&Sphere],
) -> f64 {
    let mut light = 0.0;
    let mut weight_sum = 0.0;
    for ray in RAYS {
        let norm = dot(ray, ray).sqrt();
        let ray = ray.map(|component| component / norm);
        let weight = AMBIENT_WEIGHT + (1.0 - AMBIENT_WEIGHT) * dot(ray, LIGHT).max(0.0);
        weight_sum += weight;
        let nearest = candidates
            .iter()
            .filter_map(|index| ray_distance(origin, ray, spheres[*index]))
            .filter(|distance| *distance <= maximum_distance)
            .min_by(|left, right| left.total_cmp(right));
        let occlusion = nearest.map_or(0.0, |distance| {
            let proportion = (distance / maximum_distance).clamp(0.0, 1.0);
            (1.0 - proportion).powi(2)
        });
        light += weight * (1.0 - occlusion);
    }
    light / weight_sum
}

/// Return the first positive ray distance to a sphere, when the ray intersects.
/// Projection and perpendicular distance form the bounded ray-sphere test.
fn ray_distance(origin: [f64; 3], direction: [f64; 3], sphere: &Sphere) -> Option<f64> {
    let offset = std::array::from_fn(|axis| sphere.center[axis] - origin[axis]);
    let offset_squared = dot(offset, offset);
    let radius_squared = sphere.radius * sphere.radius;
    if offset_squared < radius_squared {
        return Some(0.0);
    }
    let projection = dot(offset, direction);
    if !projection.is_finite() || projection <= 0.0 {
        return None;
    }
    let perpendicular_squared = offset_squared - projection * projection;
    if !perpendicular_squared.is_finite() || perpendicular_squared >= radius_squared {
        return None;
    }
    let half_chord = (radius_squared - perpendicular_squared).sqrt();
    let distance = (projection - half_chord).max(0.0);
    distance.is_finite().then_some(distance)
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left.into_iter().zip(right).map(|(a, b)| a * b).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exposure(spheres: &[&Sphere]) -> Vec<f64> {
        exposure_for(spheres, &vec![true; spheres.len()])
    }

    fn sphere(row: f64, column: f64, depth: f64) -> Sphere {
        Sphere {
            center: [row, column, depth],
            radius: 5.0,
            color: [0.5; 3],
            source_atom_index: 0,
            assembly_instance: 0,
            residue_id: 0,
            chain_id: 0,
            residue_number: None,
        }
    }

    #[test]
    fn isolated_sphere_is_fully_exposed() {
        let atom = sphere(0.0, 0.0, 0.0);
        assert_eq!(exposure(&[&atom]), vec![1.0]);
    }

    #[test]
    fn non_intersecting_front_neighbor_occludes_the_front_pole() {
        let receiver = sphere(0.0, 0.0, 0.0);
        let caster = sphere(0.0, 0.0, 12.0);
        assert!(caster.center[2] > receiver.radius + caster.radius);
        assert!(exposure(&[&receiver, &caster])[0] < 1.0);
    }

    #[test]
    fn upper_left_occluder_blocks_more_weighted_light_than_lower_right() {
        let receiver = sphere(0.0, 0.0, 0.0);
        let upper_left = sphere(-3.0, -3.0, 8.0);
        let lower_right = sphere(3.0, 3.0, 8.0);
        let upper = exposure(&[&receiver, &upper_left])[0];
        let lower = exposure(&[&receiver, &lower_right])[0];
        assert!(upper < lower, "upper {upper}, lower {lower}");
    }

    #[test]
    fn multiple_neighbors_and_distance_falloff_reduce_light() {
        let receiver = sphere(0.0, 0.0, 0.0);
        let close = sphere(0.0, 0.0, 12.0);
        let farther = sphere(0.0, 0.0, 17.0);
        let side = sphere(3.0, 0.0, 8.0);
        let close_light = exposure(&[&receiver, &close])[0];
        let farther_light = exposure(&[&receiver, &farther])[0];
        let two_light = exposure(&[&receiver, &close, &side])[0];
        assert!(close_light < farther_light && farther_light < 1.0);
        assert!(two_light < close_light);
    }

    #[test]
    fn neighbor_in_an_adjacent_grid_cell_is_considered() {
        // A 5-unit radius sets a 25-unit grid span. The pair straddles it.
        let receiver = sphere(24.9, 0.0, 0.0);
        let caster = sphere(25.1, 0.0, 12.0);
        assert!(exposure(&[&receiver, &caster])[0] < 1.0);
    }
}
