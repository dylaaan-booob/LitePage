use std::{fs, path::Path, process::Command};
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
    for reference in md.lines().filter(|line| line.starts_with("![")) {
        let (_, target) = reference.split_once("](").expect("Markdown image");
        let path = target.strip_suffix(')').unwrap();
        assert!(Path::new(path).starts_with("images"));
        image::open(out.path().join(path)).unwrap();
    }
    (out, md)
}
#[test]
#[ignore = "set TRANSFORMER_PDF to arXiv 1706.03762"]
fn transformer_keeps_single() {
    let (_, md) = convert(Path::new(&std::env::var("TRANSFORMER_PDF").unwrap()));
    let page = md
        .split("<!-- Page 4 -->")
        .nth(1)
        .unwrap()
        .split("<!-- Page 5 -->")
        .next()
        .unwrap();
    assert!(
        page.contains("a single hidden layer") && page.contains("a single attention function"),
        "{page}"
    );
}

#[test]
fn reads_illustration_in_place_across_pages() {
    let (out, md) = convert(Path::new("tests/fixtures/experiment.pdf"));
    assert!(!md.contains("Inside"), "{md}");
    let mut remaining = md.as_str();
    for anchor in [
        "<!-- Page 1 -->",
        "A short paper",
        "Before the experiment.",
        "![",
        "After the experiment.",
        "<!-- Page 2 -->",
        "Conclusions",
    ] {
        assert_eq!(md.matches(anchor).count(), 1, "{anchor}: {md}");
        remaining = remaining.split_once(anchor).expect("reading order").1;
    }
    let path = md.split_once("](").unwrap().1.split_once(')').unwrap().0;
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
    let first = md.split_once("<!-- Page 2 -->").unwrap().0;
    assert!(first.contains("Deep Residual Learning for Image Recognition"));
    let (four, rest) = md
        .split_once("<!-- Page 4 -->")
        .unwrap()
        .1
        .split_once("<!-- Page 5 -->")
        .unwrap();
    let (left, right) = four.split_once("Residual Network. Based on").unwrap();
    assert!(left.contains("![Page 4]") || left.contains("Figure 3. Example network architectures"));
    let (_, experiments) = right.split_once("3.4. Implementation").unwrap();
    assert!(experiments.contains("We have observed the degradation problem - the"));
    let page = rest.split_once("<!-- Page 6 -->").unwrap().0;
    let mut remaining = page;
    for anchor in [
        "![Page 5]",
        "34-layer plain net has higher",
        "have exponentially low convergence rates",
        "reducing of the training error3",
        "The reason for such",
        "We have three major observations",
        "Second, compared to its plain",
        "3We have experimented with more training",
    ] {
        remaining = remaining
            .split_once(anchor)
            .unwrap_or_else(|| panic!("missing or misplaced {anchor}: {page}"))
            .1;
        if !anchor.starts_with('!') {
            assert_eq!(page.matches(anchor).count(), 1);
        }
    }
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
    let mut tail = pages;
    for anchor in [
        "![Page 6]",
        "training to prevent",
        "Multi-layer neural network are",
        "Convolutional neural networks (CNNs)",
        "<!-- Page 7 -->",
        "![Page 7]",
        "dropout noise is applied",
        "Interestingly, although",
    ] {
        if !anchor.starts_with("![") {
            assert_eq!(pages.matches(anchor).count(), 1, "{anchor}");
        }
        tail = tail
            .split_once(anchor)
            .unwrap_or_else(|| panic!("missing or out of order: {anchor}"))
            .1;
    }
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
        let page = md
            .split_once(&format!("<!-- Page {n} -->"))
            .unwrap()
            .1
            .split_once("<!-- Page")
            .unwrap()
            .0;
        assert_eq!(page.matches(body).count(), 1, "{body}");
        assert!(
            page.split_once(body).unwrap().0.contains("!["),
            "missing visual before {body}"
        );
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
    let path = between
        .split_once("](")
        .unwrap()
        .1
        .split_once(')')
        .unwrap()
        .0;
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
    let path = trace
        .split_once("](")
        .expect("trace image")
        .1
        .split_once(')')
        .unwrap()
        .0;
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
    let path = expr.split_once("](").unwrap().1.split_once(')').unwrap().0;
    let img = image::open(out.path().join(path)).unwrap().to_rgb8();
    assert!(
        img.pixels().any(|p| p.0 == [255, 0, 0]),
        "lost lower end of the mark"
    );
    assert!(img.pixels().any(|p| p.0 == [0, 0, 255]));
}

#[test]
fn dense_plate_page_is_replaced_in_place() {
    let (out, md) = convert(Path::new("tests/fixtures/plates.pdf"));
    let page = md
        .split_once("Before the plates.")
        .unwrap()
        .1
        .split_once("After the plates.")
        .unwrap()
        .0;
    let page = page
        .split_once("<!-- Page 2 -->")
        .unwrap()
        .1
        .split_once("<!-- Page 3 -->")
        .unwrap()
        .0
        .trim();
    let path = page
        .strip_prefix("![Page 2](")
        .unwrap()
        .strip_suffix(')')
        .expect("only the full page");
    let img = image::open(out.path().join(path)).unwrap().to_rgb8();
    assert_eq!(img.get_pixel(0, 0).0, [255, 255, 255]);
    let mut rows = img.rows();
    assert!(rows.any(|mut row| row.any(|p| p.0 == [0, 0, 255])));
    assert!(rows.any(|mut row| row.any(|p| p.0 == [255, 0, 0])));
    assert!(
        rows.any(|mut row| row.any(|p| p.0 == [0, 0, 0])),
        "page number"
    );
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
    for line in between.lines().filter(|l| l.starts_with("![")) {
        let path = line.split_once("](").unwrap().1.strip_suffix(')').unwrap();
        let img = image::open(out.path().join(path)).unwrap().to_rgb8();
        for color in [[0, 0, 255], [255, 0, 0]] {
            if img.pixels().any(|p| p.0 == color) {
                colors.push(color);
            }
        }
    }
    assert_eq!(colors, [[0, 0, 255], [255, 0, 0]]);
}
