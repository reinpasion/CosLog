use circuit_core::{engine::{Sim, SolveStatus}, kind::Kind, project::*};

struct B { c: Vec<Component>, w: Vec<Wire> }
impl B {
    fn new() -> B { B { c: vec![], w: vec![] } }
    fn add(&mut self, k: Kind, x: f64, y: f64, v: Option<&str>) -> usize {
        let mut c = Component::new(k, x, y, 0);
        if let Some(v) = v { c.v = Some(v.into()); }
        self.c.push(c); self.c.len() - 1
    }
    fn pin(&self, i: usize, p: usize) -> (f64, f64) { self.c[i].pins()[p] }
    fn wire(&mut self, a: (f64, f64), b: (f64, f64)) { self.w.push(Wire { x1: a.0, y1: a.1, x2: b.0, y2: b.1 }); }
    fn conn(&mut self, a: usize, pa: usize, b: usize, pb: usize) { let (p, q) = (self.pin(a, pa), self.pin(b, pb)); self.wire(p, q); }
    fn proj(&self) -> Project { Project { app: "CircuitLite".into(), ver: 1, seed: None, c: self.c.clone(), w: self.w.clone(), view: None } }
}

#[test]
fn voltage_divider() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("10"));
    let r1 = b.add(Kind::R, 200.0, 0.0, Some("1k"));
    let r2 = b.add(Kind::R, 400.0, 0.0, Some("3k"));
    let g = b.add(Kind::Gnd, 600.0, 0.0, None);
    b.conn(v, 0, r1, 0); b.conn(r1, 1, r2, 0); b.conn(r2, 1, g, 0); b.conn(v, 1, g, 0);
    let mut s = Sim::new(&b.proj(), 1.0);
    s.advance_to(0.001, None);
    assert!((s.pin_v(r1, 0) - 10.0).abs() < 1e-4);
    assert!((s.pin_v(r1, 1) - 7.5).abs() < 1e-4, "{}", s.pin_v(r1, 1));
    assert_eq!(s.islands.len(), 1);
}

#[test]
fn rc_step_response() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let r = b.add(Kind::R, 200.0, 0.0, Some("1k"));
    let c = b.add(Kind::C, 400.0, 0.0, Some("10u"));
    let g = b.add(Kind::Gnd, 600.0, 0.0, None);
    b.conn(v, 0, r, 0); b.conn(r, 1, c, 0); b.conn(c, 1, g, 0); b.conn(v, 1, g, 0);
    let mut s = Sim::new(&b.proj(), 1.0);
    s.advance_to(0.01, None); // one time constant
    let vc = s.pin_v(c, 0);
    assert!((vc - 5.0 * (1.0 - (-1f64).exp())).abs() < 0.02, "vc={vc}");
    s.advance_to(0.06, None);
    assert!((s.pin_v(c, 0) - 5.0).abs() < 0.05);
}

#[test]
fn bridge_rectifier() {
    let mut b = B::new();
    let ac = b.add(Kind::Ac, 0.0, 0.0, Some("10"));
    let br = b.add(Kind::Br, 200.0, 0.0, None);
    let r = b.add(Kind::R, 400.0, 0.0, Some("1k"));
    let g = b.add(Kind::Gnd, 600.0, 0.0, None);
    b.conn(ac, 0, br, 0); b.conn(ac, 1, br, 1);
    b.conn(br, 3, g, 0); b.conn(br, 2, r, 0); b.conn(r, 1, g, 0);
    let mut s = Sim::new(&b.proj(), 1.0);
    assert!(s.islands[0].q);
    let (mut mx, mut mn) = (f64::MIN, f64::MAX);
    let mut t = 0.0;
    while t < 0.06 { t += 1e-4; s.advance_to(t, None); if t > 0.02 { let v = s.pin_v(r, 0); mx = mx.max(v); mn = mn.min(v); } }
    assert!(mx > 8.0 && mx < 9.2, "peak {mx}");
    assert!(mn > -0.05, "min {mn}");
}

#[test]
fn inverting_opamp() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("1"));
    let r1 = b.add(Kind::R, 200.0, 0.0, Some("1k"));
    let rf = b.add(Kind::R, 200.0, 200.0, Some("5k"));
    let op = b.add(Kind::Op, 400.0, 0.0, Some("12"));
    let g = b.add(Kind::Gnd, 600.0, 0.0, None);
    b.conn(v, 0, r1, 0); b.conn(r1, 1, op, 1); b.conn(rf, 0, op, 1); b.conn(rf, 1, op, 2);
    b.conn(op, 0, g, 0); b.conn(v, 1, g, 0);
    let mut s = Sim::new(&b.proj(), 1.0);
    s.advance_to(0.001, None);
    assert!((s.pin_v(op, 2) + 5.0).abs() < 0.05, "vout={}", s.pin_v(op, 2));
    assert_eq!(s.islands[0].fail, 0);
}

fn d555() -> Project {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("9"));
    let g = b.add(Kind::Gnd, 700.0, 0.0, None);
    let t = b.add(Kind::Tm, 200.0, 0.0, None);
    let r1 = b.add(Kind::R, 400.0, 0.0, Some("1k"));
    let r2 = b.add(Kind::R, 400.0, 200.0, Some("22k"));
    let c = b.add(Kind::C, 600.0, 200.0, Some("10u"));
    // pins: 0 VCC 1 GND 2 TRG 3 THR 4 DIS 5 OUT 6 RST 7 CTL
    b.conn(v, 0, t, 0); b.conn(v, 0, t, 6); b.conn(v, 0, r1, 0);
    b.conn(r1, 1, t, 4); b.conn(r1, 1, r2, 0);
    b.conn(r2, 1, t, 3); b.conn(t, 3, t, 2); b.conn(t, 3, c, 0);
    b.conn(c, 1, g, 0); b.conn(t, 1, g, 0); b.conn(v, 1, g, 0);
    b.proj()
}

#[test]
fn timer555_astable_frequency() {
    let p = d555();
    let mut s = Sim::new(&p, 1.0);
    assert!((s.islands[0].dt - 2e-5).abs() < 1e-12);
    let (mut edges, mut prev) = (vec![], false);
    let mut t = 0.0;
    while t < 2.0 { t += 1e-3; s.advance_to(t, None); let hi = s.pin_v(2, 5) > 4.5; if hi && !prev { edges.push(t); } prev = hi; }
    assert!(edges.len() >= 5, "edges {:?}", edges);
    let n = edges.len();
    let period = (edges[n - 1] - edges[1]) / (n - 2) as f64;
    // ideal: ln2*(R1+2*R2)*C = 0.3119 s
    assert!((period - 0.3119).abs() < 0.015, "period {period}");
}

#[test]
fn demo_project_runs_clean() {
    let p = Project::from_json(&std::fs::read_to_string("assets/demo.json").unwrap()).unwrap();
    let mut s = Sim::new(&p, 1.0);
    // rectifier+zener/LED, scope, and BJT amp are only coupled through ground
    assert!(s.islands.len() >= 2, "islands {}", s.islands.len());
    let mut fails = 0;
    let mut t = 0.0;
    while t < 0.2 { t += 5e-3; fails += s.advance_to(t, None).fails; }
    assert_eq!(fails, 0);
    for i in &s.islands {
        assert_eq!(i.solve_status, Some(SolveStatus::Solved));
        assert!(i.v.iter().all(|x| x.is_finite() && x.abs() < 100.0));
    }
    // BJT amp: collector sits between rails
    let q = p.c.iter().position(|c| c.t == Kind::Npn).unwrap();
    let vc = s.pin_v(q, 1);
    assert!(vc > 0.5 && vc < 12.0, "Vc={vc}");
}

#[test]
fn islands_split_at_ground_and_rebuild_keeps_state() {
    let mut b = B::new();
    for k in 0..3 {
        let y = 300.0 * k as f64;
        let v = b.add(Kind::Dc, 0.0, y, Some("5"));
        let r = b.add(Kind::R, 200.0, y, Some("1k"));
        let c = b.add(Kind::C, 400.0, y, Some("10u"));
        let g = b.add(Kind::Gnd, 600.0, y, None);
        b.conn(v, 0, r, 0); b.conn(r, 1, c, 0); b.conn(c, 1, g, 0); b.conn(v, 1, g, 0);
    }
    let p = b.proj();
    let mut s = Sim::new(&p, 1.0);
    assert_eq!(s.islands.len(), 3);
    s.advance_to(0.01, None);
    let vc = s.pin_v(2, 0);
    let s2 = s.rebuild(&p, 2.0);
    assert!((s2.time() - s.time()).abs() < 1e-12);
    assert!((s2.pin_v(2, 0) - vc).abs() < 1e-9 || s2.part(2).unwrap().vp > 0.0);
    assert!((s2.islands[0].dt - 2.0 * s.islands[0].dt).abs() < 1e-12);
}

#[test]
fn parallel_ideal_sources_report_unsolvable() {
    let mut b = B::new();
    let v1 = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let v2 = b.add(Kind::Dc, 200.0, 0.0, Some("9"));
    let g1 = b.add(Kind::Gnd, 0.0, 40.0, None);
    let g2 = b.add(Kind::Gnd, 200.0, 40.0, None);
    b.conn(v1, 0, v2, 0);
    b.conn(v1, 1, g1, 0);
    b.conn(v2, 1, g2, 0);

    let r = b.add(Kind::R, 0.0, -120.0, Some("1k"));
    b.conn(v1, 0, r, 0);
    b.conn(r, 1, g1, 0);

    b.c[v2].v = Some("5".into());
    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    assert_eq!(s.pin_v(v1, 0), 5.0);
    assert!((s.source_current(v1).abs() - 0.005000005).abs() < 1e-12);
    assert_eq!(s.source_current(v2), 0.0);

    b.c[v2].v = Some("9".into());
    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Unsolvable);
    assert_eq!(s.islands[0].t, 0.0);

    b.c[v2].p = Some("1".into());
    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    assert_eq!(s.pin_v(v1, 0), 5.0);
}

#[test]
fn source_loop_checks_the_omitted_voltage_constraint() {
    let mut b = B::new();
    let a = b.add(Kind::Dc, 0.0, 0.0, Some("2"));
    let c = b.add(Kind::Dc, 200.0, 0.0, Some("3"));
    let end = b.add(Kind::Dc, 400.0, 0.0, Some("5"));
    let g = b.add(Kind::Gnd, 0.0, 40.0, None);
    b.conn(a, 1, g, 0);
    b.conn(c, 1, a, 0);
    b.conn(c, 0, end, 0);
    let end_ground = b.add(Kind::Gnd, 400.0, 40.0, None);
    b.conn(end, 1, end_ground, 0);

    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    assert_eq!(s.pin_v(end, 0), 5.0);
    assert_eq!(s.source_current(end), 0.0);
    s.part_mut(end).unwrap().val += 1e-8;
    assert_eq!(s.islands[0].step(), SolveStatus::Unsolvable);
}

#[test]
fn rejected_source_step_freezes_only_its_island() {
    use circuit_core::{diagnostics::{self, DynAcc, Faults}, spec};

    let mut b = B::new();
    let v1 = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let v2 = b.add(Kind::Dc, 200.0, 0.0, Some("5"));
    let cap = b.add(Kind::C, 400.0, 0.0, Some("1u"));
    let g1 = b.add(Kind::Gnd, 0.0, 40.0, None);
    let g2 = b.add(Kind::Gnd, 200.0, 40.0, None);
    let healthy = b.add(Kind::Dc, 0.0, 300.0, Some("3"));
    let g3 = b.add(Kind::Gnd, 0.0, 340.0, None);
    b.conn(v1, 0, v2, 0);
    b.conn(v1, 1, g1, 0);
    b.conn(v2, 1, g2, 0);
    b.conn(v2, 0, cap, 0);
    b.conn(cap, 1, g2, 0);
    b.conn(healthy, 1, g3, 0);

    let project = b.proj();
    let mut s = Sim::new(&project, 1.0);
    s.advance_to(1e-3, None);
    let accepted = s.islands[0].t;
    let current = s.source_current(v1);
    assert_eq!(s.pin_v(v1, 0), 5.0);
    assert_eq!(s.part(cap).unwrap().vp, 5.0);

    s.part_mut(v2).unwrap().val = 9.0;
    for _ in 0..3 {
        let healthy_t = s.islands[1].t;
        assert!(!s.frame(1e-3, 1.0, 100.0).lag);
        assert_eq!(s.islands[0].solve_status, Some(SolveStatus::Unsolvable));
        assert_eq!(s.islands[0].t, accepted);
        assert_eq!(s.pin_v(v1, 0), 5.0);
        assert_eq!(s.source_current(v1), current);
        assert_eq!(s.part(cap).unwrap().vp, 5.0);
        assert!(s.islands[1].t > healthy_t);
        assert_eq!(s.pin_v(healthy, 0), 3.0);
    }
    let mut faults = Faults::default();
    let diagnostics = |s: &mut Sim, faults: &mut Faults| {
        diagnostics::dynamic(s, &project, faults, &DynAcc::default(), false, 1.0, 0.0)
    };
    assert!(diagnostics(&mut s, &mut faults).iter().any(|d| d.msg == spec::UNSOLVABLE_MESSAGE));
    // Rebuilding at a new quality retains the stored failure until the next successful step.
    let mut s = s.rebuild(&project, 2.0);
    assert_eq!(s.islands[0].t, accepted);
    assert_eq!(s.source_current(v1), current);
    assert!(diagnostics(&mut s, &mut faults).iter().any(|d| d.msg == spec::UNSOLVABLE_MESSAGE));
    s.advance_to(s.time() + 1e-3, None);
    assert_eq!(s.islands[0].solve_status, Some(SolveStatus::Solved));
    assert!(s.islands[0].t > accepted);
    assert!(diagnostics(&mut s, &mut faults).iter().all(|d| d.msg != spec::UNSOLVABLE_MESSAGE));
}

#[test]
fn partial_recovery_keeps_the_frame_clock_moving() {
    use circuit_core::{diagnostics, spec};

    let mut b = B::new();
    let v1 = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let v2 = b.add(Kind::Dc, 200.0, 0.0, Some("9"));
    b.add(Kind::Gnd, 0.0, 40.0, None);
    b.add(Kind::Gnd, 200.0, 40.0, None);
    b.add(Kind::Dc, 0.0, 300.0, Some("3"));
    b.add(Kind::Gnd, 0.0, 340.0, None);
    b.conn(v1, 0, v2, 0);

    let mut project = b.proj();
    let mut s = Sim::new(&project, 1.0);
    let mut messages = Vec::new();
    let mut has_singular = |s: &Sim| {
        diagnostics::sync_unsolvable(s, &mut messages);
        messages.iter().any(|d| d.msg == spec::UNSOLVABLE_MESSAGE)
    };

    s.advance_to(0.1, None);
    assert_eq!(s.islands[0].t, 0.0);
    assert!(s.time() >= 0.1);
    assert!(has_singular(&s));

    project.c[v2].v = Some("5".into());
    s.part_mut(v2).unwrap().val = 5.0;
    for quality in [1.0, 2.0, 4.0] {
        if s.qs != quality {
            let accepted = s.islands[0].t;
            let clock = s.time();
            let voltage = s.pin_v(v1, 0);
            let current = s.source_current(v1);
            assert_eq!(voltage, 5.0);
            assert_ne!(current, 0.0);
            assert!(accepted < clock);
            s = s.rebuild(&project, quality);
            assert_eq!(s.time(), clock);
            assert_eq!(s.islands[0].t, accepted);
            assert_eq!(s.pin_v(v1, 0), voltage);
            assert_eq!(s.source_current(v1), current);
            assert_eq!(s.islands[0].solve_status, Some(SolveStatus::Solved));
            assert!(!has_singular(&s));
        }
        let previous_clock = s.time();
        let previous_healthy = s.islands[1].t;
        let previous_recovering = s.islands[0].t;
        // A zero wall-clock budget stops a long-running island after its first eight steps.
        s.frame(0.0005, 1.0, 0.0);
        assert_eq!(s.islands[0].solve_status, Some(SolveStatus::Solved));
        assert!(!has_singular(&s));
        assert!((s.islands[0].t - previous_recovering - 8.0 * s.islands[0].dt).abs() < 1e-12);
        assert!(s.islands[0].t < previous_clock);
        assert!(s.time() > previous_clock, "frame clock stalled or rewound");
        assert!(s.islands[1].t > previous_healthy, "healthy island stalled");
    }
}

#[test]
fn rejected_newton_iterations_leave_the_last_solution() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("0"));
    let gate = b.add(Kind::Not, 200.0, 0.0, Some("5"));
    let diode = b.add(Kind::D, 400.0, 100.0, None);
    let g = b.add(Kind::Gnd, 0.0, 40.0, None);
    b.conn(v, 0, gate, 0);
    b.conn(gate, 0, gate, 1);
    b.conn(gate, 1, diode, 1);
    b.conn(diode, 0, g, 0);
    b.conn(v, 1, g, 0);

    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    let time = s.islands[0].t;
    let current = s.source_current(v);
    assert_ne!(current, 0.0);

    s.part_mut(v).unwrap().pn = 1e3;
    let stats = s.advance_to(time + 1.0, None);
    assert_eq!(stats.fails, 1);
    assert_eq!(s.islands[0].solve_status, Some(SolveStatus::NotConverged));
    assert_eq!(s.islands[0].t, time);
    assert_eq!(s.pin_v(gate, 1), 0.0);
    assert_eq!(s.source_current(v), current);
}

#[test]
fn ideal_source_across_ground_reports_unsolvable() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let g1 = b.add(Kind::Gnd, 0.0, -40.0, None);
    let g2 = b.add(Kind::Gnd, 0.0, 40.0, None);
    b.conn(v, 0, g1, 0);
    b.conn(v, 1, g2, 0);

    let p = b.proj();
    let mut s = Sim::new(&p, 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Unsolvable);
    let mut faults = circuit_core::diagnostics::Faults::default();
    let diagnostics = circuit_core::diagnostics::dynamic(&mut s, &p, &mut faults, &Default::default(), false, 1.0, 0.0);
    assert!(diagnostics.iter().any(|d| d.msg == circuit_core::spec::UNSOLVABLE_MESSAGE));
    assert!(faults.comps.contains_key(&v));
    assert_eq!(faults.wires.len(), 2);

    s.part_mut(v).unwrap().val = 0.0;
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    assert_eq!(s.source_current(v), 0.0);
}

#[test]
fn invalid_parameters_leave_other_islands_running() {
    use circuit_core::{diagnostics::{self, DynAcc, Faults, Level}, spec};

    for (kind, value, tolerance, parallel) in [
        (Kind::Dc, "NaN", None, None),
        (Kind::Dc, "Inf", None, None),
        (Kind::Dc, "1e309", None, None),
        (Kind::Dc, "-Infinity", None, None),
        (Kind::R, "1k", Some("108.42429320272497"), None),
        (Kind::Tr, "1e300", None, None),
        (Kind::Tr, "1e151", None, None),
        (Kind::R, "1e151", None, Some("1e-150")),
        (Kind::R, "1e-310", None, None),
    ] {
        let mut b = B::new();
        let bad = b.add(kind, 0.0, 0.0, Some(value));
        if let Some(p) = tolerance { b.c[bad].set("p", p.into()); }
        if let Some(other) = parallel {
            let r = b.add(Kind::R, 0.0, 100.0, Some(other));
            b.conn(bad, 0, r, 0);
            b.conn(bad, 1, r, 1);
        }
        let supply = b.add(Kind::Dc, 600.0, 0.0, Some("3"));
        let meter = b.add(Kind::Vm, 800.0, 0.0, None);
        b.c[meter].r = 1;
        let g1 = b.add(Kind::Gnd, 600.0, 40.0, None);
        let g2 = b.add(Kind::Gnd, 800.0, 40.0, None);
        b.conn(supply, 0, meter, 0);
        b.conn(supply, 1, g1, 0);
        b.conn(meter, 1, g2, 0);

        let project = b.proj();
        let mut s = Sim::new(&project, 1.0);
        s.advance_to(0.25, None);
        assert_eq!(s.islands[0].solve_status, Some(SolveStatus::InvalidParameters), "{kind:?} {value}, {tolerance:?}");
        assert_eq!(s.islands[0].t, 0.0);
        assert!(s.part(bad).unwrap().val.is_finite());
        assert_eq!(s.islands[1].solve_status, Some(SolveStatus::Solved));
        assert!((s.pin_v(meter, 0) - 3.0).abs() < 1e-12);
        assert!(s.part(meter).unwrap().av > 2.99);
        let diagnostics = diagnostics::dynamic(&mut s, &project, &mut Faults::default(), &DynAcc::default(), false, 1.0, 0.0);
        assert!(diagnostics.iter().any(|d| d.level == Level::Warn && d.msg == spec::INVALID_PARAMETERS_MESSAGE));
    }
}

#[test]
fn signed_dc_and_documented_fallbacks_remain_solvable() {
    use circuit_core::{diagnostics::{self, Level}, spec};

    let mut b = B::new();
    let negative = b.add(Kind::Dc, 0.0, 0.0, Some("-3"));
    let zero = b.add(Kind::Dc, 200.0, 0.0, Some("0"));
    let fallback = b.add(Kind::R, 400.0, 0.0, Some("0"));
    b.add(Kind::Gnd, 0.0, 40.0, None);
    b.add(Kind::Gnd, 200.0, 40.0, None);
    let project = b.proj();
    let mut s = Sim::new(&project, 1.0);
    s.advance_to(1e-3, None);
    assert!(s.islands.iter().all(|i| i.solve_status == Some(SolveStatus::Solved)));
    assert_eq!(s.pin_v(negative, 0), -3.0);
    assert_eq!(s.pin_v(zero, 0), 0.0);
    assert_eq!(s.part(fallback).unwrap().val, spec::FALLBACK_VALUE);
    assert!(diagnostics::statics(&project, 1.0).iter()
        .any(|d| d.level == Level::Warn && d.msg == spec::FALLBACK_MESSAGE));
}

#[test]
fn nonfinite_solution_leaves_time_and_accepted_state_untouched() {
    let mut b = B::new();
    let source = b.add(Kind::Cs, 0.0, 0.0, Some("1e-9"));
    let scope = b.add(Kind::Os, 200.0, 100.0, None);
    let g = b.add(Kind::Gnd, 40.0, 0.0, None);
    b.conn(source, 0, scope, 0);
    b.conn(source, 1, g, 0);
    b.conn(scope, 1, g, 0);
    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    let time = s.islands[0].t;
    let voltage = s.pin_v(source, 0);
    let scope_time = s.part(scope).unwrap().nt;
    assert_eq!(voltage, 1.0);

    // The stamp is within range, but dividing it by the ground conductance overflows.
    s.part_mut(source).unwrap().val = 5e299;
    assert_eq!(s.islands[0].step(), SolveStatus::InvalidParameters);
    assert_eq!(s.islands[0].t, time);
    assert_eq!(s.pin_v(source, 0), voltage);
    assert_eq!(s.part(scope).unwrap().nt, scope_time);
}

#[test]
fn rejects_overflowing_device_updates_without_committing_the_step() {
    for (kind, bad_value) in [(Kind::Mo, 1e-320), (Kind::Vm, 1e160)] {
        let mut b = B::new();
        let source = b.add(Kind::Dc, 0.0, 0.0, Some("3"));
        let cap = b.add(Kind::C, 200.0, 120.0, Some("1u"));
        let device = b.add(kind, 400.0, 240.0, None);
        let ground = b.add(Kind::Gnd, 0.0, 40.0, None);
        b.conn(source, 0, cap, 0);
        b.conn(source, 0, device, 0);
        b.conn(cap, 1, ground, 0);
        b.conn(device, 1, ground, 0);

        let mut s = Sim::new(&b.proj(), 1.0);
        assert_eq!(s.islands[0].step(), SolveStatus::Solved);
        let accepted_time = s.islands[0].t;
        let accepted_current = s.source_current(source);
        let prior = s.part(device).unwrap().clone();
        if kind == Kind::Mo {
            s.part_mut(device).unwrap().val = bad_value;
            s.part_mut(source).unwrap().val = 5.0;
        } else {
            s.part_mut(source).unwrap().val = bad_value;
        }
        assert_eq!(s.islands[0].step(), SolveStatus::InvalidParameters, "{kind:?}");
        assert_eq!(s.islands[0].t, accepted_time);
        assert_eq!(s.pin_v(source, 0), 3.0);
        assert_eq!(s.source_current(source), accepted_current);
        assert_eq!(s.part(cap).unwrap().vp, 3.0);
        let device = s.part(device).unwrap();
        assert_eq!([device.w, device.ang, device.av, device.sq], [prior.w, prior.ang, prior.av, prior.sq]);
    }
}

#[test]
fn rejects_rhs_total_at_or_above_max_ratio() {
    let mut b = B::new();
    let a = b.add(Kind::Cs, 0.0, 0.0, Some("1"));
    let d = b.add(Kind::Cs, 200.0, 0.0, Some("1"));
    let load = b.add(Kind::R, 400.0, 120.0, Some("1"));
    let ground = b.add(Kind::Gnd, 0.0, 40.0, None);
    b.conn(a, 0, d, 0);
    b.conn(a, 0, load, 0);
    b.conn(d, 1, ground, 0);
    b.conn(load, 1, ground, 0);

    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    let time = s.islands[0].t;
    let voltage = s.pin_v(load, 0);
    for current in [5e299, 9e299] {
        s.part_mut(a).unwrap().val = current;
        s.part_mut(d).unwrap().val = current;
        assert_eq!(s.islands[0].step(), SolveStatus::InvalidParameters);
        assert_eq!(s.islands[0].t, time);
        assert_eq!(s.pin_v(load, 0), voltage);
    }
}

#[test]
fn small_nonzero_pivot_still_solves() {
    let mut b = B::new();
    let v = b.add(Kind::Dc, 0.0, 0.0, Some("5"));
    let r = b.add(Kind::R, 200.0, 0.0, Some("1e-40"));
    let g = b.add(Kind::Gnd, 0.0, 40.0, None);
    b.conn(v, 0, r, 0);
    b.conn(v, 1, g, 0);
    b.conn(r, 1, g, 0);

    let mut s = Sim::new(&b.proj(), 1.0);
    assert_eq!(s.islands[0].step(), SolveStatus::Solved);
    assert!((s.pin_v(v, 0) - 5.0).abs() < 1e-12);
}
