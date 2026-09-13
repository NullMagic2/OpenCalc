//! Time-value-of-money registers. I% is the interest rate PER payment period.
//! Cash received is positive; cash paid is negative. N counts payment periods.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Register { N, Interest, Pv, Pmt, Fv }

impl Register {
    pub const ALL: [Self; 5] = [Self::N, Self::Interest, Self::Pv, Self::Pmt, Self::Fv];
    pub const fn label(self) -> &'static str {
        match self { Self::N => "N", Self::Interest => "I%", Self::Pv => "PV", Self::Pmt => "PMT", Self::Fv => "FV" }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation { Store, Compute, Recall }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key { Register(Register), Compute, Recall, BeginEnd, Clear }

#[derive(Clone, Debug, PartialEq)]
pub struct Finance {
    pub values: [f64; 5],
    pub begin: bool,
    pub operation: Operation,
}

impl Default for Finance {
    fn default() -> Self { Self { values: [0.0; 5], begin: false, operation: Operation::Store } }
}

impl Finance {
    pub fn get(&self, register: Register) -> f64 { self.values[register as usize] }

    pub fn store(&mut self, register: Register, value: f64) -> Result<(), &'static str> {
        if !value.is_finite() || (register == Register::N && value <= 0.0)
            || (register == Register::Interest && value <= -100.0) {
            return Err("Invalid financial input: N must be positive; I% must exceed -100.");
        }
        self.values[register as usize] = value;
        Ok(())
    }

    pub fn solve(&self, target: Register) -> Result<f64, &'static str> {
        let [n, interest, pv, pmt, fv] = self.values;
        if self.values.iter().any(|v| !v.is_finite())
            || (target != Register::N && n <= 0.0)
            || (target != Register::Interest && interest <= -100.0) {
            return Err("Invalid financial input: N must be positive; I% must exceed -100.");
        }
        let rate = interest / 100.0;
        let result = match target {
            Register::N => {
                if rate == 0.0 { -(pv + fv) / pmt }
                else {
                    let payment = pmt * if self.begin { 1.0 + rate } else { 1.0 };
                    // Multiply through by rate to avoid huge payment/rate terms.
                    let difference = -(pv + fv) * rate / (pv * rate + payment);
                    difference.ln_1p() / rate.ln_1p()
                }
            }
            Register::Interest => return self.solve_rate(),
            _ => {
                let (a, b, c) = coefficients(n, rate, self.begin);
                match target {
                    Register::Pv => -(pmt * b + fv * c) / a,
                    Register::Pmt => -(pv * a + fv * c) / b,
                    Register::Fv => -(pv * a + pmt * b) / c,
                    _ => unreachable!(),
                }
            }
        };
        if !result.is_finite() || (target == Register::N && result <= 0.0) {
            Err("No finite financial solution for these cash flows.")
        } else { Ok(result) }
    }

    fn solve_rate(&self) -> Result<f64, &'static str> {
        let [n, _, pv, pmt, fv] = self.values;
        let scale = pv.abs().max(pmt.abs()).max(fv.abs());
        if scale == 0.0 { return Err("Interest rate is undefined for zero cash flows."); }
        let residual = |x: f64| {
            let (a, b, c) = coefficients(n, x.exp_m1(), self.begin);
            (pv / scale) * a + (pmt / scale) * b + (fv / scale) * c
        };
        // Search log(1+r), including zero exactly, then bisect each bracket.
        // Reject ambiguous cash flows rather than silently choosing a rate.
        let mut roots: Vec<f64> = Vec::new();
        let mut left = -14.0;
        let mut fl = residual(left);
        for step in 1..=2048 {
            let right = -14.0 + 28.0 * step as f64 / 2048.0;
            let fr = residual(right);
            if fr == 0.0 { roots.push(right); }
            else if fl != 0.0 && fl.is_finite() && fr.is_finite() && fl.signum() != fr.signum() {
                let (mut lo, mut hi, mut flo) = (left, right, fl);
                for _ in 0..100 {
                    let mid = (lo + hi) / 2.0;
                    let fm = residual(mid);
                    if fm == 0.0 { lo = mid; hi = mid; break; }
                    if fm.signum() == flo.signum() { lo = mid; flo = fm; } else { hi = mid; }
                }
                roots.push((lo + hi) / 2.0);
            }
            left = right; fl = fr;
        }
        roots.dedup_by(|a, b| (*a - *b).abs() < 1e-10);
        match roots.as_slice() {
            [x] => Ok(x.exp_m1() * 100.0),
            [] => Err("No unique interest rate found in the supported range."),
            _ => Err("These cash flows have multiple interest rates."),
        }
    }
}

// Scale the TVM equation by its largest exponential to avoid overflow.
fn coefficients(n: f64, rate: f64, begin: bool) -> (f64, f64, f64) {
    if rate == 0.0 { return (1.0, n, 1.0); }
    let exponent = n * rate.ln_1p();
    let timing = if begin { 1.0 + rate } else { 1.0 };
    if rate > 0.0 {
        (1.0, -(-exponent).exp_m1() / rate * timing, (-exponent).exp())
    } else {
        (exponent.exp(), exponent.exp_m1() / rate * timing, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) { assert!((a-b).abs() < 1e-7 * b.abs().max(1.0), "{a} != {b}"); }
    #[test] fn mortgage_and_all_five_inverse_solves() {
        let mut f = Finance::default();
        f.values = [360.0, 0.5, 200_000.0, 0.0, 0.0];
        close(f.solve(Register::Pmt).unwrap(), -1199.1010503055138);
        f.values[3] = f.solve(Register::Pmt).unwrap();
        for reg in Register::ALL { close(f.solve(reg).unwrap(), f.get(reg)); }
    }
    #[test] fn zero_interest_and_begin_payments() {
        let mut f = Finance::default();
        f.values = [12.0, 0.0, 1200.0, -100.0, 0.0];
        for reg in Register::ALL { close(f.solve(reg).unwrap(), f.get(reg)); }
        f.values = [12.0, 1.0, 1000.0, 0.0, 0.0];
        let end = f.solve(Register::Pmt).unwrap();
        f.begin = true;
        close(f.solve(Register::Pmt).unwrap(), end / 1.01);
    }
    #[test] fn savings_negative_rate_and_small_rate() {
        let mut f = Finance::default();
        f.values = [10.0, -2.0, -1000.0, 0.0, 0.0];
        f.values[4] = f.solve(Register::Fv).unwrap();
        close(f.values[4], 1000.0 * 0.98_f64.powf(10.0));
        close(f.solve(Register::Interest).unwrap(), -2.0);
        f.values = [120.0, 1e-9, 12000.0, 0.0, 0.0];
        close(f.solve(Register::Pmt).unwrap(), -100.0);
    }
    #[test] fn invalid_and_unsolvable_inputs() {
        let mut f = Finance::default();
        assert!(f.store(Register::N, 0.0).is_err());
        assert!(f.store(Register::Interest, -100.0).is_err());
        assert!(f.store(Register::Pv, f64::NAN).is_err());
        assert!(f.solve(Register::Pmt).is_err());
        f.values = [12.0, 0.0, 1000.0, 100.0, 1000.0];
        assert!(f.solve(Register::Interest).is_err());
        assert!(f.solve(Register::N).is_err());
        f.values = [12.0, 0.0, 0.0, 0.0, 0.0];
        assert!(f.solve(Register::Interest).is_err());
    }
}

impl Key {
    pub const fn help_key(self) -> &'static str {
        match self {
            Self::Register(Register::N) => "finance_n",
            Self::Register(Register::Interest) => "finance_interest",
            Self::Register(Register::Pv) => "finance_pv",
            Self::Register(Register::Pmt) => "finance_pmt",
            Self::Register(Register::Fv) => "finance_fv",
            Self::Compute => "finance_compute", Self::Recall => "finance_recall",
            Self::BeginEnd => "finance_timing", Self::Clear => "finance_clear",
        }
    }
}
