use codec::morse_codify::MorseCodify;

#[test]
fn test_encode_and_decode() {
    let morse = MorseCodify::new();

    let encoded = morse.encode("SOS");
    assert_eq!(encoded, "... --- ...");

    let decoded = morse.decode("... --- ...");
    assert_eq!(decoded, "SOS");
}
