use systemprompt_harness_shared::theme::Color;

#[test]
fn mix_moves_toward_the_other_colour() {
    let mixed = Color::hex(0x00_00_00).mix(Color::hex(0xFF_FF_FF), 0.5);
    assert_eq!(mixed.rgb(), 0x80_80_80);
    assert_eq!(
        Color::hex(0x12_34_56)
            .mix(Color::hex(0xFF_FF_FF), 0.0)
            .rgb(),
        0x12_34_56
    );
}

#[test]
fn hex_round_trips_alpha() {
    assert_eq!(Color::hex(0x1a_2b_3c).to_hex(), "#1a2b3c");
    assert_eq!(Color::hex(0x1a_2b_3c).with_alpha(0.5).to_hex(), "#1a2b3c80");
}
