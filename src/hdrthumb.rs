// SPDX-License-Identifier: GPL-3.0-or-later
//! A small picture of a Radiance `.hdr` without decoding all of it: the rows are read one after the other and only
//! the pixels the picture needs are kept. A 14000 × 7000 HDRI would take more than a gigabyte decoded whole.
//!
//! The light is brought to a picture with Reinhard (x / (1 + x)) and the gamma of a screen.

use image::RgbImage;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

/// The size of a picture side, never larger than the image.
fn steps(full: usize, side: usize) -> Vec<usize> {
    let n = side.clamp(1, full.max(1));
    (0..n).map(|i| i * full / n).collect()
}

fn tone(v: f32) -> u8 {
    let x = v.max(0.0);
    let mapped = (x / (1.0 + x)).powf(1.0 / 2.2);
    (mapped * 255.0).round().clamp(0.0, 255.0) as u8
}

fn rgb(p: [u8; 4]) -> [u8; 3] {
    if p[3] == 0 {
        return [0, 0, 0];
    }
    let f = 2f32.powi(i32::from(p[3]) - 136);
    [tone(f32::from(p[0]) * f), tone(f32::from(p[1]) * f), tone(f32::from(p[2]) * f)]
}

/// One row of pixels: the run-length kind of 1991 ("2 2 hi lo"), or plain pixels.
fn read_row(reader: &mut impl Read, width: usize, row: &mut Vec<[u8; 4]>) -> Option<()> {
    row.clear();
    let mut head = [0u8; 4];
    reader.read_exact(&mut head).ok()?;
    let rle = (8..0x8000).contains(&width) && head[0] == 2 && head[1] == 2 && head[2] & 0x80 == 0;
    if !rle {
        row.push(head);
        for _ in 1..width {
            let mut p = [0u8; 4];
            reader.read_exact(&mut p).ok()?;
            row.push(p);
        }
        return Some(());
    }
    if (usize::from(head[2]) << 8 | usize::from(head[3])) != width {
        return None;
    }
    row.resize(width, [0; 4]);
    for channel in 0..4 {
        let mut x = 0;
        while x < width {
            let mut count = [0u8; 1];
            reader.read_exact(&mut count).ok()?;
            let count = usize::from(count[0]);
            if count > 128 {
                let run = count - 128;
                let mut value = [0u8; 1];
                reader.read_exact(&mut value).ok()?;
                for p in row.get_mut(x..x + run)? {
                    p[channel] = value[0];
                }
                x += run;
            } else {
                if count == 0 {
                    return None;
                }
                let mut values = vec![0u8; count];
                reader.read_exact(&mut values).ok()?;
                for (p, v) in row.get_mut(x..x + count)?.iter_mut().zip(values) {
                    p[channel] = v;
                }
                x += count;
            }
        }
    }
    Some(())
}

/// A picture of the HDRI no larger than `side` on its longer side; `None` when it is not a `.hdr` it can read.
pub fn thumbnail(path: &Path, side: u32) -> Option<RgbImage> {
    let mut reader = BufReader::with_capacity(1 << 20, std::fs::File::open(path).ok()?);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    if !line.starts_with("#?") {
        return None;
    }
    // the header ends with an empty line; then "-Y height +X width"
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line.trim().is_empty() {
            break;
        }
        if line.starts_with("FORMAT=") && !line.contains("32-bit_rle_rgbe") {
            return None;
        }
    }
    line.clear();
    reader.read_line(&mut line).ok()?;
    let parts: Vec<&str> = line.split_whitespace().collect();
    let [y_sign, height, x_sign, width] = parts[..] else { return None };
    if y_sign != "-Y" || x_sign != "+X" {
        return None; // other orientations are rare
    }
    let (width, height): (usize, usize) = (width.parse().ok()?, height.parse().ok()?);
    if width == 0 || height == 0 || width > 1 << 17 || height > 1 << 17 {
        return None;
    }
    let side = side as usize;
    let (out_w, out_h) = if width >= height { (side, (side * height / width).max(1)) } else { ((side * width / height).max(1), side) };
    let cols = steps(width, out_w);
    let rows = steps(height, out_h);
    let mut picture = RgbImage::new(u32::try_from(cols.len()).ok()?, u32::try_from(rows.len()).ok()?);
    let mut row = Vec::with_capacity(width);
    let mut next = 0;
    for y in 0..height {
        read_row(&mut reader, width, &mut row)?;
        while next < rows.len() && rows[next] == y {
            for (x, &col) in cols.iter().enumerate() {
                picture.put_pixel(x as u32, next as u32, image::Rgb(rgb(row[col])));
            }
            next += 1;
        }
        if next == rows.len() {
            break;
        }
    }
    Some(picture)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(name: &str, rows: &[Vec<u8>], width: usize, height: usize) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("openlibrary-hdr-{}-{name}.hdr", std::process::id()));
        let mut bytes = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {height} +X {width}\n").into_bytes();
        for r in rows {
            bytes.extend(r);
        }
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn plain_pixels_are_read_and_toned() {
        // 2 × 2: black, white (1.0), a bright red, and blue
        let one = [128, 128, 128, 129]; // 128 * 2^(129-136) = 1.0
        let row1 = [[0, 0, 0, 0], one].concat();
        let row2 = [[255, 0, 0, 133], [0, 0, 128, 129]].concat();
        let path = write("plain", &[row1, row2], 2, 2);
        let img = thumbnail(&path, 64).unwrap();
        assert_eq!(img.dimensions(), (2, 2));
        assert_eq!(img.get_pixel(0, 0).0, [0, 0, 0]);
        assert_eq!(img.get_pixel(1, 0).0, [186, 186, 186]); // 1.0 is half the way, with the gamma of a screen
        assert!(img.get_pixel(0, 1).0[0] > 240); // very bright, not cut flat
        assert_eq!(img.get_pixel(1, 1).0, [0, 0, 186]);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn run_length_rows_are_read_and_the_picture_is_small() {
        // 16 × 4, each row: one value per channel, repeated (runs of 16)
        let width = 16;
        let row: Vec<u8> = [2u8, 2, 0, 16].into_iter().chain([128 + 16, 128, 128 + 16, 0, 128 + 16, 0, 128 + 16, 129]).collect();
        let path = write("rle", &[row.clone(), row.clone(), row.clone(), row], width, 4);
        let img = thumbnail(&path, 8).unwrap();
        assert_eq!(img.dimensions(), (8, 2));
        assert!(img.pixels().all(|p| p.0 == [186, 0, 0]));
        assert!(thumbnail(&path, 1000).is_some_and(|i| i.dimensions() == (16, 4))); // never larger than the image
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn what_is_not_an_hdr_has_no_picture() {
        let path = std::env::temp_dir().join(format!("openlibrary-hdr-{}-bad.hdr", std::process::id()));
        std::fs::write(&path, b"not an image").unwrap();
        assert!(thumbnail(&path, 64).is_none());
        std::fs::remove_file(path).unwrap();
    }
}
