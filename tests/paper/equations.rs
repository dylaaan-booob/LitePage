use super::{Path, convert};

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
        if anchor != "![" {
            assert_eq!(page.matches(anchor).count(), 1, "{anchor}: {page}");
        }
        rest = rest
            .split_once(anchor)
            .unwrap_or_else(|| panic!("missing {anchor}: {page}"))
            .1;
    }
}

#[test]
#[ignore = "set GAN_PDF to arXiv 1406.2661"]
fn preserves_display_math_and_surrounding_prose() {
    let (_, md) = convert(Path::new(&std::env::var("GAN_PDF").unwrap()));
    let page = page_text(&md, 5);
    ordered(
        page,
        &[
            "and that by subtracting",
            "![",
            "where KL is",
            "![",
            "Since the Jensen",
            "Proof. Consider",
            "In practice, adversarial",
        ],
    );
    for marker in ["(5)", "(6)", "JSD"] {
        assert!(!page.contains(marker), "{page}");
    }
}

#[test]
#[ignore = "set GAN_PDF to arXiv 1406.2661"]
fn preserves_algorithm_and_derivation() {
    let (_, md) = convert(Path::new(&std::env::var("GAN_PDF").unwrap()));
    let page = page_text(&md, 4);
    ordered(
        page,
        &["![", "Global Optimality", "Note that the training", "!["],
    );
    for marker in [
        "Minibatch stochastic",
        "Sample minibatch",
        "gradient-based updates",
        "(4)",
        "C(G)",
    ] {
        assert!(!page.contains(marker), "{page}");
    }
}

#[test]
#[ignore = "set ADAM_PDF and VIT_PDF to arXiv 1412.6980 and 2010.11929"]
fn distinguishes_dense_derivation_from_inline_scripts() {
    let (_, md) = convert(Path::new(&std::env::var("ADAM_PDF").unwrap()));
    let page = page_text(&md, 5);
    let after = page
        .split_once("RMSProp:")
        .unwrap()
        .1
        .split_once("![")
        .unwrap_or_else(|| panic!("{page}"))
        .1;
    assert!(
        after.contains("To empirically evaluate") && !page.contains("infinitesimally close"),
        "{page}"
    );
    let (_, md) = convert(Path::new(&std::env::var("VIT_PDF").unwrap()));
    let page = page_text(&md, 3);
    ordered(
        page,
        &[
            "An overview of the model",
            "sequence of flattened",
            "is the number of channels",
            "flatten the patches",
            "we prepend a learnable",
            "The classification head",
            "Position embeddings are added",
        ],
    );
}
