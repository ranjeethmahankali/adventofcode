use std::{
    io::Write,
    time::{Duration, Instant},
};

/// A named test or bench.
#[derive(Clone, Copy)]
pub struct Case {
    /// Full module path of the function, e.g. `aoc_rust::y2026::day_4::t_part_1`.
    pub name: &'static str,
    pub run: fn(),
}

impl Case {
    /// The name shown to users and matched by filters, e.g. `2026::day_4::t_part_1`.
    fn display_name(&self) -> &'static str {
        self.name
            .strip_prefix(concat!(env!("CARGO_CRATE_NAME"), "::y"))
            .unwrap_or(self.name)
    }
}

/// Builds a `&[Case]` from function names, naming each case after its module path.
macro_rules! cases {
    ($($f:ident),* $(,)?) => {
        &[$(crate::Case { name: concat!(module_path!(), "::", stringify!($f)), run: $f }),*]
    };
}

/// Joins several `&[Case]` into one array at compile time. `N` must be their total length.
/// Use the `concat_cases!` macro instead, which works out `N`.
pub const fn concat_cases_impl<const N: usize>(parts: &[&[Case]]) -> [Case; N] {
    const EMPTY: Case = Case {
        name: "",
        run: || {},
    };
    let mut out = [EMPTY; N];
    let (mut i, mut k) = (0, 0);
    while i < parts.len() {
        let mut j = 0;
        while j < parts[i].len() {
            out[k] = parts[i][j];
            (j, k) = (j + 1, k + 1);
        }
        i += 1;
    }
    assert!(k == N, "N must be the total length of the parts");
    out
}

/// Joins several `&[Case]` constants into one `&'static [Case]` at compile time.
macro_rules! concat_cases {
    ($($part:expr),* $(,)?) => {{
        const N: usize = 0 $(+ $part.len())*;
        const OUT: [crate::Case; N] = crate::concat_cases_impl(&[$($part),*]);
        &OUT
    }};
}

mod y2019;
mod y2022;
mod y2023;
mod y2024;
mod y2025;
mod y2026;

/// Whether any filter selects the case with this name. No filters select everything.
fn is_selected(filters: &[String], name: &str) -> bool {
    filters.is_empty()
        || filters.iter().any(|f| {
            name.strip_prefix(f.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
        })
}

/// The selected cases from `all`, in registration order.
fn select(filters: &[String], all: &'static [Case]) -> Vec<&'static Case> {
    all.iter()
        .filter(|case| is_selected(filters, case.display_name()))
        .collect()
}

/// Prints the case name and flushes, so that if the case panics, the panic message
/// appears right after the name of the case that caused it.
fn print_name(case: &Case, width: usize) {
    print!("{:width$}  ", case.display_name());
    std::io::stdout().flush().unwrap();
}

fn run_tests(cases: &[&Case], width: usize) {
    for case in cases {
        print_name(case, width);
        (case.run)();
        println!("PASS");
    }
    println!();
}

fn run_benches(cases: &[&Case], width: usize) {
    /// A bench keeps running until it has used this much time (but always runs at least once)...
    const BENCH_TIME: Duration = Duration::from_millis(500);
    /// ...or has run this many times, whichever comes first.
    const BENCH_MAX_RUNS: usize = 100;
    println!(
        "{:width$}  {:>10}  {:>10}  {:>6}",
        "bench", "min", "median", "runs"
    );
    for case in cases {
        print_name(case, width);
        (case.run)(); // Warm-up.
        let mut times = Vec::new();
        let start = Instant::now();
        while times.is_empty() || (start.elapsed() < BENCH_TIME && times.len() < BENCH_MAX_RUNS) {
            let t = Instant::now();
            (case.run)();
            times.push(t.elapsed());
        }
        times.sort();
        let (min, median) = (times[0], times[times.len() / 2]);
        println!("{min:>10.2?}  {median:>10.2?}  {:>6}", times.len());
    }
    println!();
}

fn main() {
    const TESTS: &[Case] = concat_cases!(
        y2019::TESTS,
        y2022::TESTS,
        y2023::TESTS,
        y2024::TESTS,
        y2025::TESTS,
        y2026::TESTS
    );
    const BENCHES: &[Case] = concat_cases!(
        y2019::BENCHES,
        y2022::BENCHES,
        y2023::BENCHES,
        y2024::BENCHES,
        y2025::BENCHES,
        y2026::BENCHES
    );

    const USAGE: &str = "\
Usage: aoc_rust [--test] [--bench] [FILTER]...

Runs the registered tests and benches. With neither --test nor --bench, runs both.

Options:
  --test     Run tests
  --bench    Run benches
  -h, --help Print this help

Filters:
  Each FILTER selects cases by name, e.g. `2026`, `2026::day_4` or
  `2026::day_4::t_part_1`. A filter matches a name exactly or any name under it,
  so `2026::day_1` matches `2026::day_1::t_part_1` but not `2026::day_10`.
  With no filters, every case runs.";

    let (mut tests, mut benches, mut filters) = (false, false, Vec::new());
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--test" => tests = true,
            "--bench" => benches = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return;
            }
            flag if flag.starts_with('-') => {
                eprintln!("error: unknown option `{flag}`\n\n{USAGE}");
                std::process::exit(2);
            }
            _ => filters.push(arg),
        }
    }
    if !tests && !benches {
        (tests, benches) = (true, true);
    }
    let tests = if tests {
        select(&filters, TESTS)
    } else {
        Vec::new()
    };
    let benches = if benches {
        select(&filters, BENCHES)
    } else {
        Vec::new()
    };
    if tests.is_empty() && benches.is_empty() {
        eprintln!("error: no tests or benches match the given filters");
        std::process::exit(1);
    }
    let width = tests
        .iter()
        .chain(&benches)
        .map(|case| case.display_name().len())
        .max()
        .unwrap_or(0);
    if !tests.is_empty() {
        run_tests(&tests, width);
    }
    if !benches.is_empty() {
        run_benches(&benches, width);
    }
}
