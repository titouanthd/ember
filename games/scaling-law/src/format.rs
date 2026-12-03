//! Number formatting: money in short scale ($1.23M), compute and data
//! with SI prefixes (4.5 PFLOP/s), durations as m:ss.

const SHORT: [&str; 12] = [
    "", "K", "M", "B", "T", "Qa", "Qi", "Sx", "Sp", "Oc", "No", "Dc",
];
const SI: [&str; 11] = ["", "k", "M", "G", "T", "P", "E", "Z", "Y", "R", "Q"];

fn scaled(n: f64, suffixes: &[&str]) -> String {
    if !n.is_finite() {
        return "∞".into();
    }
    let neg = n < 0.0;
    let mut v = n.abs();
    if v < 1000.0 {
        let s = if v < 10.0 && v.fract() != 0.0 {
            format!("{v:.1}")
        } else {
            format!("{v:.0}")
        };
        return if neg { format!("-{s}") } else { s };
    }
    let mut i = 0;
    while v >= 1000.0 && i < suffixes.len() - 1 {
        v /= 1000.0;
        i += 1;
    }
    let s = if v >= 1000.0 {
        format!("{v:.2e}{}", suffixes[i])
    } else if v >= 100.0 {
        format!("{v:.0}{}", suffixes[i])
    } else if v >= 10.0 {
        format!("{v:.1}{}", suffixes[i])
    } else {
        format!("{v:.2}{}", suffixes[i])
    };
    if neg { format!("-{s}") } else { s }
}

/// `1234567.0` → `"1.23M"`.
pub fn short(n: f64) -> String {
    scaled(n, &SHORT)
}

/// `$1.23M`.
pub fn money(n: f64) -> String {
    if n < 0.0 {
        format!("-${}", short(-n))
    } else {
        format!("${}", short(n))
    }
}

/// SI prefix and unit: `si(4.5e15, "FLOP/s")` → `"4.50 PFLOP/s"`.
pub fn si(n: f64, unit: &str) -> String {
    let s = scaled(n, &SI);
    // A trailing prefix letter belongs to the unit.
    let split = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let prefix = &s[split.len()..];
    format!("{split} {prefix}{unit}")
}

pub fn flops(n: f64) -> String {
    si(n, "FLOP/s")
}

pub fn flop(n: f64) -> String {
    si(n, "FLOP")
}

pub fn tokens(n: f64) -> String {
    format!("{} tok", short(n))
}

pub fn watts(kw: f64) -> String {
    si(kw * 1000.0, "W")
}

/// Seconds as `m:ss` (or `h:mm:ss`).
pub fn duration(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        assert_eq!(short(999.0), "999");
        assert_eq!(short(1234.0), "1.23K");
        assert_eq!(short(12_345_678.0), "12.3M");
        assert_eq!(money(2.5e9), "$2.50B");
        assert_eq!(money(-40.0), "-$40");
        assert_eq!(flops(4.5e15), "4.50 PFLOP/s");
        assert_eq!(flops(500.0), "500 FLOP/s");
        assert_eq!(watts(25.0), "25.0 kW");
        assert_eq!(duration(3725.0), "1:02:05");
        assert_eq!(duration(65.0), "1:05");
        assert_eq!(short(2.5), "2.5");
    }
}
