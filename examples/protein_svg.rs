//! Experimental geometry-only SVG export.
//!
//! Usage: `cargo run --example protein_svg -- [--flat] INPUT SETTINGS > protein.svg`
//! The SVG is a depth-ordered collection of atom circles. It deliberately does not use the
//! raster outline, shading, or shadow passes, whose calculations are defined per output pixel.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use clap::Parser;
use oxillustrate::{Scene, SceneSettings, Sphere, load_structure, prepare_scene};

const PADDING: f64 = 3.0;
const RIM_DARKENING: f64 = 0.16;

#[derive(Parser)]
#[command(about = "Write an editable molecular SVG to standard output")]
struct Arguments {
    input: PathBuf,
    settings: PathBuf,
    /// Keep the original flat, depth-tinted fills.
    #[arg(long)]
    flat: bool,
}

fn border(scene: &Scene) -> f64 {
    (0.65 * scene.pixels_per_angstrom.sqrt()).clamp(1.3, 4.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Bounds {
    fn width(self) -> f64 {
        self.right - self.left
    }

    fn height(self) -> f64 {
        self.bottom - self.top
    }
}

fn visible_spheres(scene: &Scene) -> Vec<&Sphere> {
    let mut spheres: Vec<_> = scene
        .spheres
        .iter()
        .filter(|sphere| {
            let [y, x, z] = sphere.center;
            let dx = x - x.clamp(0.0, f64::from(scene.width));
            let dy = y - y.clamp(0.0, f64::from(scene.height));
            z < 0.0 && dx.hypot(dy) < sphere.radius
        })
        .collect();
    spheres.sort_by(|a, b| a.center[2].total_cmp(&b.center[2]));
    spheres
}

fn bounds(scene: &Scene, spheres: &[&Sphere]) -> Bounds {
    let mut bounds = Bounds {
        left: f64::from(scene.width),
        top: f64::from(scene.height),
        right: 0.0,
        bottom: 0.0,
    };
    for sphere in spheres {
        let radius = sphere.radius + border(scene);
        bounds.left = bounds.left.min(sphere.center[1] - radius);
        bounds.top = bounds.top.min(sphere.center[0] - radius);
        bounds.right = bounds.right.max(sphere.center[1] + radius);
        bounds.bottom = bounds.bottom.max(sphere.center[0] + radius);
    }
    bounds.left = (bounds.left - PADDING)
        .floor()
        .clamp(0.0, f64::from(scene.width));
    bounds.top = (bounds.top - PADDING)
        .floor()
        .clamp(0.0, f64::from(scene.height));
    bounds.right = (bounds.right + PADDING)
        .ceil()
        .clamp(0.0, f64::from(scene.width));
    bounds.bottom = (bounds.bottom + PADDING)
        .ceil()
        .clamp(0.0, f64::from(scene.height));
    bounds
}

fn fogged_color(scene: &Scene, sphere: &Sphere, back: f64, front: f64) -> [f64; 3] {
    let amount = if front > back {
        ((sphere.center[2] - back) / (front - back)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let molecular_weight = scene.fog.back + amount * (scene.fog.front - scene.fog.back);
    let shade = if scene.shadows.enabled {
        (0.80 + 0.20 * amount).max(scene.shadows.brightness_floor)
    } else {
        1.0
    };
    std::array::from_fn(|index| {
        sphere.color[index] * shade * molecular_weight
            + scene.fog.color[index] * (1.0 - molecular_weight)
    })
}

fn channels(color: [f64; 3]) -> [u8; 3] {
    color.map(|component| (component * 255.0).round() as u8)
}

fn rgb([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// Keep the center broad and matte. Small atoms need less edge contrast to
/// avoid turning a dense surface into a field of separate beads.
fn gradient(output: &mut String, color: [u8; 3], strength: f64) {
    let base = rgb(color);
    let light = rgb(color.map(|v| (v as f64 + (255 - v) as f64 * 0.08 * strength).round() as u8));
    let rim = rgb(color.map(|v| (v as f64 * (1.0 - RIM_DARKENING * strength)).round() as u8));
    writeln!(
        output,
        r#"    <radialGradient id="atom-{}" cx="38%" cy="34%" r="70%">
      <stop offset="0" stop-color="{light}"/>
      <stop offset="0.60" stop-color="{base}"/>
      <stop offset="1" stop-color="{rim}"/>
    </radialGradient>"#,
        &base[1..]
    )
    .unwrap();
}

fn svg(scene: &Scene, flat: bool) -> Result<String, String> {
    let spheres = visible_spheres(scene);
    if spheres.is_empty() {
        return Err("scene has no visible spheres".into());
    }
    let bounds = bounds(scene, &spheres);
    if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return Err("visible spheres lie outside the canvas".into());
    }
    let back = spheres[0].center[2];
    let front = spheres[spheres.len() - 1].center[2];
    let mut output = String::new();
    writeln!(
        output,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.0} {:.0} {:.0} {:.0}\" width=\"{:.0}\" height=\"{:.0}\" role=\"img\" aria-label=\"Molecular illustration\">",
        bounds.left, bounds.top, bounds.width(), bounds.height(), bounds.width(), bounds.height()
    )
    .expect("writing to String cannot fail");
    writeln!(output, "  <desc>Orthographic projection at {:.4} SVG units per Angstrom. Black rims indicate projected depth gaps. Shading is illustrative.</desc>", scene.pixels_per_angstrom).unwrap();
    let colors: Vec<_> = spheres
        .iter()
        .map(|s| channels(fogged_color(scene, s, back, front)))
        .collect();
    let shaded = !flat && scene.shadows.enabled && scene.shadows.brightness_floor < 1.0;
    if shaded {
        let strength = (scene.pixels_per_angstrom / 7.0)
            .clamp(0.2, 1.0)
            .min((1.0 - scene.shadows.brightness_floor) / RIM_DARKENING);
        output.push_str("  <defs>\n");
        for color in colors.iter().copied().collect::<BTreeSet<_>>() {
            gradient(&mut output, color, strength);
        }
        output.push_str("  </defs>\n");
    }
    if let Some(background) = scene.background {
        writeln!(
            output,
            "  <rect x=\"{:.3}\" y=\"{:.3}\" width=\"{:.3}\" height=\"{:.3}\" fill=\"{}\"/>",
            bounds.left,
            bounds.top,
            bounds.width(),
            bounds.height(),
            rgb(channels(background))
        )
        .expect("writing to String cannot fail");
    }
    // Merge two depth-ordered lists. Recess ink by a molecular distance so
    // nearby fills merge while deep gaps retain the exposed black rim.
    let recess = (3.0 * scene.pixels_per_angstrom).max(9.0);
    let mut ink = spheres.iter().peekable();
    output.push_str("  <g id=\"molecular-surface\">\n");
    for (sphere, color) in spheres.iter().zip(colors) {
        while let Some(disk) = ink.next_if(|disk| disk.center[2] - recess <= sphere.center[2]) {
            circle(&mut output, disk, disk.radius + border(scene), "#000");
        }
        let mut fill = rgb(color);
        if shaded {
            fill = format!("url(#atom-{})", &fill[1..]);
        }
        circle(&mut output, sphere, sphere.radius, &fill);
    }
    output.push_str("  </g>\n</svg>\n");
    Ok(output)
}

fn circle(output: &mut String, sphere: &Sphere, radius: f64, fill: &str) {
    let [y, x, _] = sphere.center;
    writeln!(
        output,
        "    <circle cx=\"{x:.3}\" cy=\"{y:.3}\" r=\"{radius:.3}\" fill=\"{fill}\"/>"
    )
    .expect("writing to String cannot fail");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Arguments::parse();
    let settings: SceneSettings = serde_json::from_slice(&std::fs::read(args.settings)?)?;
    let structure = load_structure(args.input)?;
    let scene = prepare_scene(&structure, &settings)?;
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    stdout.write_all(svg(&scene, args.flat)?.as_bytes())?;
    stdout.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use oxillustrate::{FogSettings, OutlineSettings, ShadowSettings};

    fn scene(spheres: Vec<Sphere>) -> Scene {
        Scene {
            width: 100,
            height: 100,
            dpi: 300,
            spheres,
            background: None,
            fog: FogSettings::default(),
            shadows: ShadowSettings {
                enabled: false,
                ..Default::default()
            },
            outlines: OutlineSettings::default(),
            pixels_per_angstrom: 1.0,
            diagnostics: Vec::new(),
        }
    }

    fn sphere(row: f64, column: f64, depth: f64, color: [f64; 3]) -> Sphere {
        Sphere {
            center: [row, column, depth],
            radius: 5.0,
            color,
            source_atom_index: 0,
            assembly_instance: 0,
            residue_id: 0,
            chain_id: 0,
            residue_number: None,
        }
    }

    #[test]
    fn shared_gradients_preserve_flat_geometry_and_respect_shadow_settings() {
        let mut scene = scene(vec![
            sphere(30.0, 40.0, -5.0, [1.0, 0.0, 0.0]),
            sphere(40.0, 40.0, -5.0, [1.0, 0.0, 0.0]),
        ]);
        let flat = svg(&scene, false).unwrap();
        scene.shadows.enabled = true;
        assert_eq!(svg(&scene, true).unwrap(), flat);
        let shaded = svg(&scene, false).unwrap();
        assert_eq!(
            shaded.matches("<radialGradient id=\"atom-ff0000\"").count(),
            1
        );
        assert_eq!(shaded.matches("url(#atom-ff0000)").count(), 2);
        assert_eq!(
            shaded.matches("<circle").count(),
            flat.matches("<circle").count()
        );
        assert!(!flat.contains("<defs>"));
    }

    #[test]
    fn depth_order_and_underpainting_are_explicit() {
        let image = svg(
            &scene(vec![
                sphere(40.0, 40.0, -2.0, [1.0, 0.0, 0.0]),
                sphere(40.0, 40.0, -10.0, [0.0, 0.0, 1.0]),
            ]),
            false,
        )
        .unwrap();
        let blue = image.find("fill=\"#0000ff\"").unwrap();
        let red = image.find("fill=\"#ff0000\"").unwrap();
        assert!(blue < red);
        assert_eq!(image.matches("fill=\"#000\"").count(), 2);
        assert!(image.rfind("fill=\"#000\"").unwrap() < blue);
        assert!(!image.contains("<rect"));
    }

    #[test]
    fn deep_gap_keeps_ink_and_off_canvas_atoms_do_not_expand_bounds() {
        let mut scene = scene(vec![
            sphere(20.0, 40.0, -30.0, [0.0, 0.0, 1.0]),
            sphere(20.0, 42.0, -2.0, [1.0, 0.0, 0.0]),
            sphere(20.0, -50.0, -1.0, [0.0; 3]),
        ]);
        scene.background = Some([1.0; 3]);
        let image = svg(&scene, false).unwrap();
        assert!(image.contains("viewBox=\"30 10 22 20\""));
        assert!(image.contains("<rect"));
        assert_eq!(image.matches("<circle").count(), 4);
        assert!(image.find("#0000ff").unwrap() < image.rfind("fill=\"#000\"").unwrap());
    }

    #[test]
    fn fog_interpolates_from_back_to_front() {
        let mut scene = scene(vec![
            sphere(20.0, 20.0, -10.0, [1.0, 0.0, 0.0]),
            sphere(40.0, 40.0, -2.0, [1.0, 0.0, 0.0]),
        ]);
        scene.fog = FogSettings {
            color: [1.0; 3],
            front: 1.0,
            back: 0.0,
        };
        let image = svg(&scene, false).unwrap();
        assert!(image.contains("fill=\"#ffffff\""));
        assert!(image.contains("fill=\"#ff0000\""));
    }
}
