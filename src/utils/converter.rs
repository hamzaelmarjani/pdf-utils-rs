use ::image::GenericImageView;
use chrono::Local;
use printpdf::*;
use std::fs;
use std::io::BufWriter;
use std::path::Path;

pub struct Converter;

impl Converter {
    /// Converts a file to PDF.
    pub fn to_pdf(path_str: String) -> anyhow::Result<String> {
        let path = Path::new(&path_str);
        let extension = path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        let supported_formats = vec![
            "txt", "text", "png", "jpg", "jpeg", "html", "docx", "xls", "pptx", "ppsx", "potx",
        ];

        if !supported_formats.contains(&extension.as_str()) {
            anyhow::bail!("Unsupported format: {}", extension);
        }

        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let dir = "dist/converter";
        fs::create_dir_all(dir)?;
        let output_path = format!("{}/{}.pdf", dir, timestamp);

        match extension.as_str() {
            "txt" | "text" => Self::text_to_pdf(&path_str, &output_path)?,
            "png" | "jpg" | "jpeg" => Self::image_to_pdf(&path_str, &output_path)?,
            "html" => Self::html_to_pdf(&path_str, &output_path)?,
            "docx" | "xls" | "pptx" | "ppsx" | "potx" => {
                anyhow::bail!(
                    "Office format conversion ({}) is currently not implemented in this version due to lack of pure-rust renderers.",
                    extension
                );
            }
            _ => anyhow::bail!("Unsupported format: {}", extension),
        }

        Ok(output_path)
    }

    fn text_to_pdf(input: &str, output: &str) -> anyhow::Result<()> {
        let content = fs::read_to_string(input)?;
        let (doc, page1, layer1) =
            PdfDocument::new("Text Document", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;
        let current_layer = doc.get_page(page1).get_layer(layer1);

        let mut y = 280.0;
        for line in content.lines() {
            current_layer.use_text(line, 12.0, Mm(10.0), Mm(y), &font);
            y -= 15.0;
            if y < 10.0 {
                break;
            }
        }

        doc.save(&mut BufWriter::new(fs::File::create(output)?))?;
        Ok(())
    }

    fn image_to_pdf(input: &str, output: &str) -> anyhow::Result<()> {
        const IMAGE_DPI: f32 = 96.0;

        let img = ::image::open(input)?;
        let (width, height) = img.dimensions();

        let mm_width = width as f32 * 25.4 / IMAGE_DPI;
        let mm_height = height as f32 * 25.4 / IMAGE_DPI;

        let (doc, page1, layer1) =
            PdfDocument::new("Image Document", Mm(mm_width), Mm(mm_height), "Layer 1");
        let current_layer = doc.get_page(page1).get_layer(layer1);

        let extension = Path::new(input)
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let (image_data, image_filter) = if extension == "jpg" || extension == "jpeg" {
            (fs::read(input)?, Some(ImageFilter::DCT))
        } else {
            (img.to_rgb8().into_raw(), None)
        };

        let image_xobject = ImageXObject {
            width: Px(width as usize),
            height: Px(height as usize),
            color_space: ColorSpace::Rgb,
            bits_per_component: ColorBits::Bit8,
            interpolate: true,
            image_data,
            image_filter,
            smask: None,
            clipping_bbox: None,
        };

        let image = Image::from(image_xobject);

        image.add_to_layer(
            current_layer,
            ImageTransform {
                translate_x: Some(Mm(0.0)),
                translate_y: Some(Mm(0.0)),
                dpi: Some(IMAGE_DPI),
                ..Default::default()
            },
        );

        doc.save(&mut BufWriter::new(fs::File::create(output)?))?;
        Ok(())
    }

    fn html_to_pdf(input: &str, output: &str) -> anyhow::Result<()> {
        use headless_chrome::{Browser, LaunchOptions};

        let browser = Browser::new(LaunchOptions::default())?;
        let tab = browser.new_tab()?;

        let absolute_path = fs::canonicalize(input)?;
        let url = format!("file://{}", absolute_path.to_str().unwrap());

        tab.navigate_to(&url)?;
        tab.wait_until_navigated()?;

        let pdf_data = tab.print_to_pdf(None)?;
        fs::write(output, pdf_data)?;

        Ok(())
    }
}
