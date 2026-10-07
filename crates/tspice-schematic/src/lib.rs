//! tspice-schematic: LTspice `.asc` schematics, `.asy` symbols and `.plt` plot
//! settings: byte-exact reading and writing, geometry, symbol-library
//! resolution, connectivity and schematic → SPICE netlist conversion.

pub mod asc;
pub mod common;
pub mod geom;
pub mod text;

pub use asc::{AscItem, Schematic, SymbolInstance};
pub use geom::{BBox, Orientation, Point, Transform, GRID};
pub mod asy;
pub mod plt;
pub use asy::Symbol;
pub use plt::PlotSettings;
