//! Shrinks the finished PDF. genpdf embeds the four Inter fonts whole, adds
//! a large colour profile for professional offset printing, and writes
//! everything uncompressed. Here the fonts keep only the glyphs that are
//! actually used, the print profile is dropped, and every stream is
//! compressed.

use anyhow::{Context, Result};
use lopdf::content::Content;
use lopdf::{Dictionary, Document, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet};

/// The fonts a page's resources name, by their resource name (e.g. `F0`).
fn page_fonts(doc: &Document, page: ObjectId) -> Result<BTreeMap<Vec<u8>, ObjectId>> {
    let resolve = |o: &Object| -> Result<Dictionary> {
        Ok(match o {
            Object::Reference(id) => doc.get_object(*id)?.as_dict()?.clone(),
            Object::Dictionary(d) => d.clone(),
            _ => Dictionary::new(),
        })
    };
    let mut fonts = BTreeMap::new();
    let Ok(resources) = doc.get_object(page)?.as_dict()?.get(b"Resources") else {
        return Ok(fonts);
    };
    let Ok(font_dict) = resolve(resources)?.get(b"Font").cloned() else {
        return Ok(fonts);
    };
    for (name, font) in resolve(&font_dict)?.iter() {
        if let Object::Reference(id) = font {
            fonts.insert(name.clone(), *id);
        }
    }
    Ok(fonts)
}

/// Glyph IDs drawn with each font, across all pages; fonts that are never
/// drawn with get an empty set. The fonts use the Identity-H encoding, so
/// every two bytes of a shown string is a glyph ID.
fn used_glyphs(doc: &Document) -> Result<BTreeMap<ObjectId, BTreeSet<u16>>> {
    let mut used: BTreeMap<ObjectId, BTreeSet<u16>> = BTreeMap::new();
    for page in doc.get_pages().into_values() {
        let fonts = page_fonts(doc, page)?;
        for &font in fonts.values() {
            used.entry(font).or_default();
        }
        let content = Content::decode(&doc.get_page_content(page)?)?;
        let mut current = None;
        for op in &content.operations {
            let strings: Vec<&Object> = match op.operator.as_str() {
                "Tf" => {
                    current = op
                        .operands
                        .first()
                        .and_then(|n| n.as_name().ok())
                        .and_then(|n| fonts.get(n))
                        .copied();
                    continue;
                }
                "Tj" | "'" | "\"" => op.operands.last().into_iter().collect(),
                "TJ" => match op.operands.first() {
                    Some(Object::Array(items)) => items.iter().collect(),
                    _ => continue,
                },
                _ => continue,
            };
            let Some(font) = current else { continue };
            let glyphs = used.entry(font).or_default();
            for s in strings {
                if let Object::String(bytes, _) = s {
                    glyphs.extend(
                        bytes
                            .chunks_exact(2)
                            .map(|c| u16::from_be_bytes([c[0], c[1]])),
                    );
                }
            }
        }
    }
    Ok(used)
}

/// The embedded font program of a Type0 font, if it has one.
fn font_file(doc: &Document, font: ObjectId) -> Result<Option<ObjectId>> {
    let font = doc.get_object(font)?.as_dict()?;
    let Ok(Object::Array(descendants)) = font.get(b"DescendantFonts") else {
        return Ok(None);
    };
    let Some(cid_font) = descendants.first() else {
        return Ok(None);
    };
    let cid_font = match cid_font {
        Object::Reference(id) => doc.get_object(*id)?.as_dict()?,
        Object::Dictionary(d) => d,
        _ => return Ok(None),
    };
    let descriptor = doc
        .get_object(cid_font.get(b"FontDescriptor")?.as_reference()?)?
        .as_dict()?;
    Ok(descriptor
        .get(b"FontFile2")
        .and_then(Object::as_reference)
        .ok())
}

/// Subsets the fonts, drops the print profile and compresses all streams.
pub(super) fn run(doc: &mut Document) -> Result<()> {
    for (font, glyphs) in used_glyphs(doc)? {
        let Some(file) = font_file(doc, font)? else {
            continue;
        };
        let stream = doc.get_object_mut(file)?.as_stream_mut()?;
        let data = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        // Glyph 0 (.notdef) is always kept. Glyph IDs stay the same, so the
        // text on the pages needs no change.
        let glyphs: Vec<u16> = std::iter::once(0).chain(glyphs).collect();
        let small = subsetter::subset(&data, 0, subsetter::Profile::pdf(&glyphs))
            .context("subsetting a font")?;
        stream.dict.remove(b"Filter");
        stream.dict.set("Length1", small.len() as i64);
        stream.set_content(small);
    }

    // The PDF/X output intent carries a CMYK profile of about half a
    // megabyte; screens and home printers do not need it.
    let root = doc.trailer.get(b"Root")?.as_reference()?;
    doc.get_object_mut(root)?
        .as_dict_mut()?
        .remove(b"OutputIntents");
    if let Ok(info) = doc.trailer.get(b"Info").and_then(Object::as_reference) {
        doc.get_object_mut(info)?
            .as_dict_mut()?
            .remove(b"GTS_PDFXVersion");
    }
    doc.prune_objects();
    doc.compress();
    Ok(())
}
