use chrono::Local;
use lopdf::{Document, Object, dictionary};
use std::fs;

pub struct Splitter;

impl Splitter {
    /// Splits a PDF file into individual pages.
    pub fn split(path: String) -> anyhow::Result<Vec<String>> {
        let doc = Document::load(&path)?;
        let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
        let dir = format!("dist/spliter/{}", timestamp);
        fs::create_dir_all(&dir)?;

        let mut output_paths = Vec::new();
        let pages = doc.get_pages();

        for (page_num, page_id) in pages {
            let mut extracted_doc = doc.clone();

            // Create a new Pages tree for this single page
            let pages_id = extracted_doc.add_object(dictionary! {
                "Type" => "Pages",
                "Kids" => vec![Object::Reference(page_id)],
                "Count" => 1,
            });

            if let Ok(catalog_ref) = extracted_doc.trailer.get(b"Root") {
                if let Ok(catalog_id) = catalog_ref.as_reference() {
                    if let Ok(catalog) = extracted_doc.get_object_mut(catalog_id) {
                        if let Ok(catalog_dict) = catalog.as_dict_mut() {
                            catalog_dict.set("Pages", pages_id);
                        }
                    }
                }
            }

            let output_path = format!("{}/{}.pdf", dir, page_num);
            extracted_doc.save(&output_path)?;
            output_paths.push(output_path);
        }

        Ok(output_paths)
    }
}
