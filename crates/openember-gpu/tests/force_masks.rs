//! Numbers from the force pass: channel masks, stacking and the old path.

mod common;

use common::{empty, has_gpu, index, params, run, seeded, wind};

#[test]
fn density_only_mask_leaves_velocity_alone() {
    if !has_gpu() {
        return;
    }
    let mut volume = empty();
    for (i, value) in volume.density.iter_mut().enumerate() {
        if i % 7 == 0 {
            *value = 1.0;
        }
    }
    let mut solver = seeded(&volume).expect("seed");
    let before = solver.read_volume().expect("read before");
    solver
        .step_with_forces(&params(), &[wind([1.0, 0.0, 0.0], 6.0, 1)])
        .expect("density step");
    let after = solver.read_volume().expect("read after");
    assert!(
        after.velocity.iter().all(|v| *v == [0.0; 3]),
        "velocity moved with a density-only mask"
    );
    let moved = before
        .density
        .iter()
        .zip(&after.density)
        .any(|(a, b)| (a - b).abs() > 1.0e-6);
    assert!(moved, "the density channel did nothing");
}

#[test]
fn velocity_only_mask_leaves_the_scalars_alone() {
    if !has_gpu() {
        return;
    }
    let volume = run(&[wind([0.0, 0.0, 1.0], 6.0, 4 | 8 | 16)]).expect("velocity step");
    assert!(volume.density.iter().all(|v| *v == 0.0));
    assert!(volume.temperature.iter().all(|v| *v == 0.0));
    assert!(volume.velocity.iter().any(|v| v[2] != 0.0));
}

#[test]
fn two_forces_add_up() {
    if !has_gpu() {
        return;
    }
    let x = wind([1.0, 0.0, 0.0], 4.0, 4);
    let y = wind([0.0, 1.0, 0.0], 3.0, 8);
    let only_x = run(&[x]).expect("x step");
    let only_y = run(&[y]).expect("y step");
    let both = run(&[x, y]).expect("both step");
    let i = index(16, 16, 16);
    // The two forces add before the pressure projection, and the fixed
    // multigrid projection is linear, so the combined step is the sum of the
    // two single-force steps in every component. Comparing X and Y separately
    // against only_x/only_y ignores the pressure gradient each force induces
    // across the other component.
    for axis in 0..3 {
        let sum = only_x.velocity[i][axis] + only_y.velocity[i][axis];
        let got = both.velocity[i][axis];
        assert!(
            (got - sum).abs() < 1.0e-4,
            "component {axis}: both {got:e} vs only_x + only_y {sum:e}"
        );
    }
}

#[test]
fn an_empty_force_list_matches_step_device() {
    if !has_gpu() {
        return;
    }
    let mut volume = empty();
    for (i, value) in volume.density.iter_mut().enumerate() {
        if i % 5 == 0 {
            *value = 0.5;
        }
    }
    for (i, value) in volume.temperature.iter_mut().enumerate() {
        if i % 11 == 0 {
            *value = 1.5;
        }
    }
    let mut plain = seeded(&volume).expect("seed plain");
    let mut forced = seeded(&volume).expect("seed forced");
    plain.step_device(&params()).expect("plain step");
    forced
        .step_with_forces(&params(), &[])
        .expect("forced step");
    let a = plain.read_volume().expect("plain read");
    let b = forced.read_volume().expect("forced read");
    assert_eq!(a.density, b.density);
    assert_eq!(a.temperature, b.temperature);
    assert_eq!(a.velocity, b.velocity);
}
