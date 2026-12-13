use super::{Mode, MorseApp};

#[test]
fn converts_text_to_morse() {
    let mut app = MorseApp {
        input: "SOS".to_owned(),
        ..Default::default()
    };

    app.convert();

    assert_eq!(app.output, "... --- ...");
}

#[test]
fn converts_morse_to_text() {
    let mut app = MorseApp {
        mode: Mode::Decode,
        input: "... --- ...".to_owned(),
        ..Default::default()
    };

    app.convert();

    assert_eq!(app.output, "SOS");
}

#[test]
fn decodes_word_separators_without_changing_the_codec() {
    let mut app = MorseApp {
        mode: Mode::Decode,
        input: ".... .. / .... . .-.. .-.. ---".to_owned(),
        ..Default::default()
    };

    app.convert();

    assert_eq!(app.output, "HI HELLO");
}

#[test]
fn swap_changes_direction_and_moves_output_to_input() {
    let mut app = MorseApp {
        input: "SOS".to_owned(),
        output: "... --- ...".to_owned(),
        ..Default::default()
    };

    app.swap();

    assert_eq!(app.mode, Mode::Decode);
    assert_eq!(app.input, "... --- ...");
    assert_eq!(app.output, "SOS");
}

#[test]
fn clear_resets_fields_and_copy_status() {
    let mut app = MorseApp {
        input: "SOS".to_owned(),
        output: "... --- ...".to_owned(),
        copied: true,
        ..Default::default()
    };

    app.clear();

    assert!(app.input.is_empty());
    assert!(app.output.is_empty());
    assert!(!app.copied);
}
