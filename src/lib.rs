//! SVG chart generation: axes with nice ticks, bar, line and pie charts.

pub mod axis;
pub mod charts;

pub use axis::{CategoryAxis, LinearScale, bar_domain, nice_ticks};
pub use charts::{BarChart, Frame, LineChart, PALETTE, PieChart, Point, Slice};
