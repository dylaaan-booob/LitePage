use super::{Path, convert, image_paths, ordered, page_text};

#[test]
fn numbered_title_and_complete_description_stay_with_table() {
    let (out, md) = convert(Path::new("tests/fixtures/caption.pdf"));
    ordered(page_text(&md, 1), &["Table I shows", "![", "A discussion"]);
    assert!(
        !md.contains("TABLE") && !md.contains("Accuracy") && !md.contains("held-out"),
        "{md}"
    );
    let image = image::open(out.path().join(image_paths(&md).next().unwrap()))
        .unwrap()
        .to_rgb8();
    let mut rows = image.rows();
    for color in [[255, 0, 0], [0, 0, 255], [0, 255, 0], [0, 0, 0]] {
        assert!(rows.any(|mut row| row.any(|p| p.0 == color)));
    }
}

#[test]
fn centered_caption_belongs_to_both_panels() {
    let (out, md) = convert(Path::new("tests/fixtures/panels.pdf"));
    ordered(
        &md,
        &[
            "A pair",
            "![",
            "We report the complete",
            "We next discuss",
            "Further discussion",
        ],
    );
    assert!(!md.contains("Two samples"));
    ordered(
        page_text(&md, 2),
        &["Another chart", "![", "We compare", "Figure 1. The pattern"],
    );
    let image = image::open(out.path().join(image_paths(&md).next().unwrap()))
        .unwrap()
        .to_rgb8();
    let mut rows = image.rows();
    for color in [[255, 0, 0], [0, 0, 255], [0, 255, 0]] {
        assert!(rows.any(|mut row| row.any(|p| p.0 == color)));
    }
}

#[test]
fn consistent_prefix_emphasis_resolves_an_ambiguous_label() {
    let (out, md) = convert(Path::new("tests/fixtures/styles.pdf"));
    ordered(page_text(&md, 2), &["![", "Figure 1 shows", "Discussion"]);
    let caption = page_text(&md, 1);
    assert!(!caption.contains("Average speed"), "{md}");
    let image = image::open(out.path().join(image_paths(caption).next().unwrap()))
        .unwrap()
        .to_rgb8();
    assert!(image.pixels().any(|p| p.0 == [0, 0, 255]));
    assert!(image.pixels().any(|p| p.0 == [255, 0, 0]));
}

#[test]
fn mixed_prefix_styles_cannot_discard_the_only_candidate_for_another_number() {
    let (_, md) = convert(Path::new("tests/fixtures/mixed.pdf"));
    ordered(
        &md,
        &[
            "Figure 1 Average speed",
            "Figure 1 shows",
            "Figure 2 Average cost",
            "Figure 3 is discussed",
        ],
    );
}

#[test]
#[ignore = "set VIT_PDF to arXiv 2010.11929"]
fn keeps_discussion_and_wrapped_figure_references_in_prose() {
    let (_, md) = convert(Path::new(&std::env::var("VIT_PDF").unwrap()));
    ordered(page_text(&md, 15), &["Figure 5 from the paper"]);
    ordered(
        page_text(&md, 17),
        &[
            "the difference in performance is fully explained",
            "Figure 9.",
        ],
    );
    ordered(page_text(&md, 18), &["Table 8 summarizes"]);
}

#[test]
fn centered_number_alone_stays_with_table() {
    let (out, md) = convert(Path::new("tests/fixtures/title.pdf"));
    ordered(&md, &["Table I shows", "![", "A discussion"]);
    assert!(!md.contains("TABLE"), "{md}");
    let image = image::open(out.path().join(image_paths(&md).next().unwrap()))
        .unwrap()
        .to_rgb8();
    assert!(image.pixels().any(|p| p.0 == [255, 0, 0]));
    assert!(image.pixels().any(|p| p.0 == [0, 0, 0]));
}
