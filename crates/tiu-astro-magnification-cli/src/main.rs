//! Kommandozeile von TIU Astro Magnification: dieselbe Rechnung wie die Oberfläche.

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};
use tiu_astro_magnification_core::job::format_angle;
use tiu_astro_magnification_core::optics::Sampling;
use tiu_astro_magnification_core::setup::parse_number;
use tiu_astro_magnification_core::{
    Distance, Object, Sensor, Setup, Video, calculate, sensor, video,
};

#[derive(Parser)]
#[command(
    name = "tiu-astro-magnification",
    version,
    about = "Field of view, magnification and object size for astrophotography"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Calculate field of view, magnification and object size
    Calc(Calc),
    /// List built-in sensor and video formats
    Sensors,
    /// List objects and their apparent diameters
    Objects,
}

#[derive(Args)]
struct Calc {
    /// Setup file (TOML) as the starting point
    #[arg(long)]
    setup: Option<std::path::PathBuf>,
    /// Focal length in mm
    #[arg(long, value_parser = number)]
    focal: Option<f64>,
    /// Aperture (diameter) in mm
    #[arg(long, value_parser = number)]
    aperture: Option<f64>,
    /// Barlow lens or reducer factor, 1 = none
    #[arg(long, value_parser = number)]
    barlow: Option<f64>,
    /// Sensor format (see `sensors`) or WIDTHxHEIGHT in mm
    #[arg(long, value_parser = parse_sensor)]
    sensor: Option<Sensor>,
    /// Pixels across the sensor width, 0 = unknown
    #[arg(long)]
    pixels: Option<u32>,
    /// Video format (4k, 1080p, 720p, svga, vga, open-gate); assumes full sensor readout
    #[arg(long, value_parser = parse_video)]
    video: Option<VideoArg>,
    /// Video width in pixels for open-gate; the height follows the sensor
    #[arg(long)]
    video_width: Option<u32>,
    /// sun, moon, mercury … pluto
    #[arg(long, value_parser = parse_object)]
    object: Option<Object>,
    /// nearest, average or farthest
    #[arg(long, value_parser = parse_distance)]
    distance: Option<Distance>,
    /// Print the result as JSON
    #[arg(long)]
    json: bool,
}

fn number(s: &str) -> Result<f64, String> {
    parse_number(s).ok_or_else(|| format!("not a number: {s}"))
}

fn parse_sensor(s: &str) -> Result<Sensor, String> {
    if let Some(f) = sensor::find(s) {
        return Ok(f.sensor);
    }
    let (w, h) = s
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("unknown sensor: {s}"))?;
    Ok(Sensor::new(number(w)?, number(h)?))
}

#[derive(Clone, Copy)]
enum VideoArg {
    Format(Video),
    OpenGate,
}

fn parse_video(s: &str) -> Result<VideoArg, String> {
    if s.eq_ignore_ascii_case("open-gate") {
        return Ok(VideoArg::OpenGate);
    }
    video::find(s)
        .map(VideoArg::Format)
        .ok_or_else(|| format!("unknown video format: {s}"))
}

fn parse_object(s: &str) -> Result<Object, String> {
    Object::ALL
        .into_iter()
        .find(|o| o.name().eq_ignore_ascii_case(s))
        .ok_or_else(|| format!("unknown object: {s}"))
}

fn parse_distance(s: &str) -> Result<Distance, String> {
    match s.to_ascii_lowercase().as_str() {
        "nearest" => Ok(Distance::Nearest),
        "average" => Ok(Distance::Average),
        "farthest" => Ok(Distance::Farthest),
        _ => Err(format!("unknown distance: {s}")),
    }
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Calc(a) => calc(a),
        Command::Sensors => {
            println!("Sensors (width × height in mm):");
            for f in sensor::FORMATS {
                println!(
                    "  {:<11} {:>5} × {:<5} {}",
                    f.key, f.sensor.width_mm, f.sensor.height_mm, f.name
                );
            }
            println!("Video formats:");
            for (key, name, _) in video::FORMATS {
                println!("  {key:<11} {name}");
            }
            println!("  open-gate   whole sensor; height follows the sensor, see --video-width");
            Ok(())
        }
        Command::Objects => {
            println!("Apparent diameter in arc seconds (farthest / average / nearest):");
            for o in Object::ALL {
                println!(
                    "  {:<8} {:>8.2} {:>8.2} {:>8.2}",
                    o.name(),
                    o.diameter_arcsec(Distance::Farthest),
                    o.diameter_arcsec(Distance::Average),
                    o.diameter_arcsec(Distance::Nearest)
                );
            }
            Ok(())
        }
    }
}

fn calc(a: Calc) -> Result<()> {
    let mut s = match &a.setup {
        Some(p) => {
            let text = std::fs::read_to_string(p)
                .with_context(|| format!("cannot read {}", p.display()))?;
            Setup::from_toml(&text)?
        }
        None => Setup::default(),
    };
    s.focal_mm = a.focal.unwrap_or(s.focal_mm);
    s.aperture_mm = a.aperture.unwrap_or(s.aperture_mm);
    s.barlow = a.barlow.unwrap_or(s.barlow);
    s.sensor = a.sensor.unwrap_or(s.sensor);
    if let Some(n) = a.pixels {
        s.sensor_pixels = (n > 0).then_some(n);
    }
    match a.video {
        Some(VideoArg::Format(v)) => (s.video, s.open_gate) = (v, false),
        Some(VideoArg::OpenGate) => s.open_gate = true,
        None => {}
    }
    if let Some(w) = a.video_width {
        if !s.open_gate {
            bail!("--video-width needs --video open-gate");
        }
        s.video.width = w;
    }
    s.object = a.object.unwrap_or(s.object);
    s.distance = a.distance.unwrap_or(s.distance);
    let r = match calculate(&s) {
        Ok(r) => r,
        Err(e) => bail!(e),
    };
    if a.json {
        println!("{}", serde_json::to_string_pretty(&r)?);
        return Ok(());
    }
    let angle = |d| {
        let (v, u) = format_angle(d);
        format!("{v:.2}{u}")
    };
    let row = |k: &str, v: String| println!("{k:<28}{v}");
    row(
        "Effective focal length",
        format!("{:.0} mm", r.effective_focal_mm),
    );
    row("Focal ratio", format!("f/{:.1}", r.f_ratio));
    row("Crop factor", format!("{:.2}", r.crop));
    row(
        "35 mm equivalent",
        format!("{:.0} mm", r.equivalent_focal_mm),
    );
    row(
        "Magnification (vs. 50 mm)",
        format!("{:.1}×", r.magnification),
    );
    row(
        "Max. useful magnification",
        format!("{:.0}×", r.max_useful_magnification),
    );
    row(
        "Field of view",
        format!(
            "{} × {}",
            angle(r.field_width_deg),
            angle(r.field_height_deg)
        ),
    );
    let mode = if s.open_gate { "open gate, " } else { "" };
    row(
        "Video",
        format!(
            "{mode}{} × {} px (assumes full sensor readout)",
            r.video.width, r.video.height
        ),
    );
    row(
        "Resolution limit (Dawes)",
        format!("{:.2}″", r.dawes_limit_arcsec),
    );
    row(
        s.object.name(),
        format!(
            "{:.2}″, {:.3} mm on the sensor",
            r.object_diameter_arcsec, r.object_on_sensor_mm
        ),
    );
    row(
        "  in the video",
        format!(
            "{:.1} px diameter, {:.0} px area",
            r.object_video_px, r.object_video_area_px
        ),
    );
    if let Some(p) = &r.pixels {
        row(
            "  on the photo sensor",
            format!("{:.1} px diameter", p.object_px),
        );
        row("Pixel size", format!("{:.2} µm", p.pitch_um));
        row("Image scale", format!("{:.2}″/px", p.scale_arcsec));
        let verdict = match p.sampling {
            Sampling::Under => "undersampled",
            Sampling::Good => "well sampled",
            Sampling::Over => "oversampled",
        };
        row(
            "Sampling",
            format!(
                "{:.2} px per resolution limit, {verdict}",
                p.per_dawes_limit
            ),
        );
    }
    if s.object == Object::Sun {
        println!(
            "\nWARNING: never point optics at the Sun without a certified solar filter on the front."
        );
    }
    Ok(())
}
