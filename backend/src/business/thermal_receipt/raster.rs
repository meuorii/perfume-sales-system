//! Rasterize the same measured page marks used by the PDF renderer.
use super::{
    CANVAS_HEIGHT, LOGO, LOGO_PIXELS, LOGO_SIZE, LOGO_TOP, Layout, MAX_CONTENT, Mark,
    PAGE_EXTRA_HEIGHT, Page, SIDE_MARGIN, WIDTH as CONTENT_WIDTH, plan, text_style,
};
use crate::{business::receipts::Receipt, error::ApiError};
use image::{DynamicImage, GrayImage, ImageFormat, Luma, imageops::FilterType};
use std::io::Cursor;

const DPI: f32 = 300.0;
const PX_PER_MM: f32 = DPI / 25.4;
const WIDTH: u32 = 945; // 80 mm at 300 DPI
const PAGES_PER_PART: usize = 4;

fn pixels(mm: f64) -> u32 {
    (mm as f32 * PX_PER_MM).round() as u32
}

fn draw_page(
    image: &mut GrayImage,
    top: u32,
    page: &Page,
    first: bool,
    layout: &Layout,
) -> Result<(), ApiError> {
    if first {
        let logo = GrayImage::from_raw(LOGO_PIXELS as u32, LOGO_PIXELS as u32, LOGO.to_vec())
            .ok_or_else(ApiError::internal)?;
        let size = pixels(LOGO_SIZE);
        let logo = image::imageops::resize(&logo, size, size, FilterType::Lanczos3);
        image::imageops::overlay(
            image,
            &logo,
            i64::from(pixels((80.0 - LOGO_SIZE) / 2.0)),
            i64::from(top + pixels(LOGO_TOP)),
        );
    }
    for mark in &page.marks {
        match mark {
            Mark::Rule { y } => {
                let y = top + pixels(5.0 + y);
                let mut x = 0.0_f64;
                while x < CONTENT_WIDTH {
                    for py in y..y + pixels(0.25).max(1) {
                        for px in pixels(SIDE_MARGIN + x)
                            ..pixels(SIDE_MARGIN + (x + 1.5).min(CONTENT_WIDTH))
                        {
                            if px < image.width() && py < image.height() {
                                image.put_pixel(px, py, Luma([0]));
                            }
                        }
                    }
                    x += 2.5;
                }
            }
            Mark::Text {
                x,
                y,
                text,
                size,
                bold,
            } => {
                let style = text_style(*size, *bold);
                let font_ref = style.font(&layout.fonts);
                let font = layout.fonts.get_rt_font(font_ref);
                let metrics = font.v_metrics_unscaled();
                let ratio = (metrics.ascent - metrics.descent) / f32::from(font.units_per_em());
                let scale = rusttype::Scale::uniform(f32::from(*size) * DPI / 72.0 * ratio);
                // Match genpdf's baseline, which uses the font's full glyph height.
                let baseline =
                    (5.0 + *y as f32) * PX_PER_MM + f32::from(*size) * DPI / 72.0 * ratio;
                let origin =
                    rusttype::point((SIDE_MARGIN as f32 + *x as f32) * PX_PER_MM, baseline);
                for glyph in font.layout(text, scale, origin) {
                    if let Some(bounds) = glyph.pixel_bounding_box() {
                        glyph.draw(|gx, gy, coverage| {
                            let px = bounds.min.x + gx as i32;
                            let py = i64::from(top) + i64::from(bounds.min.y) + i64::from(gy);
                            if px >= 0
                                && py >= 0
                                && (px as u32) < image.width()
                                && (py as u32) < image.height()
                            {
                                let pixel = image.get_pixel_mut(px as u32, py as u32);
                                pixel.0[0] = pixel.0[0].min((255.0 * (1.0 - coverage)) as u8);
                            }
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

// Four pages are at most about 11,300 pixels high and 11 MB in grayscale.
pub(in crate::business) fn render_png(
    receipt: &Receipt,
    part: usize,
) -> Result<(Vec<u8>, usize), ApiError> {
    let pages = plan(receipt)?;
    let parts = pages.len().div_ceil(PAGES_PER_PART);
    if part == 0 || part > parts {
        return Err(crate::business::common::invalid());
    }
    let start = (part - 1) * PAGES_PER_PART;
    let selected = &pages[start..pages.len().min(start + PAGES_PER_PART)];
    let heights: Vec<u32> = selected
        .iter()
        .map(|p| pixels(p.height + PAGE_EXTRA_HEIGHT))
        .collect();
    let height: u32 = heights.iter().sum();
    if height > pixels((MAX_CONTENT + PAGE_EXTRA_HEIGHT).min(CANVAS_HEIGHT) * PAGES_PER_PART as f64)
    {
        return Err(ApiError::internal());
    }
    let layout = Layout::new()?;
    let mut image = GrayImage::from_pixel(WIDTH, height, Luma([255]));
    let mut top = 0;
    for (index, (page, page_height)) in selected.iter().zip(heights).enumerate() {
        draw_page(&mut image, top, page, start + index == 0, &layout)?;
        top += page_height;
    }
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageLuma8(image)
        .write_to(&mut out, ImageFormat::Png)
        .map_err(|_| ApiError::internal())?;
    let mut bytes = out.into_inner();
    // PNG pHYs records 300 DPI for applications that honor physical dimensions.
    let mut chunk = b"pHYs".to_vec();
    chunk.extend_from_slice(&11811u32.to_be_bytes());
    chunk.extend_from_slice(&11811u32.to_be_bytes());
    chunk.push(1);
    let mut crc = !0u32;
    for byte in &chunk {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb88320 & (0u32.wrapping_sub(crc & 1)));
        }
    }
    let mut encoded = 9u32.to_be_bytes().to_vec();
    encoded.extend_from_slice(&chunk);
    encoded.extend_from_slice(&(!crc).to_be_bytes());
    bytes.splice(33..33, encoded);
    Ok((bytes, parts))
}
