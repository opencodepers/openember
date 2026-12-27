# Third-party software

OpenEmber uses these direct dependencies. All are permissively licensed.
Transitive dependencies and their exact versions are listed in `Cargo.lock`.

| Crate | Licence | Use |
| --- | --- | --- |
| [wgpu](https://crates.io/crates/wgpu) | MIT OR Apache-2.0 | GPU device, surface and compute |
| [egui](https://crates.io/crates/egui) | MIT OR Apache-2.0 | Immediate-mode UI |
| [egui-wgpu](https://crates.io/crates/egui-wgpu) | MIT OR Apache-2.0 | Draws the egui meshes with wgpu |
| [egui-winit](https://crates.io/crates/egui-winit) | MIT OR Apache-2.0 | Feeds window input to egui |
| [winit](https://crates.io/crates/winit) | Apache-2.0 | Window and input |
| [glam](https://crates.io/crates/glam) | MIT OR Apache-2.0 | Vector and matrix math |
| [bytemuck](https://crates.io/crates/bytemuck) | Zlib OR Apache-2.0 OR MIT | Plain-data casting for GPU buffers |
| [thiserror](https://crates.io/crates/thiserror) | MIT OR Apache-2.0 | Error types |
| [pollster](https://crates.io/crates/pollster) | MIT OR Apache-2.0 | Blocks on wgpu futures |

## Design tokens and fonts

| Package | Licence | Use |
| --- | --- | --- |
| [@adobe/spectrum-tokens](https://www.npmjs.com/package/@adobe/spectrum-tokens) 15.9.1 | Apache-2.0 | Spectrum 2 token JSON vendored in `design/spectrum-tokens/` (`LICENSE` beside it); source of the generated `web/vendor/spectrum2.css` and `crates/openember-ui/src/spectrum_tokens.rs` |
| Source Sans 3 6.0.1 (variable, latin) | SIL OFL 1.1 | `web/vendor/fonts/` (`SourceSans3-OFL.txt`) |
| Inter 6.0.1 (variable, latin) | SIL OFL 1.1 | `web/vendor/fonts/` (`Inter-OFL.txt`) |
| Source Code Pro 6.0.2 (variable, latin) | SIL OFL 1.1 | `web/vendor/fonts/` (`SourceCodePro-OFL.txt`) |

Adobe Clean is listed first in the font stack but is not bundled: it is Adobe's
licensed font. Motion values come from `@react-spectrum/s2` 1.9.0 (Apache-2.0).
