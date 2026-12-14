# Icons

## Origin

One logo, `assets/zed-excel-logo.svg`, in the style of the WebSkrap logo: one solid color tile with the artwork cut out of it. The artwork is a spreadsheet with one selected cell.

## Rules

- Canvas: `viewBox="0 0 512 512"`. Tile: full canvas, corner radius 112.
- Sheet cut-out: 96–416 on both axes, corner radius 32.
- Grid lines: 16 thick, at 192 and 304 on both axes. Cells are 96 wide.
- Selected cell: ring from 176 to 336, corner radius 24, inner hole 212–300, inner radius 8. Fill handle: 40×40 square at 320,320.
- Color: `#12b886`, no secondary tone. It is a logo for README use, so it uses a fixed color, not `currentColor`.

## Sizes

Shown at 200 px in the README. Gaps stay open at 64 px.

## Decisions

- No green "X" or Microsoft shapes: a copy of the Excel brand mark reads as fake. The grid and the selected cell carry the meaning.
- The first draft, a header bar over 3×2 rounded cells, read as a calculator. It was dropped.
- Three `<path>` elements: an even-odd tile with a hole, the grid lines, and an even-odd ring. One even-odd path cannot hold the overlaps.
