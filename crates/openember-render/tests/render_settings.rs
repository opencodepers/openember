//! The render settings of 0.12.0, checked as numbers.
//!
//! Every new row defaults to the value the look had before the row existed, so
//! the first test plays the 0.11.0 formulas next to the new ones and asks for
//! the same numbers. The other tests each move one row and ask for a different
//! result.

use openember_render::{
    LookSettings, blackbody_color, blackbody_ramp, emission_at, emission_at_value, emission_stops,
    fire_ramp, kelvin_color, primary_steps, ramp_by_name, ramp_is_blackbody,
};

fn transmissions() -> Vec<f32> {
    (0..=20).map(|step| step as f32 / 20.0).collect()
}

#[test]
fn the_default_settings_keep_the_shading_numbers_of_before() {
    let look = LookSettings::fire();
    assert_eq!(look.shadows_on, 1);
    assert_eq!(look.shadow_strength, 1.0);
    assert_eq!(look.self_shadow, 1);
    assert_eq!(look.self_shadow_strength, 1.0);
    assert!((1.5..=3.0).contains(&look.smoke_absorption));
    assert_eq!(look.scatter_on, 1);
    assert_eq!(look.scatter_amount, 1.0);
    assert!((32..=48).contains(&(look.light_steps + 8)));
    assert_eq!(look.emission_ramp_on, 0);

    // The 0.11.0 shadow term was the clamped product and nothing else.
    for transmission in transmissions() {
        for density in [0.0, 0.35, 1.0] {
            let before = (transmission * density).clamp(0.0, 1.0);
            assert_eq!(
                look.shadow_term(transmission, density),
                before,
                "shadow term at {transmission} and {density}"
            );
        }
        // The 0.11.0 ground contact shadow was the sampled value alone.
        assert_eq!(look.ground_shadow_term(transmission), transmission);
        // The 0.11.0 scatter multiplier was the shade node value alone.
        assert_eq!(look.scatter_term(1.0), 1.0);
        // No emission ramp means no extra emission, exactly zero.
        assert_eq!(look.emission_colour(1200.0, 0.9), [0.0; 3]);
    }

    // A zero light steps row still lets the quality setting pick the count.
    let mut auto = look;
    auto.light_steps = 0;
    for quality in [4.0, 8.0, 10.0, 24.0] {
        assert_eq!(auto.light_steps_or(quality), quality);
    }
    assert_eq!(primary_steps(&auto, 1.0, false)[1], 10.0);
}

#[test]
fn soot_darkens_the_flame_and_clean_smoke_stays_cool() {
    let look = LookSettings::fire();
    let clean = look.smoke_albedo(0.1, 0.4);
    assert!(
        clean[0] > 0.8 && clean[0] < 1.0 && clean[2] > clean[0],
        "clean smoke is near 0.9 with a cool tint: {clean:?}"
    );
    let dirty = look.smoke_albedo(2.5, 1.0);
    assert!(
        dirty.iter().all(|channel| (0.15..=0.35).contains(channel)),
        "soot near the flame sits in 0.15 to 0.35: {dirty:?}"
    );
    assert!(dirty.iter().sum::<f32>() < clean.iter().sum::<f32>() * 0.4);
    assert!(
        (1.5..=3.0).contains(&look.smoke_absorption),
        "absorption is 1.5 to 3 times scattering"
    );
    let pack = look.pack();
    assert_eq!(&pack[344..347], &[0.27, 0.23, 0.21]);
    assert_eq!(pack[347], 1.0);
}

#[test]
fn turning_self_shadow_off_changes_the_shading() {
    let mut look = LookSettings::fire();
    let shadowed = look.shadow_term(0.2, 1.0);
    assert_eq!(shadowed, 0.2, "the light march darkens the sample");
    look.self_shadow = 0;
    let free = look.shadow_term(0.2, 1.0);
    assert_eq!(
        free, 1.0,
        "without self shadow the sample keeps all its light"
    );
    assert!(
        shadowed < free,
        "turning self shadow on must darken the sample"
    );

    // The strength of the self shadow moves the term towards one.
    look.self_shadow = 1;
    look.self_shadow_strength = 0.5;
    let half = look.shadow_term(0.2, 1.0);
    assert!(
        half > shadowed,
        "half a self shadow is lighter than the full one"
    );
    assert!(half < free);
}

#[test]
fn shadow_strength_and_the_off_switch_move_the_floor_shadow() {
    let mut look = LookSettings::fire();
    look.shadow_strength = 0.0;
    assert_eq!(
        look.ground_shadow_term(0.3),
        1.0,
        "zero strength is no shadow"
    );
    look.shadow_strength = 0.5;
    let half = look.ground_shadow_term(0.3);
    assert!(
        half > 0.3 && half < 1.0,
        "half a shadow sits between: {half}"
    );
    look.shadow_strength = 1.0;
    assert_eq!(look.ground_shadow_term(0.3), 0.3);
    look.shadows_on = 0;
    assert_eq!(look.ground_shadow_term(0.3), 1.0, "off is no shadow at all");
    // The floor shadow does not touch the light the smoke keeps.
    assert_eq!(look.shadow_term(0.3, 1.0), 0.3);
    look.shadows_on = 1;
    look.self_shadow = 0;
    assert_eq!(look.shadow_term(0.3, 1.0), 1.0);
}

#[test]
fn scattering_off_removes_the_light_term_and_the_amount_scales_it() {
    let mut look = LookSettings::fire();
    assert_eq!(look.scatter_term(0.7), 0.7);
    look.scatter_amount = 2.5;
    assert!((look.scatter_term(0.7) - 1.75).abs() < 1.0e-6);
    look.scatter_on = 0;
    assert_eq!(look.scatter_term(0.7), 0.0);
}

#[test]
fn the_shadow_steps_row_sets_the_light_march_length() {
    let mut look = LookSettings::fire();
    look.light_steps = 4;
    assert_eq!(look.light_steps_or(24.0), 4.0);
    assert_eq!(look.pack()[103], 4.0, "the step count reaches the shader");
    look.light_steps = 0;
    assert_eq!(
        look.pack()[103],
        0.0,
        "zero tells the shader to pick its own"
    );
}

#[test]
fn the_emission_ramp_colours_the_fire() {
    let mut look = LookSettings::fire();
    look.emission_ramp_on = 1;
    look.emission_ramp = [
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.35],
        [0.0, 0.0, 1.0, 0.70],
        [1.0, 1.0, 1.0, 1.0],
    ];
    // A cold sample is on the first stop, so it gives no light.
    assert_eq!(look.emission_colour(0.0, 0.5), [0.0; 3]);
    // A hot sample lands on the blue stop.
    let hot = look.emission_colour(3.0, 0.5);
    assert!(hot[2] > 0.5, "the hot end reads blue: {hot:?}");
    // A density source reads the same ramp on the density instead.
    look.emission_source = 1;
    let dense = look.emission_colour(0.0, 0.5);
    assert!(
        dense[1] > 0.2 && dense[2] > 0.2,
        "half density sits between the green and blue stops: {dense:?}"
    );
    // The packed block carries the switch, the source and the four stops.
    let pack = look.pack();
    assert_eq!(pack[168], 1.0);
    assert_eq!(pack[169], 1.0);
    assert_eq!(&pack[172..176], &[0.0, 0.0, 0.0, 0.0]);
    assert_eq!(&pack[184..188], &[1.0, 1.0, 1.0, 1.0]);
}

#[test]
fn the_shipped_ramp_runs_from_dark_to_a_hot_core() {
    let stops = emission_stops();
    assert!(stops.windows(2).all(|pair| pair[0][3] < pair[1][3]));
    let low = emission_at(&stops, 0.1);
    let high = emission_at(&stops, 0.9);
    assert!(high.iter().sum::<f32>() > low.iter().sum::<f32>());
    assert!(high[0] > 0.8 && high[2] > 0.6, "the tip is near white");
}

#[test]
fn exposure_moves_the_graded_value_up_and_down() {
    let mut look = LookSettings::fire();
    let base = look.grade([0.4, 0.2, 0.1]);
    look.exposure = 1.0;
    let bright = look.grade([0.4, 0.2, 0.1]);
    look.exposure = -1.0;
    let dark = look.grade([0.4, 0.2, 0.1]);
    assert!(bright[0] > base[0], "one stop up is brighter");
    assert!(dark[0] < base[0], "one stop down is darker");
}

#[test]
fn the_ramp_names_and_colours_are_untouched() {
    // The artist ramps stay available as options.
    assert_eq!(ramp_by_name("fire"), fire_ramp());
    assert_eq!(ramp_by_name("blackbody"), blackbody_ramp());
    assert!(ramp_is_blackbody("blackbody"));
    assert!(!ramp_is_blackbody("fire"));
}

#[test]
fn the_blackbody_ramp_runs_from_soot_to_a_white_yellow_core() {
    assert_eq!(blackbody_color(300.0), [0.0; 3], "nothing below 700 K");
    assert_eq!(blackbody_color(700.0), [0.0; 3], "700 K is soot");
    let red = blackbody_color(1000.0);
    assert!(
        red[0] > red[1] && red[1] >= red[2],
        "dark red skirt: {red:?}"
    );
    let orange = blackbody_color(1700.0);
    assert!(
        orange[0] > 0.99 && orange[1] > 0.5 && orange[1] < 0.7,
        "orange body: {orange:?}"
    );
    let core = blackbody_color(5000.0);
    assert!(
        core[0] > 0.9 && core[1] > 0.9 && core[2] > 0.9,
        "white-yellow core: {core:?}"
    );
    // The default look is blackbody, and bloom sits in the LOOK SPEC ranges.
    let look = LookSettings::fire();
    assert_eq!(look.ramp_blackbody, 1);
    assert_eq!(look.ramp, blackbody_ramp());
    assert_eq!(look.pack()[340], 1.0);
    assert!((0.15..=0.4).contains(&look.bloom));
    assert!((1.0..=1.5).contains(&look.bloom_threshold));
    // An artist ramp is still selectable by clearing the flag.
    let mut artist = look;
    artist.ramp_blackbody = 0;
    artist.ramp = fire_ramp();
    assert_eq!(artist.pack()[340], 0.0);
    assert_eq!(artist.ramp_color(300.0), [0.020, 0.020, 0.024]);
}

/// A default look is the look 0.12.0 drew: every 0.13.0 row starts at the
/// value the shading of 0.12.0 already assumed.
#[test]
fn the_new_rows_start_at_the_values_of_0_12_0() {
    let look = LookSettings::default();
    let fire = LookSettings::fire();
    // Scene: the grade and the styles leave the image alone.
    assert_eq!(look.vibrance, 0.0);
    assert_eq!(look.brightness, 1.0);
    assert_eq!(look.saturation, 1.0);
    assert_eq!(look.swizzle, 0);
    assert_eq!(look.vignette_intensity, 0.0);
    assert_eq!(look.vignette_width, 0.4);
    assert_eq!(look.dithering, 0.0);
    assert_eq!(look.style, 0);
    assert_eq!(look.bloom_radius, 1.0);
    // Render: every pass draws, opaque, lit shapes at full masking.
    assert_eq!(look.alpha_blend, 0);
    assert_eq!(look.emissive_alpha, 0);
    assert_eq!(look.invert_alpha, 0);
    assert_eq!(look.shapes_rendering, 1);
    assert_eq!(look.shapes_masking, 1.0);
    assert_eq!(look.invert_shapes_alpha, 0);
    assert_eq!(look.render_volume, 1);
    assert_eq!(look.render_particles, 1);
    assert_eq!(look.smoke_range_min, 0.0);
    assert_eq!(look.smoke_range_max, 1.0);
    assert_eq!(look.temperature_range_min, 0.0);
    assert_eq!(look.temperature_range_max, 1.0);
    assert_eq!(look.depth_min, 0.0);
    assert_eq!(look.depth_max, 100.0);
    // Shading Advance: full shadows, no clamps.
    assert_eq!(look.volumetric_shadow_intensity, 1.0);
    assert_eq!(look.shapes_shadow_intensity, 1.0);
    assert_eq!(look.shadow_density_clamp, 0.0);
    assert_eq!(look.smoke_shadow_density, 1.0);
    assert_eq!(look.smoke_shadow_intensity, 1.0);
    assert_eq!(look.flames_contribution, 0.0);
    assert_eq!(look.scattering_radius, 0.0);
    assert_eq!(look.scattering_occlusion, 0.0);
    assert_eq!(look.shadow_softness, 0.0);
    assert_eq!(look.cloud_powder, 0.0);
    // AO off.
    assert_eq!(look.ao_active, 0);
    assert_eq!(look.ao_intensity, 0.0);
    // Flames and smoke on, with their 0.12.0 ramps.
    assert_eq!(look.render_flames, 1);
    assert_eq!(look.flames_remap_min, 0.0);
    assert_eq!(look.flames_remap_max, 1.0);
    assert_eq!(look.flames_remap_ramp, 1.0);
    assert_eq!(look.flames_remap_clamp, 0);
    assert_eq!(look.shaping_flames, 1.0);
    assert_eq!(look.shaping_density, 1.0);
    assert_eq!(look.flames_coloring, 0);
    assert_eq!(look.flames_translucent, 0);
    assert_eq!(look.flames_min_limit, 0.0);
    assert_eq!(look.flames_density_scale, 1.0);
    assert_eq!(look.flames_opacity, 1.0);
    assert_eq!(look.render_smoke, 1);
    assert_eq!(look.smoke_remap_temperature, 0);
    assert_eq!(look.smoke_remap_min, 0.0);
    assert_eq!(look.smoke_remap_max, 1.0);
    assert_eq!(look.smoke_remap_ramp, 1.0);
    assert_eq!(look.smoke_coloring, 0);
    assert_eq!(look.smoke_min_limit, 0.0);
    assert_eq!(look.smoke_density_clamp, 0.0);
    assert_eq!(look.smoke_density_scale, 1.0);
    // The two shipped looks agree on every new row, so a default Render node
    // and the fire look pack the same new floats.
    let packed_default = look.pack();
    let packed_fire = fire.pack();
    // The new look adds a light vignette and dithering (195, 196) and clamps
    // the light march density (226); every other row of the 0.13.0 block still
    // matches between the legacy and fire looks.
    for index in 188..292 {
        if index == 226 {
            assert_eq!(packed_default[index], 0.0, "legacy keeps no density clamp");
            assert_eq!(packed_fire[index], 0.8, "the fire look clamps at 0.8");
        } else if index == 195 {
            assert_eq!(packed_default[index], 0.0, "legacy has no vignette");
            assert_eq!(
                packed_fire[index], 0.22,
                "the fire look adds a light vignette"
            );
        } else if index == 196 {
            assert_eq!(packed_default[index], 0.0, "legacy has no dithering");
            assert_eq!(packed_fire[index], 0.4, "the fire look dithers");
        } else {
            assert_eq!(
                packed_default[index], packed_fire[index],
                "new row {index} differs between the legacy and fire looks"
            );
        }
    }
    assert_eq!(
        &packed_default[292..316],
        &packed_fire[292..316],
        "the 0.15.0 rows start off in both shipped looks"
    );
    assert_eq!(
        &packed_default[316..328],
        &packed_fire[316..328],
        "the 0.16.0 rows start at the old values in both shipped looks"
    );
    assert_eq!(
        &packed_default[328..340],
        &packed_fire[328..340],
        "the 0.18.0 rows start off in both shipped looks"
    );
}

/// The v0.14.0 default look packs exactly the floats v0.13.0 wrote, and the
/// 0.15.0 rows are appended after them. The golden hash is FNV-1a over the bit
/// patterns of every float of `LookSettings::pack()`.
///
/// v0.22.0 phase 1 moved the hash from `0x2307701e2c7e1cc0` to
/// `0x2e5fa74e50250053`: the default ramp is now the LOOK SPEC blackbody
/// ramp instead of the artist fire ramp, and the default hot-core bloom is
/// 0.25 with threshold 1.2 instead of 0.10 with threshold 1.0.
///
/// v0.22.0 phase 3 moved the first-292-float hash to `0xc7b59c44563a0490`: the
/// default smoke albedo is now the clean, cool smoke colour (0.88, 0.92, 0.96)
/// instead of the old warm grey (0.66, 0.68, 0.72).
///
/// v0.22.0 phase 4 appends four detail erosion rows at floats 368..371 and
/// moves the golden hash over the full block from `0xc7b59c44563a0490`
/// (first 292 floats) to `0x47f39f3bb92fda42`; the old prefix hash is still checked
/// below so the legacy 0.14.0 window stays frozen.
///
/// v0.22.0 phase 5 tunes the default detail rows from 0.34/3.2/0.65/0.55 to
/// 0.48/2.4/0.70/0.70 so wisps read at full size, moving the full-block hash
/// from `0x47f39f3bb92fda42` to `0x48a7b2e9b41e16c4`; the prefix hash stays
/// `0xc7b59c44563a0490`.
///
/// v0.37.0 appends the 68-float render quality block after the frozen
/// 420-float frame, so the 372-float golden hash stays
/// `0x48a7b2e9b41e16c4` and the full 488-float block moves to
/// `0xef27bc9c0005b1fe`.
#[test]
fn the_default_look_pack_matches_0_13_0() {
    let pack = LookSettings::default().pack();
    let hash_pack = |slice: &[f32]| {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for value in slice {
            for byte in value.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        hash
    };
    // 0.32.0 appends the 48-float split Volume Processing block and 0.37.0
    // appends the 68-float render quality block after the frozen 372-float
    // frame. The old golden hash still covers those 372 floats exactly; the
    // full 488-float block has its own hash below.
    let hash = hash_pack(&pack[..372]);
    assert_eq!(
        hash, 0x48a7b2e9b41e16c4,
        "the 372-float golden frame moved away from v0.22.0 phase 4 (hash {hash:#018x})"
    );
    let full = hash_pack(&pack);
    assert_eq!(
        full, 0xef27bc9c0005b1fe,
        "the full 488-float block moved (hash {full:#018x})"
    );
    assert_eq!(
        hash_pack(&pack[..292]),
        0xc7b59c44563a0490,
        "the v0.14.0 legacy block stays unchanged"
    );
    assert_eq!(pack[292], 0.0, "spot light starts off");
    assert_eq!(pack[299], 0.0, "spot light starts dark");
    assert_eq!(pack[311], 0.0, "colour override starts off");
    assert_eq!(pack[315], 0.0, "camera look at starts off");
    assert_eq!(pack[316], 0.0, "spot penumbra keeps the old edge");
    assert_eq!(pack[317], 0.0, "spot bulb starts as a point");
    assert_eq!(pack[318], 0.0, "camera look fov keeps the lens fov");
    assert_eq!(
        pack[319], 0.0,
        "camera look space defaults to Fixed Position"
    );
    assert_eq!(
        &pack[320..323],
        &[0.0, 0.0, 0.0],
        "camera position keeps the eye"
    );
    assert_eq!(pack[323], 3.0, "camera radius default");
    assert_eq!(pack[324], 0.0, "camera yaw default");
    assert_eq!(pack[325], 0.0, "camera pitch default");
    assert_eq!(&pack[344..347], &[0.27, 0.23, 0.21], "soot albedo");
    assert_eq!(pack[347], 1.0, "soot strength");
    assert_eq!(pack[348], 0.0, "legacy has no multiple scattering");
}

#[test]
fn multiple_scattering_keeps_the_lit_face_three_to_five_times_brighter() {
    let look = LookSettings::fire();
    assert!((32..=48).contains(&(look.light_steps + 8)));
    assert!(
        look.shadow_density_clamp > 0.0,
        "the light march clamps density"
    );
    assert!((0.3..=0.6).contains(&look.multiple_scattering));
    let lit = look.ms_lift(1.0);
    let dark = look.ms_lift(0.0);
    let ratio = lit / dark;
    assert!(
        (3.0..=5.0).contains(&ratio),
        "lit face / shadow face is {ratio}, expected 3 to 5"
    );
    assert!(dark > 0.2 && dark < 0.35, "the interior stays dark grey");
    assert_eq!(look.pack()[348], look.multiple_scattering);
    // The old look keeps the single-scattered shadow exactly.
    let legacy = LookSettings::legacy();
    assert_eq!(legacy.ms_lift(0.0), 0.0);
    assert_eq!(legacy.ms_lift(0.5), 0.5);
}

#[test]
fn the_fire_look_ships_with_the_studio_stage_and_light_rig() {
    let look = LookSettings::fire();
    assert_eq!(look.stage_on, 1);
    assert_eq!(look.stage_ground_on, 1);
    assert_eq!(look.rim_on, 1);
    assert!(look.stage_environment > 0.0 && look.stage_environment <= 1.0);
    assert!(look.stage_contact_shadow > 0.0);
    let ratio = look.rim_intensity / look.key_intensity;
    assert!(
        (0.25..=0.40).contains(&ratio),
        "rim is {ratio} of the key, expected 25 to 40 percent"
    );
    let warm = kelvin_color(3000.0);
    assert!(
        warm[0] > warm[2] * 2.0 && warm[1] > warm[2],
        "3000 K key is warm: {warm:?}"
    );
    let cool = kelvin_color(7500.0);
    assert!(
        cool[2] > cool[0] && cool[2] >= cool[1],
        "7500 K rim is cool: {cool:?}"
    );
    assert_eq!(look.key_color, kelvin_color(3000.0));
    assert_eq!(look.rim_color, kelvin_color(8000.0));
    assert_eq!(look.ambient_color, kelvin_color(8000.0));
    assert!(look.ambient <= 0.08, "ambient stays low");
    assert!(
        look.background_top[2] > look.background_top[0],
        "cool studio top"
    );
    assert!(look.background_top.iter().sum::<f32>() < 0.6, "dark studio");
    // The stage and rig rows still sit in the frozen 372-float frame; 0.32.0
    // appends 48 floats and 0.37.0 appends 68 floats after it.
    let pack = look.pack();
    assert_eq!(pack.len(), 488);
    assert_eq!(&pack[352..356], &[1.0, 1.0, 0.84, 0.85]);
    assert_eq!(&pack[356..360], &[0.12, 0.135, 0.16, 0.75]);
    assert_eq!(pack[363], 1.0, "rim on");
    assert_eq!(&pack[364..367], &look.rim_color);
    assert_eq!(pack[367], look.rim_intensity);
    assert_eq!(&pack[368..372], &[0.48, 2.4, 0.70, 0.70]);
    // The legacy look keeps no stage, no rim and no detail erosion.
    let legacy = LookSettings::default().pack();
    assert_eq!(&legacy[352..354], &[0.0, 0.0]);
    assert_eq!(legacy[363], 0.0);
    assert_eq!(legacy[367], 0.0);
    assert_eq!(legacy[368], 0.48);
}

/// The three alpha blending modes keep their saved numbers: Opaque is 0,
/// Alpha is 1, and Straight Alpha is 2, the colour-divide branch.
#[test]
fn the_alpha_blending_modes_are_opaque_alpha_and_straight_alpha() {
    let mut look = LookSettings::fire();
    assert_eq!(look.pack()[201], 0.0, "Opaque starts at 0");
    look.alpha_blend = 1;
    assert_eq!(look.pack()[201], 1.0, "Alpha is 1");
    look.alpha_blend = 2;
    assert_eq!(look.pack()[201], 2.0, "Straight Alpha is 2");
}

/// The new block is guarded so the defaults of 0.13.0 give back exactly the
/// floats 0.12.0 wrote for the old block (indices 0 to 188).
#[test]
fn the_new_rows_do_not_touch_the_old_block() {
    let look = LookSettings::default();
    let mut changed = look;
    changed.vibrance = 0.7;
    changed.ao_active = 1;
    changed.render_flames = 0;
    changed.render_smoke = 0;
    assert_eq!(&look.pack()[..188], &changed.pack()[..188]);
}

// ---- v0.46.0 render settings and AOV tests ----

fn fnv_pack(values: &[f32]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for value in values {
        for byte in value.to_bits().to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

#[test]
fn v046_controls_have_defaults_and_reach_their_own_pack_lanes() {
    let look = LookSettings::fire();
    assert_eq!(look.self_shadow_distance, 0.65);
    assert_eq!(look.emission_temperature_count, 0);
    assert_eq!(look.emission_density_count, 0);
    let base = look.pack_v046();
    assert_eq!(&base[..488], &look.pack(), "the frozen frame stays first");
    assert!((base[488] - 0.65).abs() < 1.0e-6);
    assert_eq!(base.len(), openember_render::LOOK_FLOATS_V046);

    let mut far = look;
    far.self_shadow_distance = 9.0;
    assert_eq!(far.pack_v046()[488], 4.0, "the reach clamps to 4");
    far.self_shadow_distance = 0.0;
    assert_eq!(far.pack_v046()[488], 0.05, "the reach clamps to 0.05");

    let mut ramp = look;
    let stops = [[1.0, 0.5, 0.25, 0.0, 0.5], [0.25, 0.5, 1.0, 1.0, 2.0]];
    ramp.emission_temperature_ramp[..2].copy_from_slice(&stops);
    ramp.emission_temperature_count = 2;
    let packed = ramp.pack_v046();
    assert_eq!(packed[489], 2.0);
    assert_eq!(&packed[492..496], &[1.0, 0.5, 0.25, 0.5]);
    assert_eq!(packed[496], 0.0);
    assert_eq!(&packed[500..504], &[0.25, 0.5, 1.0, 2.0]);
    assert_eq!(packed[504], 1.0);
    // The frozen block does not move for a v0.46.0 row.
    assert_eq!(packed[..488], base[..488]);
}

#[test]
fn v046_variable_emission_ramps_interpolate_colour_and_value() {
    let stops = [[1.0, 0.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 1.0, 2.0]];
    assert_eq!(emission_at_value(&stops, 0.0), [0.0, 0.0, 0.0]);
    assert_eq!(emission_at_value(&stops, 1.0), [0.0, 0.0, 2.0]);
    let middle = emission_at_value(&stops, 0.5);
    assert!(
        middle[0] > 0.0 && middle[2] > 0.0,
        "mid stop blends: {middle:?}"
    );
    assert!(emission_at_value(&[], 0.5) == [0.0; 3]);

    let mut look = LookSettings::fire();
    look.emission_ramp_on = 1;
    look.emission_temperature_ramp[..2].copy_from_slice(&stops);
    look.emission_temperature_count = 2;
    let hot = look.emission_colour(4.0, 0.5);
    assert_eq!(hot, [0.0, 0.0, 2.0], "the variable ramp drives emission");
    // A density ramp multiplies the colour by its own value.
    look.emission_density_ramp[..2]
        .copy_from_slice(&[[1.0, 1.0, 1.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0, 0.5]]);
    look.emission_density_count = 2;
    let dense = look.emission_colour(4.0, 0.0);
    assert!(
        (dense[2] - 2.0).abs() < 1.0e-5,
        "density value 1 keeps 2.0: {dense:?}"
    );
    let thin = look.emission_colour(4.0, 1.0);
    assert!(
        (thin[2] - 1.0).abs() < 1.0e-5,
        "density value 0.5 halves it: {thin:?}"
    );
}

#[test]
fn volume_light_shadow_taps_follow_self_shadow_steps_and_zero_disables() {
    let mut look = LookSettings::fire();
    for (steps, packed) in [(0u32, 0.0f32), (1, 1.0), (4, 4.0), (8, 8.0), (40, 32.0)] {
        look.self_shadow_steps = steps;
        assert_eq!(
            look.pack()[420],
            packed,
            "self_shadow_steps {steps} packs into vol_meta.x"
        );
    }
    // Desktop volume_light_at uses self_shadow_steps (not shadow_steps, the key
    // light march): 0 disables the light shadow and 1/2 use max(steps, 2).
    let src = include_str!("../src/raymarch.wgsl");
    assert!(src.contains("let steps = max(look_self_shadow_steps(), 2);"));
    assert!(src.contains("density_scale > 0.0 && look_self_shadow_steps() > 0"));
}

#[test]
fn velocity_transform_samples_at_the_transformed_point_like_density() {
    let src = include_str!("../src/raymarch.wgsl");
    let start = src
        .find("fn sample_velocity(position: vec3<f32>) -> vec3<f32> {")
        .expect("sample_velocity exists");
    let end = start + src[start..].find('}').expect("sample_velocity closes");
    let body = &src[start..end];
    assert!(
        body.contains("let point = look_volume_point(position);"),
        "sample_velocity applies the volume Transform like read_density"
    );
    assert!(
        body.contains("aux_cell(point, textureDimensions(velocity_volume))"),
        "velocity is read at the transformed point"
    );
    // Pressure keeps its raw grid, as on web.
    let pstart = src
        .find("fn sample_pressure(position: vec3<f32>) -> f32 {")
        .expect("sample_pressure exists");
    let pend = pstart + src[pstart..].find('}').expect("sample_pressure closes");
    assert!(!src[pstart..pend].contains("look_volume_point"));
}

#[test]
fn v046_golden_hashes_hold_for_three_settings_combinations() {
    let default = LookSettings::fire().pack_v046();
    let mut shadows = LookSettings::fire();
    shadows.shadows_on = 0;
    shadows.self_shadow = 0;
    shadows.shadow_softness = 0.75;
    shadows.self_shadow_distance = 1.25;
    let shadow_pack = shadows.pack_v046();
    let mut grade = LookSettings::fire();
    grade.tonemap = 3;
    grade.exposure = 2.5;
    grade.gamma = 1.8;
    grade.emission_ramp_on = 1;
    grade.emission_temperature_ramp[..2]
        .copy_from_slice(&[[1.0, 0.2, 0.05, 0.0, 0.25], [0.9, 0.95, 1.0, 1.0, 1.5]]);
    grade.emission_temperature_count = 2;
    grade.emission_density_ramp[..2]
        .copy_from_slice(&[[1.0, 1.0, 1.0, 0.0, 0.5], [1.0, 1.0, 1.0, 1.0, 1.0]]);
    grade.emission_density_count = 2;
    let grade_pack = grade.pack_v046();
    let d = fnv_pack(&default);
    let s = fnv_pack(&shadow_pack);
    let g = fnv_pack(&grade_pack);
    assert_eq!(d, 0xb61cda7a6184dd01, "default v0.46.0 pack");
    assert_eq!(s, 0x66bca2d54b5d86be, "shadows off, soft and far pack");
    assert_eq!(
        g, 0xa6863c7340fa6bb7,
        "reinhard, exposure and emission ramps pack"
    );
}
