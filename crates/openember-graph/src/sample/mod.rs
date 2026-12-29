//! Turns emitter geometry into the field the solver reads.

mod field;
mod flight;
mod inject;
pub mod mesh;
mod shape;
pub mod subframe;

pub use field::{emitter_field, emitter_field_with_span};
pub use flight::{SpritePuff, sprite_puffs, sprite_puffs_with_env, sprite_puffs_with_scene};
pub use inject::{EmitterFields, emitter_fields, emitter_fields_with_span};
pub use shape::rotation_matrix;
pub use shape::{bounds, weight};
pub use subframe::emitter_fields_over;
