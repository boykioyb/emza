#[cfg_attr(
    not(debug_assertions),
    expect(
        dead_code,
        reason = "M2-T16 wires protocol events to the Inspector in release"
    )
)]
pub mod state;
pub mod view;
