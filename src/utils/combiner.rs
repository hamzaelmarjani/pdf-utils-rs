use anyhow::Context;
use chrono::Local;
use lopdf::{Document, Object, dictionary};
use std::fs;

pub struct Combiner;

impl Combiner {
    /// Combines multiple PDF files into one.
    pub fn combine(paths: Vec<String>, output: Option<String>) -> anyhow::Result<String> {
        if paths.len() < 2 {
            anyhow::bail!("At least 2 PDF files are required to combine.");
        }

        let output_path = match output {
            Some(p) => p,
            None => {
                let timestamp = Local::now().format("%Y%m%d_%H%M%S").to_string();
                let dir = "dist/combiner";
                fs::create_dir_all(dir)?;
                format!("{}/{}.pdf", dir, timestamp)
            }
        };

        let mut result_doc = Document::with_version("1.5");
        let mut pages = Vec::new();
        let mut page_ids = Vec::new();
        let mut next_obj_id = 1;

        for path in paths {
            let mut doc = Self::load_pdf(&path)?;
            doc.renumber_objects_with(next_obj_id);
            next_obj_id = doc.max_id + 1;

            let doc_pages = doc.get_pages();
            for (_page_num, page_id) in doc_pages {
                pages.push(Object::Reference(page_id));
                page_ids.push(page_id);
            }

            for (id, object) in doc.objects {
                result_doc.max_id = result_doc.max_id.max(id.0);
                result_doc.objects.insert(id, object);
            }
        }

        let count = pages.len() as i32;
        let pages_id = result_doc.add_object(dictionary! {
            "Type" => "Pages",
            "Kids" => pages,
            "Count" => count,
        });

        for page_id in page_ids {
            if let Ok(page) = result_doc.get_object_mut(page_id) {
                if let Ok(page_dict) = page.as_dict_mut() {
                    page_dict.set("Parent", pages_id);
                }
            }
        }

        let catalog_id = result_doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        result_doc.trailer.set("Root", catalog_id);
        result_doc.trailer.remove(b"Info");
        result_doc.prune_objects();
        result_doc.renumber_objects();
        result_doc.compress();

        result_doc.save(&output_path)?;

        Ok(output_path)
    }

    fn load_pdf(path: &str) -> anyhow::Result<Document> {
        match Document::load(path) {
            Ok(doc) => Ok(doc),
            Err(original_error) => {
                let bytes = fs::read(path)?;
                let repaired = Self::repair_startxref(&bytes)
                    .with_context(|| format!("Failed to load PDF {path}: {original_error}"))?;
                Document::load_mem(&repaired).with_context(|| {
                    format!("Failed to load PDF {path} after repairing startxref whitespace")
                })
            }
        }
    }

    fn repair_startxref(bytes: &[u8]) -> Option<Vec<u8>> {
        let marker = b"startxref";
        let marker_pos = bytes
            .windows(marker.len())
            .rposition(|window| window == marker)?;
        let mut value_start = marker_pos + marker.len();
        while bytes.get(value_start).is_some_and(u8::is_ascii_whitespace) {
            value_start += 1;
        }

        let mut value_end = value_start;
        while bytes.get(value_end).is_some_and(u8::is_ascii_digit) {
            value_end += 1;
        }

        if value_start == value_end {
            return None;
        }

        let eof_marker = b"%%EOF";
        let eof_pos = bytes[value_end..]
            .windows(eof_marker.len())
            .position(|window| window == eof_marker)
            .map(|pos| value_end + pos)?;
        let value = std::str::from_utf8(&bytes[value_start..value_end]).ok()?;

        let mut repaired = Vec::with_capacity(marker_pos + marker.len() + value.len() + 16);
        repaired.extend_from_slice(&bytes[..marker_pos]);
        repaired.extend_from_slice(b"startxref\n");
        repaired.extend_from_slice(value.as_bytes());
        repaired.extend_from_slice(b"\n");
        repaired.extend_from_slice(&bytes[eof_pos..eof_pos + eof_marker.len()]);
        repaired.extend_from_slice(b"\n");
        Some(repaired)
    }
}
