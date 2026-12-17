use std::{fs, path::Path, process::Command};
fn page_text(md: &str, page: usize) -> &str {
    md.split_once(&format!("<!-- Page {page} -->"))
        .unwrap()
        .1
        .split("<!-- Page ")
        .next()
        .unwrap()
}

fn ordered(page: &str, anchors: &[&str]) {
    let mut rest = page;
    for &anchor in anchors {
        if !anchor.starts_with("![") {
            assert_eq!(page.matches(anchor).count(), 1, "{anchor}: {page}");
        }
        rest = rest
            .split_once(anchor)
            .unwrap_or_else(|| panic!("missing {anchor}: {page}"))
            .1;
    }
}

fn image_paths(md: &str) -> impl Iterator<Item = &str> {
    md.lines()
        .filter(|line| line.starts_with("!["))
        .map(|line| {
            let (_, target) = line.split_once("](").expect("Markdown image");
            let path = target.strip_suffix(')').unwrap();
            assert!(Path::new(path).starts_with("images"));
            path
        })
}

fn convert(input: &Path) -> (tempfile::TempDir, String) {
    let out = tempfile::tempdir().unwrap();
    assert!(
        Command::new(env!("CARGO_BIN_EXE_litepage"))
            .arg(input)
            .arg(out.path())
            .status()
            .unwrap()
            .success()
    );
    let md = fs::read_to_string(out.path().join("paper.md")).unwrap();
    for path in image_paths(&md) {
        image::open(out.path().join(path)).unwrap();
    }
    (out, md)
}
#[test]
#[ignore = "set TRANSFORMER_PDF to arXiv 1706.03762"]
fn transformer_keeps_title_between_rules_and_preserves_word_single_in_prose() {
    let (_, md) = convert(Path::new(&std::env::var("TRANSFORMER_PDF").unwrap()));
    ordered(
        page_text(&md, 1),
        &["![", "Attention Is All You Need", "![", "Noam Shazeer"],
    );
    let page = page_text(&md, 4);
    assert!(
        page.contains("a single hidden layer") && page.contains("a single attention function"),
        "{page}"
    );
}

#[test]
fn reads_illustration_in_place_across_pages() {
    let (out, md) = convert(Path::new("tests/fixtures/experiment.pdf"));
    assert!(!md.contains("Inside"), "{md}");
    assert_eq!(md.matches("![").count(), 1);
    ordered(
        &md,
        &[
            "<!-- Page 1 -->",
            "A short paper",
            "Before the experiment.",
            "![",
            "After the experiment.",
            "<!-- Page 2 -->",
            "Conclusions",
        ],
    );
    let path = image_paths(&md).next().unwrap();
    let img = image::open(out.path().join(path)).unwrap().to_rgb8();
    let (w, h) = img.dimensions();
    assert_eq!(img.get_pixel(w / 4, h / 4).0, [255, 0, 0]);
    assert_eq!(img.get_pixel(3 * w / 4, 3 * h / 4).0, [255, 255, 0]);
    assert!(
        img.pixels().any(|pixel| pixel.0.iter().all(|&v| v < 60)),
        "missing printed label"
    );
}

#[test]
#[ignore = "set RESNET_PDF to arXiv 1512.03385"]
fn resnet_keeps_spanning_material_above_columns() {
    let (_, md) = convert(Path::new(&std::env::var("RESNET_PDF").unwrap()));
    let first = page_text(&md, 1);
    assert!(first.contains("Deep Residual Learning for Image Recognition"));
    let four = page_text(&md, 4);
    let (left, right) = four.split_once("Residual Network. Based on").unwrap();
    assert!(left.contains("![Page 4]") || left.contains("Figure 3. Example network architectures"));
    let (_, experiments) = right.split_once("3.4. Implementation").unwrap();
    assert!(experiments.contains("We have observed the degradation problem - the"));
    let page = page_text(&md, 5);
    ordered(
        page,
        &[
            "![Page 5]",
            "34-layer plain net has higher",
            "have exponentially low convergence rates",
            "reducing of the training error3",
            "The reason for such",
            "We have three major observations",
            "Second, compared to its plain",
            "3We have experimented with more training",
        ],
    );
    assert!(!page.contains("Training on ImageNet"));
}

#[test]
#[ignore = "set ADAM_PDF to arXiv 1412.6980"]
fn adam_keeps_discussion_between_illustrations() {
    let (_out, md) = convert(Path::new(&std::env::var("ADAM_PDF").unwrap()));
    let pages = md
        .split_once("<!-- Page 6 -->")
        .unwrap()
        .1
        .split_once("<!-- Page 8 -->")
        .unwrap()
        .0;
    for label in [
        "Figure 1:",
        "Figure 2:",
        "Figure 3:",
        "iterations over entire dataset",
        "training cost over 45 epochs",
    ] {
        assert!(!pages.contains(label), "leaked {label}");
    }
    ordered(
        pages,
        &[
            "![Page 6]",
            "training to prevent",
            "Multi-layer neural network are",
            "Convolutional neural networks (CNNs)",
            "<!-- Page 7 -->",
            "![Page 7]",
            "dropout noise is applied",
            "Interestingly, although",
        ],
    );
}

#[test]
#[ignore = "set TRANSFORMER_PDF to arXiv 1706.03762"]
fn transformer_keeps_shared_caption_and_table_layout() {
    let (_out, md) = convert(Path::new(&std::env::var("TRANSFORMER_PDF").unwrap()));
    for (n, body, labels) in [
        (
            4,
            "of the values, where",
            [
                "Figure 2:",
                "attention layers running in parallel",
                "Scaled Dot-Product Attention Multi-Head",
            ],
        ),
        (
            8,
            "Residual Dropout",
            ["Table 2:", "Training Cost (FLOPs)", "ByteNet"],
        ),
        (
            9,
            "We used beam search",
            ["Table 3:", "per-word perplexities", "Unlisted values"],
        ),
    ] {
        let page = page_text(&md, n);
        ordered(page, &["![", body]);
        for label in labels {
            assert!(!page.contains(label), "leaked {label}");
        }
    }
}

#[test]
fn keeps_borderless_table_rows_together() {
    let (out, md) = convert(Path::new("tests/fixtures/table.pdf"));
    let between = md
        .split_once("We measure")
        .unwrap()
        .1
        .split_once("The cost increases")
        .unwrap()
        .0;
    for cell in ["Table 1:", "Control", "Adapted", "0.56"] {
        assert!(!md.contains(cell), "leaked {cell}");
    }
    let path = image_paths(between).next().unwrap();
    let img = image::open(out.path().join(path)).unwrap().to_rgb8();
    let mut rows = img.rows();
    assert!(rows.any(|mut row| row.any(|p| p.0 == [0, 0, 255])));
    assert!(rows.any(|mut row| row.any(|p| p.0 == [255, 0, 0])));
}
#[path = "paper/equations.rs"]
mod equations;

#[test]
fn preserves_isolated_trace_without_native_text() {
    let (out, md) = convert(Path::new("tests/fixtures/trace.pdf"));
    let trace = md
        .split_once("red trace")
        .unwrap()
        .1
        .split_once("response dips")
        .unwrap()
        .0;
    let path = image_paths(trace).next().unwrap();
    assert!(
        image::open(out.path().join(path))
            .unwrap()
            .to_rgb8()
            .pixels()
            .any(|p| p.0 == [255, 0, 0])
    );
}

#[test]
fn keeps_extended_marks_with_the_expression() {
    let (out, md) = convert(Path::new("tests/fixtures/limits.pdf"));
    let expr = md
        .split_once("Before the expression.")
        .unwrap()
        .1
        .split_once("After the expression.")
        .unwrap()
        .0;
    assert!(!md.contains("x = y"));
    let path = image_paths(expr).next().unwrap();
    let img = image::open(out.path().join(path)).unwrap().to_rgb8();
    assert!(
        img.pixels().any(|p| p.0 == [255, 0, 0]),
        "lost lower end of the mark"
    );
    assert!(img.pixels().any(|p| p.0 == [0, 0, 255]));
}

#[test]
fn dense_plates_stay_in_order_across_footer_variants() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("plates.pdf");
    let fixture = include_str!("fixtures/plates.pdf");
    let mut reference = None;
    for footer in ["(Page 2)", "(2)", "(2024)"] {
        // Pad outside the PDF string to preserve stream lengths and xref offsets.
        fs::write(&input, fixture.replace("(Page 2)", &format!("{footer:>8}"))).unwrap();
        let (out, md) = convert(&input);
        ordered(
            &md,
            &[
                "Before the plates.",
                "<!-- Page 2 -->",
                "<!-- Page 3 -->",
                "<!-- Page 4 -->",
                "<!-- Page 5 -->",
                "After the plates.",
            ],
        );
        assert!(!md.contains("Panel"), "{md}");
        let second = page_text(&md, 2);
        let remaining: Vec<_> = second
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with("!["))
            .collect();
        if footer == "(2024)" {
            assert_eq!(remaining, ["2024"]);
            ordered(second, &["![", "![", "2024"]);
        } else {
            assert!(remaining.is_empty(), "{md}");
        }
        ordered(
            page_text(&md, 4),
            &[
                "continued from above.",
                "Results",
                "![",
                "![",
                "1 Data: https://example.org",
            ],
        );

        for n in 2..=4 {
            let mut panels = vec![];
            for path in image_paths(page_text(&md, n)) {
                let img = image::open(out.path().join(path)).unwrap().to_rgb8();
                let (w, h) = img.dimensions();
                let color = img.get_pixel(w / 2, h / 2).0;
                if n == 3 && panels.len() == 2 && img.pixels().all(|p| p[0] == p[1] && p[1] == p[2])
                {
                    continue; // The raster footer may be its own image.
                }
                // Check the panel extends to all four corners around its label.
                for x in [w / 10, w * 9 / 10] {
                    for y in [h / 10, h * 9 / 10] {
                        assert_eq!(img.get_pixel(x, y).0, color);
                    }
                }
                assert!(img.pixels().any(|p| p.0 == [0; 3]), "missing panel label");
                panels.push((color, w, h));
            }
            assert_eq!(
                panels.iter().map(|p| p.0).collect::<Vec<_>>(),
                [[0, 0, 255], [255, 0, 0]]
            );
            if n != 4 {
                assert_eq!(reference.get_or_insert_with(|| panels.clone()), &panels);
            }
        }
    }
}

#[test]
fn keeps_both_equations_when_the_first_overlaps_an_illustration() {
    let (out, md) = convert(Path::new("tests/fixtures/overlap.pdf"));
    let between = md
        .split_once("Before both equations.")
        .unwrap()
        .1
        .split_once("After both equations.")
        .unwrap()
        .0;
    assert!(
        !between.contains("u = v") && !between.contains("x = y"),
        "{md}"
    );
    let mut colors = vec![];
    for path in image_paths(between) {
        let img = image::open(out.path().join(path)).unwrap().to_rgb8();
        for color in [[0, 0, 255], [255, 0, 0]] {
            if img.pixels().any(|p| p.0 == color) {
                colors.push(color);
            }
        }
    }
    assert_eq!(colors, [[0, 0, 255], [255, 0, 0]]);
}

#[test]
#[ignore = "set SIGNATURE_PDF to arXiv 1607.04573"]
fn keeps_roman_table_captions_with_their_tables() {
    let (_, md) = convert(Path::new(&std::env::var("SIGNATURE_PDF").unwrap()));
    for label in [
        "Table I.",
        "Table II.",
        "Table III.",
        "ERRORS AND STANDARD DEVIATIONS",
    ] {
        assert!(!md.contains(label), "leaked {label}");
    }
    ordered(
        page_text(&md, 2),
        &[
            "from which we obtain the representation",
            "![Page 2]",
            "the signature). Multiple studies",
            "Table I shows the architectures",
        ],
    );
    ordered(
        &md,
        &[
            "Table II shows the detailed result",
            "<!-- Page 6 -->",
            "![Page 6]",
            "to slowly-traced skilled forgeries",
        ],
    );
}

#[path = "paper/captions.rs"]
mod captions;
#[test]
fn displayed_order_survives_rotation_with_and_without_labels_in_the_crop() {
    let (out, md) = convert(Path::new("tests/fixtures/positions.pdf"));
    // The two Method labels face opposite directions and share a top edge.
    // Page one has /Rotate 90 and bare bars. Page two adds a vertical
    // axis label and a caption, so the plot owns some native items.
    for n in [1, 2] {
        let page = page_text(&md, n);
        ordered(
            page,
            &[
                "Observations before",
                "Method A",
                "Method B",
                "First group Second group",
                "![",
                "The trial ended",
            ],
        );
        let path = image_paths(page).next().unwrap();
        let plot = image::open(out.path().join(path)).unwrap().to_rgb8();
        let (w, h) = plot.dimensions();
        assert_eq!(plot.get_pixel(w / 4, h / 2).0, [255, 0, 0]);
        assert_eq!(plot.get_pixel(3 * w / 4, h / 2).0, [0, 0, 255]);
        if n == 2 {
            assert!(!page.contains("Accuracy") && !page.contains("Outcome"));
            let dark = |p: &image::Rgb<u8>| p.0.iter().all(|&v| v < 60);
            assert!(
                plot.enumerate_pixels()
                    .any(|(x, y, p)| x < w / 4 && y < h / 2 && dark(p)),
                "axis label"
            );
            assert!(
                plot.rows().rev().take((h / 5) as usize).flatten().any(dark),
                "caption"
            );
        }
    }
}

#[path = "paper/arxiv.rs"]
mod arxiv;

#[test]
fn separated_page_numbers_are_omitted_but_uncertain_numbers_remain() {
    let (_, md) = convert(Path::new("tests/fixtures/margins.pdf"));
    assert_eq!(page_text(&md, 1).trim(), "Observation 1.");
    ordered(page_text(&md, 2), &["Observation 2.", "2024"]);
    ordered(page_text(&md, 3), &["Observation 3.", "Note 42"]);
    assert!(!page_text(&md, 4).contains("Page 4"));
}

#[test]
fn alternating_headers_and_rules_are_omitted_from_the_start() {
    let (_, md) = convert(Path::new("tests/fixtures/margins.pdf"));
    assert!(
        !md.contains("Proceedings") && !page_text(&md, 3).contains("!["),
        "{md}"
    );
    ordered(page_text(&md, 2), &["Study 15", "Observation 2."]);
    ordered(page_text(&md, 4), &["Study 20", "Observation 4."]);
}

#[test]
fn number_next_to_a_colour_scale_does_not_remove_the_scale() {
    let (out, md) = convert(Path::new("tests/fixtures/margins.pdf"));
    let page = page_text(&md, 5);
    ordered(page, &["Colour scale", "!["]);
    assert!(image_paths(page).any(|path| {
        image::open(out.path().join(path))
            .unwrap()
            .to_rgb8()
            .pixels()
            .any(|p| p.0 == [0, 0, 255])
    }));
}
#[path = "paper/paint.rs"]
mod paint;

#[test]
fn different_plots_with_the_same_margin_label_survive() {
    let (out, md) = convert(Path::new("tests/fixtures/margins.pdf"));
    for n in [6, 7] {
        let page = page_text(&md, n);
        ordered(page, &["Measurement", "!["]);
        let plot = image::open(out.path().join(image_paths(page).next().unwrap()))
            .unwrap()
            .to_rgb8();
        assert!(plot.pixels().any(|p| p.0 == [0, 0, 255]));
        assert!(plot.pixels().any(|p| p.0 == [0, 0, 0]));
    }
}
