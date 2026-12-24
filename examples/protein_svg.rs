//! Experimental geometry-only SVG export.
//!
//! Usage: `cargo run --example protein_svg -- [OPTIONS] INPUT SETTINGS > protein.svg`
//! The SVG is a depth-ordered collection of atom circles. It deliberately does not use the
//! raster outline, shading, or shadow passes, whose calculations are defined per output pixel.

#[path = "protein_svg/ambient.rs"]
mod ambient;
#[path = "protein_svg/boundaries.rs"]
mod boundaries;
#[path = "protein_svg/contact.rs"]
mod contact;
#[path = "protein_svg/visibility.rs"]
mod visibility;
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Write;
use std::path::PathBuf;

use clap::Parser;
use oxillustrate::{Scene, SceneSettings, Sphere, load_structure, prepare_scene};

const PADDING: f64 = 3.0;
const RIM_DARKENING: f64 = 0.16;
const CONTACT_DARKENING: f64 = 0.26;

#[derive(Parser)]
#[command(about = "Write an editable molecular SVG to standard output")]
struct Arguments {
    input: PathBuf,
    settings: PathBuf,
    #[command(flatten)]
    options: Options,
}

#[derive(Clone, Copy, clap::Args)]
struct Options {
    #[arg(long, value_enum, default_value_t = Lighting::Ambient)]
    lighting: Lighting,
    #[arg(long, value_enum, default_value_t = Outlines::Hierarchical)]
    outlines: Outlines,
    /// Retain covered disks for editing and comparison.
    #[arg(long)]
    keep_hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
enum Outlines {
    /// Recessed black disks only.
    Depth,
    /// Emphasize the silhouette and chain boundaries over internal detail.
    Hierarchical,
}

#[derive(Clone, Copy, Debug, PartialEq, clap::ValueEnum)]
enum Lighting {
    /// Depth tint only.
    Flat,
    /// Uniform illumination from the upper left.
    Gradient,
    /// Shade overlapping atoms according to local 3D geometry.
    Contact,
    /// Combine contact shadows with local hemisphere exposure.
    Ambient,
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

fn bounds(scene: &Scene, spheres: &[&Sphere], outline_width: f64) -> Bounds {
    let mut bounds = Bounds {
        left: f64::from(scene.width),
        top: f64::from(scene.height),
        right: 0.0,
        bottom: 0.0,
    };
    for sphere in spheres {
        let radius = sphere.radius + outline_width;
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

fn fogged_color(scene: &Scene, sphere: &Sphere, back: f64, front: f64, exposure: f64) -> [f64; 3] {
    let amount = if front > back {
        ((sphere.center[2] - back) / (front - back)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let molecular_weight = scene.fog.back + amount * (scene.fog.front - scene.fog.back);
    let shade = if scene.shadows.enabled {
        ((0.80 + 0.20 * amount) * (0.80 + 0.20 * exposure)).max(scene.shadows.brightness_floor)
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

/// Each atom has one opaque fill. A contact replaces its generic rim with
/// a soft shadow anchored to the nearest projected edge of the caster.
fn gradient(output: &mut String, color: [u8; 3], strength: f64, shadow: contact::Contact) {
    let base = rgb(color);
    let id = paint_id(color, shadow);
    if shadow.level > 0 {
        let [x, y] = shadow.center();
        let edge = 0.5 - f64::from(shadow.edge) * 0.25;
        let amount = f64::from(shadow.level) / 3.0;
        let dark =
            rgb(color
                .map(|v| (v as f64 * (1.0 - CONTACT_DARKENING * amount * strength)).round() as u8));
        writeln!(
            output,
            r#"    <radialGradient id="{id}" cx="{x:.3}" cy="{y:.3}" r="1">
      <stop offset="{}" stop-color="{dark}"/>
      <stop offset="{}" stop-color="{base}"/>
    </radialGradient>"#,
            edge - 0.08,
            edge + 0.25
        )
        .unwrap();
    } else {
        let light =
            rgb(color.map(|v| (v as f64 + (255 - v) as f64 * 0.08 * strength).round() as u8));
        let rim = rgb(color.map(|v| (v as f64 * (1.0 - RIM_DARKENING * strength)).round() as u8));
        writeln!(
            output,
            r#"    <radialGradient id="{id}" cx="38%" cy="34%" r="70%">
      <stop offset="0" stop-color="{light}"/>
      <stop offset="0.60" stop-color="{base}"/>
      <stop offset="1" stop-color="{rim}"/>
    </radialGradient>"#
        )
        .unwrap();
    }
}

fn paint_id(color: [u8; 3], shadow: contact::Contact) -> String {
    let base = format!("atom-{}", &rgb(color)[1..]);
    if shadow.level == 0 {
        base
    } else {
        format!(
            "{base}-{}{}{}",
            shadow.direction,
            shadow.level,
            shadow.edge + 1
        )
    }
}

#[cfg(test)]
fn svg(scene: &Scene, lighting: Lighting) -> Result<String, String> {
    render_svg(
        scene,
        Options {
            lighting,
            outlines: Outlines::Depth,
            keep_hidden: true,
        },
    )
}

fn paint_layers(
    scene: &Scene,
    spheres: &[&Sphere],
    hierarchical: bool,
    width: f64,
) -> Vec<(usize, f64)> {
    // A separate silhouette layer keeps exposed edges heavier than internal
    // depth gaps. Each ink disk is a paint operation with its own visibility.
    let mut layers = Vec::new();
    if hierarchical && (scene.outlines.contour_enabled || scene.outlines.subunit_enabled) {
        layers.extend((0..spheres.len()).map(|index| (index, width * 1.55)));
    }
    let recess = (3.0 * scene.pixels_per_angstrom).max(9.0);
    let mut ink = 0;
    for (i, sphere) in spheres.iter().enumerate() {
        if !hierarchical || scene.outlines.contour_enabled {
            while ink < spheres.len() && spheres[ink].center[2] - recess <= sphere.center[2] {
                layers.push((ink, if hierarchical { width * 0.55 } else { width }));
                ink += 1;
            }
        }
        layers.push((i, 0.0));
    }
    layers
}

fn render_svg(scene: &Scene, options: Options) -> Result<String, String> {
    let lighting = options.lighting;
    let spheres = visible_spheres(scene);
    if spheres.is_empty() {
        return Err("scene has no visible spheres".into());
    }
    let hierarchical = options.outlines == Outlines::Hierarchical;
    let width = border(scene);
    let boundary_width = width * 1.15;
    let chains = hierarchical && scene.outlines.subunit_enabled;
    let paths = if chains {
        boundaries::paths(&spheres, boundary_width)
    } else {
        Vec::new()
    };
    let layers = paint_layers(scene, &spheres, hierarchical, width);
    let bounds = bounds(
        scene,
        &spheres,
        layers.iter().map(|x| x.1).fold(0.0, f64::max),
    );
    let keep = if options.keep_hidden {
        vec![true; layers.len()]
    } else {
        let disks: Vec<_> = layers
            .iter()
            .map(|&(i, extra)| {
                let [y, x, _] = spheres[i].center;
                [y, x, spheres[i].radius + extra]
            })
            .collect();
        visibility::visible_with_padding(&disks, |layer| {
            let (i, extra) = layers[layer];
            if chains && extra == 0.0 && !paths[i].is_empty() {
                boundary_width
            } else {
                0.0
            }
        })
    };
    let retained: Vec<_> = layers
        .into_iter()
        .zip(keep)
        .filter_map(|(layer, keep)| keep.then_some(layer))
        .collect();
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
    writeln!(output, "  <desc>Orthographic projection at {:.4} SVG units per Angstrom. Outlines and shading illustrate projected geometry.</desc>", scene.pixels_per_angstrom).unwrap();
    let exposure = if lighting == Lighting::Ambient && scene.shadows.enabled {
        ambient::exposure(&spheres)
    } else {
        vec![1.0; spheres.len()]
    };
    let colors: Vec<_> = spheres
        .iter()
        .zip(exposure)
        .map(|(s, e)| channels(fogged_color(scene, s, back, front, e)))
        .collect();
    let shaded =
        lighting != Lighting::Flat && scene.shadows.enabled && scene.shadows.brightness_floor < 1.0;
    let contacts = if shaded && matches!(lighting, Lighting::Contact | Lighting::Ambient) {
        contact::contacts(&spheres)
    } else {
        vec![contact::Contact::default(); spheres.len()]
    };
    if shaded {
        let scale = (scene.pixels_per_angstrom / 7.0).clamp(0.2, 1.0);
        output.push_str("  <defs>\n");
        for (color, shadow) in retained
            .iter()
            .filter(|layer| layer.1 == 0.0)
            .map(|&(i, _)| (colors[i], contacts[i]))
            .collect::<BTreeSet<_>>()
        {
            let contrast = if shadow.level == 0 {
                RIM_DARKENING
            } else {
                CONTACT_DARKENING
            };
            let strength = scale.min((1.0 - scene.shadows.brightness_floor) / contrast);
            gradient(&mut output, color, strength, shadow);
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
    output.push_str("  <g id=\"molecular-surface\">\n");
    let mut group = None;
    for (index, extra) in retained {
        let sphere = spheres[index];
        let identity = boundaries::identity(sphere);
        if group != Some(identity) {
            if group.is_some() {
                output.push_str("  </g>\n");
            }
            writeln!(
                output,
                "  <g class=\"chain-{} copy-{}\">",
                identity.0, identity.1
            )
            .unwrap();
            group = Some(identity);
        }
        if extra > 0.0 {
            circle(&mut output, sphere, sphere.radius + extra, "#000");
            continue;
        }
        if chains {
            output.push_str(&paths[index]);
        }
        let color = colors[index];
        let fill = if shaded {
            format!("url(#{})", paint_id(color, contacts[index]))
        } else {
            rgb(color)
        };
        circle(&mut output, sphere, sphere.radius, &fill);
    }
    if group.is_some() {
        output.push_str("  </g>\n");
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
    stdout.write_all(render_svg(&scene, args.options)?.as_bytes())?;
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
    fn default_export_respects_outline_switches_and_keeps_chain_order() {
        let options = Arguments::parse_from(["protein_svg", "in.cif", "scene.json"]).options;
        let mut scene = scene(vec![
            sphere(20.0, 20.0, -12.0, [1.0; 3]),
            sphere(20.0, 25.0, -5.0, [1.0; 3]),
        ]);
        scene.spheres[1].chain_id = 3;
        let drawing = render_svg(&scene, options).unwrap();
        assert!(drawing.contains("<path"));
        assert!(drawing.find("chain-0 copy-0").unwrap() < drawing.find("chain-3 copy-0").unwrap());
        scene.outlines.subunit_enabled = false;
        let contours = render_svg(&scene, options).unwrap();
        assert!(!contours.contains("<path"));
        assert!(contours.contains("#000"));
        scene.outlines.contour_enabled = false;
        assert!(!render_svg(&scene, options).unwrap().contains("#000"));
    }

    #[test]
    fn nearest_underlying_chain_or_assembly_copy_owns_the_boundary() {
        let front = sphere(20.0, 20.0, -5.0, [1.0; 3]);
        let middle = sphere(20.0, 25.0, -10.0, [1.0; 3]);
        let mut far = sphere(20.0, 25.0, -15.0, [1.0; 3]);
        far.chain_id = 1;
        assert!(boundaries::paths(&[&far, &front], 1.0)[1].contains("<path"));
        assert!(boundaries::paths(&[&far, &middle, &front], 1.0)[2].is_empty());
        far.chain_id = 0;
        far.assembly_instance = 1;
        assert!(boundaries::paths(&[&far, &front], 1.0)[1].contains("<path"));
    }

    #[test]
    fn contacts_follow_front_neighbors_across_cells_and_ignore_depth_gaps() {
        // Radius 5 gives 15-unit cells. These centers straddle all three boundaries.
        let receiver = sphere(14.0, 14.0, -17.0, [1.0; 3]);
        let caster = sphere(17.0, 18.0, -12.0, [1.0; 3]);
        let shadows = contact::contacts(&[&receiver, &caster]);
        assert_eq!(shadows[0].level, 3);
        assert_eq!(shadows[0].direction, 1);
        assert_eq!(shadows[0].edge, 0);
        assert_eq!(shadows[1], contact::Contact::default());
        let weaker = sphere(14.0, 9.0, -16.0, [1.0; 3]);
        assert_eq!(
            contact::contacts(&[&receiver, &weaker, &caster])[0],
            shadows[0]
        );
        for other in [
            sphere(14.0, 19.0, -17.0, [1.0; 3]),
            sphere(14.0, 19.0, -2.0, [1.0; 3]),
            sphere(14.0, 24.0, -12.0, [1.0; 3]),
        ] {
            assert_eq!(
                contact::contacts(&[&receiver, &other])[0],
                contact::Contact::default()
            );
        }
    }

    #[test]
    fn contact_changes_only_the_receiving_fill_and_honors_disabled_shadows() {
        let mut scene = scene(vec![
            sphere(20.0, 20.0, -10.0, [1.0; 3]),
            sphere(20.0, 25.0, -5.0, [1.0; 3]),
        ]);
        assert_eq!(svg(&scene, Lighting::Contact), svg(&scene, Lighting::Flat));
        scene.shadows.enabled = true;
        let contact = svg(&scene, Lighting::Contact).unwrap();
        let gradient = svg(&scene, Lighting::Gradient).unwrap();
        assert!(contact.contains("cx=\"1.000\" cy=\"0.500\""));
        assert_eq!(contact.matches("<circle").count(), 4);
        assert_ne!(contact, gradient);
        let front_fill = |image: &str| {
            image
                .lines()
                .filter(|line| line.contains("<circle"))
                .next_back()
                .unwrap()
                .to_owned()
        };
        assert_eq!(front_fill(&contact), front_fill(&gradient));
        scene.shadows.brightness_floor = 1.0;
        assert_eq!(svg(&scene, Lighting::Contact), svg(&scene, Lighting::Flat));
    }

    #[test]
    fn shared_gradients_preserve_flat_geometry_and_respect_shadow_settings() {
        let mut scene = scene(vec![
            sphere(30.0, 40.0, -5.0, [1.0, 0.0, 0.0]),
            sphere(40.0, 40.0, -5.0, [1.0, 0.0, 0.0]),
        ]);
        let flat = svg(&scene, Lighting::Contact).unwrap();
        scene.shadows.enabled = true;
        assert_eq!(svg(&scene, Lighting::Flat).unwrap(), flat);
        let shaded = svg(&scene, Lighting::Contact).unwrap();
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
            Lighting::Contact,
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
        let image = svg(&scene, Lighting::Contact).unwrap();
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
        let image = svg(&scene, Lighting::Contact).unwrap();
        assert!(image.contains("fill=\"#ffffff\""));
        assert!(image.contains("fill=\"#ff0000\""));
    }
}
