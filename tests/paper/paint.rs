use super::*;

#[test]
fn path_paint_preserves_prose_and_visible_diagrams() {
    let (out, md) = convert(Path::new("tests/fixtures/path-paint.pdf"));
    // Same prose with no path, opaque and translucent white, transparent
    // fill, transparent stroke, both transparent, and an unpainted path.
    for page in 1..=7 {
        ordered(
            page_text(&md, page),
            &[
                "First paragraph",
                "Fifth paragraph",
                "Tenth paragraph",
                "Our final discussion",
            ],
        );
    }

    // Red outlines with white and transparent interiors, then a white mask on black.
    let page = page_text(&md, 8);
    ordered(page, &["![", "Our final discussion"]);
    assert!(!page.contains("Native label"));
    let mut edges = 0;
    let mut mask = false;
    for path in image_paths(page) {
        let img = image::open(out.path().join(path)).unwrap().to_rgb8();
        edges += img
            .rows()
            .map(|row| {
                let mut inside = false;
                let mut starts = 0;
                for pixel in row {
                    let red = pixel.0 == [255, 0, 0];
                    if red && !inside {
                        starts += 1;
                    }
                    inside = red;
                }
                starts
            })
            .max()
            .unwrap();
        let w = img.width();
        mask |= (0..img.height()).any(|y| {
            [w / 4, w / 2, 3 * w / 4].map(|x| img.get_pixel(x, y).0) == [[0; 3], [255; 3], [0; 3]]
        });
    }
    assert_eq!(edges, 4, "both outlines");
    assert!(mask);
}
