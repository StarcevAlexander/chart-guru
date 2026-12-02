# chart-guru

**SVG chart generator for Rust** — bar charts with band-gap control, line charts with markers, pie charts with donut holes, nice-tick linear axes, category band axes and the classic categorical palette. Zero dependencies.

## Install

```toml
[dependencies]
chart-guru = "0.1"
```

The crate has no dependencies.

## Bar chart

```rust
use chart_guru::{BarChart, Frame};

let chart = BarChart::new(&["mon", "tue", "wed"], &[3.0, 7.0, 5.0]).with_bar_ratio(0.7);
let svg = chart.to_svg(&Frame::new(400.0, 300.0));
```

Bars center on category bands, the value domain is zero-based for positive data and symmetric around zero for mixed data, and optional grid lines draw at nice ticks.

## Line and pie

```rust
use chart_guru::{LineChart, PieChart};

let line = LineChart::new(&[("q1", 1.0), ("q2", 3.0)]).to_svg(&Frame::new(400.0, 300.0));
let donut = PieChart::new(&[("a", 1.0), ("b", 3.0)]).with_donut(0.5).to_svg(&Frame::new(300.0, 300.0));
```

`nice_ticks(min, max, target)` rounds the step to 1/2/5-multiples and always covers both domain ends; `LinearScale` maps values into pixel space with clamping.

## What is verified

Unit tests cover tick coverage and prettiness, degenerate domains, scale mapping and clamping, bar domains per sign mix, band centers and widths, bar/line/pie SVG structure (counts of `<rect>`/`<polyline>`/`<circle>`/`<path>`), bar-ratio width growth and donut inner arcs.
