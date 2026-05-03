# PDF Utils Library

A comprehensive Rust library for PDF manipulation, conversion, and more.

## Features

- **Combiner**: Merge multiple PDF files into one.
- **Splitter**: Split a PDF into individual pages.
- **Compressor**: Compress PDF files to reduce size.
- **Converter**: Convert various formats (Text, Images, HTML) to PDF.
- **Reverser**: Convert PDF to Text, HTML, or first-page images.

## Requirements

- **HTML Conversion**: Requires a Chrome or Chromium installation on the system as it uses `headless_chrome`.
- **PDF to Image Conversion**: Uses Chrome/Chromium when available, with native fallbacks for macOS `sips` or ImageMagick.
- **Platform Support**: Works on Windows, macOS, and Linux.

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
pdf_utils = "0.1.1"
```

## Usage

### Initialize the Utility

```rust
use pdf_utils::PDFUtils;

let utils = PDFUtils::new();
```

### 1. Combine PDFs

```rust
let paths = vec![
    "file1.pdf".to_string(),
    "file2.pdf".to_string()
];
let output = utils.combine(paths, None)?;
println!("Combined PDF saved at: {}", output);
```

### 2. Split PDF

```rust
let pages = utils.split("large_file.pdf".to_string())?;
for (i, page_path) in pages.iter().enumerate() {
    println!("Page {} saved at: {}", i + 1, page_path);
}
```

### 3. Compress PDF

```rust
let compressed_path = utils.compress("original.pdf".to_string(), 0.5)?;
println!("Compressed PDF saved at: {}", compressed_path);
```

### 4. Convert File to PDF

Supported formats: `txt`, `png`, `jpg`, `jpeg`, `html`.

```rust
let pdf_path = utils.convert_to_pdf("image.jpeg".to_string())?;
println!("Generated PDF: {}", pdf_path);
```

### 5. Convert PDF to Other Formats

Supported formats: `text`, `html`, `png`, `jpg`, `jpeg`.

```rust
let text_path = utils.reverse_from_pdf("document.pdf".to_string(), "text".to_string())?;
println!("Extracted text saved at: {}", text_path);
```

## Test

1. Clone the repository and enter the project folder:

```bash
git clone https://github.com/hamzaelmarjani/pdf-utils-rs.git pdf-utils-rs && cd pdf-utils-rs
```

2. Create a new `tests_data` folder in the project root, and set the source files there.
3. Run the tests:

```bash
cargo test
```

4. Check the results inside the `./dist` folder.

## License

MIT
