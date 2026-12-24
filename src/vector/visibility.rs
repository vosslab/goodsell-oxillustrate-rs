//! Conservative culling of fully hidden opaque disks.
//!
//! The caller supplies disks in paint order, from back to front. A disk is
//! removed only after later disks prove coverage of its complete area. The
//! proof subdivides the disk's bounding square and accepts a cell only when a
//! single later disk contains the cell with a one-pixel safety inset. Cells
//! that cannot be proved remain visible.

use std::collections::HashMap;

const SAFETY_INSET: f64 = 1.0;
const MAX_SUBDIVISION: u8 = 7;

type Disk = [f64; 3];

#[derive(Clone, Copy)]
struct Cell {
    top: f64,
    left: f64,
    size: f64,
}

impl Cell {
    fn disjoint_from(self, [row, column, radius]: Disk) -> bool {
        let nearest_row = row.clamp(self.top, self.top + self.size);
        let nearest_column = column.clamp(self.left, self.left + self.size);
        let row_delta = row - nearest_row;
        let column_delta = column - nearest_column;
        row_delta * row_delta + column_delta * column_delta > radius * radius
    }

    fn contained_by(self, [row, column, radius]: Disk) -> bool {
        let radius = radius - SAFETY_INSET;
        if radius <= 0.0 {
            return false;
        }
        let half = self.size * 0.5;
        let row_delta = (row - self.top - half).abs() + half;
        let column_delta = (column - self.left - half).abs() + half;
        row_delta * row_delta + column_delta * column_delta <= radius * radius
    }
}

/// Index each retained opaque center once. A boundary path enlarges the
/// target tested for removal, but never enlarges an occluder.
pub(super) fn visible_with_padding(disks: &[Disk], padding: impl Fn(usize) -> f64) -> Vec<bool> {
    let span = disks.iter().map(|disk| disk[2]).fold(0.0, f64::max);
    if span <= SAFETY_INSET {
        return vec![true; disks.len()];
    }
    let mut grid: HashMap<[i64; 2], Vec<Disk>> = HashMap::new();
    let mut answer = vec![true; disks.len()];
    let mut candidates = Vec::new();
    for (i, &[y, x, r]) in disks.iter().enumerate().rev() {
        let radius = r + padding(i);
        let reach = radius + span;
        let cell = |value: f64| (value / span).floor() as i64;
        candidates.clear();
        for row in cell(y - reach)..=cell(y + reach) {
            for col in cell(x - reach)..=cell(x + reach) {
                if let Some(neighbors) = grid.get(&[row, col]) {
                    for &[cy, cx, cr] in neighbors {
                        if (cy - y).powi(2) + (cx - x).powi(2) < (cr + radius).powi(2) {
                            candidates.push([cy, cx, cr]);
                        }
                    }
                }
            }
        }
        let cell_bounds = Cell {
            top: y - radius,
            left: x - radius,
            size: radius * 2.0,
        };
        let target = [y, x, radius];
        if candidates.iter().any(|&disk| contains_disk(disk, target))
            || covers_cell(cell_bounds, target, 0, &candidates)
        {
            answer[i] = false;
        } else if r > SAFETY_INSET {
            grid.entry([cell(y), cell(x)]).or_default().push([y, x, r]);
        }
    }
    answer
}

fn contains_disk(
    [row, column, radius]: Disk,
    [target_row, target_column, target_radius]: Disk,
) -> bool {
    (row - target_row).hypot(column - target_column) + target_radius + SAFETY_INSET <= radius
}

fn covers_cell(cell: Cell, target: Disk, depth: u8, candidates: &[Disk]) -> bool {
    // Empty portions of the bounding square require no occluder.
    if cell.disjoint_from(target) {
        return true;
    }
    if candidates.iter().any(|&disk| cell.contained_by(disk)) {
        return true;
    }
    if depth == MAX_SUBDIVISION {
        return false;
    }
    let half = cell.size / 2.0;
    [
        Cell { size: half, ..cell },
        Cell {
            top: cell.top + half,
            size: half,
            ..cell
        },
        Cell {
            left: cell.left + half,
            size: half,
            ..cell
        },
        Cell {
            top: cell.top + half,
            left: cell.left + half,
            size: half,
        },
    ]
    .into_iter()
    .all(|child| covers_cell(child, target, depth + 1, candidates))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn visible(disks: &[Disk]) -> Vec<bool> {
        visible_with_padding(disks, |_| 0.0)
    }

    #[test]
    fn isolated_and_partial_disks_remain_visible() {
        assert_eq!(visible(&[[0.0, 0.0, 4.0]]), [true]);
        assert_eq!(visible(&[[0.0, 0.0, 4.0], [5.0, 0.0, 4.0]]), [true, true]);
    }

    #[test]
    fn larger_later_disk_hides_an_earlier_disk() {
        assert_eq!(visible(&[[0.0, 0.0, 3.0], [0.0, 0.0, 5.0]]), [false, true]);
    }

    #[test]
    fn padding_keeps_a_boundary_path_visible() {
        let disks = [[0.0, 0.0, 3.0], [0.0, 0.0, 5.0]];
        assert_eq!(visible(&disks), [false, true]);
        assert_eq!(visible_with_padding(&disks, |_| 2.0), [true, true]);
    }

    #[test]
    fn indirect_and_cross_cell_containment_are_proved() {
        assert_eq!(
            visible(&[[14.9, 14.9, 1.5], [14.9, 14.9, 4.0], [14.9, 14.9, 7.0]]),
            [false, false, true]
        );
    }

    #[test]
    fn subdivision_distinguishes_complete_coverage_from_an_exposed_rim() {
        // Neither inset disk covers the target alone. Together they reach
        // sqrt(3^2 - 2^2) units above and below its fixed center.
        let mut disks = [[0.0, 0.0, 2.0], [0.0, -2.0, 4.0], [0.0, 2.0, 4.0]];
        assert!(!visible(&disks)[0]);
        disks[0][2] = 2.5;
        assert!(visible(&disks)[0]);
    }

    #[test]
    fn shared_coverage_without_safety_margin_stays_visible() {
        // Four disks meet at the target center. Their nominal union covers
        // nearly all of the target, but no inset proof exists at the joins.
        assert!(
            visible(&[
                [0.0, 0.0, 2.0],
                [-1.0, -1.0, 2.0],
                [-1.0, 1.0, 2.0],
                [1.0, -1.0, 2.0],
                [1.0, 1.0, 2.0],
            ])[0]
        );
    }
}
