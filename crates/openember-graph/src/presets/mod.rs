//! The shipped presets, expressed as graphs.

mod catalogue;
mod colliders;
mod emitters;
mod forces;
mod library;
mod library_blend;
mod library_cinematic;
mod library_colliders;
mod library_colour;
mod library_emitters;
mod library_fire;
mod library_forces;
mod library_import;
mod library_iso;
mod library_masks;
mod library_mesh;
mod library_midi;
mod library_motion;
mod library_nodes;
mod library_scene;
mod library_shapes;
mod library_sky;
mod library_slabs;
mod library_smoke;
mod library_sparks;
mod library_timeline;
mod library_twin;
mod library_volume;
mod look;
mod plume;
mod samples;
mod shapes;

use crate::pin::{Pin, PinKind};
use crate::{Document, Graph, NodeId, PinRef};

pub use catalogue::{CATALOGUE, PresetMeta, catalogue, find_meta};
pub use colliders::smoke_wall_document;
pub use emitters::{dust_jet_document, hot_lowjet_document};
pub use forces::{noise_burst_document, vortex_plume_document, wind_gust_document};
pub use library_blend::twin_plumes_document;
pub use library_cinematic::{candle_flame_document, fireball_document, rolling_smoke_document};
pub use library_colliders::{
    plume_around_box_document, smoke_floor_plane_document, smoke_hits_sphere_document,
    wind_past_sphere_document,
};
pub use library_colour::colour_fade_document;
pub use library_emitters::{ember_puffs_document, split_jet_document};
pub use library_fire::{
    campfire_ring_document, candle_document, explosion_box_document, fire_tornado_document,
    jet_engine_document, muzzle_flash_document, scene_campfire_document, scene_column_document,
    scene_plume_document,
};
pub use library_forces::{
    line_and_swirl_document, line_and_swirl_off_document, pulse_rate_document,
};
pub use library_forces::{vortex_spin_document, wind_bent_flame_document};
pub use library_import::mesh_stream_document;
pub use library_iso::{
    hot_flame_iso_document, smoke_ball_hard_document, thick_flame_floor_document,
    thick_smoke_iso_document,
};
pub use library_masks::{ball_cut_document, half_room_document, hollow_fire_document};
pub use library_mesh::{CHALICE, FUNNEL, chalice_smoke_document, funnel_flame_document};
pub use library_midi::midi_pulse_document;
pub use library_motion::{pulsing_jet_document, sweeping_flame_document};
pub use library_nodes::{import_fire_document, oscillator_breath_document, particle_veil_document};
pub use library_scene::single_light_document;
pub use library_shapes::cone_flame_document;
pub use library_sky::dusk_plume_document;
pub use library_slabs::{floor_mask_document, smoke_block_document};
pub use library_smoke::{
    chimney_smoke_document, dry_ice_document, dust_devil_document, ghost_wisp_document,
    steam_vent_document, waterfall_mist_document,
};
pub use library_sparks::{embers_document, sparks_document};
pub use library_timeline::keyed_burst_document;
pub use library_twin::{twin_colliders_document, twin_wind_document};
pub use library_volume::thin_haze_document;
pub use look::{LOOK_PRESET_NAMES, look_fire_document, look_fire_legacy_document, look_preset};
pub use plume::{plume_document, plume_graph, plume_sim};
pub use samples::{SAMPLE_SCENES, SampleScene, sample, sample_document};
pub use shapes::{box_jet_document, hollow_torus_document, two_emitters_document};

/// The graph presets, in menu order.
pub const GRAPH_PRESET_NAMES: [&str; 69] = [
    "box_jet",
    "hollow_torus",
    "two_emitters",
    "vortex_plume",
    "wind_gust",
    "noise_burst",
    "dust_jet",
    "hot_lowjet",
    "smoke_wall",
    "smoke_block",
    "floor_mask",
    "look_fire",
    "look_fire_legacy",
    "candle",
    "campfire_ring",
    "steam_vent",
    "dust_devil",
    "waterfall_mist",
    "dry_ice",
    "jet_engine",
    "chimney_smoke",
    "explosion_box",
    "muzzle_flash",
    "ghost_wisp",
    "fire_tornado",
    "hot_flame_iso",
    "thick_smoke_iso",
    "smoke_floor_plane",
    "plume_around_box",
    "wind_past_sphere",
    "thick_flame_floor",
    "smoke_ball_hard",
    "wind_bent_flame",
    "vortex_spin",
    "funnel_flame",
    "chalice_smoke",
    "sweeping_flame",
    "pulsing_jet",
    "half_room",
    "ball_cut",
    "hollow_fire",
    "cone_flame",
    "split_jet",
    "ember_puffs",
    "sparks",
    "embers",
    "line_and_swirl",
    "line_and_swirl_off",
    "smoke_hits_sphere",
    "pulse_rate",
    "colour_fade",
    "single_light",
    "dusk_plume",
    "thin_haze",
    "mesh_stream",
    "keyed_burst",
    "midi_pulse",
    "twin_plumes",
    "twin_wind",
    "twin_colliders",
    "import_fire",
    "particle_veil",
    "oscillator_breath",
    "rolling_smoke",
    "fireball",
    "candle_flame",
    "scene_campfire",
    "scene_plume",
    "scene_column",
];

/// The document for one graph preset name, or `None` when the name is unknown.
pub fn graph_preset(name: &str) -> Option<Document> {
    let mut document = match name {
        "box_jet" => Some(box_jet_document()),
        "hollow_torus" => Some(hollow_torus_document()),
        "two_emitters" => Some(two_emitters_document()),
        "vortex_plume" => Some(vortex_plume_document()),
        "wind_gust" => Some(wind_gust_document()),
        "noise_burst" => Some(noise_burst_document()),
        "dust_jet" => Some(dust_jet_document()),
        "hot_lowjet" => Some(hot_lowjet_document()),
        "smoke_wall" => Some(smoke_wall_document()),
        "smoke_block" => Some(smoke_block_document()),
        "floor_mask" => Some(floor_mask_document()),
        "look_fire" => Some(look_fire_document()),
        "look_fire_legacy" => Some(look_fire_legacy_document()),
        "smoke_floor_plane" => Some(smoke_floor_plane_document()),
        "plume_around_box" => Some(plume_around_box_document()),
        "wind_past_sphere" => Some(wind_past_sphere_document()),
        "thick_flame_floor" => Some(thick_flame_floor_document()),
        "smoke_ball_hard" => Some(smoke_ball_hard_document()),
        "candle" => Some(candle_document()),
        "campfire_ring" => Some(campfire_ring_document()),
        "scene_campfire" => Some(scene_campfire_document()),
        "scene_plume" => Some(scene_plume_document()),
        "scene_column" => Some(scene_column_document()),
        "steam_vent" => Some(steam_vent_document()),
        "dust_devil" => Some(dust_devil_document()),
        "waterfall_mist" => Some(waterfall_mist_document()),
        "dry_ice" => Some(dry_ice_document()),
        "jet_engine" => Some(jet_engine_document()),
        "chimney_smoke" => Some(chimney_smoke_document()),
        "explosion_box" => Some(explosion_box_document()),
        "muzzle_flash" => Some(muzzle_flash_document()),
        "ghost_wisp" => Some(ghost_wisp_document()),
        "fire_tornado" => Some(fire_tornado_document()),
        "hot_flame_iso" => Some(hot_flame_iso_document()),
        "thick_smoke_iso" => Some(thick_smoke_iso_document()),
        "wind_bent_flame" => Some(wind_bent_flame_document()),
        "vortex_spin" => Some(vortex_spin_document()),
        "funnel_flame" => Some(funnel_flame_document()),
        "chalice_smoke" => Some(chalice_smoke_document()),
        "sweeping_flame" => Some(sweeping_flame_document()),
        "half_room" => Some(half_room_document()),
        "ball_cut" => Some(ball_cut_document()),
        "hollow_fire" => Some(hollow_fire_document()),
        "cone_flame" => Some(cone_flame_document()),
        "split_jet" => Some(split_jet_document()),
        "ember_puffs" => Some(ember_puffs_document()),
        "sparks" => Some(sparks_document()),
        "embers" => Some(embers_document()),
        "line_and_swirl" => Some(line_and_swirl_document()),
        "line_and_swirl_off" => Some(line_and_swirl_off_document()),
        "smoke_hits_sphere" => Some(smoke_hits_sphere_document()),
        "pulse_rate" => Some(pulse_rate_document()),
        "colour_fade" => Some(colour_fade_document()),
        "single_light" => Some(single_light_document()),
        "dusk_plume" => Some(dusk_plume_document()),
        "thin_haze" => Some(thin_haze_document()),
        "mesh_stream" => Some(mesh_stream_document()),
        "keyed_burst" => Some(keyed_burst_document()),
        "midi_pulse" => Some(midi_pulse_document()),
        "twin_plumes" => Some(twin_plumes_document()),
        "twin_wind" => Some(twin_wind_document()),
        "twin_colliders" => Some(twin_colliders_document()),
        "pulsing_jet" => Some(pulsing_jet_document()),
        "import_fire" => Some(import_fire_document()),
        "particle_veil" => Some(particle_veil_document()),
        "oscillator_breath" => Some(oscillator_breath_document()),
        "rolling_smoke" => Some(rolling_smoke_document()),
        "fireball" => Some(fireball_document()),
        "candle_flame" => Some(candle_flame_document()),
        _ => None,
    }?;
    // A shipped preset opens where its effect reads, not on the first frame
    // where the emitter is still a bare shape.
    if document.timeline.start == 0 && document.timeline.end == 119 {
        document.timeline.start = 45;
        document.timeline.end = 165;
    }
    Some(document)
}

/// Sets the playback range of a preset, so it opens where the effect reads.
pub(crate) fn ranged(mut document: Document, start: u32, end: u32) -> Document {
    document.timeline.start = start;
    document.timeline.end = end;
    document
}

/// Links an output pin of `from` to the input pin of the same type on `to`.
pub(crate) fn link(graph: &mut Graph, from: NodeId, kind: PinKind, to: NodeId) {
    graph
        .add_link(
            PinRef::new(from, Pin::output(kind)),
            PinRef::new(to, Pin::input(kind)),
        )
        .expect("the preset links are valid");
}
