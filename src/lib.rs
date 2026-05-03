//! # PDF Utility Library
//!
//! A simple and efficient PDF utility library for Rust.
//!
//! ## Example
//! ```rust
//! use pdf_utils::PDFUtils;
//!
//! fn main() -> anyhow::Result<()> {
//!     let utils = PDFUtils::new();
//!     
//!     // Combine PDFs
//!     // let combined = utils.combine(vec!["file1.pdf".to_string(), "file2.pdf".to_string()], None)?;
//!     
//!     // Split PDF
//!     // let pages = utils.split("combined.pdf".to_string())?;
//!     
//!     // Compress PDF
//!     // let compressed = utils.compress("file.pdf".to_string(), 0.5)?;
//!     
//!     // Convert to PDF
//!     // let pdf = utils.convert_to_pdf("document.txt".to_string())?;
//!     
//!     // Reverse from PDF
//!     // let text = utils.reverse_from_pdf("file.pdf".to_string(), "text".to_string())?;
//!     
//!     Ok(())
//! }
//! ```

pub mod utils;

use crate::utils::combiner::Combiner;
use crate::utils::compressor::Compressor;
use crate::utils::converter::Converter;
use crate::utils::reverser::Reverser;
use crate::utils::splitter::Splitter;

/// PDFUtils is a high-level utility for PDF operations.
pub struct PDFUtils;

impl PDFUtils {
    /// Creates a new instance of PDFUtils.
    pub fn new() -> Self {
        Self
    }

    /// Combines multiple PDF files into one.
    ///
    /// # Arguments
    /// * `paths` - A vector of paths to the PDF files to combine.
    /// * `output` - Optional output path.
    pub fn combine(&self, paths: Vec<String>, output: Option<String>) -> anyhow::Result<String> {
        Combiner::combine(paths, output)
    }

    /// Splits a PDF file into individual pages.
    ///
    /// # Arguments
    /// * `path` - Path to the PDF file.
    pub fn split(&self, path: String) -> anyhow::Result<Vec<String>> {
        Splitter::split(path)
    }

    /// Compresses a PDF file.
    ///
    /// # Arguments
    /// * `path` - Path to the PDF file.
    /// * `percentage` - Compression percentage (0.0 to 1.0).
    pub fn compress(&self, path: String, percentage: f32) -> anyhow::Result<String> {
        Compressor::compress(path, percentage)
    }

    /// Converts a file to PDF.
    ///
    /// # Arguments
    /// * `path` - Path to the source file.
    pub fn convert_to_pdf(&self, path: String) -> anyhow::Result<String> {
        Converter::to_pdf(path)
    }

    /// Converts a PDF to another format.
    ///
    /// # Arguments
    /// * `path` - Path to the PDF file.
    /// * `format` - Target format (e.g., "text", "png").
    pub fn reverse_from_pdf(&self, path: String, format: String) -> anyhow::Result<String> {
        Reverser::from_pdf(path, format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::lopdf::Document as LoDocument;
    use printpdf::*;
    use std::fs;
    use std::io::BufWriter;

    fn _create_dummy_pdf(path: &str) -> anyhow::Result<()> {
        let (doc, page1, layer1) =
            PdfDocument::new("Test Document", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica)?;
        let current_layer = doc.get_page(page1).get_layer(layer1);
        current_layer.use_text("Hello World", 12.0, Mm(10.0), Mm(280.0), &font);
        doc.save(&mut BufWriter::new(fs::File::create(path)?))?;
        Ok(())
    }

    #[test]
    fn test_combine() -> anyhow::Result<()> {
        let utils = PDFUtils::new();
        let files = vec![
            "tests_data/to-combine-1.pdf".to_string(),
            "tests_data/to-combine-2.pdf".to_string(),
        ];
        let output = utils.combine(files.clone(), None)?;
        assert!(fs::metadata(&output)?.is_file());
        let doc = LoDocument::load(&output)?;
        assert_eq!(doc.get_pages().len(), files.len());
        Ok(())
    }

    #[test]
    fn test_split() -> anyhow::Result<()> {
        let utils = PDFUtils::new();
        let pages = utils.split("tests_data/to-split.pdf".to_string())?;
        assert!(!pages.is_empty());
        Ok(())
    }

    #[test]
    fn test_compress() -> anyhow::Result<()> {
        let utils = PDFUtils::new();
        let input = "tests_data/to-compress.pdf";
        let input_size = fs::metadata(input)?.len();
        let output = utils.compress(input.to_string(), 0.8)?;
        assert!(fs::metadata(&output)?.is_file());
        assert!(fs::metadata(&output)?.len() < input_size);
        Ok(())
    }

    #[test]
    fn test_convert_text() -> anyhow::Result<()> {
        let utils = PDFUtils::new();
        let output = utils.convert_to_pdf("tests_data/to-pdf.png".to_string())?;
        assert!(fs::metadata(&output)?.is_file());
        let doc = LoDocument::load(&output)?;
        assert_eq!(doc.get_pages().len(), 1);
        Ok(())
    }

    #[test]
    fn test_reverse_text() -> anyhow::Result<()> {
        let utils = PDFUtils::new();
        let output =
            utils.reverse_from_pdf("tests_data/to-image.pdf".to_string(), "jpeg".to_string())?;
        assert!(fs::metadata(&output)?.len() > 0);
        Ok(())
    }
}
