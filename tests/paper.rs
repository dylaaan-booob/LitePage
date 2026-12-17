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

#[path = "paper/equations.rs"]
mod equations;
