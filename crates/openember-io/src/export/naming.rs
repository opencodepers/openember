//! File names from a pattern with tokens.

use std::path::{Component, Path};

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
                    Ok(width) => out.push_str(&padded(frame, width)),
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

/// Widest zero padding of a frame number. The formatter panics above 65535. File
/// systems stop at 255 characters, so the cut never changes a name that could
/// be written.
const MAX_PADDING: usize = 256;

/// A frame number with zeros in front, up to `width` digits.
pub fn padded(frame: u32, width: usize) -> String {
    let width = width.min(MAX_PADDING);
    format!("{frame:0width$}")
}

/// True when `name` joined to `folder` stays in that folder: it has no root, no
/// `..`, no part that ends in a dot or a space, and no link on the way that
/// leads out. A sub-folder is fine, and `folder` itself may be a link.
pub fn stays_inside(folder: &Path, name: &str) -> bool {
    let mut parts = Path::new(name).components().peekable();
    if parts.peek().is_none()
        || !parts.all(|part| match part {
            // Windows drops a dot or space at the end of a part, so `link.`
            // would pass as a new folder here and be written through `link`.
            Component::Normal(text) => !text.to_string_lossy().ends_with(['.', ' ']),
            other => other == Component::CurDir,
        })
    {
        return false;
    }
    let Ok(root) = folder.canonicalize() else {
        // The folder does not exist yet, so it holds no link.
        return true;
    };
    let mut path = root.clone();
    for part in Path::new(name).components() {
        path.push(part);
        if path.symlink_metadata().is_err() {
            // Nothing exists from here on.
            return true;
        }
        // A link with no target fails here and is refused too.
        if !path
            .canonicalize()
            .is_ok_and(|real| real.starts_with(&root))
        {
            return false;
        }
    }
    true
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_padding_is_cut_and_never_a_panic() {
        let name = file_name("a_{frame:0100000}.{ext}", "x", 7, "png");
        assert_eq!(name.len(), "a_.png".len() + MAX_PADDING);
        assert_eq!(padded(7, 4), "0007");
    }

    #[test]
    fn a_padding_that_fits_a_file_name_is_kept() {
        assert_eq!(padded(7, 33).len(), 33);
        assert_eq!(padded(7, 255).len(), 255);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_folder_does_not_stay_inside() {
        use std::os::unix::fs::symlink;
        let root = std::env::temp_dir().join(format!("openember-naming-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let out = root.join("out");
        std::fs::create_dir_all(out.join("sub")).unwrap();
        std::fs::create_dir_all(root.join("other")).unwrap();
        std::fs::write(root.join("other/a.png"), "").unwrap();
        symlink(root.join("other"), out.join("link")).unwrap();
        symlink(root.join("other/a.png"), out.join("a.png")).unwrap();
        symlink(root.join("missing.png"), out.join("dangling.png")).unwrap();
        symlink(out.join("sub"), out.join("within")).unwrap();
        symlink(&out, root.join("alias")).unwrap();
        for name in ["link/b.png", "link/new/b.png", "a.png", "dangling.png"] {
            assert!(!stays_inside(&out, name), "{name}");
        }
        for name in ["b.png", "sub/b.png", "new/b.png", "within/b.png"] {
            assert!(stays_inside(&out, name), "{name}");
            assert!(stays_inside(&root.join("alias"), name), "alias {name}");
        }
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn only_a_name_below_the_folder_stays_inside() {
        let folder = Path::new("no-such-folder");
        for name in ["a.png", "sub/a.png", "./a.png", "a..b.png"] {
            assert!(stays_inside(folder, name), "{name}");
        }
        for name in ["", "..", "../a.png", "sub/../../a.png", "/tmp/a.png"] {
            assert!(!stays_inside(folder, name), "{name}");
        }
        for name in ["link./a.png", "link /a.png", "sub/link. ./a.png", "a.png."] {
            assert!(!stays_inside(folder, name), "{name:?}");
        }
    }
}
