//! The task runner's public contract for worker limits and verdicts.

#[test]
fn only_verifier_names_select_a_verifier() {
    use xtask::worker::Verifier;
    for step in Verifier::ALL {
        assert_eq!(Verifier::named(step.name()), Some(step));
    }
    for name in [
        "unknown",
        "prolog",
        "specs/a.als",
        "Cargo.lock",
        "specs/a.qnt",
    ] {
        assert_eq!(Verifier::named(name), None);
    }
}

#[test]
fn a_status_alone_never_overrides_exhaustion() {
    use xtask::worker::completed;
    for exit in [0, 1, 12, 42, 123] {
        assert!(completed(exit, false, false));
        assert!(!completed(exit, true, false));
        assert!(!completed(exit, false, true));
        assert!(!completed(exit, true, true));
    }
    for exit in [
        i32::MIN,
        -1,
        124,
        125,
        126,
        127,
        130,
        137,
        143,
        255,
        i32::MAX,
    ] {
        assert!(!completed(exit, false, false));
    }
}

#[test]
fn the_standard_budget_and_a_smaller_budget_are_admitted() {
    use xtask::worker::Limits;
    assert!(Limits::STANDARD.bounded());
    assert!(
        Limits {
            cpu_nanos: 1,
            memory: 1,
            memory_swap: 1,
            processes: 1,
            ..Limits::STANDARD
        }
        .bounded()
    );
    assert!(
        Limits {
            cpu_nanos: 0,
            cpu_quota: 200_000,
            cpu_period: 100_000,
            ..Limits::STANDARD
        }
        .bounded()
    );
}

#[test]
fn each_missing_or_excessive_limit_is_refused() {
    use xtask::worker::{CPU_NANOS, Limits, MEMORY_BYTES, PROCESS_LIMIT};
    let standard = Limits::STANDARD;
    for cpu_nanos in [i64::MIN, -1, 0, CPU_NANOS + 1, i64::MAX] {
        let limits = Limits {
            cpu_nanos,
            ..standard
        };
        assert!(!limits.bounded());
    }
    for memory in [i64::MIN, -1, 0, MEMORY_BYTES + 1, i64::MAX] {
        let limits = Limits { memory, ..standard };
        assert!(!limits.bounded());
        let swap = Limits {
            memory_swap: memory,
            ..standard
        };
        assert!(!swap.bounded());
    }
    for processes in [i64::MIN, -1, 0, PROCESS_LIMIT + 1, i64::MAX] {
        let limits = Limits {
            processes,
            ..standard
        };
        assert!(!limits.bounded());
    }
    for (cpu_nanos, cpu_quota, cpu_period) in [
        (CPU_NANOS, 1, 0),
        (CPU_NANOS, 0, 1),
        (0, 200_001, 100_000),
        (0, 300_000, 100_000),
        (0, 1, i64::MAX),
    ] {
        let limits = Limits {
            cpu_nanos,
            cpu_quota,
            cpu_period,
            ..standard
        };
        assert!(!limits.bounded());
    }
}
