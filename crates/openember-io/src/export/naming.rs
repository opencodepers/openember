//! File names from a pattern with tokens.

/// Pattern used when the caller gives none.
pub const DEFAULT_PATTERN: &str = "{name}_{frame:04}.{ext}";

/// Builds one file name.
///
/// Known tokens are `{name}`, `{frame}`, `{frame:04}` (the width after the
/// colon pads with zeros) and `{ext}`. Every other character is copied as it is,
/// so a pattern without a frame token writes the same file again for each frame.
pub fn file_name(pattern: &str, name: &str, frame: u32, ext: &str) -> String {
    let mut out = String::with_capacity(pattern.len() + 16);
    let mut rest = pattern;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(end) = after.find('}') else {
            // An unclosed brace is literal text.
            out.push_str(after);
            return finish(out, ext);
        };
        let token = &after[1..end];
        match token {
            "name" => out.push_str(name),
            "frame" => out.push_str(&frame.to_string()),
            "ext" => out.push_str(ext),
            _ => match token.strip_prefix("frame:") {
                Some(width) => match width.parse::<usize>() {
                    Ok(width) => out.push_str(&format!("{frame:0width$}")),
                    Err(_) => out.push_str(&after[..end + 1]),
                },
                None => out.push_str(&after[..end + 1]),
            },
        }
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    finish(out, ext)
}

/// Appends the extension when the pattern has no `{ext}` token.
fn finish(mut out: String, ext: &str) -> String {
    if !ext.is_empty() && !out.ends_with(&format!(".{ext}")) {
        out.push('.');
        out.push_str(ext);
    }
    out
}

/// File name of one AOV frame beside the beauty pass. The extension is `png`
/// and the AOV name is appended to the beauty stem, so `{name}_{frame:04}.{ext}`
/// gives `plume_0000_density.png` for the density AOV.
pub fn aov_file_name(pattern: &str, name: &str, aov: &str, frame: u32) -> String {
    let beauty = file_name(pattern, name, frame, "png");
    let (stem, ext) = match beauty.rsplit_once('.') {
        Some((stem, ext)) => (stem.to_string(), ext.to_string()),
        None => (beauty, "png".to_string()),
    };
    format!("{stem}_{aov}.{ext}")
}

/// The same name with another extension, for the flipbook sidecar.
pub fn with_extension(name: &str, ext: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, _)) => format!("{stem}.{ext}"),
        None => format!("{name}.{ext}"),
    }
}
