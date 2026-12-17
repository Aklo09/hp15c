//! SOLVE against the original firmware: every x the search tries, and where it ends.
//!
//! Each case is a run logged from the HP-15C ROM in a simulator (2026-12-17): the keys of
//! the function and of the start, the x at every call of the function, and the stack
//! the firmware leaves. The test keys the program in, starts SOLVE and steps the program
//! one line at a time, reading X at the function's first line, so it compares every x and
//! the final display and stack digit for digit. The values are derived outputs of those
//! runs, not the ROM.
//!
//! The runs that use TAN near π/2, COS or SIN are left out where the emulator's function
//! differs from the firmware's in the last digits (`docs/open-issues.md`): that moves f(x),
//! not the search. The `probe_lin_guard_*` runs are linear functions whose step lands on
//! the guard point again.

mod common;

use hp15c_core::{Calculator, Real, RunState};

/// How a run ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    /// A root: the display shows X.
    Root,
    /// No root.
    Error8,
    /// The function fails at the next x (the 1/x of a pole, the square root of a negative
    /// number), so the run stops there with Error 0 and the search is still in progress.
    Error0,
}

struct Case {
    name: &'static str,
    /// Keys pressed before the start (mode and coefficients).
    setup: &'static str,
    /// The label key of the function and its body, which ends with RTN.
    label: &'static str,
    body: &'static str,
    /// The estimates and the SOLVE.
    start: &'static str,
    /// The x of every call of the function that returned.
    xs: &'static [&'static str],
    end: End,
    /// X, Y, Z and T at the end.
    stack: [&'static str; 4],
}

/// A long run, judged by its number of calls and its final stack.
struct LongCase {
    name: &'static str,
    setup: &'static str,
    label: &'static str,
    body: &'static str,
    start: &'static str,
    calls: usize,
    end: End,
    stack: [&'static str; 4],
}

/// The number written like `-99.0000001` or `1.505960796E-25`.
fn real(text: &str) -> Real {
    let (mantissa, exponent) = text.split_once('E').unwrap_or((text, "0"));
    let (negative, digits) = mantissa
        .strip_prefix('-')
        .map_or((false, mantissa), |rest| (true, rest));
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let magnitude: u64 = format!("{whole}{fraction}").parse().unwrap();
    let places = i32::try_from(fraction.len()).unwrap();
    Real::from_scaled(
        negative,
        magnitude,
        exponent.parse::<i32>().unwrap() - places,
    )
}

/// Keys the function in as `LBL label, body, RTN`, presses the setup keys and the start
/// keys, and steps until the program stops. Returns the calculator and the X at the
/// first line of the function (its LBL) of every call, including the one that failed.
fn run(setup: &str, label: &str, body: &str, start: &str) -> (Calculator, Vec<Real>) {
    let mut c = Calculator::new();
    c.press_keys(&format!("g R/S f SST {label} {body} g GSB g R/S"))
        .unwrap();
    c.press_keys(setup).unwrap();
    c.press_keys(start).unwrap();
    let mut xs = Vec::new();
    for _ in 0..1_000_000 {
        if c.run_state() == RunState::Stopped {
            return (c, xs);
        }
        if c.current_line() == 1 {
            xs.push(c.x());
        }
        c.step(1);
    }
    panic!("the SOLVE did not stop");
}

/// Checks the ending against the logged stack: the display and X, Y, Z and T.
#[track_caller]
fn assert_end(name: &str, c: &Calculator, end: End, stack: [&str; 4]) {
    let shown = c.display().text;
    match end {
        End::Root => assert!(!shown.contains("Error"), "{name}: {shown}"),
        End::Error8 => assert_eq!(shown, " Error  8", "{name}"),
        End::Error0 => assert_eq!(shown, " Error  0", "{name}"),
    }
    let got = [c.x(), c.y(), c.z(), c.t()];
    let want = stack.map(real);
    assert_eq!(
        got.map(|v| v.to_string()),
        want.map(|v| v.to_string()),
        "{name}: stack X, Y, Z, T"
    );
}

#[track_caller]
fn check(case: &Case) {
    let (c, mut xs) = run(case.setup, case.label, case.body, case.start);
    if case.end == End::Error0 {
        // The call that failed is the last one in the trace and is where the stack's Y,
        // Z and T hold x.
        let failed = xs.pop();
        assert_eq!(
            failed,
            Some(real(case.stack[1])),
            "{}: x of the failing call",
            case.name
        );
    }
    let want: Vec<Real> = case.xs.iter().map(|x| real(x)).collect();
    for (n, (got, want)) in xs.iter().zip(&want).enumerate() {
        assert_eq!(got, want, "{}: x at call {}", case.name, n + 1);
    }
    assert_eq!(xs.len(), want.len(), "{}: number of calls", case.name);
    assert_end(case.name, &c, case.end, case.stack);
}

#[test]
fn logged_runs_match_every_x_and_the_final_stack() {
    for case in CASES {
        check(case);
    }
}

#[test]
fn long_runs_match_the_number_of_calls_and_the_final_stack() {
    for case in LONG_CASES {
        let (c, xs) = run(case.setup, case.label, case.body, case.start);
        let calls = xs.len() - usize::from(case.end == End::Error0);
        assert_eq!(calls, case.calls, "{}: number of calls", case.name);
        assert_end(case.name, &c, case.end, case.stack);
    }
}

const CASES: &[Case] = &[
    Case {
        name: "check72",
        setup: "",
        label: "6",
        body: "g sqrt 4 -",
        start: "1 ENTER 3 f / 6",
        xs: &[
            "1",
            "3",
            "1.750000001",
            "1.947368421",
            "2.003558719",
            "1.999952593",
            "1.999999958",
            "2.000003513",
            "2",
        ],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "check73",
        setup: "",
        label: "7",
        body: "1",
        start: "1 ENTER 2 f / 7",
        xs: &[
            "1",
            "2",
            "-99.0000001",
            "-49.00000005",
            "5001.00001",
            "2501.000005",
            "-249999.0007",
            "-124999.0004",
            "12500001.05",
        ],
        end: End::Error8,
        stack: ["1", "-124999.0004", "1", "12500001.05"],
    },
    Case {
        name: "check74a",
        setup: "4 . 2 7 2 5 EEX CHS 8 STO 4 1 . 9 9 3 1 CHS EEX CHS 5 STO 3 1 . 0 2 2 9 EEX CHS 3 STO 2 3 . 7 6 8 EEX CHS 1 STO 1 2 . 8 8 0 6 CHS STO 0",
        label: "sqrt",
        body: "RCL 4 * RCL 3 + * RCL 2 + * RCL 1 + * RCL 0 +",
        start: "1 ENTER 3 2 f / sqrt",
        xs: &[
            "1",
            "32",
            "7.40209917",
            "7.512612501",
            "7.537075426",
            "7.513719748",
            "7.513719789",
        ],
        end: End::Root,
        stack: ["7.513719789", "7.513719789", "0", "7.513719789"],
    },
    Case {
        name: "check74b",
        setup: "4 . 2 7 2 5 EEX CHS 8 STO 4 1 . 9 9 3 1 CHS EEX CHS 5 STO 3 1 . 0 2 2 9 EEX CHS 3 STO 2 3 . 7 6 8 EEX CHS 1 STO 1 2 . 8 8 0 6 CHS STO 0",
        label: "sqrt",
        body: "RCL 4 * RCL 3 + * RCL 2 + * RCL 1 + * RCL 0 +",
        start: "1 0 0 0 ENTER 1 1 0 0 f / sqrt",
        xs: &[
            "1000",
            "1100",
            "820.5961247",
            "707.4706067",
            "606.0901827",
            "527.6147521",
            "463.9296652",
            "413.6826756",
            "373.9490667",
            "342.5453489",
            "316.9539283",
            "293.7328387",
            "263.3956982",
            "-918.4097482",
            "278.4496643",
            "415.0943609",
            "274.3899161",
            "684.424485",
            "276.79418",
            "443.9980947",
        ],
        end: End::Error8,
        stack: ["278.4496643", "276.79418", "7.89479326", "443.9980947"],
    },
    Case {
        name: "constneg7",
        setup: "",
        label: "1",
        body: "7 CHS",
        start: "1 ENTER 2 f / 1",
        xs: &[
            "1",
            "2",
            "-99.0000001",
            "-49.00000005",
            "5001.00001",
            "2501.000005",
            "-249999.0007",
            "-124999.0004",
            "12500001.05",
        ],
        end: End::Error8,
        stack: ["1", "-124999.0004", "-7", "12500001.05"],
    },
    Case {
        name: "exp2_bracket",
        setup: "",
        label: "1",
        body: "ex 2 -",
        start: "0 ENTER 1 f / 1",
        xs: &[
            "0",
            "1",
            "0.5819767072",
            "0.676692704",
            "0.6940813995",
            "0.6931394746",
            "0.693147177",
            "0.6931481103",
            "0.6931471805",
        ],
        end: End::Root,
        stack: ["0.6931471805", "0.6931471805", "0", "0.6931471805"],
    },
    Case {
        name: "sq2_bracket",
        setup: "",
        label: "1",
        body: "g sqrt 2 -",
        start: "1 ENTER 2 f / 1",
        xs: &[
            "1",
            "2",
            "1.333333334",
            "1.4",
            "1.414634146",
            "1.414211438",
            "1.414213562",
            "1.414213982",
            "1.414213563",
        ],
        end: End::Root,
        stack: ["1.414213562", "1.414213563", "-1E-9", "1.414213563"],
    },
    Case {
        name: "sq2_adjacent",
        setup: "",
        label: "1",
        body: "g sqrt 2 -",
        start: "1 . 4 1 4 2 1 3 5 6 2 ENTER 1 . 4 1 4 2 1 3 5 6 3 f / 1",
        xs: &["1.414213562", "1.414213563"],
        end: End::Root,
        stack: ["1.414213562", "1.414213563", "-1E-9", "1.414213563"],
    },
    Case {
        name: "box_p190b",
        setup: "",
        label: "3",
        body: "6 - * 8 + * 4 * 7 . 5 -",
        start: "3 ENTER 4 f / 3",
        xs: &[
            "3",
            "4",
            "4.625000005",
            "4.154440154",
            "4.191799714",
            "4.202896004",
            "4.20256016",
            "4.202562419",
            "4.202562418",
        ],
        end: End::Root,
        stack: ["4.202562419", "4.202562418", "8E-9", "4.202562418"],
    },
    Case {
        name: "lin3_far",
        setup: "",
        label: "1",
        body: "3 -",
        start: "1 ENTER 1 EEX 1 0 f / 1",
        xs: &["1", "10000000000", "13", "3.000000008", "2.998002006", "3"],
        end: End::Root,
        stack: ["3", "3", "0", "3"],
    },
    Case {
        name: "pow5_1_wide",
        setup: "",
        label: "1",
        body: "1 - ENTER g sqrt g sqrt *",
        start: "4 CHS ENTER 6 f / 1",
        xs: &[
            "-4",
            "6",
            "1.000000002",
            "0.995004997",
            "1.000000001",
            "0.999995011",
            "1",
        ],
        end: End::Root,
        stack: ["1", "1", "0", "1"],
    },
    Case {
        name: "inv_x_minus3_a",
        setup: "",
        label: "1",
        body: "3 - 1/x",
        start: "2 ENTER 5 f / 1",
        xs: &[
            "2",
            "5",
            "4",
            "2.800239953",
            "3.800239952",
            "3.600479905",
            "3.120431944",
            "2.921015058",
            "3.041447002",
            "2.96246206",
            "3.003909062",
            "2.966371122",
            "2.970280184",
            "2.990453476",
            "2.998901753",
            "3.002022971",
            "3.000924724",
            "2.999711184",
            "3.000635908",
            "3.000347092",
            "2.999965623",
            "3.000312715",
            "3.000278338",
            "3.000090747",
            "3.00001216",
            "2.999983119",
            "2.999995279",
            "3.000005406",
            "3.000000685",
            "2.999997442",
            "2.999998127",
            "2.999999661",
            "3.000000298",
            "2.999999959",
            "3.000000257",
            "3.000000216",
            "3.000000062",
            "2.999999997",
            "3.000000059",
            "3.000000056",
            "3.000000021",
            "3.000000006",
        ],
        end: End::Error0,
        stack: ["0", "3", "3", "3"],
    },
    Case {
        name: "inv_x_minus3_c",
        setup: "",
        label: "1",
        body: "3 - 1/x",
        start: "2 . 9 9 9 9 9 9 ENTER 3 . 0 0 0 0 0 1 f / 1",
        xs: &["2.999999", "3.000001"],
        end: End::Error0,
        stack: ["0", "3", "3", "3"],
    },
    Case {
        name: "dbl2_b",
        setup: "",
        label: "1",
        body: "2 - g sqrt",
        start: "1 ENTER 3 f / 1",
        xs: &["1", "3", "-199.0000002", "2"],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "dbl2_a",
        setup: "",
        label: "1",
        body: "2 - g sqrt",
        start: "0 ENTER 1 f / 1",
        xs: &[
            "0",
            "1",
            "1.333333335",
            "1.600000002",
            "1.750000003",
            "1.84615385",
            "1.904761909",
            "1.941176475",
            "1.963636368",
            "1.977528094",
            "1.986111115",
            "1.991416313",
            "1.994694964",
            "1.996721316",
            "1.997973662",
            "1.998747656",
            "1.99922601",
            "1.99952165",
            "1.999704365",
            "1.999817289",
            "1.99988708",
            "1.999930213",
            "1.999956871",
            "1.999973346",
            "1.999983529",
            "1.999989822",
            "1.999993711",
            "1.999996115",
            "1.999997601",
            "1.999998519",
            "1.999999086",
            "1.999999437",
            "1.999999654",
            "1.999999788",
            "1.999999871",
            "1.999999922",
            "1.999999953",
            "1.999999973",
            "1.999999985",
            "1.999999992",
            "1.999999997",
            "2",
        ],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "sq_plus1_a",
        setup: "",
        label: "1",
        body: "g sqrt 1 +",
        start: "1 ENTER 2 f / 1",
        xs: &[
            "1",
            "2",
            "0.3333333327",
            "-0.5000000026",
            "7.34E-11",
            "-3.000000003",
            "-3.856E-10",
            "4.597340005E-8",
            "2.302340003E-8",
            "-2.294926605E-6",
        ],
        end: End::Error8,
        stack: ["7.34E-11", "2.302340003E-8", "1", "-2.294926605E-6"],
    },
    Case {
        name: "err8_asymptote",
        setup: "",
        label: ". 0",
        body: "g CHS CHS ex x<>y g sqrt * ex 2 * CHS x<>y g CHS CHS 1 0 / ex + 3 +",
        start: "1 0 ENTER ENTER f / . 0",
        xs: &[
            "10.00001",
            "10",
            "10.00101001",
            "10.10101102",
            "20.10111204",
            "71.22335386",
            "455.433484",
            "38876.44654",
            "19665.94001",
            "-1920595.221",
            "-960069.8938",
            "96052988.26",
            "48026721.85",
            "-4802626191",
        ],
        end: End::Error8,
        stack: ["455.433484", "48026721.85", "1", "-4802626191"],
    },
    Case {
        name: "negexp_d",
        setup: "",
        label: "1",
        body: "CHS ex",
        start: "2 0 0 ENTER 3 0 0 f / 1",
        xs: &["200", "300"],
        end: End::Root,
        stack: ["300", "300", "0", "300"],
    },
    Case {
        name: "single_sq4",
        setup: "",
        label: "1",
        body: "g sqrt 4 -",
        start: "3 ENTER ENTER f / 1",
        xs: &[
            "3.000001",
            "3",
            "2.9999",
            "2.9899",
            "2.165247755",
            "2.031731147",
            "2.001249351",
            "2.00000983",
            "2.000000003",
            "2",
        ],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "single_const1",
        setup: "",
        label: "1",
        body: "1",
        start: "1 ENTER ENTER f / 1",
        xs: &[
            "1.000001",
            "1",
            "1.000101001",
            "1.000051001",
            "0.9950008999",
            "0.99750095",
            "1.250006001",
            "1.125003501",
            "-11.50024911",
        ],
        end: End::Error8,
        stack: ["1.000001", "1.125003501", "1", "-11.50024911"],
    },
    Case {
        name: "probe_tiny_step",
        setup: "",
        label: "1",
        body: "ex 2 -",
        start: "1 ENTER 2 0 0 f / 1",
        xs: &["1", "200", "0.9999999999"],
        end: End::Error8,
        stack: ["1", "0.9999999999", "0.718281828", "0.9999999999"],
    },
    Case {
        name: "probe_tiny_step_b",
        setup: "",
        label: "1",
        body: "ex 2 -",
        start: "2 0 0 ENTER 1 f / 1",
        xs: &["200", "1", "0.9999999999"],
        end: End::Error8,
        stack: ["1", "0.9999999999", "0.718281828", "0.9999999999"],
    },
    Case {
        name: "cplx_sq4",
        setup: "g 4 8",
        label: "1",
        body: "g sqrt 4 -",
        start: "1 ENTER 3 f / 1",
        xs: &[
            "1",
            "3",
            "1.750000001",
            "1.947368421",
            "2.003558719",
            "1.999952593",
            "1.999999958",
            "2.000003513",
            "2",
        ],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "cplx_const1",
        setup: "g 4 8",
        label: "1",
        body: "1",
        start: "1 ENTER 2 f / 1",
        xs: &[
            "1",
            "2",
            "-99.0000001",
            "-49.00000005",
            "5001.00001",
            "2501.000005",
            "-249999.0007",
            "-124999.0004",
            "12500001.05",
        ],
        end: End::Error8,
        stack: ["1", "-124999.0004", "1", "12500001.05"],
    },
    Case {
        name: "err_sqrt_second",
        setup: "",
        label: "1",
        body: "sqrt 2 -",
        start: "1 ENTER 1 CHS f / 1",
        xs: &["1"],
        end: End::Error0,
        stack: ["-1", "-1", "-1", "-1"],
    },
    Case {
        name: "zero_first_a",
        setup: "",
        label: "1",
        body: "g sqrt 4 -",
        start: "2 ENTER 3 f / 1",
        xs: &["2"],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "zero_first_b",
        setup: "",
        label: "1",
        body: "g sqrt 4 -",
        start: "3 ENTER 2 f / 1",
        xs: &["3", "2"],
        end: End::Root,
        stack: ["2", "2", "0", "2"],
    },
    Case {
        name: "roundoff_p224",
        setup: "",
        label: "1",
        body: "g CHS 1 + EEX 1 5 + g sqrt EEX 3 0 -",
        start: "1 ENTER 2 f / 1",
        xs: &["1"],
        end: End::Root,
        stack: ["1", "1", "0", "1"],
    },
    Case {
        name: "sunrise_neg",
        setup: "4 . 2 7 2 5 EEX CHS 8 STO 4 1 . 9 9 3 1 CHS EEX CHS 5 STO 3 1 . 0 2 2 9 EEX CHS 3 STO 2 3 . 7 6 8 EEX CHS 1 STO 1 2 . 8 8 0 6 CHS STO 0",
        label: "sqrt",
        body: "RCL 4 * RCL 3 + * RCL 2 + * RCL 1 + * RCL 0 +",
        start: "1 0 0 0 CHS ENTER 1 1 0 0 CHS f / sqrt",
        xs: &[
            "-1000",
            "-1100",
            "-762.0595094",
            "-621.243675",
            "-491.1623681",
            "-391.3310349",
            "-310.0109243",
            "-246.3665944",
            "-197.1305295",
            "-160.5538199",
            "-135.0466683",
            "-119.3066323",
            "-111.6455444",
            "-109.2813092",
            "-108.9561075",
            "-108.944119",
            "-108.9440639",
            "-108.9440088",
            "-108.9440638",
        ],
        end: End::Root,
        stack: ["-108.9440639", "-108.9440638", "1.6E-8", "-108.9440638"],
    },
    Case {
        name: "system_n0",
        setup: "g 8 1 STO 0",
        label: "sqrt",
        body: "STO 2 ex RCL 2 9 + * 8 / STO 3 g COS CHS RCL 0 g EEX * + STO 1 RCL 3 g sqrt CHS 1 + sqrt RCL 1 / 8 * g ex CHS RCL 2 +",
        start: ". 1 1 CHS ENTER . 2 CHS f / sqrt",
        xs: &[
            "-0.11",
            "-0.2",
            "-0.1763687297",
            "-0.1392120026",
            "-0.1525501814",
            "-0.1500657255",
            "-0.1497346432",
            "-0.1497439733",
            "-0.1497439422",
            "-0.1497439329",
            "-0.1497439421",
        ],
        end: End::Root,
        stack: ["-0.1497439421", "-0.1497439422", "6E-10", "2.831907581"],
    },
    Case {
        name: "system_n1",
        setup: "g 8 3 STO 0",
        label: "sqrt",
        body: "STO 2 ex RCL 2 9 + * 8 / STO 3 g COS CHS RCL 0 g EEX * + STO 1 RCL 3 g sqrt CHS 1 + sqrt RCL 1 / 8 * g ex CHS RCL 2 +",
        start: "1 CHS ENTER 2 CHS f / sqrt",
        xs: &[
            "-1",
            "-2",
            "-0.1809887577",
            "-0.585019097",
            "-0.4777314806",
            "-0.4108949899",
            "-0.4204161774",
            "-0.4198517018",
            "-0.419842754",
            "-0.4198457639",
            "-0.4198457638",
            "-0.4198457608",
            "-0.4198457637",
        ],
        end: End::Root,
        stack: ["-0.4198457638", "-0.4198457637", "-1E-10", "8.636128567"],
    },
    Case {
        name: "probe_lin_guard_a",
        setup: "",
        label: "1",
        body: "6 . 5 EEX 1 * 1 +",
        start: "9 6 . 9 1 3 CHS ENTER ENTER f / 1",
        xs: &[
            "-96.91301",
            "-96.913",
            "-96.91199999",
            "-96.81199898",
            "-86.81189797",
            "-0.01538457728",
            "-0.01538461538",
            "-0.1020944189",
            "-0.01538461547",
            "-0.01538461538",
            "-0.01538461539",
        ],
        end: End::Root,
        stack: ["-0.01538461539", "-0.01538461539", "0", "-0.01538461539"],
    },
    Case {
        name: "probe_lin_guard_b",
        setup: "",
        label: "1",
        body: "5 . 6 2 0 2 4 EEX 2 * 6 . 8 5 2 +",
        start: "4 0 0 ENTER 6 0 0 f / 1",
        xs: &[
            "400",
            "600",
            "-0.01219200001",
            "-0.01219165018",
            "0.3874209289",
            "-0.0121916498",
            "-0.01219165018",
            "-0.01219165017",
        ],
        end: End::Root,
        stack: [
            "-0.01219165018",
            "-0.01219165017",
            "-1E-9",
            "-0.01219165017",
        ],
    },
    Case {
        name: "probe_lin_guard_c",
        setup: "",
        label: "1",
        body: "5 . 9 2 CHS EEX CHS 1 * 9 EEX CHS 1 +",
        start: "8 0 0 0 ENTER ENTER f / 1",
        xs: &[
            "8000.001",
            "8000",
            "7999.899999",
            "7989.899898",
            "6989.889797",
            "1.520265193",
            "1.52027027",
            "8.501658409",
            "1.520270277",
            "1.52027027",
            "1.520270271",
        ],
        end: End::Root,
        stack: ["1.52027027", "1.520270271", "2E-10", "1.520270271"],
    },
];

const LONG_CASES: &[LongCase] = &[
    LongCase {
        name: "single_inv_x",
        setup: "",
        label: "1",
        body: "1/x",
        start: "2 ENTER ENTER f / 1",
        calls: 477,
        end: End::Root,
        stack: ["1.349915076E99", "1.349915076E99", "0", "1.349915076E99"],
    },
    LongCase {
        name: "inv_x_a",
        setup: "",
        label: "1",
        body: "1/x",
        start: "1 CHS ENTER 2 f / 1",
        calls: 447,
        end: End::Error0,
        stack: ["0", "0", "0", "0"],
    },
    LongCase {
        name: "pole_one_side",
        setup: "",
        label: "1",
        body: "3 - 1/x",
        start: "4 ENTER 5 f / 1",
        calls: 475,
        end: End::Root,
        stack: ["1.3447203E99", "1.3447203E99", "0", "1.3447203E99"],
    },
    LongCase {
        name: "underflow_x4",
        setup: "",
        label: "1",
        body: "g sqrt g sqrt",
        start: "1 ENTER 2 f / 1",
        calls: 289,
        end: End::Root,
        stack: ["1.505960796E-25", "1.505960796E-25", "0", "1.505960796E-25"],
    },
];
