//! Shrinks the finished PDF. genpdf embeds the four Inter fonts whole, adds
//! a large colour profile for professional offset printing, and writes
//! everything uncompressed. Here the fonts keep only the glyphs that are
//! actually used, the print profile is dropped, and every stream is
//! compressed.

use anyhow::{Context, Result};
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
        for (name, bytes) in shown_strings(&doc.get_page_content(page)?) {
            let Some(&font) = fonts.get(&name) else {
                continue;
            };
            used.entry(font).or_default().extend(
                bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]])),
            );
        }
    }
    Ok(used)
}

/// One operand in a content stream, as far as text needs it.
enum Operand {
    Name(Vec<u8>),
    Text(Vec<u8>),
    Texts(Vec<Vec<u8>>),
    Other,
}

/// The strings a content stream shows, each with the resource name of its
/// font. A small scanner instead of `lopdf::content::Content::decode`,
/// which is slow on the large drawings of the landscapes: it only keeps
/// names, strings and arrays of strings, and skips everything else.
fn shown_strings(content: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out = Vec::new();
    let mut operands: Vec<Operand> = Vec::new();
    let mut font: Option<Vec<u8>> = None;
    let mut array: Option<Vec<Vec<u8>>> = None;
    let mut i = 0;
    let delimiter = |c: u8| c.is_ascii_whitespace() || b"()<>[]{}/%".contains(&c);
    while i < content.len() {
        let c = content[i];
        match c {
            _ if c.is_ascii_whitespace() => i += 1,
            b'%' => {
                while i < content.len() && !b"\r\n".contains(&content[i]) {
                    i += 1;
                }
            }
            b'/' => {
                let start = i + 1;
                i = start;
                while i < content.len() && !delimiter(content[i]) {
                    i += 1;
                }
                operands.push(Operand::Name(content[start..i].to_vec()));
            }
            b'(' => {
                let (text, end) = literal(content, i);
                i = end;
                match &mut array {
                    Some(items) => items.push(text),
                    None => operands.push(Operand::Text(text)),
                }
            }
            b'<' if content.get(i + 1) == Some(&b'<') => {
                i += 2;
                operands.push(Operand::Other);
            }
            b'>' if content.get(i + 1) == Some(&b'>') => i += 2,
            b'<' => {
                let (text, end) = hex(content, i);
                i = end;
                match &mut array {
                    Some(items) => items.push(text),
                    None => operands.push(Operand::Text(text)),
                }
            }
            b'[' => {
                array = Some(Vec::new());
                i += 1;
            }
            b']' => {
                operands.push(array.take().map_or(Operand::Other, Operand::Texts));
                i += 1;
            }
            _ => {
                let start = i;
                while i < content.len() && !delimiter(content[i]) {
                    i += 1;
                }
                i = i.max(start + 1);
                let word = &content[start..i];
                let is_number = word
                    .iter()
                    .all(|b| b.is_ascii_digit() || b"+-.".contains(b));
                if is_number || array.is_some() {
                    if array.is_none() {
                        operands.push(Operand::Other);
                    }
                    continue;
                }
                // An operator: use and clear its operands.
                match word {
                    b"Tf" => {
                        font = operands.iter().find_map(|o| match o {
                            Operand::Name(n) => Some(n.clone()),
                            _ => None,
                        });
                    }
                    b"Tj" | b"'" | b"\"" | b"TJ" => {
                        if let (Some(f), Some(last)) = (&font, operands.pop()) {
                            match last {
                                Operand::Text(t) => out.push((f.clone(), t)),
                                Operand::Texts(ts) => {
                                    out.extend(ts.into_iter().map(|t| (f.clone(), t)))
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                }
                operands.clear();
            }
        }
    }
    out
}

/// A literal string `(...)` starting at `start`: its bytes and the index
/// after it. Handles nested brackets and backslash escapes.
fn literal(content: &[u8], start: usize) -> (Vec<u8>, usize) {
    let mut out = Vec::new();
    let mut depth = 0;
    let mut i = start;
    while i < content.len() {
        let c = content[i];
        i += 1;
        match c {
            b'(' => {
                if depth > 0 {
                    out.push(c);
                }
                depth += 1;
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
                out.push(c);
            }
            b'\\' => {
                let Some(&e) = content.get(i) else { break };
                i += 1;
                match e {
                    b'n' => out.push(b'\n'),
                    b'r' => out.push(b'\r'),
                    b't' => out.push(b'\t'),
                    b'b' => out.push(8),
                    b'f' => out.push(12),
                    b'\r' => {
                        if content.get(i) == Some(&b'\n') {
                            i += 1;
                        }
                    }
                    b'\n' => {}
                    b'0'..=b'7' => {
                        let mut value = u32::from(e - b'0');
                        for _ in 0..2 {
                            match content.get(i) {
                                Some(&d @ b'0'..=b'7') => {
                                    value = value * 8 + u32::from(d - b'0');
                                    i += 1;
                                }
                                _ => break,
                            }
                        }
                        out.push(value as u8);
                    }
                    _ => out.push(e),
                }
            }
            _ => out.push(c),
        }
    }
    (out, i)
}

/// A hex string `<...>` starting at `start`: its bytes and the index after it.
fn hex(content: &[u8], start: usize) -> (Vec<u8>, usize) {
    let mut digits = Vec::new();
    let mut i = start + 1;
    while i < content.len() && content[i] != b'>' {
        if let Some(d) = (content[i] as char).to_digit(16) {
            digits.push(d as u8);
        }
        i += 1;
    }
    if digits.len() % 2 == 1 {
        digits.push(0);
    }
    let bytes = digits.chunks(2).map(|p| p[0] << 4 | p[1]).collect();
    (bytes, i + 1)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shown_strings() {
        let content = b"q 1 0 0 1 5 5 cm 0.5 0 1 RG 2 w 10 10 m 20 20 l S Q\n\
            BT /F1 12 Tf <00410042> Tj [(\\(a\\)) -20 <0043>] TJ /F2 9 Tf (b\\101) ' ET";
        assert_eq!(
            shown_strings(content),
            vec![
                (b"F1".to_vec(), vec![0, 0x41, 0, 0x42]),
                (b"F1".to_vec(), b"(a)".to_vec()),
                (b"F1".to_vec(), vec![0, 0x43]),
                (b"F2".to_vec(), b"bA".to_vec()),
            ]
        );
    }
}
