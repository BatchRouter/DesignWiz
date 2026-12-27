//! Keeps a picture of the app's own window, as `egui::Event::Screenshot`
//! gives it.

use std::{fs, io, path::Path};

/// Writes `image` to `path` as a PNG, with the folders it lies in. A file that
/// is already there is replaced, and every failure to write is returned.
pub fn save_screenshot(path: impl AsRef<Path>, image: &egui::ColorImage) -> io::Result<()> {
    let path = path.as_ref();
    let mut encoded = Vec::new();
    let mut encoder = png::Encoder::new(&mut encoded, image.width() as u32, image.height() as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    let pixels: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_array())
        .collect();
    writer.write_image_data(&pixels).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)?;

    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, encoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, ColorImage};

    #[test]
    fn the_picture_reads_back_and_failures_are_told() {
        let folder = std::env::temp_dir().join(format!("wiz-screenshot-{}", std::process::id()));
        let path = folder.join("deeper").join("shot.png");
        let mut image = ColorImage::filled([2, 1], Color32::RED);
        image.pixels[1] = Color32::BLUE;
        save_screenshot(&path, &image).expect("saved");
        save_screenshot(&path, &image).expect("replaced");

        let file = io::BufReader::new(fs::File::open(&path).expect("there"));
        let mut reader = png::Decoder::new(file).read_info().expect("a picture");
        let mut pixels = vec![0; reader.output_buffer_size().expect("a size")];
        let info = reader.next_frame(&mut pixels).expect("its pixels");
        assert_eq!((info.width, info.height), (2, 1));
        assert_eq!(pixels, [255, 0, 0, 255, 0, 0, 255, 255]);

        // A folder stands where the file should go.
        assert!(save_screenshot(&folder, &image).is_err());
        fs::remove_dir_all(&folder).expect("gone");
    }
}
