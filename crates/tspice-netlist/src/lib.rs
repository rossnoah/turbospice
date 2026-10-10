//! Netlist front end (LTspice dialect, plus KiCad exports): lossless parsing +
//! elaboration into a [`circuit::FlatCircuit`].
//!
//! ```
//! let n = tspice_netlist::parse_str("title\nV1 in 0 1\nR1 in 0 1k\n.op\n", "x.cir");
//! assert!(!n.has_errors());
//! let r = tspice_netlist::elaborate(&n, &tspice_netlist::ElabOptions::default()).unwrap();
//! assert_eq!(r.circuits.len(), 1);
//! assert_eq!(r.circuits[0].elements.len(), 2);
//! ```

pub mod ast;
pub mod circuit;
pub mod corpus;
pub mod diag;
pub mod elab;
pub mod kicad;
pub mod lines;
pub mod parser;
pub mod source;

pub use diag::{DiagCode, Diagnostic, Severity, render_all};
pub use elab::{ElabError, ElabOptions, ElabResult, StepDimension, elaborate};
pub use parser::{parse_file, parse_source, parse_str};
pub use source::{Encoding, FileId, SourceMap, Span, decode, detect_protected};
