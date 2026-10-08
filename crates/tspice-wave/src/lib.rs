//! Simulation results: in-memory dataset, LTspice `.raw` read/write, native
//! results store, decimation, FFT, `.meas`.

pub mod cfmt;
pub mod dataset;
pub mod decimate;
pub mod fft;
pub mod interp;
pub mod lazy;
pub mod meas;
pub mod raw;
pub mod rpc;
pub mod store;
pub mod wav;
