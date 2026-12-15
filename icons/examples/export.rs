//! Write a Windows ICO for each catalog entry with PNG frames at common sizes.

#[cfg(feature = "raster")]
use std::{fs, io};

#[cfg(feature = "raster")]
const FRAME_SIZES: [u32; 10] = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];

#[cfg(feature = "raster")]
fn render_ico(id: &str) -> io::Result<Vec<u8>> {
    let mut directory = Vec::new();
    let mut images = Vec::new();
    directory.extend_from_slice(&0u16.to_le_bytes()); // Reserved
    directory.extend_from_slice(&1u16.to_le_bytes()); // Icon resource
    directory.extend_from_slice(&(FRAME_SIZES.len() as u16).to_le_bytes());

    let directory_size = 6 + FRAME_SIZES.len() * 16;
    for size in FRAME_SIZES {
        let png = wiz_icons::render(id, size)
            .ok_or_else(|| io::Error::other(format!("Cannot render {id} at {size} pixels")))?
            .encode_png()
            .map_err(|error| {
                io::Error::other(format!("Cannot encode {id} at {size} pixels: {error}"))
            })?;

        let dimension = u8::try_from(size).unwrap_or(0); // ICO uses 0 to represent 256.
        directory.extend_from_slice(&[dimension, dimension, 0, 0]);
        directory.extend_from_slice(&1u16.to_le_bytes()); // Color planes
        directory.extend_from_slice(&32u16.to_le_bytes()); // Bits per pixel
        directory.extend_from_slice(&(png.len() as u32).to_le_bytes());
        directory.extend_from_slice(&((directory_size + images.len()) as u32).to_le_bytes());
        images.extend_from_slice(&png);
    }

    directory.extend_from_slice(&images);
    Ok(directory)
}

#[cfg(feature = "raster")]
fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let (Some(output), None) = (args.next(), args.next()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Usage: export <output-directory>",
        ));
    };
    let output = std::path::PathBuf::from(output);
    fs::create_dir_all(&output)?;
    for &id in wiz_icons::ICONS {
        fs::write(output.join(format!("{id}.ico")), render_ico(id)?)?;
    }
    Ok(())
}

#[cfg(not(feature = "raster"))]
fn main() -> std::process::ExitCode {
    eprintln!("Run this example with --features raster to export Windows icons.");
    std::process::ExitCode::FAILURE
}
