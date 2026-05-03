use anyhow::Context;
use chrono::Local;
use headless_chrome::protocol::cdp::Page;
use headless_chrome::{Browser, LaunchOptions};
use lopdf::{Document, Object};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

pub struct Reverser;

impl Reverser {
    /// Converts a PDF to another format.
    pub fn from_pdf(path_str: String, format: String) -> anyhow::Result<String> {
        let format = format.to_lowercase();
        let supported_formats = vec!["text", "png", "jpg", "jpeg", "html"];
        if !supported_formats.contains(&format.as_str()) {
            anyhow::bail!("Unsupported format: {}", format);
        }

        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let dir = "dist/reverser";
        fs::create_dir_all(dir)?;
        let output_path = format!("{}/{}.{}", dir, timestamp, format);

        match format.as_str() {
            "text" => Self::pdf_to_text(&path_str, &output_path)?,
            "html" => Self::pdf_to_html(&path_str, &output_path)?,
            "png" | "jpg" | "jpeg" => Self::pdf_to_image(&path_str, &output_path, &format)?,
            _ => anyhow::bail!("Unsupported format: {}", format),
        }

        Ok(output_path)
    }

    fn pdf_to_text(input: &str, output: &str) -> anyhow::Result<()> {
        let content = pdf_extract::extract_text(input)?;
        fs::write(output, content)?;
        Ok(())
    }

    fn pdf_to_html(input: &str, output: &str) -> anyhow::Result<()> {
        let content = pdf_extract::extract_text(input)?;
        let html_content = format!(
            "<html><body><pre>{}</pre></body></html>",
            Self::escape_html(&content)
        );
        fs::write(output, html_content)?;
        Ok(())
    }

    fn pdf_to_image(input: &str, output: &str, format: &str) -> anyhow::Result<()> {
        match Self::pdf_to_image_with_chrome(input, output, format) {
            Ok(()) => Ok(()),
            Err(chrome_error) => Self::pdf_to_image_with_native_tool(input, output, format)
                .with_context(|| {
                    format!(
                        "Chrome/Chromium rendering failed ({chrome_error}); native PDF rendering fallback also failed"
                    )
                }),
        }
    }

    fn pdf_to_image_with_chrome(input: &str, output: &str, format: &str) -> anyhow::Result<()> {
        let (width, height) = Self::first_page_viewport(input).unwrap_or((1200, 1600));
        let options = LaunchOptions::default_builder()
            .window_size(Some((width, height)))
            .sandbox(false)
            .build()
            .map_err(|err| anyhow::anyhow!(err.to_string()))?;
        let browser =
            Browser::new(options).context("Failed to launch Chrome/Chromium for PDF rendering")?;
        let tab = browser.new_tab()?;

        let url = format!(
            "{}#page=1&toolbar=0&navpanes=0&scrollbar=0&zoom=page-fit",
            Self::file_url(input)?
        );
        tab.navigate_to(&url)?;
        tab.wait_until_navigated()?;
        thread::sleep(Duration::from_millis(500));

        let screenshot_format = if format == "png" {
            Page::CaptureScreenshotFormatOption::Png
        } else {
            Page::CaptureScreenshotFormatOption::Jpeg
        };
        let quality = if format == "png" { None } else { Some(90) };
        let image_data = tab.capture_screenshot(screenshot_format, quality, None, true)?;
        fs::write(output, image_data)?;
        Ok(())
    }

    fn pdf_to_image_with_native_tool(
        input: &str,
        output: &str,
        format: &str,
    ) -> anyhow::Result<()> {
        let sips_format = if format == "png" { "png" } else { "jpeg" };
        if Self::run_command(
            "sips",
            &["-s", "format", sips_format, input, "--out", output],
        )? {
            return Ok(());
        }

        let first_page = format!("{input}[0]");
        if Self::run_command("magick", &[&first_page, output])? {
            return Ok(());
        }

        if Self::run_command("convert", &[&first_page, output])? {
            return Ok(());
        }

        anyhow::bail!(
            "No available PDF renderer found. Install Chrome/Chromium, macOS sips, or ImageMagick."
        );
    }

    fn run_command(program: &str, args: &[&str]) -> anyhow::Result<bool> {
        let output = match Command::new(program).args(args).output() {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.into()),
        };

        Ok(output.status.success())
    }

    fn first_page_viewport(input: &str) -> anyhow::Result<(u32, u32)> {
        let doc = Document::load(input)?;
        let pages = doc.get_pages();
        let first_page_id = pages
            .values()
            .next()
            .copied()
            .context("PDF does not contain any pages")?;
        let page = doc.get_object(first_page_id)?.as_dict()?;
        let media_box = page.get(b"MediaBox")?.as_array()?;
        if media_box.len() != 4 {
            anyhow::bail!("Invalid first-page MediaBox");
        }

        let x0 = Self::number(&media_box[0])?;
        let y0 = Self::number(&media_box[1])?;
        let x1 = Self::number(&media_box[2])?;
        let y1 = Self::number(&media_box[3])?;
        let width_points = (x1 - x0).abs().max(1.0);
        let height_points = (y1 - y0).abs().max(1.0);
        let scale = 144.0 / 72.0;
        let width = (width_points * scale).round().clamp(1.0, 2400.0) as u32;
        let height = (height_points * scale).round().clamp(1.0, 3200.0) as u32;

        Ok((width, height))
    }

    fn number(object: &Object) -> anyhow::Result<f32> {
        object.as_float().context("Expected numeric PDF value")
    }

    fn file_url(path: &str) -> anyhow::Result<String> {
        let absolute_path = fs::canonicalize(Path::new(path))?;
        let path = absolute_path
            .to_str()
            .context("Only UTF-8 paths are supported for PDF rendering")?;
        let mut url = String::from("file://");
        for byte in path.as_bytes() {
            match *byte {
                b'A'..=b'Z'
                | b'a'..=b'z'
                | b'0'..=b'9'
                | b'/'
                | b':'
                | b'-'
                | b'_'
                | b'.'
                | b'~' => url.push(*byte as char),
                other => url.push_str(&format!("%{other:02X}")),
            }
        }
        Ok(url)
    }

    fn escape_html(content: &str) -> String {
        content
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }
}
