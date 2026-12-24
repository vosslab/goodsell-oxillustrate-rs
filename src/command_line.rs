use clap::{Parser, ValueEnum};
use std::fs;
use std::path::{Path, PathBuf};

use oxillustrate::{Error, Lighting, Outlines, RenderStyle, SceneSettings, VectorOptions};

#[derive(Parser)]
#[command(
    name = "illustrate",
    version,
    about = "Native molecular illustration",
    arg_required_else_help = true
)]
struct Arguments {
    /// Local PDB, mmCIF, or PDBML structure, optionally gzip compressed.
    #[arg(required_unless_present = "pdb", conflicts_with = "pdb")]
    input: Option<PathBuf>,
    /// Download an RCSB entry by PDB ID, for example 1lmb.
    #[arg(long, value_name = "ID", required_unless_present = "input")]
    pdb: Option<String>,
    /// Rendering style. Vector (default) supports all formats. Goodsell supports PNG and WebP.
    #[arg(long, value_enum)]
    style: Option<Style>,
    /// Vector shading (default ambient).
    #[arg(long, value_enum)]
    lighting: Option<Lighting>,
    /// Vector outlines (default hierarchical).
    #[arg(long, value_enum)]
    outlines: Option<Outlines>,
    /// Preserve covered geometry for editing an SVG.
    #[arg(long)]
    keep_hidden: bool,
    /// Preserve exact WebP colors instead of using quality 90. Requires .webp output.
    #[arg(long)]
    lossless: bool,
    /// Destination .svg, .png or .webp file.
    #[arg(short, long)]
    output: PathBuf,
    /// Write JSON canvas dimensions and crop origin for fixed-canvas reconstruction.
    #[arg(long, value_name = "PATH")]
    metadata: Option<PathBuf>,
    /// JSON scene settings; explicit command-line flags take precedence.
    #[arg(long)]
    scene: Option<PathBuf>,
    /// Render canvas width in pixels, before trimming; default 800.
    #[arg(long)]
    width: Option<u32>,
    /// Render canvas height in pixels, before trimming; default 800.
    #[arg(long)]
    height: Option<u32>,
    /// Print resolution in pixels per inch; default 300, without resampling.
    #[arg(long)]
    dpi: Option<u32>,
    #[arg(long)]
    model: Option<i32>,
    #[arg(long)]
    assembly: Option<String>,
    /// Override scene background; transparent is the default without a scene color.
    #[arg(long, value_enum)]
    background: Option<Background>,
    /// Select Goodsell with adaptive borders, overriding a reference scene.
    #[arg(long, conflicts_with = "reference_outlines")]
    adaptive_outlines: bool,
    /// Select Goodsell with the original outline kernels.
    #[arg(long)]
    reference_outlines: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Background {
    Transparent,
    White,
    Black,
}

#[derive(Clone, Copy, ValueEnum, PartialEq)]
enum Style {
    Vector,
    Goodsell,
}

impl Arguments {
    fn rendering(&self) -> Result<(RenderStyle, bool), Error> {
        let svg = match self
            .output
            .extension()
            .and_then(|x| x.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("png" | "svg") if self.lossless => {
                return Err(Error::Settings("--lossless requires WebP output".into()));
            }
            Some("svg") => true,
            Some("png" | "webp") => false,
            _ => {
                return Err(Error::Settings(
                    "output filename must end in .svg, .png or .webp".into(),
                ));
            }
        };
        let raster_flags = self.reference_outlines || self.adaptive_outlines;
        if raster_flags && self.style == Some(Style::Vector) {
            return Err(Error::Settings(
                "adaptive and reference outline flags require --style goodsell".into(),
            ));
        }
        if self.keep_hidden && !svg {
            return Err(Error::Settings("--keep-hidden requires SVG output".into()));
        }
        let style = if raster_flags || self.style == Some(Style::Goodsell) {
            if svg || self.lighting.is_some() || self.outlines.is_some() {
                return Err(Error::Settings(
                    "SVG output, --lighting and --outlines require --style vector".into(),
                ));
            }
            RenderStyle::Goodsell
        } else {
            RenderStyle::Vector(VectorOptions {
                lighting: self.lighting.unwrap_or_default(),
                outlines: self.outlines.unwrap_or_default(),
                keep_hidden: self.keep_hidden,
            })
        };
        Ok((style, svg))
    }
}

pub fn run() -> Result<(), Error> {
    let arguments = Arguments::parse();
    if let Some(input) = &arguments.input {
        protect_input(&arguments.output, input)?;
    }
    if let Some(path) = &arguments.scene {
        protect_input(&arguments.output, path)?;
    }
    if let Some(metadata) = &arguments.metadata {
        // ASVS 2.2.1: output destinations must not overwrite structural or scene inputs.
        for input in [&arguments.input, &arguments.scene].into_iter().flatten() {
            protect_input(metadata, input)?;
        }
        protect_input(metadata, &arguments.output)?;
    }
    let (style, svg) = arguments.rendering()?;
    let mut settings = match &arguments.scene {
        Some(path) => {
            let text = fs::read_to_string(path).map_err(|source| Error::Io {
                path: path.clone(),
                source,
            })?;
            serde_json::from_str::<SceneSettings>(&text)
                .map_err(|error| Error::Settings(format!("{}: {error}", path.display())))?
        }
        None => SceneSettings::default(),
    };
    if let Some(width) = arguments.width {
        settings.width = width;
    }
    if let Some(height) = arguments.height {
        settings.height = height;
    }
    if let Some(dpi) = arguments.dpi {
        settings.dpi = dpi;
    }
    if let Some(model) = arguments.model {
        settings.model = Some(model);
    }
    if let Some(assembly) = arguments.assembly {
        settings.assembly = Some(assembly);
    }
    if let Some(background) = arguments.background {
        settings.background = match background {
            Background::Transparent => None,
            Background::White => Some([1.0; 3]),
            Background::Black => Some([0.0; 3]),
        };
    }
    if arguments.adaptive_outlines {
        settings.outlines.adaptive = true;
    } else if arguments.reference_outlines {
        settings.outlines.adaptive = false;
    }
    settings.validate()?;
    let structure = match (&arguments.input, &arguments.pdb) {
        (Some(input), None) => oxillustrate::load_structure(input)?,
        (None, Some(id)) => oxillustrate::load_pdb(id)?,
        _ => return Err(Error::Selection("provide a local input or --pdb ID".into())),
    };
    let scene = oxillustrate::prepare_scene(&structure, &settings)?;
    for diagnostic in &scene.diagnostics {
        eprintln!("illustrate: {diagnostic}");
    }
    let ([width, height], crop_origin) = match style {
        RenderStyle::Vector(options) if svg => {
            let drawing = oxillustrate::render_svg(&scene, options)?;
            drawing.save(&arguments.output)?;
            (drawing.dimensions(), drawing.crop_origin())
        }
        _ => {
            let (image, origin) = style.render_with_bounds(&scene)?;
            if arguments.lossless {
                image.save_webp_lossless(&arguments.output)?;
            } else {
                image.save(&arguments.output)?;
            }
            ([image.width, image.height], origin)
        }
    };
    if let Some(path) = &arguments.metadata {
        let metadata = serde_json::json!({
            "canvas": [scene.width, scene.height],
            "crop_origin": crop_origin,
        });
        fs::write(path, format!("{metadata}\n")).map_err(|source| Error::Io {
            path: path.clone(),
            source,
        })?;
    }
    if svg {
        eprintln!("illustrate: {width} x {height} SVG units");
    } else {
        eprintln!(
            "illustrate: {width} x {height} pixels at {} dpi; print size {:.2} x {:.2} inches",
            scene.dpi,
            f64::from(width) / f64::from(scene.dpi),
            f64::from(height) / f64::from(scene.dpi)
        );
    }
    Ok(())
}

fn protect_input(output: &Path, input: &Path) -> Result<(), Error> {
    let canonical_input = canonical_destination(input).map_err(|source| Error::Io {
        path: input.to_owned(),
        source,
    })?;
    match canonical_destination(output) {
        Ok(canonical_output) if canonical_output == canonical_input => {
            Err(Error::Settings(format!(
                "output {} would overwrite input {}; choose a different output path",
                output.display(),
                input.display()
            )))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(Error::Io {
            path: output.to_owned(),
            source,
        }),
    }
}

fn canonical_destination(path: &Path) -> std::io::Result<PathBuf> {
    fs::canonicalize(path).or_else(|error| {
        if error.kind() != std::io::ErrorKind::NotFound {
            return Err(error);
        }
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        Ok(fs::canonicalize(parent)?.join(path.file_name().unwrap_or_default()))
    })
}
