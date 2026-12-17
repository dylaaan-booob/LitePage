use super::*;

#[test]
fn moving_rotated_arxiv_stamp_preserves_columns_and_illustration() {
    for variant in ["bare", "side", "move"] {
        let (out, md) = convert(Path::new(&format!("tests/fixtures/columns-{variant}.pdf")));
        ordered(
            &md,
            &[
                "Reading across two columns",
                "arXiv:example",
                "L23",
                "![",
                "R10",
                "R23",
            ],
        );
        for text in [
            "unlistedDraft",
            "cs.CV",
            "Jan",
            "2024",
            "Signal",
            "Figure 1",
        ] {
            assert!(!md.contains(text), "{variant}: {md}");
        }
        let path = image_paths(&md).next().unwrap();
        let img = image::open(out.path().join(path)).unwrap().to_rgb8();
        // Red trace, blue rotated axis label and green caption in reading order.
        let mut rows = img.rows();
        assert!(rows.any(|mut row| row.any(|p| p.0 == [255, 0, 0])));
        assert!(img.pixels().any(|p| p.0 == [0, 0, 255]));
        assert!(rows.any(|mut row| row.any(|p| p[1] > p[0] && p[1] > p[2])));
    }
}
