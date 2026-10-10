//! The app's engine calls (`tspice_app_core::call`) as a WebAssembly module
//! for the browser build. Built for `wasm32-wasip1`: files go through WASI to
//! the in-memory file system the JS host provides (`app/src/bridge/web/`),
//! so the engine's `std::fs` code runs unchanged.
//!
//! ABI (all exports `extern "C"`):
//! - `tspice_alloc(len) -> ptr` / `tspice_free(ptr, len)`: buffers the host
//!   writes the command name and JSON arguments into;
//! - `tspice_call(cmd, cmd_len, args, args_len) -> status`: run one call. The
//!   reply is read with `tspice_out_ptr()` / `tspice_out_len()` and stays
//!   valid until the next call. Status: [`OK_JSON`], [`ERR_TEXT`] or
//!   [`OK_BINARY`].
//!
//! Imports (module `tspice_host`), used while `sim_run` blocks the worker:
//! - `sim_start(cancel, pause)`: addresses of the run's cancel and pause flags
//!   (one byte each). The host sets them while the run calls back into it;
//! - `sim_progress(fraction, x, x_end, step, steps)`: run progress, every
//!   solver step (`x_end` is NaN when unknown).

use std::cell::RefCell;

use serde_json::Value;

/// Reply is JSON (UTF-8).
pub const OK_JSON: u32 = 0;
/// Reply is an error message (UTF-8).
pub const ERR_TEXT: u32 = 1;
/// Reply is binary (a TSWV waveform buffer).
pub const OK_BINARY: u32 = 2;

/// Run one engine call. Besides the dispatcher's commands this answers
/// `wave_open` (`{path}` → a TSWV buffer, like the desktop app's command).
pub fn dispatch(cmd: &str, args: &[u8]) -> (u32, Vec<u8>) {
    let args: Value = if args.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(args) {
            Ok(v) => v,
            Err(e) => return (ERR_TEXT, format!("bad arguments: {e}").into_bytes()),
        }
    };
    if cmd == "wave_open" {
        let Some(path) = args.get("path").and_then(Value::as_str) else {
            return (ERR_TEXT, b"wave_open: missing path".to_vec());
        };
        return match tspice_app_core::read_waveform(std::path::Path::new(path)) {
            Ok(ds) => (OK_BINARY, tspice_app_core::wavebin::encode(&ds)),
            Err(e) => (ERR_TEXT, e.into_bytes()),
        };
    }
    match tspice_app_core::call(cmd, args) {
        Ok(v) => (OK_JSON, serde_json::to_vec(&v).unwrap_or_default()),
        Err(e) => (ERR_TEXT, e.into_bytes()),
    }
}

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn tspice_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` must come from [`tspice_alloc`] with the same `len`, freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tspice_free(ptr: *mut u8, len: usize) {
    // SAFETY: per the contract above, `ptr` is a live allocation of
    // capacity `len.max(1)` made by `tspice_alloc`.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// # Safety
/// `cmd`/`args` must point to `cmd_len`/`args_len` readable bytes (buffers
/// from [`tspice_alloc`] the host filled in).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tspice_call(
    cmd: *const u8,
    cmd_len: usize,
    args: *const u8,
    args_len: usize,
) -> u32 {
    install_observer();
    // SAFETY: per the contract above, both ranges are initialized bytes the
    // host owns for the duration of this call.
    let (cmd, args) = unsafe {
        (
            std::slice::from_raw_parts(cmd, cmd_len),
            std::slice::from_raw_parts(args, args_len),
        )
    };
    let (status, out) = match std::str::from_utf8(cmd) {
        Ok(c) => dispatch(c, args),
        Err(_) => (ERR_TEXT, b"command name is not UTF-8".to_vec()),
    };
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

#[unsafe(no_mangle)]
pub extern "C" fn tspice_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn tspice_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

#[cfg(target_family = "wasm")]
mod host {
    #[link(wasm_import_module = "tspice_host")]
    unsafe extern "C" {
        pub fn sim_start(cancel: *const u8, pause: *const u8);
        pub fn sim_progress(fraction: f64, x: f64, x_end: f64, step: u32, steps: u32);
    }
}

#[cfg(target_family = "wasm")]
fn install_observer() {
    use std::sync::atomic::AtomicBool;
    use tspice_app_core::sim::{RunObserver, set_observer};
    fn start(cancel: &AtomicBool, pause: &AtomicBool) {
        // SAFETY: a plain host call; the addresses stay valid for the run
        // (the flags are `Arc`s the run holds) and the host only stores
        // 0 or 1 into them, which are valid `AtomicBool` bytes.
        unsafe { host::sim_start(cancel.as_ptr().cast(), pause.as_ptr().cast()) }
    }
    set_observer(RunObserver {
        start,
        progress: |p| {
            // SAFETY: a plain host call with scalar arguments.
            unsafe {
                host::sim_progress(
                    p.fraction,
                    p.x,
                    p.x_end.unwrap_or(f64::NAN),
                    p.step as u32,
                    p.steps as u32,
                )
            }
        },
    });
}

#[cfg(not(target_family = "wasm"))]
fn install_observer() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_calls_and_errors() {
        let (s, out) = dispatch(
            "schematic_parse",
            br#"{"text":"Version 4\nSHEET 1 880 680\n"}"#,
        );
        assert_eq!(s, OK_JSON);
        let v: Value = serde_json::from_slice(&out).unwrap();
        assert!(v.is_object());
        let (s, out) = dispatch("no_such_command", b"{}");
        assert_eq!(s, ERR_TEXT);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains("unknown engine command")
        );
        assert_eq!(dispatch("wave_open", b"{}").0, ERR_TEXT);
        assert_eq!(dispatch("schematic_parse", b"{not json").0, ERR_TEXT);
    }

    #[test]
    fn alloc_and_call_roundtrip() {
        let cmd = b"symbol_parse";
        let args = br#"{"text":"Version 4\nSymbolType CELL\n"}"#;
        let (pc, pa) = (tspice_alloc(cmd.len()), tspice_alloc(args.len()));
        // SAFETY: fresh buffers of exactly these sizes.
        unsafe {
            std::ptr::copy_nonoverlapping(cmd.as_ptr(), pc, cmd.len());
            std::ptr::copy_nonoverlapping(args.as_ptr(), pa, args.len());
            assert_eq!(tspice_call(pc, cmd.len(), pa, args.len()), OK_JSON);
            tspice_free(pc, cmd.len());
            tspice_free(pa, args.len());
        }
        assert!(tspice_out_len() > 0);
    }
}
