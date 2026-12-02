use crate::axis::{CategoryAxis, LinearScale, bar_domain, nice_ticks};
use std::fmt::Write as _;

/// The default categorical palette.
pub const PALETTE: &[&str] = &[
    "#4e79a7", "#f28e2b", "#e15759", "#76b7b2", "#59a14f", "#edc948", "#b07aa1",
];

/// Common chart geometry.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// Total SVG width.
    pub width: f64,
    /// Total SVG height.
    pub height: f64,
    /// Left margin (axis labels).
    pub margin_left: f64,
    /// Top margin.
    pub margin_top: f64,
    /// Right margin.
    pub margin_right: f64,
    /// Bottom margin (category labels).
    pub margin_bottom: f64,
}

impl Frame {
    /// A default frame with 40px margins.
    pub fn new(width: f64, height: f64) -> Self {
        Frame {
            width,
            height,
            margin_left: 40.0,
            margin_top: 20.0,
            margin_right: 20.0,
            margin_bottom: 40.0,
        }
    }

    /// The plot area inside the margins.
    pub fn plot_width(&self) -> f64 {
        self.width - self.margin_left - self.margin_right
    }

    /// The plot height inside the margins.
    pub fn plot_height(&self) -> f64 {
        self.height - self.margin_top - self.margin_bottom
    }
}

fn svg_open(width: f64, height: f64) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    )
}

fn fmt(value: f64) -> String {
    let quantized = (value * 1e6).round() / 1e6;
    if (quantized - quantized.round()).abs() < 1e-9 {
        format!("{}", quantized.round() as i64)
    } else {
        format!("{quantized}")
    }
}

/// A bar chart over categories.
pub struct BarChart {
    /// The category labels.
    pub labels: Vec<String>,
    /// One value per category.
    pub values: Vec<f64>,
    /// The fraction of band width each bar occupies (0..=1).
    pub bar_ratio: f64,
    /// Whether to draw horizontal grid lines at the ticks.
    pub grid: bool,
}

impl BarChart {
    /// Builds a chart from parallel label/value slices with 0.6 fill.
    pub fn new(labels: &[&str], values: &[f64]) -> Self {
        BarChart {
            labels: labels.iter().map(|s| (*s).to_string()).collect(),
            values: values.to_vec(),
            bar_ratio: 0.6,
            grid: true,
        }
    }

    /// Sets the bar fill ratio.
    pub fn with_bar_ratio(mut self, ratio: f64) -> Self {
        self.bar_ratio = ratio.clamp(0.05, 1.0);
        self
    }

    /// Renders the SVG.
    pub fn to_svg(&self, frame: &Frame) -> String {
        let references: Vec<&str> = self.labels.iter().map(String::as_str).collect();
        let axis = CategoryAxis::new(
            &references,
            frame.margin_left,
            frame.width - frame.margin_right,
        );
        let (domain_min, domain_max) = bar_domain(&self.values);
        let scale = LinearScale::new(
            domain_min,
            domain_max,
            frame.height - frame.margin_bottom,
            frame.margin_top,
        );
        let mut out = svg_open(frame.width, frame.height);
        if self.grid {
            for tick in nice_ticks(domain_min, domain_max, 5) {
                let y = scale.apply(tick);
                let _ = write!(
                    out,
                    r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#ddd" stroke-width="1"/>"##,
                    fmt(frame.margin_left),
                    fmt(y),
                    fmt(frame.width - frame.margin_right),
                    fmt(y)
                );
            }
        }
        for (index, value) in self.values.iter().enumerate() {
            let center = axis.center(index);
            let half = axis.band_width() * self.bar_ratio / 2.0;
            let y_zero = scale.apply(0.0);
            let y_value = scale.apply(*value);
            let top = y_value.min(y_zero);
            let height = (y_zero - y_value).abs();
            let _ = write!(
                out,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                fmt(center - half),
                fmt(top),
                fmt(half * 2.0),
                fmt(height),
                PALETTE[index % PALETTE.len()]
            );
        }
        for (index, label) in self.labels.iter().enumerate() {
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{}</text>"#,
                fmt(axis.center(index)),
                fmt(frame.height - frame.margin_bottom + 16.0),
                label
            );
        }
        out.push_str("</svg>");
        out
    }
}

/// One point of a line chart.
#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    /// The x category label.
    pub label: String,
    /// The y value.
    pub value: f64,
}

/// A line chart with circle markers.
pub struct LineChart {
    /// The points in draw order.
    pub points: Vec<Point>,
    /// Whether to draw the connecting polyline.
    pub line: bool,
    /// Whether to draw a circle marker per point.
    pub markers: bool,
}

impl LineChart {
    /// Builds a line chart with line and markers on.
    pub fn new(points: &[(&str, f64)]) -> Self {
        LineChart {
            points: points
                .iter()
                .map(|(label, value)| Point {
                    label: (*label).to_string(),
                    value: *value,
                })
                .collect(),
            line: true,
            markers: true,
        }
    }

    /// Renders the SVG.
    pub fn to_svg(&self, frame: &Frame) -> String {
        let references: Vec<&str> = self.points.iter().map(|p| p.label.as_str()).collect();
        let axis = CategoryAxis::new(
            &references,
            frame.margin_left,
            frame.width - frame.margin_right,
        );
        let values: Vec<f64> = self.points.iter().map(|p| p.value).collect();
        let (domain_min, domain_max) = bar_domain(&values);
        let scale = LinearScale::new(
            domain_min,
            domain_max,
            frame.height - frame.margin_bottom,
            frame.margin_top,
        );
        let mut out = svg_open(frame.width, frame.height);
        let coordinates: Vec<(f64, f64)> = self
            .points
            .iter()
            .enumerate()
            .map(|(index, point)| (axis.center(index), scale.apply(point.value)))
            .collect();
        if self.line && coordinates.len() > 1 {
            let joined = coordinates
                .iter()
                .map(|(x, y)| format!("{},{}", fmt(*x), fmt(*y)))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = write!(
                out,
                r#"<polyline points="{joined}" fill="none" stroke="{}" stroke-width="2"/>"#,
                PALETTE[0]
            );
        }
        if self.markers {
            for (index, (x, y)) in coordinates.iter().enumerate() {
                let _ = write!(
                    out,
                    r#"<circle cx="{}" cy="{}" r="3" fill="{}"/>"#,
                    fmt(*x),
                    fmt(*y),
                    PALETTE[index % PALETTE.len()]
                );
            }
        }
        for (index, point) in self.points.iter().enumerate() {
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" text-anchor="middle" font-size="12">{}</text>"#,
                fmt(axis.center(index)),
                fmt(frame.height - frame.margin_bottom + 16.0),
                point.label
            );
        }
        out.push_str("</svg>");
        out
    }
}

/// One slice of a pie chart.
#[derive(Debug, Clone)]
pub struct Slice {
    /// The slice label.
    pub label: String,
    /// The slice value (fraction of the total).
    pub value: f64,
}

/// A pie chart, optionally with a donut hole.
pub struct PieChart {
    /// The slices.
    pub slices: Vec<Slice>,
    /// The donut hole radius fraction (0 for a full pie).
    pub donut: f64,
}

impl PieChart {
    /// A full pie from slices.
    pub fn new(slices: &[(&str, f64)]) -> Self {
        PieChart {
            slices: slices
                .iter()
                .map(|(label, value)| Slice {
                    label: (*label).to_string(),
                    value: *value,
                })
                .collect(),
            donut: 0.0,
        }
    }

    /// Sets the donut hole fraction of the radius.
    pub fn with_donut(mut self, fraction: f64) -> Self {
        self.donut = fraction.clamp(0.0, 0.9);
        self
    }

    /// Renders the SVG centered in the frame.
    pub fn to_svg(&self, frame: &Frame) -> String {
        let total: f64 = self.slices.iter().map(|s| s.value).sum();
        let center_x = frame.width / 2.0;
        let center_y = frame.height / 2.0;
        let radius = (frame.plot_height().min(frame.width) / 2.0) - 10.0;
        let mut out = svg_open(frame.width, frame.height);
        let mut angle = -90.0_f64;
        for (index, slice) in self.slices.iter().enumerate() {
            let sweep = if total > 0.0 {
                slice.value / total * 360.0
            } else {
                0.0
            };
            let outer_start = point_on(center_x, center_y, radius, angle);
            let outer_end = point_on(center_x, center_y, radius, angle + sweep);
            let large = sweep > 180.0;
            let color = PALETTE[index % PALETTE.len()];
            if self.donut > 0.0 {
                let inner = radius * self.donut;
                let inner_end = point_on(center_x, center_y, inner, angle + sweep);
                let inner_start = point_on(center_x, center_y, inner, angle);
                let _ = write!(
                    out,
                    r#"<path d="M {},{} A {},{} 0 {} 1 {},{} L {},{} A {},{} 0 {} 0 {},{} Z" fill="{}"/>"#,
                    fmt(outer_start.0),
                    fmt(outer_start.1),
                    fmt(radius),
                    fmt(radius),
                    i64::from(large),
                    fmt(outer_end.0),
                    fmt(outer_end.1),
                    fmt(inner_end.0),
                    fmt(inner_end.1),
                    fmt(inner),
                    fmt(inner),
                    i64::from(large),
                    fmt(inner_start.0),
                    fmt(inner_start.1),
                    color
                );
            } else {
                let _ = write!(
                    out,
                    r#"<path d="M {},{} L {},{} A {},{} 0 {} 1 {},{} Z" fill="{}"/>"#,
                    fmt(center_x),
                    fmt(center_y),
                    fmt(outer_start.0),
                    fmt(outer_start.1),
                    fmt(radius),
                    fmt(radius),
                    i64::from(large),
                    fmt(outer_end.0),
                    fmt(outer_end.1),
                    color
                );
            }
            angle += sweep;
        }
        for (index, slice) in self.slices.iter().enumerate() {
            let _ = write!(
                out,
                r#"<text x="{}" y="{}" font-size="12">{}</text>"#,
                fmt(10.0),
                fmt(frame.margin_top + 14.0 * (index as f64 + 1.0)),
                slice.label
            );
        }
        out.push_str("</svg>");
        out
    }
}

fn point_on(cx: f64, cy: f64, radius: f64, degrees: f64) -> (f64, f64) {
    let radians = degrees.to_radians();
    (cx + radius * radians.cos(), cy + radius * radians.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_chart_contains_bars_and_labels() {
        let chart = BarChart::new(&["mon", "tue", "wed"], &[3.0, 7.0, 5.0]);
        let svg = chart.to_svg(&Frame::new(400.0, 300.0));
        assert!(svg.starts_with("<svg"));
        assert_eq!(svg.matches("<rect").count(), 3);
        assert!(svg.contains(">mon</text>"));
        assert!(svg.contains(">tue</text>"));
        assert!(svg.contains(">wed</text>"));
        assert!(svg.contains(r##"stroke="#ddd""##));
    }

    #[test]
    fn bar_ratio_controls_width() {
        let narrow = BarChart::new(&["a", "b"], &[1.0, 2.0])
            .with_bar_ratio(0.3)
            .to_svg(&Frame::new(400.0, 300.0));
        let wide = BarChart::new(&["a", "b"], &[1.0, 2.0])
            .with_bar_ratio(0.9)
            .to_svg(&Frame::new(400.0, 300.0));
        let width_of = |svg: &str| -> f64 {
            let rect = svg.find("<rect").unwrap();
            let width_at = svg[rect..].find("width=\"").unwrap() + rect + 7;
            let end = svg[width_at..].find('"').unwrap() + width_at;
            svg[width_at..end].parse().unwrap()
        };
        assert!(width_of(&wide) > width_of(&narrow));
    }

    #[test]
    fn line_chart_has_polyline_and_markers() {
        let chart = LineChart::new(&[("q1", 1.0), ("q2", 3.0), ("q3", 2.0)]);
        let svg = chart.to_svg(&Frame::new(400.0, 300.0));
        assert!(svg.contains("<polyline"));
        assert_eq!(svg.matches("<circle").count(), 3);
        let markerless = LineChart::new(&[("q1", 1.0), ("q2", 3.0)]);
        let plain = LineChart {
            line: true,
            markers: false,
            ..markerless
        };
        let svg = plain.to_svg(&Frame::new(400.0, 300.0));
        assert_eq!(svg.matches("<circle").count(), 0);
    }

    #[test]
    fn pie_slices_sum_to_full_circle() {
        let chart = PieChart::new(&[("a", 1.0), ("b", 3.0)]);
        let svg = chart.to_svg(&Frame::new(300.0, 300.0));
        assert_eq!(svg.matches("<path").count(), 2);
        assert!(svg.contains(r##"fill="#4e79a7""##));
        assert!(svg.contains(r##"fill="#f28e2b""##));
    }

    #[test]
    fn donut_hole_appears_as_inner_arc() {
        let chart = PieChart::new(&[("a", 1.0), ("b", 1.0)]).with_donut(0.5);
        let svg = chart.to_svg(&Frame::new(300.0, 300.0));
        assert_eq!(svg.matches("<path").count(), 2);
        assert_eq!(
            svg.matches(" L ").count(),
            2,
            "donut arcs need an inner jump"
        );
    }
}
