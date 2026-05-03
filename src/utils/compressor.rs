use anyhow::Context;
use chrono::Local;
use flate2::read::ZlibDecoder;
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageBuffer};
use lopdf::{Document, Object, Stream};
use std::fs;
use std::io::Read;

pub struct Compressor;

impl Compressor {
    /// Compresses a PDF file.
    pub fn compress(path: String, percentage: f32) -> anyhow::Result<String> {
        if !(0.0..=1.0).contains(&percentage) {
            anyhow::bail!("Percentage must be between 0 and 1");
        }

        let mut doc = Document::load(&path)?;
        Self::recompress_images(&mut doc, percentage)?;
        doc.compress();
        doc.prune_objects();
        doc.renumber_objects();

        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let dir = "dist/compressor";
        fs::create_dir_all(dir)?;
        let output_path = format!("{}/{}.pdf", dir, timestamp);

        doc.save(&output_path)?;

        Ok(output_path)
    }

    fn recompress_images(doc: &mut Document, percentage: f32) -> anyhow::Result<usize> {
        let quality = Self::jpeg_quality(percentage);
        let scale = percentage.clamp(0.1, 1.0);
        let mut changed = 0;

        for object in doc.objects.values_mut() {
            let Object::Stream(stream) = object else {
                continue;
            };

            if !Self::is_image_stream(stream) {
                continue;
            }

            let Some(image) = Self::decode_image_stream(stream)? else {
                continue;
            };

            let resized = Self::resize_image(image, scale);
            let jpeg = Self::encode_jpeg(&resized, quality)?;
            if jpeg.len() >= stream.content.len() {
                continue;
            }

            let (width, height) = resized.dimensions();
            stream.set_content(jpeg);
            stream
                .dict
                .set("Filter", Object::Name(b"DCTDecode".to_vec()));
            stream
                .dict
                .set("ColorSpace", Object::Name(b"DeviceRGB".to_vec()));
            stream.dict.set("BitsPerComponent", 8);
            stream.dict.set("Width", width as i64);
            stream.dict.set("Height", height as i64);
            stream.dict.remove(b"DecodeParms");
            stream.dict.remove(b"SMask");
            stream.dict.remove(b"Mask");
            changed += 1;
        }

        Ok(changed)
    }

    fn jpeg_quality(percentage: f32) -> u8 {
        (10.0 + percentage.clamp(0.0, 1.0) * 85.0).round() as u8
    }

    fn is_image_stream(stream: &Stream) -> bool {
        stream
            .dict
            .get(b"Subtype")
            .and_then(Object::as_name_str)
            .ok()
            == Some("Image")
    }

    fn decode_image_stream(stream: &Stream) -> anyhow::Result<Option<DynamicImage>> {
        let filters = Self::filter_names(stream)?;

        if filters.iter().any(|filter| filter == "DCTDecode") {
            return image::load_from_memory(&stream.content)
                .map(Some)
                .context("Failed to decode embedded JPEG image");
        }

        if filters
            .iter()
            .any(|filter| filter != "FlateDecode" && filter != "Fl")
        {
            return Ok(None);
        }

        let width = Self::dict_i64(stream, b"Width")? as u32;
        let height = Self::dict_i64(stream, b"Height")? as u32;
        let bits = Self::dict_i64(stream, b"BitsPerComponent").unwrap_or(8);
        if bits != 8 {
            return Ok(None);
        }

        let data = if filters.is_empty() {
            stream.content.clone()
        } else {
            Self::decode_flate(&stream.content)?
        };

        let color_space = stream
            .dict
            .get(b"ColorSpace")
            .and_then(Object::as_name_str)
            .unwrap_or("DeviceRGB");

        match color_space {
            "DeviceRGB" => {
                let Some(buffer) = ImageBuffer::from_raw(width, height, data) else {
                    return Ok(None);
                };
                Ok(Some(DynamicImage::ImageRgb8(buffer)))
            }
            "DeviceGray" => {
                let Some(buffer) = ImageBuffer::from_raw(width, height, data) else {
                    return Ok(None);
                };
                Ok(Some(DynamicImage::ImageLuma8(buffer)))
            }
            _ => Ok(None),
        }
    }

    fn filter_names(stream: &Stream) -> anyhow::Result<Vec<String>> {
        let Ok(filter) = stream.dict.get(b"Filter") else {
            return Ok(Vec::new());
        };

        if let Ok(name) = filter.as_name_str() {
            return Ok(vec![name.to_string()]);
        }

        if let Ok(filters) = filter.as_array() {
            return filters
                .iter()
                .map(|item| {
                    item.as_name_str()
                        .map(str::to_string)
                        .context("Invalid image filter entry")
                })
                .collect();
        }

        Ok(Vec::new())
    }

    fn dict_i64(stream: &Stream, key: &[u8]) -> anyhow::Result<i64> {
        stream
            .dict
            .get(key)
            .and_then(Object::as_i64)
            .with_context(|| format!("Missing or invalid image dictionary key {:?}", key))
    }

    fn decode_flate(content: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut decoder = ZlibDecoder::new(content);
        let mut output = Vec::new();
        decoder.read_to_end(&mut output)?;
        Ok(output)
    }

    fn resize_image(image: DynamicImage, scale: f32) -> DynamicImage {
        if scale >= 0.999 {
            return image;
        }

        let (width, height) = image.dimensions();
        let target_width = ((width as f32 * scale).round() as u32).max(1);
        let target_height = ((height as f32 * scale).round() as u32).max(1);

        if target_width >= width && target_height >= height {
            image
        } else {
            image.resize(target_width, target_height, FilterType::Triangle)
        }
    }

    fn encode_jpeg(image: &DynamicImage, quality: u8) -> anyhow::Result<Vec<u8>> {
        let rgb = image.to_rgb8();
        let mut output = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut output, quality);
        encoder.encode_image(&DynamicImage::ImageRgb8(rgb))?;
        Ok(output)
    }
}
