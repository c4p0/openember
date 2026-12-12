//! Pattern tokens for file names.

use openember_io::export::Format;
use openember_io::export::manifest::extension_of;
use openember_io::export::naming;

#[test]
fn the_default_pattern_pads_the_frame_number() {
    let name = naming::file_name(naming::DEFAULT_PATTERN, "plume", 42, "png");
    assert_eq!(name, "plume_0042.png");
    let name = naming::file_name(naming::DEFAULT_PATTERN, "explosion", 7, "exr");
    assert_eq!(name, "explosion_0007.exr");
}

#[test]
fn every_token_and_literal_text_works() {
    assert_eq!(naming::file_name("{frame}", "x", 9, "png"), "9.png");
    assert_eq!(
        naming::file_name("shot_{name}_v2_{frame:02}.{ext}", "plume", 5, "exr"),
        "shot_plume_v2_05.exr"
    );
    assert_eq!(
        naming::file_name("{name}_{frame:06}.{ext}", "a", 1234, "vdb"),
        "a_001234.vdb"
    );
    // An unknown token is literal text.
    assert_eq!(
        naming::file_name("{name}_{foo}.{ext}", "a", 1, "png"),
        "a_{foo}.png"
    );
    // A missing {ext} gets the extension of the format.
    assert_eq!(
        naming::file_name("frame_{frame:03}", "a", 3, "png"),
        "frame_003.png"
    );
}

#[test]
fn each_format_has_one_extension() {
    assert_eq!(extension_of(Format::Png), "png");
    assert_eq!(extension_of(Format::Exr), "exr");
    assert_eq!(extension_of(Format::Vdb), "vdb");
    assert_eq!(extension_of(Format::Flipbook), "png");
    assert_eq!(Format::from_name("exr"), Some(Format::Exr));
    assert_eq!(Format::from_name("nope"), None);
    assert_eq!(Format::Flipbook.label(), "Flipbook");
}
