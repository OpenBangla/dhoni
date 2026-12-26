use dhoni::{avro, khipro};

#[test]
fn decomposed_o_matches_precomposed() {
    check_spellings("ক\u{09C7}\u{09BE}", "কো");
}

#[test]
fn decomposed_au_matches_precomposed() {
    check_spellings("ক\u{09C7}\u{09D7}", "কৌ");
}

fn check_spellings(split: &str, composed: &str) {
    assert_eq!(avro::convert(split), avro::convert(composed));
    assert_eq!(khipro::convert(split), khipro::convert(composed));
    assert_eq!(
        avro::convert_variants(split),
        avro::convert_variants(composed)
    );
    assert_eq!(
        khipro::convert_variants(split),
        khipro::convert_variants(composed)
    );
}
