"""Run against complete local papers. See docs/acceptance.md."""
from pathlib import Path
import re
import subprocess
import sys
import time
import unicodedata

from PIL import Image, ImageChops, ImageStat
import pypdfium2 as pdfium


# Unique first-page landmarks in reading order, including both columns.
LANDMARKS = {
    "1406.2661": ("We propose a new framework", "All code and hyperparameters"),
    "1409.0473": ("a recently proposed approach", "all the previous generated"),
    "1409.1556": ("we investigate the effect", "University of Oxford and Google"),
    "1412.6980": ("We introduce Adam", "Author ordering determined"),
    "1506.02640": ("We present YOLO", "Second, YOLO reasons globally"),
    "1512.00567": ("networks are at the core", "Still, the complexity of the Inception"),
    "1512.03385": ("Deeper neural networks are more", "our current solvers on hand"),
    "1607.04573": ("a large variety of handcrafted", "We also perform an analysis"),
    "1612.00593": ("Point cloud is an important", "before the PointNet processes"),
    "1704.04861": ("We present a class of", "Compression based on product"),
    "1706.03762": ("The dominant sequence transduction", "Neural Information Processing Systems"),
    "1810.04805": ("We introduce a new language", "original vocabulary id"),
    "2010.11929": ("While the Transformer architecture", "pre-trained models are available"),
    "joss": ("Classical datasets such as", "a focus on explicit rating"),
    "plos": ("Sharing research data provides", "Sharing information facilitates", "competing interests exist"),
}


def normal(text):
    return re.sub("[^a-z]", "", unicodedata.normalize("NFKC", text).lower())


def read_pages(output):
    md = (output / "paper.md").read_text()
    parts = re.split(r"<!-- Page (\d+) -->", md)
    numbers = list(map(int, parts[1::2]))
    if parts[0] or not numbers or numbers != sorted(set(numbers)):
        raise ValueError(f"{output}/paper.md: invalid or unordered page markers {numbers}")
    return dict(zip(numbers, parts[2::2]))


def page_items(output, number, body):
    """Yield text lines and image paths in LitePage reading order."""
    for line in body.splitlines():
        if match := re.fullmatch(rf"!\[Page {number}\]\(([^)]+)\)", line):
            yield output / match[1]
        elif "![" in line:
            raise ValueError(f"{output}/paper.md page {number}: invalid reference {line}")
        elif line.strip():
            yield line


def inspect(name, source, output):
    pages = read_pages(output)
    assert list(pages) == list(range(1, len(source) + 1))
    seen = set()
    full = []
    for number, body in pages.items():
        assert body.strip(), (name, number)
        width, height = source[number - 1].get_size()
        for image in page_items(output, number, body):
            if isinstance(image, str):
                continue
            assert image not in seen
            seen.add(image)
            with Image.open(image) as shot:
                shot.load()
                if abs(shot.width / width - shot.height / height) < 0.003 and shot.width >= width:
                    assert body.strip() == f"![Page {number}]({image.relative_to(output)})", (name, number)
                    original = source[number - 1].render(scale=shot.width / width).to_pil()
                    assert original.size == shot.size
                    diff = ImageChops.difference(original.convert("RGB"), shot.convert("RGB"))
                    assert max(ImageStat.Stat(diff).mean) < 1, (name, number)
                    full.append(number)
    assert seen == set((output / "images").iterdir())
    if name == "1512.00567":
        assert "Table 5." not in pages[9] and "![Page 9]" in pages[9]
        assert normal(pages[9]).count(normal("We have provided several design principles")) == 1
    if name == "1706.03762":
        equation = pages[4].split("matrix of outputs as:")[1].split("The two most commonly")[0]
        assert "![Page 4]" in equation and "softmax" not in equation
    if name == "1406.2661":
        assert "Stacked CAE" not in pages[6] and "Table 1:" not in pages[6], "GAN p6"
        assert "![Page 6]" in pages[6].split("of the Gaussians")[0]
    for paper, page, caption in [
        ("1612.00593", 14, "Figure 17."),
        ("1704.04861", 3, "Figure 2."),
        ("1810.04805", 15, "Figure 4:"),
    ]:
        if name == paper:
            assert caption not in pages[page] and f"![Page {page}]" in pages[page], caption
    text = normal(pages[1])
    offset = 0
    for phrase in LANDMARKS[name]:
        anchor = normal(phrase)
        if text.count(anchor) != 1 or text.find(anchor) < offset:
            raise ValueError(f"{name} p1 missing, duplicated or out of order: {phrase}")
        offset = text.index(anchor) + len(anchor)
    return len(seen), full


if __name__ == "__main__":
    binary, papers, root = map(Path, sys.argv[1:])
    root.mkdir()
    errors = []
    for name in LANDMARKS:
        paper = papers / f"{name}.pdf"
        output = root / name
        start = time.perf_counter()
        subprocess.run([binary, paper, output], check=True)
        elapsed = time.perf_counter() - start
        with pdfium.PdfDocument(paper) as source:
            try:
                images, full = inspect(name, source, output)
                print(name, len(source), images, full, f"{elapsed:.3f}s")
            except (AssertionError, ValueError, IndexError) as error:
                errors.append(f"{name}: {error!r}")
    if errors:
        sys.exit("\n".join(errors))
