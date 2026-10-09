use super::*;
use crate::circuit::*;

fn elab(src: &str) -> ElabResult {
    let n = crate::parse_str(src, "t.cir");
    match elaborate(&n, &ElabOptions::default()) {
        Ok(r) => r,
        Err(e) => panic!("elaboration failed:\n{e}"),
    }
}

fn elab_err(src: &str) -> String {
    let n = crate::parse_str(src, "t.cir");
    match elaborate(&n, &ElabOptions::default()) {
        Ok(_) => panic!("expected an error for:\n{src}"),
        Err(e) => e.to_string(),
    }
}

fn el<'a>(c: &'a FlatCircuit, name: &str) -> &'a Element {
    c.elements
        .iter()
        .find(|e| e.name == name)
        .unwrap_or_else(|| {
            panic!(
                "no element {name}; have {:?}",
                c.elements.iter().map(|e| &e.name).collect::<Vec<_>>()
            )
        })
}

fn node(c: &FlatCircuit, id: NodeId) -> &str {
    &c.nodes[id as usize]
}

fn p(e: &Element, k: &str) -> f64 {
    *e.params
        .get(k)
        .unwrap_or_else(|| panic!("{}: no param {k}; have {:?}", e.name, e.params))
}

/// Temporary directory for file-based tests.
fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("tspice-netlist-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn smoke() {
    let r = elab("t\nV1 a 0 1\nR1 a 0 1k\n.op\n");
    assert_eq!(r.circuits.len(), 1);
    let c = &r.circuits[0];
    assert_eq!(c.title, "t");
    assert_eq!(c.nodes, vec!["0", "a"]);
    assert_eq!(c.analyses, vec![Analysis::Op]);
    assert_eq!(c.temp, 27.0);
    assert!(c.step_params.is_empty());
}

#[test]
fn rc_values_and_params() {
    let r = elab(
        "rc\n.param rv=2k cv={1u/2} tau=rv*cv\nV1 in 0 PULSE(0 1 0 1n 1n 1m 2m) AC 1\nR1 in out {rv}\nC1 out 0 {cv} Rser=10m ic=0.5\nL1 out x 10µ Rser=1 Cpar=1p\nR2 x 0 R={tau*1e6}\n.tran 0 5m\n",
    );
    let c = &r.circuits[0];
    assert_eq!(p(el(c, "r1"), "r"), 2000.0);
    let c1 = el(c, "c1");
    assert_eq!(p(c1, "c"), 0.5e-6);
    assert_eq!(p(c1, "rser"), 10e-3);
    assert_eq!(p(c1, "ic"), 0.5);
    let l1 = el(c, "l1");
    assert_eq!(p(l1, "l"), 10e-6);
    assert_eq!(p(l1, "cpar"), 1e-12);
    assert!((p(el(c, "r2"), "r") - 1000.0).abs() < 1e-9);
    let v1 = el(c, "v1");
    assert_eq!(
        v1.ac,
        Some(AcSpec {
            mag: 1.0,
            phase_deg: 0.0
        })
    );
    assert!(
        matches!(v1.source, Some(SourceSpec::Pulse { v2, ton, tper, ncycles: None, .. }) if v2 == 1.0 && ton == 1e-3 && tper == 2e-3)
    );
    assert_eq!(
        c.analyses,
        vec![Analysis::Tran {
            tstep: 0.0,
            tstop: 5e-3,
            tstart: 0.0,
            tmaxstep: None,
            uic: false,
            startup: false,
            steady: false
        }]
    );
}

/// Oracle OQ-H3: instance > params: default > local .param > global.
#[test]
fn param_precedence() {
    let r = elab(
        "t\n.param p=4\n.subckt sa a b params: p=1\n.param p=2\nR1 a b {p}\n.ends sa\n.subckt sb a b params: p=1\nR1 a b {p}\n.ends\n.subckt sc a b\n.param p=2\nR1 a b {p}\n.ends\n.subckt sd a b\nR1 a b {p}\n.ends\nV1 1 0 1\nX1 1 0 sa p=3\nX2 1 0 sa\nX3 1 0 sb p=3\nX4 1 0 sb\nX5 1 0 sc p=3\nX6 1 0 sc\nX7 1 0 sd p=3\nX8 1 0 sd\n.op\n",
    );
    let c = &r.circuits[0];
    let got: Vec<f64> = (1..=8)
        .map(|i| p(el(c, &format!("x{i}:r1")), "r"))
        .collect();
    assert_eq!(got, vec![3.0, 1.0, 3.0, 1.0, 3.0, 2.0, 3.0, 4.0]);
}

/// Oracle: names in the .raw are `V(xtop:x2:mid)` and `I(xtop:x2:Rq)`.
#[test]
fn hierarchical_names_and_globals() {
    let r = elab(
        "t\n.global vcc\n.subckt inner in out\nR1 in mid 1k\nRq mid out 1k\nC1 mid 0 1p\nRg mid $G_bus 1k\nRv mid vcc 1k\nRgnd mid GND 1\n.ends inner\n.subckt Outer A B\nXU1 A n1 inner\nX2 n1 B inner\nRz n1 0 1k\n.ends\nV1 IN 0 1\nVcc vcc 0 2\nVb $G_BUS 0 3\nXTop IN OUT outer\nRload OUT 0 1k\n.tran 1u\n",
    );
    let c = &r.circuits[0];
    let rq = el(c, "xtop:x2:rq");
    assert_eq!(c.display_names["xtop:x2:rq"], "xtop:x2:Rq");
    assert_eq!(c.display_names["rload"], "Rload");
    assert_eq!(node(c, rq.nodes[0]), "xtop:x2:mid");
    assert_eq!(node(c, rq.nodes[1]), "out");
    let r1 = el(c, "xtop:xu1:r1");
    assert_eq!(node(c, r1.nodes[0]), "in");
    assert_eq!(node(c, r1.nodes[1]), "xtop:xu1:mid");
    assert_eq!(node(c, el(c, "xtop:xu1:rg").nodes[1]), "$g_bus");
    assert_eq!(node(c, el(c, "xtop:xu1:rv").nodes[1]), "vcc");
    assert_eq!(el(c, "xtop:xu1:rgnd").nodes[1], GROUND);
    assert_eq!(node(c, el(c, "xtop:rz").nodes[0]), "xtop:n1");
    assert_eq!(node(c, el(c, "vb").nodes[0]), "$g_bus");
}

/// Oracle: the first .step is the innermost loop and is sorted ascending;
/// later dimensions keep their order.
#[test]
fn step_order_and_reevaluation() {
    let r = elab(
        "t\n.param a=1 b=1 c=1 d=b*2\nV1 1 0 {a*100+b*10+c}\nR1 1 0 {d}\n.step param b list 3 1 2\n.step param a 1 2 1\n.step param c list 5 4\n.tran 1u\n",
    );
    assert_eq!(r.circuits.len(), 12);
    assert_eq!(
        r.steps.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(),
        vec!["b", "a", "c"]
    );
    let v: Vec<f64> = r
        .circuits
        .iter()
        .map(|c| match el(c, "v1").source {
            Some(SourceSpec::Dc(v)) => v,
            ref s => panic!("{s:?}"),
        })
        .collect();
    assert_eq!(
        v,
        vec![
            115.0, 125.0, 135.0, 215.0, 225.0, 235.0, 114.0, 124.0, 134.0, 214.0, 224.0, 234.0
        ]
    );
    assert_eq!(
        r.circuits[4].step_params,
        vec![("b".into(), 2.0), ("a".into(), 2.0), ("c".into(), 5.0)]
    );
    // .param d=b*2 is re-evaluated for every step
    assert_eq!(p(el(&r.circuits[1], "r1"), "r"), 4.0);
}

#[test]
fn step_ranges_temp_sources_models() {
    let r = elab("t\nV1 1 0 1\nD1 1 0 dm\n.model dm D(Is=1e-14)\n.step V1 0 1 0.3\n.op\n");
    assert_eq!(
        r.steps[0].values,
        vec![0.0, 0.3, 0.6, 0.8999999999999999, 1.0]
    );
    assert!(matches!(el(&r.circuits[2], "v1").source, Some(SourceSpec::Dc(v)) if v == 0.6));
    let r = elab(
        "t\nV1 1 0 1\nD1 1 0 dm\n.model dm D(Is=1e-14)\n.step D dm(Is) list 1e-15 1e-13\n.op\n",
    );
    assert_eq!(r.circuits.len(), 2);
    assert_eq!(r.circuits[1].models["dm"].params["is"], 1e-13);
    assert_eq!(r.circuits[1].step_params, vec![("dm(is)".into(), 1e-13)]);
    let r = elab("t\nV1 1 0 1\nR1 1 0 1k\n.step temp -55 125 90\n.op\n");
    assert_eq!(
        r.circuits.iter().map(|c| c.temp).collect::<Vec<_>>(),
        vec![-55.0, 35.0, 125.0]
    );
    let r = elab("t\nV1 1 0 {temp}\nR1 1 0 1k\n.temp 85\n.op\n");
    assert_eq!(r.circuits.len(), 1);
    assert_eq!(r.circuits[0].temp, 85.0);
    assert!(matches!(el(&r.circuits[0], "v1").source, Some(SourceSpec::Dc(v)) if v == 85.0));
    let r = elab("t\nV1 1 0 1\nR1 1 0 1k\n.temp 0 50 100\n.op\n");
    assert_eq!(r.circuits.len(), 3);
    let r = elab("t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step dec param x 1 100 3\n.op\n");
    assert_eq!(r.circuits.len(), 7);
    let r = elab("t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step param x 0 1 0.1\n.op\n");
    assert_eq!(r.circuits.len(), 11);
}

#[test]
fn step_errors() {
    let e = elab_err("t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step param x list 1\n.op\n");
    assert!(e.contains("This results in only one step."), "{e}");
    let e = elab_err("t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step param x 1 2 0\n.op\n");
    assert!(e.contains("Increment must not be zero."), "{e}");
}

#[test]
fn step_wrong_sign_increment_is_corrected() {
    for src in [
        "t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step param x 1 2 -0.25\n.op\n",
        "t\n.param x=1\nV1 1 0 {x}\nR1 1 0 1k\n.step param x 2 1 0.25\n.op\n",
    ] {
        let r = elab(src);
        assert_eq!(r.circuits.len(), 5, "{src}");
        assert!(
            r.diagnostics
                .iter()
                .any(|d| d.message.contains("Corrected wrong sign of increment.")),
            "{src}"
        );
    }
}

#[test]
fn source_forms() {
    let r = elab(
        "t\nV1 a 0 DC 1 AC 1 90\nV2 b 0 SINE(0 1 1k 1m 10 90 3) AC 2\nV3 c 0 SIN(1 2)\nV4 d 0 EXP(0 1 1u 1u 2u 1u)\nV5 e 0 SFFM(0 1 1meg 5 1k)\nV6 f 0 PULSE(0 5 1u 1n)\nI1 g 0 2m load\nV7 h 0 AC=2\nV8 i 0 PULSE(0 1 0 1n 1n 1u 2u 5) Rser=50 Cpar=1p\nI2 j 0 1m AC=1,45\nV9 k 0 {2*3}\n.tran 1m\n",
    );
    let c = &r.circuits[0];
    let v1 = el(c, "v1");
    assert_eq!(v1.source, Some(SourceSpec::Dc(1.0)));
    assert_eq!(
        v1.ac,
        Some(AcSpec {
            mag: 1.0,
            phase_deg: 90.0
        })
    );
    assert_eq!(
        el(c, "v2").source,
        Some(SourceSpec::Sin {
            voff: 0.0,
            vamp: 1.0,
            freq: 1e3,
            td: 1e-3,
            theta: 10.0,
            phi: 90.0,
            ncycles: Some(3.0)
        })
    );
    assert!(
        matches!(el(c, "v3").source, Some(SourceSpec::Sin { voff, freq, .. }) if voff == 1.0 && freq == 0.0)
    );
    assert!(matches!(el(c, "v4").source, Some(SourceSpec::Exp { tau2, .. }) if tau2 == 1e-6));
    assert!(matches!(el(c, "v5").source, Some(SourceSpec::Sffm { fcar, .. }) if fcar == 1e6));
    // 4-parameter PULSE: stays high forever
    assert!(
        matches!(el(c, "v6").source, Some(SourceSpec::Pulse { ton, tf, .. }) if ton.is_infinite() && tf == 0.0)
    );
    let i1 = el(c, "i1");
    assert_eq!(i1.source, Some(SourceSpec::Dc(2e-3)));
    assert_eq!(i1.flags, vec!["load"]);
    assert_eq!(
        el(c, "v7").ac,
        Some(AcSpec {
            mag: 2.0,
            phase_deg: 0.0
        })
    );
    assert_eq!(el(c, "v7").source, Some(SourceSpec::Dc(0.0)));
    let v8 = el(c, "v8");
    assert_eq!(p(v8, "rser"), 50.0);
    assert!(matches!(v8.source, Some(SourceSpec::Pulse { ncycles: Some(n), .. }) if n == 5.0));
    assert_eq!(
        el(c, "i2").ac,
        Some(AcSpec {
            mag: 1.0,
            phase_deg: 45.0
        })
    );
    assert_eq!(el(c, "v9").source, Some(SourceSpec::Dc(6.0)));
    let e = elab_err("t\nV1 a 0 PULSE(0 1)\nR1 a 0 1\n.op\n");
    assert!(
        e.contains("Minimum of 4 parameters required. Only 2 specified."),
        "{e}"
    );
}

#[test]
fn pwl_forms() {
    let r = elab(
        "t\n.param tp=1u\nV1 a 0 PWL(0 0 1u 1 2u 0)\nV2 b 0 PWL REPEAT FOR 2 (1u 1 2u 0) ENDREPEAT\nV3 c 0 PWL TIME_SCALE_FACTOR=2 VALUE_SCALE_FACTOR=3 (0 0 1 1)\nV4 d 0 PWL(0 0 +1u 1 +{tp} 0)\nV5 e 0 PWL(0,1) REPEAT FOREVER (1u 0 2u 1) ENDREPEAT\n.tran 5u\n",
    );
    let c = &r.circuits[0];
    let pts = |n: &str| match &el(c, n).source {
        Some(SourceSpec::Pwl { points }) => points.clone(),
        s => panic!("{s:?}"),
    };
    assert_eq!(pts("v1"), vec![(0.0, 0.0), (1e-6, 1.0), (2e-6, 0.0)]);
    assert_eq!(
        pts("v2"),
        vec![(1e-6, 1.0), (2e-6, 0.0), (3e-6, 1.0), (4e-6, 0.0)]
    );
    assert_eq!(pts("v3"), vec![(0.0, 0.0), (2.0, 3.0)]);
    assert_eq!(pts("v4"), vec![(0.0, 0.0), (1e-6, 1.0), (2e-6, 0.0)]);
    let v5 = pts("v5");
    assert_eq!(v5[0], (0.0, 1.0));
    assert!(v5.last().unwrap().0 >= 5e-6, "{v5:?}");
    let e = elab_err("t\nV1 a 0 PWL(0 0 1u 1 1u 2)\nR1 a 0 1\n.tran 1m\n");
    assert!(
        e.contains("Monotonically increasing value expected."),
        "{e}"
    );
}

#[test]
fn pwl_and_table_files() {
    let d = tmpdir("pwl");
    std::fs::write(d.join("wave.txt"), "* comment\n0 0\n1u, 1\n2u 0.5 ; tail\n").unwrap();
    std::fs::write(d.join("tab.txt"), "0 0\n1 10\n").unwrap();
    std::fs::write(
        d.join("t.cir"),
        "t\nV1 a 0 PWL file=wave.txt\nE1 b 0 a 0 table=tab.txt\nR1 b 0 1\n.tran 1u\n",
    )
    .unwrap();
    let n = crate::parse_file(d.join("t.cir")).unwrap();
    let r = elaborate(&n, &ElabOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let c = &r.circuits[0];
    assert_eq!(
        el(c, "v1").source,
        Some(SourceSpec::Pwl {
            points: vec![(0.0, 0.0), (1e-6, 1.0), (2e-6, 0.5)]
        })
    );
    let e1 = el(c, "e1");
    assert!(
        e1.exprs["value"]
            .to_string()
            .starts_with("table(V(a,0),0,0,1,10)"),
        "{}",
        e1.exprs["value"]
    );
}

#[test]
fn controlled_sources() {
    let r = elab(
        "t\nV1 a 0 1\nVs a s 0\nRs s 0 1k\nE1 o1 0 a 0 10\nG1 o2 0 a 0 1m\nE2 o3 0 value={V(a)*2^3}\nG2 o4 0 value={V(a)**2}\nE3 o5 0 a 0 table=(0,0,1,10,2,15)\nE4 o6 0 POLY(2) (a,0) (s,0) 1 2 3 4 5 6\nF1 o7 0 Vs 2\nH1 o8 0 Vs 1k\nF2 o9 0 POLY(1) Vs 0 1\nE5 o10 0 a 0 Laplace=1/(1+s/1k)\nH2 o11 0 value={I(Vs)*1k}\nR1 o1 0 1\nR2 o2 0 1\nR3 o3 0 1\nR4 o4 0 1\nR5 o5 0 1\nR6 o6 0 1\nR7 o7 0 1\nR8 o8 0 1\nR9 o9 0 1\nR10 o10 0 1\nR11 o11 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    let e1 = el(c, "e1");
    assert_eq!(e1.kind, ElementKind::Vcvs);
    assert_eq!(e1.nodes.len(), 4);
    assert_eq!(p(e1, "gain"), 10.0);
    assert_eq!(p(el(c, "g1"), "gain"), 1e-3);
    // caret is power in E value={} (oracle)
    let e2 = el(c, "e2");
    assert_eq!(e2.nodes.len(), 2);
    assert_eq!(e2.exprs["value"].to_string(), "V(a)*8");
    assert_eq!(el(c, "g2").kind, ElementKind::Vccs);
    let e3 = el(c, "e3");
    assert_eq!(e3.nodes.len(), 2);
    assert_eq!(e3.exprs["value"].to_string(), "table(V(a,0),0,0,1,10,2,15)");
    let e4 = el(c, "e4");
    assert!(
        e4.exprs["value"].to_string().contains("V(a,0)*V(s,0)"),
        "{}",
        e4.exprs["value"]
    );
    let f1 = el(c, "f1");
    assert_eq!(f1.control.as_deref(), Some("vs"));
    assert_eq!(p(f1, "gain"), 2.0);
    assert_eq!(el(c, "h1").kind, ElementKind::Ccvs);
    assert_eq!(el(c, "f2").exprs["value"].to_string(), "1*I(vs)");
    let e5 = el(c, "e5");
    assert_eq!(e5.nodes.len(), 4);
    assert!(e5.exprs["laplace"].idents().contains("s"));
    assert_eq!(el(c, "h2").exprs["value"].to_string(), "I(vs)*1000");
    let r =
        elab("t\nV1 a 0 1\nEK k 0 TABLE {V(a)*2} = (-100,0) (0.1,0.11) (100,1.0)\nR1 k 0 1\n.op\n");
    assert_eq!(
        el(&r.circuits[0], "ek").exprs["value"].to_string(),
        "table(V(a)*2,-100,0,0.1,0.11,100,1)"
    );
}

#[test]
fn behavioral_sources() {
    let r = elab(
        "t\n.param k=2 nm=\"a\"\n.func sq(x) {x*x}\n.subckt sub in out\nB1 out 0 V=sq(V(in))*k + time\n.ends\nV1 a 0 1\nX1 a b sub\nB3 c 0 V=V({nm})*2^3 ic=1 tripdv=1 tripdt=1n\nC9 c 0 Q=1p*x\n.tran 1m\n",
    );
    let c = &r.circuits[0];
    let b1 = el(c, "x1:b1");
    assert_eq!(b1.kind, ElementKind::Behavioral);
    assert_eq!(b1.exprs["v"].to_string(), "V(a)*V(a)*2+time");
    assert_eq!(node(c, b1.nodes[0]), "b");
    let b3 = el(c, "b3");
    // ^ is XOR in B-sources: V(a)*2 ^ 3
    assert_eq!(b3.exprs["v"].to_string(), "V(a)*2^3");
    assert_eq!(p(b3, "ic"), 1.0);
    assert_eq!(p(b3, "tripdt"), 1e-9);
    assert_eq!(el(c, "c9").exprs["q"].to_string(), "1e-12*x");
    let e = elab_err("t\nB1 a 0 V=V(b)*undefinedthing\nR1 a 0 1\n.op\n");
    assert!(
        e.contains("No such parameter defined: `undefinedthing`"),
        "{e}"
    );
    let e = elab_err("t\nB1 a 0 V=freq\nR1 a 0 1\n.ac dec 1 1 10\n");
    assert!(e.contains("No such parameter defined: `freq`"), "{e}");
    let e = elab_err("t\nB1 a 0 V=nofunc(1)\nR1 a 0 1\n.op\n");
    assert!(e.contains("No such function"), "{e}");
}

/// help:func example: free names in a .func body resolve at the call site.
#[test]
fn func_dynamic_scope() {
    let r = elab(
        "t\n.param voltage=1\n.func doubled() {2*voltage}\n.subckt s out\n.param voltage=10\nV1 out 0 {doubled()}\n.ends\nX1 o s\nV2 p 0 {doubled()}\nR1 o 0 1\nR2 p 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(el(c, "x1:v1").source, Some(SourceSpec::Dc(20.0)));
    assert_eq!(el(c, "v2").source, Some(SourceSpec::Dc(2.0)));
    let e = elab_err("t\n.func sqrt(x) {x}\nV1 a 0 1\nR1 a 0 1\n.op\n");
    assert!(e.contains("built-in function"), "{e}");
}

#[test]
fn models_ako_scope_and_errors() {
    let r = elab(
        "t\n.model NORMAL D(Is=1e-14 tt=1n)\n.model SLOW ako:NORMAL D(tt=10n)\n.model dx D(Is=1)\n.subckt s a\n.model dx D(Is=2)\nD1 a 0 dx\n.ends\nX1 n s\nD2 n 0 dx 2 off\nD3 n 0 SLOW\nQ1 c b 0 qn\n.model qn NPN(BF=100 VAF={50*2}) \n.model sw1 SW(Ron=1 Roff=1Meg Vt=0.5 Noiseless)\nS1 a 0 c 0 sw1 off\n.op\n",
    );
    let c = &r.circuits[0];
    let slow = &c.models["slow"];
    assert_eq!(slow.kind, "d");
    assert_eq!(slow.params["is"], 1e-14);
    assert_eq!(slow.params["tt"], 10e-9);
    // local model shadows the global one (oracle OQ-H4)
    let d1 = el(c, "x1:d1");
    assert_eq!(d1.model.as_deref(), Some("x1:dx"));
    assert_eq!(c.models["x1:dx"].params["is"], 2.0);
    let d2 = el(c, "d2");
    assert_eq!(d2.model.as_deref(), Some("dx"));
    assert_eq!(p(d2, "area"), 2.0);
    assert_eq!(d2.flags, vec!["off"]);
    assert_eq!(c.models["qn"].params["vaf"], 100.0);
    assert_eq!(el(c, "q1").nodes.len(), 3);
    assert_eq!(c.models["sw1"].params["noiseless"], 1.0);
    assert_eq!(el(c, "s1").flags, vec!["off"]);
    // no default models (oracle OQ-M2)
    let e = elab_err("t\nD1 b 0 D\nR1 b 0 1\n.op\n");
    assert!(e.contains("Undefined model \"d\""), "{e}");
    // ambiguous models
    let src = "t\n.model dm D(Is=1)\n.model dm D(Is=2)\nD1 b 0 dm\nR1 b 0 1\n.op\n";
    let e = elab_err(src);
    assert!(e.contains("multiple definitions"), "{e}");
    let r = elab(&src.replace(".op", ".op\n.options allow_ambiguous_models"));
    assert_eq!(r.circuits[0].models["dm"].params["is"], 1.0);
    // identical duplicates and same name with another type are fine
    elab(
        "t\n.model dm D(Is=1)\n.model dm  D( Is=1 )\n.model dm NPN(BF=1)\nD1 b 0 dm\nR1 b 0 1\n.op\n",
    );
}

/// Oracle OQ-X10: the first token naming a defined model is the model.
#[test]
fn node_model_disambiguation() {
    let r = elab(
        "t\n.model NM NMOS(Kp=1m)\n.model VD VDMOS(Rd=1)\n.model QN NPN\nM1 d g s b NM L=1u W=10u\nM2 d g s VD\nM3 d g s s VD\nQ1 c b e QN\nQ2 c b e sub QN 3\nM4 d g 0 NM NM\nV1 d 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(el(c, "m1").nodes.len(), 4);
    assert_eq!(p(el(c, "m1"), "l"), 1e-6);
    assert_eq!(el(c, "m2").nodes.len(), 3);
    assert_eq!(el(c, "m3").nodes.len(), 3);
    assert_eq!(el(c, "q1").nodes.len(), 3);
    assert_eq!(el(c, "q2").nodes.len(), 4);
    assert_eq!(p(el(c, "q2"), "area"), 3.0);
    assert_eq!(node(c, el(c, "m4").nodes[3]), "nm");
    let e = elab_err("t\n.model NM NMOS\nM1 d g 0 NM\nV1 d 0 1\n.op\n");
    assert!(e.contains("Node or model name expected."), "{e}");
}

#[test]
fn mos_binning() {
    let src = "t\n.model nb.1 NMOS(Lmin=0.1u Lmax=1u Wmin=1u Wmax=100u Kp=1)\n.model nb.2 NMOS(Lmin=1u Lmax=10u Wmin=1u Wmax=100u Kp=2)\nM1 d g 0 0 nb L=2u W=10u\nM2 d g 0 0 nb L=0.5u W=10u\nV1 d 0 1\n.op\n";
    let c = &elab(src).circuits[0];
    assert_eq!(el(c, "m1").model.as_deref(), Some("nb.2"));
    assert_eq!(el(c, "m2").model.as_deref(), Some("nb.1"));
    let e = elab_err(&src.replace("L=2u", "L=20u"));
    assert!(e.contains("don't match"), "{e}");
}

#[test]
fn passive_extras_and_errors() {
    let r = elab(
        "t\n.model rx RES(R=2)\nR1 a 0 1k tc=1m, 2u temp=50\nR2 a 0 rx 1k\nC1 a 0 1u m=2\nL1 a 0 1m\nL2 a 0 1m Rser=0\nK1 L1 L2 0.99\nR3 a 0 2k noiseless\nV1 a 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    let r1 = el(c, "r1");
    assert_eq!(
        (p(r1, "tc1"), p(r1, "tc2"), p(r1, "temp")),
        (1e-3, 2e-6, 50.0)
    );
    let r2 = el(c, "r2");
    assert_eq!(r2.model.as_deref(), Some("rx"));
    assert_eq!(p(r2, "r"), 1000.0);
    assert_eq!(p(el(c, "c1"), "m"), 2.0);
    assert!(!el(c, "l1").params.contains_key("rser"));
    assert_eq!(p(el(c, "l2"), "rser"), 0.0);
    let k1 = el(c, "k1");
    assert_eq!(k1.kind, ElementKind::MutualInductance);
    assert_eq!(k1.extra, vec!["l1", "l2"]);
    assert_eq!(p(k1, "k"), 0.99);
    assert_eq!(el(c, "r3").flags, vec!["noiseless"]);
    let e = elab_err("t\nR1 a 0 0\nV1 a 0 1\n.op\n");
    assert!(e.contains("Resistance must not be zero."), "{e}");
    let e = elab_err("t\n.param r=1k\nR1 a 0 r\nV1 a 0 1\n.op\n");
    assert!(e.contains("Undefined model \"r\""), "{e}");
    let e = elab_err("t\nR1 a 0 1k\nr1 a 0 2k\nV1 a 0 1\n.op\n");
    assert!(
        e.contains("Instance with that name already defined."),
        "{e}"
    );
}

#[test]
fn diagnostics() {
    let e = elab_err("t\nR1 a 0 {nope*2}\nV1 a 0 1\n.op\n");
    assert!(e.contains("t.cir(2:8)"), "{e}");
    assert!(e.contains("No such parameter defined: `nope`"), "{e}");
    let e = elab_err("t\n.param a=b b=a\nR1 x 0 {a}\nV1 x 0 1\n.op\n");
    assert!(e.contains("Circular parameter definition"), "{e}");
    let e = elab_err("t\n.subckt s a\nR1 a 0 1\n.ends\nX1 1 2 s\nV1 1 0 1\n.op\n");
    assert!(
        e.contains("Number of nodes (2) does not match number of pins (1) of sub-circuit \"s\"."),
        "{e}"
    );
    let e = elab_err("t\nX1 1 2 nosuch\nV1 1 0 1\n.op\n");
    assert!(e.contains("Unknown subcircuit"), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.tran 1m\n.ac dec 10 1 1k\n");
    assert!(e.contains("More than one analysis specified."), "{e}");
    let e = elab_err("t\n.param x=1\n.param x=2\nV1 a 0 {x}\nR1 a 0 1\n.op\n");
    assert!(
        e.contains("A parameter with this name is already defined elsewhere."),
        "{e}"
    );
    let e = elab_err("t\nR1 a 0 1k5V\nV1 a 0 1\n.op\n");
    assert!(e.contains("Bad value"), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.dc R1 0 1 0.1\n");
    assert!(
        e.contains("DC sweep source must be an independent source."),
        "{e}"
    );
    let e = elab_err("t\n.param x=1/0\nV1 a 0 {x}\nR1 a 0 1\n.op\n");
    assert!(e.contains("Division by zero."), "{e}");
    let e = elab_err("t\n.param x=time\nV1 a 0 {x}\nR1 a 0 1\n.op\n");
    assert!(e.contains("No such parameter defined: `time`"), "{e}");
}

#[test]
fn options_handling() {
    let r = elab(
        "t\nV1 a 0 1\nR1 a 0 1\n.options reltol=1e-4 gmin 1e-13 method=gear noopiter numdgt=16 plotwinsize=0 maxstep=1u\n.op\n",
    );
    let o = &r.circuits[0].options;
    assert_eq!(o.reltol, 1e-4);
    assert_eq!(o.gmin, 1e-13);
    assert_eq!(o.method, IntegrationMethod::Gear);
    assert!(o.noopiter);
    assert_eq!(o.numdgt, 16);
    assert_eq!(o.maxstep, Some(1e-6));
    assert_eq!(o.other["plotwinsize"], "0");
    assert_eq!(o.measdgt, 12);
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.options foo=1\n.op\n");
    assert!(e.contains("unknown option `foo`"), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.options debugtran=0\n.op\n");
    assert!(e.contains("takes no value"), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.options method=euler\n.op\n");
    assert!(e.contains("Unknown integration method"), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1kohm\n.options reject_number_tails\n.op\n");
    assert!(e.contains("Bad value"), "{e}");
    let r = elab("t\nV1 a 0 1\nR1 a 0 1\n.options temp=50\n.op\n");
    assert_eq!(r.circuits[0].temp, 50.0);
}

#[test]
fn analyses_and_outputs() {
    let r = elab(
        "t\n.subckt s a\nR1 a n 1\nR2 n 0 1\n.ends\nX1 in s\nV1 in 0 1 AC 1\nL1 in 0 1m\n.ac dec 10 1 1k\n.ic V(in)=2 I(L1)=1m V(x1:n)=0.5\n.nodeset V(in)=1\n.save V(in) I(L1)\n.meas AC g FIND V(in) AT=1k\n.meas p PARAM 2*3\n.four 1k 5 V(in) I(L1)\n",
    );
    let c = &r.circuits[0];
    let Analysis::Ac { sweep } = &c.analyses[0] else {
        panic!()
    };
    assert_eq!(sweep.points().len(), 31);
    let id_in = c.nodes.iter().position(|n| n == "in").unwrap() as NodeId;
    let id_n = c.nodes.iter().position(|n| n == "x1:n").unwrap() as NodeId;
    assert_eq!(
        c.ics,
        vec![
            InitialCondition::NodeVoltage(id_in, 2.0),
            InitialCondition::InductorCurrent("l1".into(), 1e-3),
            InitialCondition::NodeVoltage(id_n, 0.5)
        ]
    );
    assert_eq!(c.nodesets, vec![(id_in, 1.0)]);
    assert_eq!(c.saves, vec!["V(in)", "I(L1)"]);
    assert_eq!(
        c.measures[0],
        MeasureSpec {
            analysis: Some("ac".into()),
            name: "g".into(),
            body: "FIND V(in) AT=1k".into(),
            span: c.measures[0].span,
        }
    );
    assert_eq!(c.measures[1].analysis, None);
    assert_eq!(
        c.fourier,
        vec![FourierSpec {
            freq: 1e3,
            nharmonics: 5,
            nperiods: None,
            outputs: vec!["V(in)".into(), "I(L1)".into()]
        }]
    );
    let r = elab("t\nV1 a 0 1\nV2 b 0 1\nR1 a b 1\n.dc V1 0 1 0.5 V2 list 1 2\n");
    let Analysis::Dc { sweeps } = &r.circuits[0].analyses[0] else {
        panic!()
    };
    assert_eq!(sweeps[0].source, "v1");
    assert_eq!(sweeps[0].sweep.points(), vec![0.0, 0.5, 1.0]);
    assert_eq!(sweeps[1].sweep, Sweep::List(vec![1.0, 2.0]));
    let r = elab("t\nV1 a 0 1\nR1 a b 1\nR2 b 0 1\n.noise V(b) V1 oct 3 1 10\n");
    let Analysis::Noise {
        output,
        input_source,
        sweep,
    } = &r.circuits[0].analyses[0]
    else {
        panic!()
    };
    assert_eq!(node(&r.circuits[0], output.0), "b");
    assert_eq!(output.1, GROUND);
    assert_eq!(input_source, "v1");
    assert_eq!(sweep.points().len(), 11);
    let r = elab("t\nV1 a 0 1\nR1 a b 1\nR2 b 0 1\n.tf V(b) V1\n");
    assert!(
        matches!(&r.circuits[0].analyses[0], Analysis::Tf { output: OutputVar::Voltage(_, 0), input_source } if input_source == "v1")
    );
    let r = elab("t\nV1 a 0 1\nR1 a 0 1\n.tran 1u 10m 1m 2u uic startup\n");
    assert_eq!(
        r.circuits[0].analyses[0],
        Analysis::Tran {
            tstep: 1e-6,
            tstop: 10e-3,
            tstart: 1e-3,
            tmaxstep: Some(2e-6),
            uic: true,
            startup: true,
            steady: false
        }
    );
}

/// Oracle OQ-D2 sweep point counts.
#[test]
fn sweep_points() {
    assert_eq!(
        Sweep::Dec {
            start: 1.0,
            stop: 1e3,
            points: 10.0
        }
        .points()
        .len(),
        31
    );
    let oct = Sweep::Oct {
        start: 1.0,
        stop: 10.0,
        points: 3.0,
    }
    .points();
    assert_eq!(oct.len(), 11);
    assert_eq!(*oct.last().unwrap(), 10.0);
    assert_eq!(
        Sweep::Lin {
            start: 1.0,
            stop: 10.0,
            step: 1.0
        }
        .points()
        .len(),
        10
    );
    assert_eq!(
        Sweep::Lin {
            start: 0.0,
            stop: 1.0,
            step: 0.3
        }
        .points(),
        vec![0.0, 0.3, 0.6, 0.8999999999999999, 1.0]
    );
    assert_eq!(
        Sweep::Lin {
            start: 1.0,
            stop: 0.0,
            step: -0.5
        }
        .points(),
        vec![1.0, 0.5, 0.0]
    );
    assert_eq!(
        Sweep::Dec {
            start: 1.0,
            stop: 100.0,
            points: 3.0
        }
        .points()
        .len(),
        7
    );
}

#[test]
fn string_params_for_names_and_nodes() {
    let r = elab(
        "t\n.param CONNECT=\"N001\" which=1 dmod=select(which, \"d1\", \"d2\") sub=\"div\"\n.model d1 D(Is=1)\n.model d2 D(Is=2)\n.subckt div a b\nR1 a b 1\n.ends\nI1 {CONNECT} 0 2m\nD1 n001 0 {dmod}\nX1 n001 0 {sub}\nR9 {2.5} 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(node(c, el(c, "i1").nodes[0]), "n001");
    assert_eq!(el(c, "d1").model.as_deref(), Some("d2"));
    assert!(c.elements.iter().any(|e| e.name == "x1:r1"));
    assert_eq!(node(c, el(c, "r9").nodes[0]), "2.5");
}

/// `.end` in an included file ends that file only; the includer goes on.
/// Oracle: answers.md "`.end` in an included file".
#[test]
fn end_in_include_ends_only_that_file() {
    let d = tmpdir("endinc");
    std::fs::write(
        d.join("inc.inc"),
        "R2 a b 1k\n.meas op inc_before FIND V(a)\n.end\nR4 a d 1k\n.meas op inc_after FIND V(a)\n",
    )
    .unwrap();
    std::fs::write(
        d.join("t.cir"),
        "t\nV1 a 0 1\n.include inc.inc\nR3 a 0 1k\n.op\n.meas op top FIND V(a)\n.end\n.meas op after FIND V(a)\nR5 a 0 1\n",
    )
    .unwrap();
    let n = crate::parse_file(d.join("t.cir")).unwrap();
    let r = elaborate(&n, &ElabOptions::default()).unwrap_or_else(|e| panic!("{e}"));
    let c = &r.circuits[0];
    let names: Vec<&str> = c.elements.iter().map(|e| e.name.as_str()).collect();
    assert!(names.contains(&"r2") && names.contains(&"r3"), "{names:?}");
    assert!(
        !names.contains(&"r4") && !names.contains(&"r5"),
        "{names:?}"
    );
    let meas: Vec<&str> = c.measures.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(meas, vec!["inc_before", "top"]);
}

#[test]
fn includes_and_libraries() {
    let d = tmpdir("inc");
    std::fs::create_dir_all(d.join("sub")).unwrap();
    std::fs::create_dir_all(d.join("libdir")).unwrap();
    std::fs::write(d.join("sub/inc.cir"), ".param rv=2k\n.include inner.cir\n").unwrap();
    std::fs::write(d.join("sub/inner.cir"), "R9 a 0 {rv}\n").unwrap();
    std::fs::write(d.join("sects.lib"), "* sections\n.lib slow\n.model dfast D(Is=1e-12)\n.endl slow\n.lib fast\n.model dfast D(Is=1e-9)\n.param libp=2\n.endl\n").unwrap();
    std::fs::write(
        d.join("libdir/parts.lib"),
        "* lib\n.subckt buf in out\nR1 in out 1\n.ends\nR77 x y 1\n.step param q 1 2 1\n",
    )
    .unwrap();
    std::fs::write(d.join("Mixed.LIB"), ".model dm D(Is=3)\n").unwrap();
    std::fs::write(
        d.join("enc.lib"),
        "* LTspice Encrypted File\n*\n* Begin:\n  A1 B2 C3\n",
    )
    .unwrap();
    std::fs::write(
        d.join("t.cir"),
        "t\n.include sub\\inc.cir\n.lib \"sects.lib\" fast\n.lib parts.lib\n.lib mixed.lib\nV1 a 0 1\nD1 a b dfast\nD2 a b dm\nX1 a b buf\nR1 b 0 {libp}\n.op\n",
    )
    .unwrap();
    let n = crate::parse_file(d.join("t.cir")).unwrap();
    let opts = ElabOptions {
        lib_paths: vec![d.join("libdir")],
        ..Default::default()
    };
    let r = elaborate(&n, &opts).unwrap_or_else(|e| panic!("{e}"));
    let c = &r.circuits[0];
    assert_eq!(p(el(c, "r9"), "r"), 2000.0);
    assert_eq!(c.models["dfast"].params["is"], 1e-9);
    assert_eq!(c.models["dm"].params["is"], 3.0);
    assert!(c.elements.iter().any(|e| e.name == "x1:r1"));
    // elements in .lib files are ignored; a .step there applies (LTspice
    // 26.1.1 oracle, coverage/directives/lib_step)
    assert!(!c.elements.iter().any(|e| e.name == "r77"));
    assert_eq!(r.circuits.len(), 2);
    assert_eq!(p(el(c, "r1"), "r"), 2.0);
    assert!(r.sources.files.len() >= 5);

    std::fs::write(
        d.join("t2.cir"),
        "t\n.lib enc.lib\n.lib missing.lib\nV1 a 0 1\nR1 a 0 1\n.op\n",
    )
    .unwrap();
    let n = crate::parse_file(d.join("t2.cir")).unwrap();
    let e = elaborate(&n, &opts).unwrap_err().to_string();
    assert!(e.contains("vendor-encrypted"), "{e}");
    assert!(e.contains("File not found: `missing.lib`"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn utf16_netlist_file() {
    let d = tmpdir("u16");
    let text = "title\r\nV1 nµ 0 1\r\nR1 nμ 0 1k\r\n.op\r\n";
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(text.encode_utf16().flat_map(|u| u.to_le_bytes()));
    std::fs::write(d.join("u.cir"), bytes).unwrap();
    let n = crate::parse_file(d.join("u.cir")).unwrap();
    let r = elaborate(&n, &ElabOptions::default()).unwrap();
    // µ (U+00B5) and μ (U+03BC) name the same node
    assert_eq!(r.circuits[0].nodes, vec!["0", "nμ"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn special_devices() {
    let r = elab(
        "t\nA1 in 0 0 0 0 out 0 0 BUF Vhigh=5 tripdt=1n\nT1 a 0 b 0 Zo=50 Td=1n\n.model lt LTRA(R=1 L=1n C=1p Len=1)\nO1 a 0 c 0 lt\n.model ur URC(K=2)\nU1 a c 0 ur L=1m N=5\nV1 a 0 1\n.model cs CSW(It=1m)\nW1 a 0 V1 cs on\n.op\n",
    );
    let c = &r.circuits[0];
    let a1 = el(c, "a1");
    assert_eq!(a1.nodes.len(), 8);
    assert_eq!(a1.model.as_deref(), Some("buf"));
    assert_eq!(p(a1, "vhigh"), 5.0);
    assert_eq!(p(el(c, "t1"), "zo"), 50.0);
    assert_eq!(el(c, "o1").model.as_deref(), Some("lt"));
    assert_eq!(p(el(c, "u1"), "n"), 5.0);
    let w1 = el(c, "w1");
    assert_eq!(w1.control.as_deref(), Some("v1"));
    assert_eq!(w1.flags, vec!["on"]);
}

#[test]
fn monte_carlo_is_deterministic() {
    let src = "t\n.param r=mc(1k,0.1)\nV1 a 0 1\nR1 a 0 {r}\n.step param run 1 3 1\n.op\n";
    let a = elab(src);
    let b = elab(src);
    let ra: Vec<f64> = a.circuits.iter().map(|c| p(el(c, "r1"), "r")).collect();
    let rb: Vec<f64> = b.circuits.iter().map(|c| p(el(c, "r1"), "r")).collect();
    assert_eq!(ra, rb);
    assert!(ra.iter().all(|r| (900.0..=1100.0).contains(r)));
    assert!(ra[0] != ra[1]);
}

#[test]
fn vendor_spellings() {
    let r = elab(
        "t\n.model vsw SW(Ron=1)\nV1 a 0 1\nS1 90 91 (a,0) vsw\nEZ (145 0) (a 0) 1\nG105 (18,0) (a,0) 1E-3\nEPSY 21 0 POLY(1) (a,0) -2.128+00 0.133E+00\nB1 x 0 I=V(a) Rpar=1 NoJacob\nR1 a 0 500K tc = 0 -.25u 0 30p noiseless\nG60 0 61 TABLE { V(a, 0) } ((0, 0)(500M,16.0E-18)(1.6,16.0U))\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(el(c, "s1").nodes.len(), 4);
    assert_eq!(el(c, "ez").nodes.len(), 4);
    assert_eq!(el(c, "g105").nodes.len(), 4);
    assert_eq!(
        el(c, "epsy").exprs["value"].to_string(),
        "-2.128+0.133*V(a,0)*V(a,0)" // oracle: `-2.128+00` reads as -2.128 and +00
    );
    assert_eq!(el(c, "b1").flags, vec!["nojacob"]);
    let r1 = el(c, "r1");
    assert_eq!(
        (p(r1, "tc1"), p(r1, "tc2"), p(r1, "tc4")),
        (0.0, -0.25e-6, 30e-12)
    );
    assert_eq!(r1.flags, vec!["noiseless"]);
    assert!(
        el(c, "g60").exprs["value"]
            .to_string()
            .starts_with("table(V(a,0),0,0,0.5")
    );
}

#[test]
fn model_param_validation() {
    let r = elab(
        "t\n.model d1 D(Is=1n cjo=2p zzbogus=3 mfg=\"x\")\n.model q1 NPN(VAF=50 IKF=1 Noiseless)\nD1 a 0 d1\nQ1 a a 0 q1\nV1 a 0 1\n.op\n",
    );
    let c = &r.circuits[0];
    let d1 = &c.models["d1"];
    assert_eq!(d1.params["cjo"], 2e-12);
    assert!(!d1.params.contains_key("zzbogus"));
    assert_eq!(d1.text["mfg"], "x");
    assert!(r.diagnostics.iter().any(|d| {
        d.message
            .contains("Ignoring unknown model parameter `zzbogus`")
    }));
    let q1 = &c.models["q1"];
    assert_eq!(
        (q1.params["vaf"], q1.params["ikf"], q1.params["noiseless"]),
        (50.0, 1.0, 1.0)
    );
    let e = elab_err("t\n.model m NMOS(level=10)\nM1 d g 0 0 m\nV1 d 0 1\n.op\n");
    assert!(e.contains("Invalid level parameter."), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.options maxclocks=3\n.op\n");
    assert!(e.contains("unknown option `maxclocks`"), "{e}");
    let r =
        elab("t\n.param n=\"\"+1.5\nV1 a 0 1\nR1 a 0 1\n.options plotreltol=1e-3 threads=3\n.op\n");
    assert_eq!(r.circuits[0].options.other["threads"], "3");
    let e = elab_err("t\nV1 a 0 1\nR1 a, 0, 1k\n.op\n");
    assert!(e.contains("Expected node name here."), "{e}");
    let e = elab_err("t\n.param vhi=1\nV1 a 0 PULSE(0 vhi 0 1n 1n 1u 2u)\nR1 a 0 1\n.op\n");
    assert!(e.contains("Expected \")\" here."), "{e}");
}

#[test]
fn net_directive() {
    let r =
        elab("t\nV1 a 0 AC 1\nR1 a b 1k\nRout b 0 50\n.ac dec 1 1 10\n.net I(Rout) V1 Rin=75\n");
    let n = r.circuits[0].net.clone().unwrap();
    assert_eq!(n.input_source, "v1");
    assert_eq!(n.output, Some(OutputVar::Current("rout".into())));
    assert_eq!((n.rin, n.rout), (Some(75.0), None));
    let r = elab("t\nI1 0 a AC 1\nR1 a 0 1k\n.ac dec 1 1 10\n.net I1\n");
    let n = r.circuits[0].net.clone().unwrap();
    assert_eq!((n.output, n.input_source.as_str()), (None, "i1"));
    let r = elab("t\nV1 a 0 AC 1\nR1 a b 1k\nR2 b c 1\n.ac dec 1 1 10\n.net V(b,c) V1 Rout=10\n");
    let c = &r.circuits[0];
    let n = c.net.clone().unwrap();
    let Some(OutputVar::Voltage(p, m)) = n.output else {
        panic!()
    };
    assert_eq!((node(c, p), node(c, m), n.rout), ("b", "c", Some(10.0)));
}

#[test]
fn state_directives() {
    let r = elab(
        "t\nV1 a 0 1\nR1 a 0 1\n.tran 1m\n.savestate \"a.state\" time=0.5m\n.savestate\n.loadstate \"b.state\" reset\n",
    );
    let c = &r.circuits[0];
    assert_eq!(
        c.savestates,
        vec![
            StateSave {
                file: Some("a.state".into()),
                time: Some(0.5e-3)
            },
            StateSave {
                file: None,
                time: None
            }
        ]
    );
    assert_eq!(
        c.loadstate,
        Some(StateLoad {
            file: Some("b.state".into()),
            reset: true
        })
    );
    let r = elab(
        "t\nV1 a 0 1\nR1 a 0 1\n.tran 0 1m loadstate=\"x.st\" savestate=\"y.st\" savestatetime=0.2m\n",
    );
    let c = &r.circuits[0];
    assert_eq!(c.loadstate.as_ref().unwrap().file.as_deref(), Some("x.st"));
    assert_eq!(c.savestates[0].file.as_deref(), Some("y.st"));
    assert_eq!(c.savestates[0].time, Some(0.2e-3));
    let r = elab("t\nV1 a 0 1\nR1 a 0 1\n.tran 1m savestate loadstate\n");
    let c = &r.circuits[0];
    assert_eq!(c.savestates[0].file, None);
    assert_eq!(c.loadstate.as_ref().unwrap().file, None);
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1\n.tran 1m savestate=y.st\n");
    assert!(e.contains("Expected quoted string here."), "{e}");
}

#[test]
fn differential_ic() {
    let r = elab("t\nV1 a 0 1\nR1 a b 1k\nC1 b c 1u\nR2 c 0 1k\n.ic V(b,c)=2 V(a)=1\n.tran 1m\n");
    let c = &r.circuits[0];
    let ids: Vec<_> = c.ics.clone();
    let (b, cc) = (
        c.nodes.iter().position(|n| n == "b").unwrap() as NodeId,
        c.nodes.iter().position(|n| n == "c").unwrap() as NodeId,
    );
    assert!(ids.contains(&InitialCondition::NodeVoltageDiff(b, cc, 2.0)));
    assert_eq!(ids.len(), 2);
}

#[test]
fn wave_directive() {
    let r = elab("t\nV1 a 0 1\nR1 a 0 1k\n.tran 1m\n.wave \"out dir/x.wav\" 16 44.1K V(a) I(R1)\n");
    let w = &r.circuits[0].waves[0];
    assert_eq!(w.file, "out dir/x.wav");
    assert_eq!((w.bits, w.sample_rate), (16, 44100.0));
    assert_eq!(w.traces, vec!["V(a)", "I(R1)"]);
    let r = elab("t\nV1 a 0 1\nR1 a 0 1k\n.tran 1m\n.wave x.wav 8 8k Ib(R1)\n");
    assert_eq!(r.circuits[0].waves[0].file, "x.wav");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1k\n.tran 1m\n.wave x.wav 16 8k V(a,0)\n");
    assert!(e.contains("Syntax error."), "{e}");
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1k\n.tran 1m\n.wave x.wav 33 8k V(a)\n");
    assert!(e.contains("bits"), "{e}");
}

#[test]
fn behavioral_random_and_select_contexts() {
    // oracle: gauss/flat/select are rejected in B-sources, mc() is drawn once
    assert!(elab_err("t\nB1 a 0 V=gauss(1)\nR1 a 0 1\n").contains("not supported in this context"));
    assert!(elab_err("t\nB1 a 0 V=flat(1)\nR1 a 0 1\n").contains("not supported in this context"));
    assert!(
        elab_err("t\nB1 a 0 V=select(1,2,3)\nR1 a 0 1\n").contains("not supported in this context")
    );
    let r = elab("t\nB1 a 0 V=mc(10,0.1)*V(b)\nR1 a 0 1\nV1 b 0 1\n");
    let b1 = el(&r.circuits[0], "b1");
    let mut mcs = 0;
    b1.exprs["v"].walk(&mut |x| {
        if matches!(x, tspice_expr::Expr::Call(n, _) if n == "mc") {
            mcs += 1;
        }
    });
    assert_eq!(mcs, 0, "mc() of constants is folded at elaboration");
}

#[test]
fn current_source_rejects_trigger() {
    assert!(
        elab_err("t\nI1 0 a PULSE(0 1 1u 1u 1u 1u 4u) trigger=V(t)\nR1 a 0 1\nR2 t 0 1\n")
            .contains("Unknown parameter")
    );
}

/// Oracle: `R§LOAD` is the resistor `LOAD` and `X§U1` the instance `u1`
/// (vectors `I(LOAD)`, `V(u1:n1)`, `Ix(u1:p)`); references use the bare name.
#[test]
fn section_sign_names() {
    let r = elab(
        "t\n.subckt sub p q\nR§R5 p n1 1k\nR2 n1 q 1k\n.ends\nV§VIN in 0 1\nR§LOAD in a 1k\nX§U1 a 0 sub\nF1 0 f VIN 1\nRf f 0 1k\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(c.display_names["load"], "LOAD");
    assert_eq!(c.display_names["u1:r5"], "u1:R5");
    assert_eq!(node(c, el(c, "u1:r5").nodes[1]), "u1:n1");
    assert_eq!(el(c, "vin").kind, ElementKind::VoltageSource);
    assert_eq!(el(c, "f1").control.as_deref(), Some("vin"));
    assert!(
        c.subckt_pins
            .iter()
            .any(|p| p.instance == "u1" && p.pin == "p")
    );
    assert_eq!(strip_section_sign("X§U1"), "U1");
    assert_eq!(strip_section_sign("R1"), "R1");
    assert_eq!(strip_section_sign("R§"), "R§");
}

/// Oracle: `C1 a b 1u x2` is two capacitors in parallel (m=2); the later of
/// `xN` and `m=` wins. R and L reject `xN`.
#[test]
fn capacitor_parallel_count() {
    let r = elab(
        "t\nV1 a 0 1\nC1 a 0 1u x3\nC2 a 0 1u m=2 x3\nC3 a 0 1u x3 m=2\nC4 a 0 1u X2 Rser=.1\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(p(el(c, "c1"), "m"), 3.0);
    assert_eq!(p(el(c, "c2"), "m"), 3.0);
    assert_eq!(p(el(c, "c3"), "m"), 2.0);
    assert_eq!(p(el(c, "c4"), "m"), 2.0);
    assert!(elab_err("t\nV1 a 0 1\nR1 a 0 1k x2\n.op\n").contains("Unknown parameter"));
    assert!(elab_err("t\nV1 a 0 1\nL1 a 0 1m x2\n.op\n").contains("Unknown parameter"));
    // only decimal digits (oracle: x02 is 2; x2.5, x2k, x2e1 are errors)
    assert_eq!(
        p(
            el(&elab("t\nV1 a 0 1\nC1 a 0 1u x02\n.op\n").circuits[0], "c1"),
            "m"
        ),
        2.0
    );
    for v in ["x2.5", "x2k", "x2e1", "x3abc"] {
        let e = elab_err(&format!("t\nV1 a 0 1\nC1 a 0 1u {v}\n.op\n"));
        assert!(e.contains("Unknown parameter"), "{v}: {e}");
    }
}

#[test]
fn vendor_text_values_and_model_types() {
    // mfg/pn/type text values are kept and ignored (oracle)
    let r = elab("t\nV1 a 0 1\nR1 a 0 1k mfg=Acme pn=x\nC1 a 0 1n type=X7R mfg=A\n.op\n");
    let c = &r.circuits[0];
    assert!(el(c, "r1").extra.contains(&"mfg=Acme".to_string()));
    assert!(el(c, "c1").extra.contains(&"type=X7R".to_string()));
    // a numeric parameter still needs a defined value
    let e = elab_err("t\nV1 a 0 1\nR1 a 0 1k tc1=foo\n.op\n");
    assert!(e.contains("No such parameter defined"), "{e}");
    // NVDMOS/PVDMOS are VDMOS; LNPN is accepted for Q
    let r = elab(
        "t\nV1 d 0 1\nM1 d d 0 MN\nM2 d d 0 MP\nQ1 d d 0 s QL\n.model MN NVDMOS(vto=3)\n.model MP PVDMOS(vto=-3)\n.model QL LNPN(bf=80)\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(c.models["mn"].kind, "vdmos");
    assert_eq!(c.models["mp"].kind, "vdmos");
    assert_eq!(c.models["mp"].params["pchan"], 1.0);
    assert_eq!(c.models["ql"].kind, "lnpn");
    assert_eq!(el(c, "q1").nodes.len(), 4);
}

#[test]
fn quoted_braces_and_e_table_expression() {
    let r = elab("t\n.param a=3\nV1 n1 0 {'a+2'}\n.op\n");
    match &el(&r.circuits[0], "v1").source {
        Some(SourceSpec::Dc(v)) => assert_eq!(*v, 5.0),
        s => panic!("{s:?}"),
    }
    // quotes group like parentheses (oracle: 1.5 and 8)
    let r = elab("t\n.param a=3 b=2\nV1 n1 0 {'a'/'b'}\nV2 n2 0 {2*'a+1'}\n.op\n");
    for (n, want) in [("v1", 1.5), ("v2", 8.0)] {
        match &el(&r.circuits[0], n).source {
            Some(SourceSpec::Dc(v)) => assert_eq!(*v, want, "{n}"),
            s => panic!("{s:?}"),
        }
    }
    let r = elab("t\nV1 a 0 2\nE1 e 0 table={V(a)} (0,0) (1,10) (3,20)\n.op\n");
    let e = el(&r.circuits[0], "e1");
    assert!(
        matches!(&e.exprs["value"], tspice_expr::Expr::Call(n, args) if n == "table" && args.len() == 7)
    );
}

#[test]
fn pwl_repeat_from_zero_joins() {
    let r = elab("t\nV1 a 0 PWL REPEAT FOR 3 (0 0 1u 1 2u 0) ENDREPEAT\n.tran 8u\n");
    let Some(SourceSpec::Pwl { points }) = &el(&r.circuits[0], "v1").source else {
        panic!()
    };
    assert_eq!(points.len(), 7);
    assert_eq!(points[3], (3e-6, 1.0));
    // the joined values must agree (oracle messages)
    let e = elab_err("t\nV1 a 0 PWL REPEAT FOR 3 (0 1 1u 0) ENDREPEAT\n.tran 5u\n");
    assert!(e.contains("Last value differs from first value"), "{e}");
    let e = elab_err("t\nV1 a 0 PWL 0 0 1u 2 REPEAT FOR 2 (0 1 1u 0) ENDREPEAT\n.tran 5u\n");
    assert!(e.contains("differs from the previous value (2)"), "{e}");
}

#[test]
fn current_source_resistor_form() {
    let r = elab("t\nI2 b 0 R=500\nV2 b 0 1\n.op\n");
    let e = el(&r.circuits[0], "i2");
    assert!(matches!(
        &e.exprs["i"],
        tspice_expr::Expr::Binary(tspice_expr::BinaryOp::Div, ..)
    ));
    // a current together with R= is fatal (oracle)
    for src in ["1m", "PULSE(0 1m 1u 1u)"] {
        let e = elab_err(&format!("t\nI4 0 d {src} R=2k\nR4 d 0 2k\n.op\n"));
        assert!(e.contains("Current specified with a resistance"), "{e}");
    }
}

#[test]
fn options_inside_subckt_rejected() {
    let e = elab_err(
        "t\nV1 a 0 1\nX1 a 0 S\n.subckt S p n\n.options gmin=1e-10\nR1 p n 1k\n.ends\n.op\n",
    );
    assert!(e.contains("Expected a sequence"), "{e}");
}

#[test]
fn subckt_params_are_lexical() {
    // a subcircuit defined at top level sees the top-level .param, not the
    // one of the subcircuit that instantiates it (oracle)
    let r = elab(
        "t\n.param v=1\n.subckt leaf o\nV1 o 0 {v*2}\n.ends\n.subckt mid o1\n.param v=5\nX1 o1 leaf\n.ends\nX1 n1 mid\n.op\n",
    );
    match &el(&r.circuits[0], "x1:x1:v1").source {
        Some(SourceSpec::Dc(v)) => assert_eq!(*v, 2.0),
        s => panic!("{s:?}"),
    }
}

#[test]
fn instance_values_are_limited() {
    let r = elab("t\n.param a=1e250\nV1 a 0 {1e250}\nV2 b 0 {a/1e100}\n.op\n");
    let c = &r.circuits[0];
    let dc = |n: &str| match &el(c, n).source {
        Some(SourceSpec::Dc(v)) => *v,
        s => panic!("{s:?}"),
    };
    assert_eq!(dc("v1"), 1e200);
    assert_eq!(dc("v2"), 1e150);
}

#[test]
fn machine_block_elaborates() {
    let r = elab(
        "t\nV1 clk 0 1\nR1 o 0 1k\n.machine 1u\n.state S0 0\n.state S1 1\n.rule S0 S1 V(clk)>0.5\n.rule * S0 V(clk)<0.1\n.output (o) state*1m\n.endmachine\n.tran 1m\n",
    );
    let c = &r.circuits[0];
    let m = c
        .elements
        .iter()
        .find(|e| e.kind == ElementKind::Machine)
        .expect("machine element");
    assert_eq!(p(m, "nstate"), 2.0);
    assert_eq!(p(m, "state1"), 1.0);
    assert_eq!(p(m, "tripdt"), 1e-6);
    // the wildcard rule is checked first
    assert_eq!(p(m, "rule0from"), -1.0);
    assert_eq!(p(m, "rule1from"), 0.0);
    assert_eq!(p(m, "rule1to"), 1.0);
    assert_eq!(m.nodes.len(), 2);
    assert_eq!(node(c, m.nodes[0]), "o");
}

/// Oracle: `mfactor=`/`mfact=` are `m=` on R, C (also Q= capacitors), L and
/// D, and the last one given wins.
#[test]
fn m_aliases_last_wins() {
    let r = elab(
        "t\nV1 a 0 1\nR1 a 0 1k m=2 mfact=4\nR2 a 0 1k mfact=4 m=2\nC1 a 0 1p mfactor=3\n\
         C2 a 0 Q=1p*x m=2 mfact=4\nL1 a 0 1u mfactor=5\nD1 a 0 DX mfact=4 m=2\n\
         .model DX D\n.op\n",
    );
    let c = &r.circuits[0];
    assert_eq!(p(el(c, "r1"), "m"), 4.0);
    assert_eq!(p(el(c, "r2"), "m"), 2.0);
    assert_eq!(p(el(c, "c1"), "m"), 3.0);
    assert_eq!(p(el(c, "c2"), "m"), 4.0);
    assert_eq!(p(el(c, "l1"), "m"), 5.0);
    assert_eq!(p(el(c, "d1"), "m"), 2.0);
}

#[test]
fn cpl_element_and_matrix_model() {
    let r = elab(
        "t\nP1 in1 in2 0 out1 out2 0 pmod\n\
         .model pmod CPL R=0.2 0 0.2 L=9e-9 1e-9 9e-9 G=0 0 0 C=4e-12 -1e-12 4e-12 length=0.1\n.tran 1n\n",
    );
    let c = &r.circuits[0];
    let e = el(c, "p1");
    assert_eq!(e.kind, ElementKind::Cpl);
    assert_eq!(e.nodes.len(), 6);
    let m = &c.models[e.model.as_ref().unwrap()];
    assert_eq!(m.params["c"], 4e-12);
    assert_eq!(m.params["c#1"], -1e-12);
    assert_eq!(m.params["c#2"], 4e-12);
    assert_eq!(m.params["r#1"], 0.0);
    assert_eq!(m.params["length"], 0.1);
}

#[test]
fn ic_and_nodeset_inside_subckt_apply_per_instance() {
    let r = elab(
        "t\n.subckt s a v=1\nR1 a n 1\nC1 n 0 1u\nL1 n 0 1m\n.ic V(n)={v} I(L1)=2m\n.nodeset V(a)=3\n.ends\nX1 in s v=0.5\nX2 in s\nV1 in 0 1\n.tran 1m\n",
    );
    let c = &r.circuits[0];
    let id = |n: &str| c.nodes.iter().position(|x| x == n).unwrap() as NodeId;
    assert_eq!(
        c.ics,
        vec![
            InitialCondition::NodeVoltage(id("x1:n"), 0.5),
            InitialCondition::InductorCurrent("x1:l1".into(), 2e-3),
            InitialCondition::NodeVoltage(id("x2:n"), 1.0),
            InitialCondition::InductorCurrent("x2:l1".into(), 2e-3),
        ]
    );
    assert_eq!(c.nodesets, vec![(id("in"), 3.0), (id("in"), 3.0)]);
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
}

#[test]
fn machine_inside_subckt_per_instance() {
    // LTspice runs a `.machine` written in a subcircuit for each instance
    // (oracle)
    let r = elab(
        "t\nV1 clk 0 1\nX1 clk o1 S\nX2 clk o2 S\nR1 o1 0 1k\nR2 o2 0 1k\n.subckt S c out\n.machine\n.state a 0\n.state b 1\n.rule a b V(c)>0.5\n.output (out) state\n.endmachine\n.ends\n.tran 1m\n",
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let c = &r.circuits[0];
    let ms: Vec<_> = c
        .elements
        .iter()
        .filter(|e| e.kind == ElementKind::Machine)
        .collect();
    assert_eq!(ms.len(), 2);
    assert_eq!(node(c, ms[0].nodes[0]), "o1");
    assert_eq!(node(c, ms[1].nodes[0]), "o2");
}

#[test]
fn digital_block_elaborates() {
    use crate::circuit::DigitalPin;
    let r = elab(
        "t\n.param T=2u\nV1 in 0 1\nR1 out 0 1k\n.digital\n.model cmos logic(vil=0.3 vih=0.7 voh={1+0.5})\n\
         u0 clock clk period={T}\nu1 a2d a in model=cmos\nu2 counter q[3:0] clk tpd=1n\n\
         u3 d2a out q[3] model=cmos ; comment\n.enddigital\n.tran 10u\n",
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let c = &r.circuits[0];
    let d = &c.digital;
    assert_eq!(d.models["cmos"].params["voh"], 1.5);
    assert_eq!(d.insts.len(), 4);
    assert_eq!(d.insts[0].params["period"], 2e-6);
    assert_eq!(d.insts[1].kind, "a2d");
    assert_eq!(d.insts[1].pins[0], DigitalPin::Net(vec!["a".into()]));
    let DigitalPin::Node(n) = d.insts[1].pins[1] else {
        panic!("analog pin")
    };
    assert_eq!(node(c, n), "in");
    assert_eq!(d.insts[1].text["model"], "cmos");
    assert_eq!(
        d.insts[2].pins[0],
        DigitalPin::Net(vec![
            "q[3]".into(),
            "q[2]".into(),
            "q[1]".into(),
            "q[0]".into()
        ])
    );
    let DigitalPin::Node(n) = d.insts[3].pins[0] else {
        panic!("analog pin")
    };
    assert_eq!(node(c, n), "out");
}

#[test]
fn digital_block_inside_subckt_per_instance() {
    use crate::circuit::DigitalPin;
    let r = elab(
        "t\nV1 in 0 1\nX1 in o1 c S\nX2 in o2 c S\nR1 o1 0 1k\nR2 o2 0 1k\n\
         .subckt S a y ck\n.digital\nu1 a2d n a\nu2 dff q qb n ck\nu3 d2a y q\n.enddigital\n.ends\n.tran 1m\n",
    );
    assert!(r.diagnostics.is_empty(), "{:?}", r.diagnostics);
    let c = &r.circuits[0];
    let d = &c.digital;
    assert_eq!(d.insts.len(), 6);
    assert_eq!(d.insts[0].name, "x1:u1");
    assert_eq!(d.insts[0].pins[0], DigitalPin::Net(vec!["x1:n".into()]));
    let DigitalPin::Node(n) = d.insts[0].pins[1] else {
        panic!()
    };
    assert_eq!(node(c, n), "in");
    // the clock port maps to the outer digital net `c`
    assert_eq!(d.insts[1].pins[3], DigitalPin::Net(vec!["c".into()]));
    let DigitalPin::Node(n) = d.insts[5].pins[0] else {
        panic!()
    };
    assert_eq!(node(c, n), "o2");
}

#[test]
fn mos_level6_rejects_instance_m() {
    // oracle: LTspice stops with "Unknown parameter" under `m=2` for level 6;
    // levels 1-3 take it (re/docs/spec/answers.md)
    let e = elab_err("t\nV1 d 0 1\nM6 d d 0 0 N6 m=2 w=5u l=2u\n.model N6 NMOS(level=6)\n.op\n");
    assert!(e.contains("Unknown parameter"), "{e}");
    let r = elab("t\nV1 d 0 1\nM1 d d 0 0 N1 m=2 w=5u l=2u\n.model N1 NMOS(level=3)\n.op\n");
    assert_eq!(p(el(&r.circuits[0], "m1"), "m"), 2.0);
    elab("t\nV1 d 0 1\nM6 d d 0 0 N6 w=5u l=2u\n.model N6 NMOS(level=6)\n.op\n");
}
