//! ecsim: command-line circuit simulator of EM-Circuit-EDA.
//!
//! Phase 1 has one command, `rc`, which simulates an RC low-pass driven by a voltage step
//! and prints `time_s,v_out` as CSV. It works once `em_circuit_eda_engine::rc::simulate` is
//! implemented; until then it stops with a "not yet implemented" message.

use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use em_circuit_eda_engine::rc;
use em_circuit_eda_engine::si::parse_si;

const USAGE: &str = "\
ecsim: circuit simulator (EM-Circuit-EDA)

USAGE:
    ecsim rc --r <ohm> --c <farad> --tend <seconds> [--steps <n>] [--vin <volt>]
    ecsim --version
    ecsim --help

VALUES accept SPICE-style suffixes: 1k, 2.2u, 10meg, 5m, 1e-3
(m and M both mean milli; write meg for mega).

EXAMPLE:
    ecsim rc --r 1k --c 1u --tend 5m --steps 500 > rc.csv
";

#[derive(Debug, PartialEq)]
struct RcOptions {
    r: f64,
    c: f64,
    tend: f64,
    steps: usize,
    vin: f64,
}

fn parse_rc_options(args: &[String]) -> Result<RcOptions, String> {
    let (mut r, mut c, mut tend, mut steps, mut vin) = (None, None, None, 500_usize, 1.0_f64);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .ok_or_else(|| format!("missing value after {name}"))
        };
        match flag.as_str() {
            "--r" => r = Some(number(flag, value(flag)?)?),
            "--c" => c = Some(number(flag, value(flag)?)?),
            "--tend" => tend = Some(number(flag, value(flag)?)?),
            "--vin" => vin = number(flag, value(flag)?)?,
            "--steps" => {
                let text = value(flag)?;
                steps = text
                    .parse::<usize>()
                    .map_err(|_| format!("--steps must be a whole number, got '{text}'"))?;
            }
            other => return Err(format!("unknown option '{other}'")),
        }
    }
    let r = r.ok_or("--r is required")?;
    let c = c.ok_or("--c is required")?;
    let tend = tend.ok_or("--tend is required")?;
    if r <= 0.0 {
        return Err("--r must be greater than 0".into());
    }
    if c <= 0.0 {
        return Err("--c must be greater than 0".into());
    }
    if tend <= 0.0 {
        return Err("--tend must be greater than 0".into());
    }
    if steps == 0 {
        return Err("--steps must be at least 1".into());
    }
    Ok(RcOptions {
        r,
        c,
        tend,
        steps,
        vin,
    })
}

fn number(flag: &str, text: &str) -> Result<f64, String> {
    parse_si(text).map_err(|e| format!("{flag}: {e}"))
}

fn run_rc(opts: &RcOptions) -> Result<(), String> {
    let v = rc::simulate(opts.r, opts.c, opts.vin, opts.tend, opts.steps);
    let dt = opts.tend / opts.steps as f64;
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    let write = |out: &mut BufWriter<io::StdoutLock>| -> io::Result<()> {
        writeln!(out, "time_s,v_out")?;
        for (i, value) in v.iter().enumerate() {
            writeln!(out, "{:.9e},{:.9e}", i as f64 * dt, value)?;
        }
        out.flush()
    };
    write(&mut out).map_err(|e| format!("could not write output: {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help" | "help") => {
            print!("{USAGE}");
            Ok(())
        }
        Some("--version" | "-V") => {
            println!("ecsim {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("rc") => run_rc(&parse_rc_options(&args[1..])?),
        Some(other) => Err(format!("unknown command '{other}'")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_a_full_command() {
        let o = parse_rc_options(&args(&[
            "--r", "1k", "--c", "1u", "--tend", "5m", "--steps", "100", "--vin", "3",
        ]))
        .unwrap();
        assert_eq!(o.steps, 100);
        assert_eq!(o.vin, 3.0);
        assert!((o.r - 1000.0).abs() < 1e-9);
        assert!((o.c - 1e-6).abs() < 1e-18);
        assert!((o.tend - 5e-3).abs() < 1e-15);
    }

    #[test]
    fn defaults_are_applied() {
        let o = parse_rc_options(&args(&["--r", "1k", "--c", "1u", "--tend", "5m"])).unwrap();
        assert_eq!(o.steps, 500);
        assert_eq!(o.vin, 1.0);
    }

    #[test]
    fn rejects_bad_input() {
        let bad: &[&[&str]] = &[
            &["--c", "1u", "--tend", "5m"],               // missing --r
            &["--r", "1k", "--c", "1u"],                  // missing --tend
            &["--r", "-1k", "--c", "1u", "--tend", "5m"], // negative R
            &["--r", "0", "--c", "1u", "--tend", "5m"],   // zero R
            &["--r", "1k", "--c", "1u", "--tend", "5m", "--steps", "0"],
            &["--r", "1k", "--c", "1u", "--tend", "5m", "--steps", "1.5"],
            &["--r", "1x", "--c", "1u", "--tend", "5m"], // bad suffix
            &["--r", "1k", "--c", "1u", "--tend", "5m", "--bogus", "1"],
            &["--r"], // missing value
        ];
        for case in bad {
            assert!(
                parse_rc_options(&args(case)).is_err(),
                "should fail: {case:?}"
            );
        }
    }
}
