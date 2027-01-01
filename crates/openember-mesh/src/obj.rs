//! A very small OBJ reader: vertices and triangles only.
//!
//! Materials, normals, texture coordinates and groups are ignored. A face with
//! more than three corners is fanned into triangles. The reader refuses a file
//! that is too big, too dense, or that holds no triangles at all.

use std::fs;
use std::path::Path;

use crate::MeshError;

/// Largest file the reader accepts, in bytes.
pub const MAX_BYTES: u64 = 256 * 1024;

/// Largest triangle count the reader accepts.
pub const MAX_TRIANGLES: usize = 20_000;

/// Reads an OBJ file from disk.
pub fn load(path: &Path) -> Result<Vec<[[f32; 3]; 3]>, MeshError> {
    let name = path.display().to_string();
    let size = fs::metadata(path)
        .map_err(|error| MeshError::new(&name, format!("cannot read the file: {error}")))?
        .len();
    if size > MAX_BYTES {
        return Err(MeshError::new(
            &name,
            format!("the file is {size} bytes; the limit is {MAX_BYTES}"),
        ));
    }
    let text = fs::read_to_string(path)
        .map_err(|error| MeshError::new(&name, format!("cannot read the file as text: {error}")))?;
    parse_named(&text, &name)
}

/// Parses OBJ text with a name for error messages.
pub fn parse_named(text: &str, name: &str) -> Result<Vec<[[f32; 3]; 3]>, MeshError> {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut triangles: Vec<[[f32; 3]; 3]> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let point = [
                    number_at(&mut parts, name, number)?,
                    number_at(&mut parts, name, number)?,
                    number_at(&mut parts, name, number)?,
                ];
                vertices.push(point);
            }
            Some("f") => {
                let corners: Vec<usize> = parts
                    .map(|token| vertex_index(token, vertices.len(), name, number))
                    .collect::<Result<_, _>>()?;
                // Fan from the first corner so a quad 1 2 3 4 becomes the
                // non-overlapping triangles 123 and 134 that cover the face.
                for i in 1..corners.len().saturating_sub(1) {
                    triangles.push([
                        vertices[corners[0]],
                        vertices[corners[i]],
                        vertices[corners[i + 1]],
                    ]);
                    if triangles.len() > MAX_TRIANGLES {
                        return Err(MeshError::new(
                            name,
                            format!("more than {MAX_TRIANGLES} triangles"),
                        ));
                    }
                }
            }
            _ => {}
        }
    }
    if triangles.is_empty() {
        return Err(MeshError::new(name, "the file has no triangles"));
    }
    Ok(triangles)
}

/// Parses OBJ text without a name; errors use `(text)` as the path.
pub fn parse(text: &str) -> Result<Vec<[[f32; 3]; 3]>, MeshError> {
    parse_named(text, "(text)")
}

/// One `x`, `y` or `z` value of a vertex line. A missing value is zero.
fn number_at<'a>(
    parts: &mut impl Iterator<Item = &'a str>,
    name: &str,
    line: usize,
) -> Result<f32, MeshError> {
    match parts.next() {
        Some(text) => text.parse::<f32>().map_err(|_| {
            MeshError::new(name, format!("line {}: `{text}` is not a number", line + 1))
        }),
        None => Ok(0.0),
    }
}

/// Zero-based vertex index of one face corner.
///
/// `12`, `12/7` and `12//3` all mean vertex 12. A negative index counts back
/// from the last vertex, as the format allows.
fn vertex_index(token: &str, vertices: usize, name: &str, line: usize) -> Result<usize, MeshError> {
    let first = token.split('/').next().unwrap_or_default();
    let index: i64 = first.parse().map_err(|_| {
        MeshError::new(
            name,
            format!("line {}: `{token}` is not a face index", line + 1),
        )
    })?;
    let index = if index < 0 {
        vertices as i64 + index
    } else {
        index - 1
    };
    if index < 0 || index as usize >= vertices {
        return Err(MeshError::new(
            name,
            format!("line {}: face index {token} is out of range", line + 1),
        ));
    }
    Ok(index as usize)
}
