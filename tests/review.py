"""Compare or display existing LitePage outputs. See docs/acceptance.md."""
import argparse
from contextlib import closing
import difflib
import hashlib
from pathlib import Path
import tempfile
import textwrap

from PIL import Image, ImageDraw, ImageFont
import pypdfium2 as pdfium

from corpus import page_items, read_pages


def signature(output, number, body):
    lines, images = [], []
    for item in page_items(output, number, body):
        if isinstance(item, str):
            lines.append("  " + item)
        else:
            with Image.open(item) as image:
                digest = hashlib.sha256(image.convert("RGB").tobytes()).hexdigest()
                label = f"PNG {image.width}x{image.height} {digest}"
                lines.append(label)
                images.append(label)
    return lines, images


def compare(old, new, details):
    for root in (old, new):
        if not root.is_dir():
            raise ValueError(f"Not an output directory: {root}")
    single = (old / "paper.md").is_file() or (new / "paper.md").is_file()
    if single:
        names = {"."}
    else:
        names = {md.parent.name for root in (old, new) for md in root.glob("*/paper.md")}
        if not names:
            raise ValueError("No LitePage outputs found")
    total = changed = pixels = 0
    for name in sorted(names):
        left, right = old / name, new / name
        if not single and (not left.exists() or not right.exists()):
            print(name, "added paper" if right.exists() else "removed paper")
            continue
        before, after = read_pages(left), read_pages(right)
        for number in sorted(before.keys() | after.keys()):
            total += 1
            key = f"{name} p{number}" if not single else f"p{number}"
            if number not in before or number not in after:
                print(key, "added page" if number in after else "removed page")
                changed += 1
                continue
            previous, old_images = signature(left, number, before[number])
            current, new_images = signature(right, number, after[number])
            if previous == current:
                continue
            changed += 1
            pixels += old_images != new_images
            print(key, "images" if old_images != new_images else "text/order")
            if details:
                for line in difflib.unified_diff(previous, current, "before", "after", n=1, lineterm=""):
                    print(line)
    print(f"{changed}/{total} pages changed in matched papers, {pixels} with image changes")


def column(items, font, width):
    rows = []
    for item in items:
        if isinstance(item, str):
            rows.extend(textwrap.wrap(item, int(width / font.getlength("M"))))
        else:
            with Image.open(item) as image:
                image.thumbnail((width, image.height))
                rows.append(image.convert("RGB"))
    height = sum(18 if isinstance(row, str) else row.height + 8 for row in rows)
    result = Image.new("RGB", (width, max(1, height)), "white")
    draw = ImageDraw.Draw(result)
    y = 0
    for row in rows:
        if isinstance(row, str):
            draw.text((0, y), row, font=font, fill="black")
            y += 18
        else:
            result.paste(row, (0, y))
            y += row.height + 8
    return result


def view(args):
    outputs = [("Current", args.output)]
    if args.before:
        outputs.insert(0, ("Before", args.before))
    papers = [(label, root, read_pages(root)) for label, root in outputs]
    dest = args.out or Path(tempfile.mkdtemp(prefix="litepage-view-"))
    dest.mkdir(parents=True, exist_ok=True)
    for face in ("/System/Library/Fonts/Menlo.ttc", "DejaVuSansMono.ttf"):
        try:
            font = ImageFont.truetype(face, 13)
            break
        except OSError:
            continue
    else:
        font = ImageFont.load_default(size=13)
    with pdfium.PdfDocument(args.pdf) as doc:
        for n in args.pages:
            if not 1 <= n <= len(doc):
                raise ValueError(f"{args.pdf}: no page {n}")
            with closing(doc[n - 1]) as page:
                original = page.render(scale=760 / page.get_width()).to_pil().convert("RGB")
            panels = [("Original", original)]
            for label, root, pages in papers:
                if n not in pages:
                    raise ValueError(f"{root}/paper.md: no page {n}")
                panels.append((label, column(page_items(root, n, pages[n]), font, 760)))
            height = max(image.height for _, image in panels)
            sheet = Image.new("RGB", (780 * len(panels) + 20, height + 64), "#edf0f4")
            for i, (label, image) in enumerate(panels):
                x = 20 + i * 780
                ImageDraw.Draw(sheet).text((x, 14), f"{label}   /   p{n}", font=font, fill="#263548")
                sheet.paste(image, (x, 44))
            path = dest / f"{args.pdf.stem}-{n}.png"
            sheet.save(path)
            print(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True, dest="command")
    diff = commands.add_parser("diff", help="compare two paper outputs or two corpus directories")
    diff.add_argument("old", type=Path)
    diff.add_argument("new", type=Path)
    diff.add_argument("--details", action="store_true", help="show text and image differences")
    show = commands.add_parser("view", help="render original and output side by side")
    show.add_argument("pdf", type=Path)
    show.add_argument("output", type=Path)
    show.add_argument("pages", type=int, nargs="+", help="one-based page numbers")
    show.add_argument("--before", type=Path, help="also show an earlier output")
    show.add_argument("--out", type=Path, help="destination (default: new temporary directory)")
    args = parser.parse_args()
    try:
        if args.command == "diff":
            compare(args.old, args.new, args.details)
        else:
            view(args)
    except (OSError, ValueError, pdfium.PdfiumError) as error:
        parser.error(str(error))
