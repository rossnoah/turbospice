//! Shared number vectors (`vectors.txt`), also checked by the app's
//! TypeScript port (`app/src/schematic/units.test.ts`).

use tspice_units::{EngFormat, format_eng, parse_number};

fn close(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

#[test]
fn shared_vectors() {
    let text = include_str!("vectors.txt");
    let mut n = 0;
    for line in text.lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 3, "bad vector line {line:?}");
        let (kind, input, want) = (cols[0], cols[1], cols[2]);
        match kind {
            "parse" => {
                let got = parse_number(input);
                if want == "ERR" {
                    assert!(got.is_err(), "{input:?} should not parse, got {got:?}");
                } else {
                    let w: f64 = want.parse().unwrap();
                    let g = got.unwrap_or_else(|e| panic!("{input:?}: {e}"));
                    assert!(close(g, w), "{input:?} -> {g}, expected {w}");
                }
            }
            "eng" => {
                let v: f64 = input.parse().unwrap();
                assert_eq!(format_eng(v, EngFormat::default()), want, "format_eng({v})");
            }
            _ => panic!("unknown vector kind {kind}"),
        }
        n += 1;
    }
    assert!(n > 40);
}
