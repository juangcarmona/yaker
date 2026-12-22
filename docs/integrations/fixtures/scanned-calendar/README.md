# Synthetic scanned calendar

DomusMind can use [synthetic-calendar.pdf](synthetic-calendar.pdf) as an original for OCR and layout qualification. The calendar is fictional. It contains one upright 900 × 600 pt PDF page with one full-page 1200 × 800 pixel image. PdfPig 0.1.16 found zero text glyphs and zero extractable text. The labeled page is an idealized scan with crisp text and table borders.

| Original page | Date | Menu variant | Expected dish |
| --- | --- | --- | --- |
| 1 | 2043-12-21 | General | Arroz con setas |
| 1 | 2043-12-22 | General | Merluza al limón |
| 1 | 2043-12-21 | Vegetariano | Garbanzos con espinacas |
| 1 | 2043-12-22 | Vegetariano | Calabaza con lentejas |

## Qualification

Use [expected-evidence.json](expected-evidence.json) for the labeled facts and allowable anchor regions. [reference-evidence.json](reference-evidence.json) is a hand-labeled example of the extractor's export shape. Derive the date from the December 2043 title and the column header. Derive the variant from the row heading. Resolve the dish inside their intersection. Keep the four records separate. The vegetarian dish on day 21 wraps across two visual lines in one cell.

Export each candidate entry with its one-based original `page`, ISO `date`, variant key (`general` or `vegetariano`), `dish` and `boxes` for `month`, `day`, `variant` and `dish`. Coordinates are `[left, top, right, bottom]` in the top-left-oriented 1200 × 800 reference raster. Scale OCR boxes from the actual render size into this coordinate system. For wrapped text use the enclosing box of the words. An anchor can be tighter than its labeled region but must stay inside it. The checker normalizes case, whitespace and Unicode composition while preserving accents and words.

Run from this directory with Python 3.

```sh
python3 verify-evidence.py --self-test
python3 verify-evidence.py --actual reference-evidence.json
python3 verify-evidence.py --actual /path/to/domusmind-evidence.json
```

The self-test accepts the four hand-labeled records and rejects a dish from the neighboring date, a dish from the other diet, misbound day and diet headings, a neighboring dish box and a wrong page. The `--actual` check returns exit status 1 when an export fails. Feed it an export from your extractor to qualify that extractor. The reference export exercises the checker. OCR accuracy remains unmeasured because no local OCR executable or library was available for this run.

Page 1 covers only these two dates and two menu variants. The fixture establishes the planned dishes printed in the grid. Rotation, perspective, noise, missing cells, multipage provenance and the full school menu require separate evidence.

## Rebuild the scan

[calendar-source.html](calendar-source.html) is the authoring input. Render it to a 1200 × 800 screenshot, then print a wrapper containing only that image to a single PDF page. The original fixture used local Chromium 159.0.8154.6 and DejaVu Sans. PDF metadata can vary on regeneration. This optional rebuild uses an already-installed Chromium headless shell, a private scratch directory, one page, one renderer at a time and a 20-second deadline for each stage.

```sh
CHROME=/path/to/chrome-headless-shell
scratch=$(mktemp -d)
render() {
  timeout --kill-after=3s 20s "$CHROME" --no-sandbox --disable-gpu \
    --disable-background-networking --host-resolver-rules='MAP * ~NOTFOUND' \
    --renderer-process-limit=1 --user-data-dir="$scratch/renderer" "$@"
}
render --force-device-scale-factor=1 --hide-scrollbars --window-size=1200,800 \
  --screenshot="$scratch/scan.png" "file://$PWD/calendar-source.html"

cat > "$scratch/scan.html" <<'HTML'
<!doctype html>
<meta charset="utf-8">
<title>Synthetic scanned calendar</title>
<style>@page { size: 1200px 800px; margin: 0; } body { margin: 0; } img { display: block; width: 1200px; height: 800px; }</style>
<img src="scan.png" alt="">
HTML
render --no-pdf-header-footer --print-to-pdf="$scratch/synthetic-calendar.pdf" "file://$scratch/scan.html"
```
