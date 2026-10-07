//! tspice-schematic: LTspice `.asc` schematics, `.asy` symbols and `.plt` plot
//! settings: byte-exact reading and writing, geometry, symbol-library
//! resolution, connectivity and schematic → SPICE netlist conversion.

pub mod asc;
pub mod common;
pub mod geom;
pub mod text;

pub use asc::{AscItem, Schematic, SymbolInstance};
pub use geom::{BBox, GRID, Orientation, Point, Transform};
pub mod asy;
pub mod plt;
pub use asy::Symbol;
pub use plt::PlotSettings;
pub mod connectivity;
pub mod library;
pub use connectivity::Connectivity;
pub use library::{LibraryConfig, SymbolLibrary};
pub mod netlist;
pub use netlist::{NetlistOptions, NetlistResult, netlist, netlist_file};
pub mod placement;
