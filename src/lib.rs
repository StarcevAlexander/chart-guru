#![deny(missing_docs)]

//! SVG chart generation: axes with nice ticks, bar, line and pie charts.

/// Linear scales, category axes and nice tick generation.
pub mod axis;
/// Bar, line and pie chart builders over a shared frame.
pub mod charts;

pub use axis::{CategoryAxis, LinearScale, bar_domain, nice_ticks};
pub use charts::{BarChart, Frame, LineChart, PALETTE, PieChart, Point, Slice};
