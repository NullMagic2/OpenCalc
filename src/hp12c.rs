//! HP 12C-style RPN calculator, implemented from the published user guide.
//! No firmware, ROM, or emulation dependency is used.
use crate::calc::BinaryOp;
use crate::shortcuts::Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    N,
    I,
    Pv,
    Pmt,
    Fv,
    Chs,
    D7,
    D8,
    D9,
    Div,
    Pow,
    Recip,
    Total,
    Change,
    Percent,
    Eex,
    D4,
    D5,
    D6,
    Mul,
    Run,
    Step,
    Roll,
    Swap,
    Clx,
    Enter,
    D1,
    D2,
    D3,
    Sub,
    On,
    F,
    G,
    Sto,
    Rcl,
    D0,
    Dot,
    Sigma,
    Add,
    Back,
}
pub const KEYS: [Key; 39] = [
    Key::N,
    Key::I,
    Key::Pv,
    Key::Pmt,
    Key::Fv,
    Key::Chs,
    Key::D7,
    Key::D8,
    Key::D9,
    Key::Div,
    Key::Pow,
    Key::Recip,
    Key::Total,
    Key::Change,
    Key::Percent,
    Key::Eex,
    Key::D4,
    Key::D5,
    Key::D6,
    Key::Mul,
    Key::Run,
    Key::Step,
    Key::Roll,
    Key::Swap,
    Key::Clx,
    Key::Enter,
    Key::D1,
    Key::D2,
    Key::D3,
    Key::Sub,
    Key::F,
    Key::G,
    Key::Sto,
    Key::Rcl,
    Key::D0,
    Key::Dot,
    Key::Sigma,
    Key::Add,
    Key::Back,
];
pub const WIDTH: i32 = 574;
pub const HEIGHT: i32 = 244;
pub const EMPTY_KEY_RECT: [i32; 4] = [12, 200, 48, 32];
impl Key {
    pub fn digit(self) -> Option<u8> {
        match self {
            Self::D0 => Some(0),
            Self::D1 => Some(1),
            Self::D2 => Some(2),
            Self::D3 => Some(3),
            Self::D4 => Some(4),
            Self::D5 => Some(5),
            Self::D6 => Some(6),
            Self::D7 => Some(7),
            Self::D8 => Some(8),
            Self::D9 => Some(9),
            _ => None,
        }
    }
    pub fn from_digit(d: u8) -> Self {
        [
            Self::D0,
            Self::D1,
            Self::D2,
            Self::D3,
            Self::D4,
            Self::D5,
            Self::D6,
            Self::D7,
            Self::D8,
            Self::D9,
        ][d as usize]
    }
    pub fn labels(self) -> (&'static str, &'static str, &'static str) {
        use Key::*;
        match self {
            N => ("n", "AMORT", "12×"),
            I => ("i", "INT", "12÷"),
            Pv => ("PV", "NPV", "CF₀"),
            Pmt => ("PMT", "RND", "CFⱼ"),
            Fv => ("FV", "IRR", "Nⱼ"),
            Chs => ("CHS", "", "DATE"),
            D7 => ("7", "", "BEG"),
            D8 => ("8", "", "END"),
            D9 => ("9", "", "MEM"),
            Div => ("÷", "", ""),
            Pow => ("yˣ", "PRICE", "√x"),
            Recip => ("1/x", "YTM", "eˣ"),
            Total => ("%T", "SL", "LN"),
            Change => ("Δ%", "SOYD", "FRAC"),
            Percent => ("%", "DB", "INTG"),
            Eex => ("EEX", "", "ΔDYS"),
            D4 => ("4", "", "D.MY"),
            D5 => ("5", "", "M.DY"),
            D6 => ("6", "", "x̄w"),
            Mul => ("×", "", ""),
            Run => ("R/S", "P/R", "PSE"),
            Step => ("SST", "Σ", "BST"),
            Roll => ("R↓", "PRGM", "GTO"),
            Swap => ("x↔y", "FIN", "x≤y"),
            Clx => ("CE", "REG", "x=0"),
            Enter => ("ENTER", "PREFIX", "LST x"),
            D1 => ("1", "", "x̂,r"),
            D2 => ("2", "", "ŷ,r"),
            D3 => ("3", "", "n!"),
            Sub => ("−", "", ""),
            Back => ("Back", "", ""),
            On => ("ON", "", ""),
            F => ("f", "", ""),
            G => ("g", "", ""),
            Sto => ("STO", "", ""),
            Rcl => ("RCL", "", ""),
            D0 => ("0", "", "x̄"),
            Dot => (".", "", "s"),
            Sigma => ("Σ+", "", "Σ−"),
            Add => ("+", "", ""),
        }
    }
    fn position(self) -> (i32, i32) {
        let i = self as i32;
        if i < 30 {
            (i / 10, i % 10)
        } else {
            (3, if i >= 35 { i - 29 } else { i - 30 })
        }
    }
    pub fn rect(self) -> [i32; 4] {
        if self == Self::Back { return [460,40,102,32]; }
        let (row, col) = self.position();
        // Separate financial functions, stack controls, and the number pad.
        [12 + col * 54 + if col >= 5 { 10 } else { 0 } + if col >= 6 { 6 } else { 0 },
         80 + row * 40, 48, if self == Self::Enter { 72 } else { 32 }]
    }
    pub fn tone(self, shift: u8) -> &'static str {
        let (_, f, g) = self.labels();
        if self == Self::F || (shift == 1 && (!f.is_empty() || self.digit().is_some() || self == Self::Dot)) { "amber" }
        else if self == Self::G || (shift == 2 && !g.is_empty()) { "teal" }
        else if self.digit().is_some() || self == Self::Dot { "blue" }
        else if matches!(self, Self::Add | Self::Sub | Self::Mul | Self::Div | Self::Clx | Self::On | Self::Back) { "red" }
        else if matches!(self, Self::Chs | Self::Eex | Self::Enter | Self::Roll | Self::Swap | Self::Sto | Self::Rcl) { "navy" }
        else { "maroon" }
    }
    pub fn help_key(self) -> &'static str {
        [
            "hp_n",
            "hp_i",
            "hp_pv",
            "hp_pmt",
            "hp_fv",
            "hp_chs",
            "hp_7",
            "hp_8",
            "hp_9",
            "hp_div",
            "hp_pow",
            "hp_recip",
            "hp_total",
            "hp_change",
            "hp_percent",
            "hp_eex",
            "hp_4",
            "hp_5",
            "hp_6",
            "hp_mul",
            "hp_run",
            "hp_step",
            "hp_roll",
            "hp_swap",
            "hp_clx",
            "hp_enter",
            "hp_1",
            "hp_2",
            "hp_3",
            "hp_sub",
            "hp_on",
            "hp_f",
            "hp_g",
            "hp_sto",
            "hp_rcl",
            "hp_0",
            "hp_dot",
            "hp_sigma",
            "hp_add",
            "back",
        ][self as usize]
    }
    pub fn code(self) -> u8 {
        if self == Self::Back { return 0; } // Editing is not a programmable HP key.
        self.digit().unwrap_or_else(|| {
            let (row, col) = self.position();
            (row + 1) as u8 * 10 + (col + 1) as u8 % 10
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hp12c {
    pub stack: [f64; 4],
    pub last_x: f64,
    pub financial: [f64; 5],
    pub registers: [f64; 20],
    pub counts: [u16; 21],
    pub begin: bool,
    pub dmy: bool,
    pub compound: bool,
    pub decimals: u8,
    pub scientific: bool,
    pub shift: u8,
    pub error: Option<u8>,
    pub powered: bool,
    pub program: Vec<Vec<Key>>,
    pub pc: usize,
    pub programming: bool,
    pub running: bool,
    pub pause_ticks: u8,
    pub notice: Option<String>,
    entry: Option<String>,
    lift: bool,
    store_financial: bool,
    prefix: Vec<Key>,
}
impl Default for Hp12c {
    fn default() -> Self {
        Self {
            stack: [0.; 4],
            last_x: 0.,
            financial: [0.; 5],
            registers: [0.; 20],
            counts: [1; 21],
            begin: false,
            dmy: false,
            compound: false,
            decimals: 2,
            scientific: false,
            shift: 0,
            error: None,
            powered: true,
            program: Vec::new(),
            pc: 0,
            programming: false,
            running: false,
            pause_ticks: 0,
            notice: None,
            entry: None,
            lift: true,
            store_financial: false,
            prefix: Vec::new(),
        }
    }
}
type Result<T> = std::result::Result<T, u8>;
impl Hp12c {
    pub fn x(&self) -> f64 {
        self.stack[0]
    }
    pub fn display(&self, separator: char) -> String {
        if !self.powered {
            return String::new();
        }
        if let Some(e) = self.error {
            return format!("Error {e}");
        }
        if self.programming {
            return self.program_line();
        }
        if let Some(s) = &self.notice {
            return s.clone();
        }
        let s = if let Some(s) = &self.entry {
            s.clone()
        } else if self.scientific
            || self.x().abs() >= 1e10
            || (self.x() != 0. && self.x().abs() < 10f64.powi(-(self.decimals as i32)))
        {
            format!("{:.*e}", self.decimals as usize, self.x())
        } else {
            format!("{:.*}", self.decimals as usize, self.x())
        };
        s.replace('.', &separator.to_string())
    }
    pub fn status(&self) -> String {
        [
            if self.shift == 1 {
                "f"
            } else if self.shift == 2 {
                "g"
            } else {
                ""
            },
            if self.begin { "BEGIN" } else { "" },
            if self.shift == 2 { if self.dmy { "D.MY" } else { "M.DY" } } else { "" },
            if self.compound { "C" } else { "" },
            if self.programming {
                "PRGM"
            } else if self.running {
                "R/S"
            } else {
                ""
            },
        ]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("   ")
    }
    fn program_line(&self) -> String {
        let codes = self
            .pc
            .checked_sub(1)
            .and_then(|i| self.program.get(i))
            .map(|p| {
                p.iter()
                    .map(|k| format!("{:02}", k.code()))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        format!("{:02}- {codes}", self.pc)
    }
    fn push(&mut self, v: f64) {
        self.stack = [v, self.stack[0], self.stack[1], self.stack[2]];
    }
    fn done(&mut self) {
        self.entry = None;
        self.lift = true;
        self.store_financial = true;
    }
    fn output(&mut self, v: f64) -> Result<()> {
        if !v.is_finite() || v.abs() >= 1e100 {
            return Err(0);
        }
        self.last_x = self.x();
        self.stack[0] = if v.abs() < 1e-99 { 0. } else { v };
        self.done();
        Ok(())
    }
    fn binary(&mut self, f: impl Fn(f64, f64) -> f64) -> Result<()> {
        let v = f(self.stack[1], self.x());
        self.output(v)?;
        self.stack[1] = self.stack[2];
        self.stack[2] = self.stack[3];
        Ok(())
    }
    fn pair(&mut self, x: f64, y: f64) -> Result<()> {
        self.output(x)?;
        self.stack[1] = y;
        Ok(())
    }
    pub fn input_value(&mut self, v: f64) {
        if self.lift {
            self.push(v)
        } else {
            self.stack[0] = v
        }
        self.done();
    }
    pub fn backspace(&mut self) {
        if let Some(mut s) = self.entry.take() {
            s.pop();
            if s.is_empty() || s == "-" {
                s = "0".into()
            }
            self.stack[0] = parse_entry(&s);
            self.entry = Some(s);
        } else {
            self.press(Key::Clx)
        }
    }
    fn number(&mut self, k: Key) {
        if self.entry.is_none() {
            if self.lift {
                self.push(0.)
            }
            self.entry = Some(String::new());
        }
        let s = self.entry.as_mut().unwrap();
        if let Some(d) = k.digit() {
            if let Some(pos) = s.find('e') {
                let exp = &s[pos + 1..];
                if exp.trim_start_matches('-').len() >= 2 {
                    s.truncate(pos + 1);
                }
            } else if s.chars().filter(|c| c.is_ascii_digit()).count() >= 10 {
                return;
            }
            if s == "0" {
                *s = String::new()
            }
            s.push((b'0' + d) as char);
        } else if k == Key::Dot && !s.contains('.') && !s.contains('e') {
            if s.is_empty() {
                s.push('0')
            }
            s.push('.')
        } else if k == Key::Eex && !s.contains('e') {
            if s.is_empty() {
                s.push('1')
            }
            s.push('e')
        }
        self.stack[0] = parse_entry(s);
        self.store_financial = true;
        self.lift = false;
    }
    pub fn press(&mut self, k: Key) {
        if k == Key::On {
            self.powered = !self.powered;
            self.running = false;
            return;
        }
        if !self.powered {
            return;
        }
        if self.running {
            self.running = false;
            self.pause_ticks = 0;
            return;
        }
        if self.error.take().is_some() {
            return;
        }
        self.notice = None;
        if k == Key::Back { self.prefix.clear(); self.shift=0; self.backspace(); return; }
        self.prefix.push(k);
        if k == Key::F || k == Key::G {
            self.shift = if k == Key::F { 1 } else { 2 };
            if self.prefix.len() > 1 && (k == Key::F || self.prefix[0] != Key::Rcl) {
                self.prefix = vec![k];
            }
            return;
        }
        let p = self.prefix.clone();
        if !complete(&p) {
            return;
        }
        self.prefix.clear();
        self.shift = 0;
        if p == [Key::F, Key::Run] {
            self.programming = !self.programming;
            self.running = false;
            self.pc = 0;
            return;
        }
        if p == [Key::F, Key::Roll] {
            self.pc = 0;
            if self.programming {
                self.program.clear()
            }
            return;
        }
        if p == [Key::F, Key::Enter] {
            return;
        }
        if p == [Key::Step] || p == [Key::G, Key::Step] {
            if self.programming {
                if p.len() == 1 {
                    self.pc = (self.pc + 1).min(self.program.len())
                } else {
                    self.pc = self.pc.saturating_sub(1)
                }
            } else if p.len() == 1 {
                self.running = true;
                self.step_program();
                self.running = false
            } else {
                self.pc = self.pc.saturating_sub(1);
                self.notice = Some(self.program_line())
            }
            return;
        }
        if p.starts_with(&[Key::G, Key::Roll, Key::Dot]) {
            let (Some(a), Some(b)) = (p[3].digit(), p[4].digit()) else {
                self.error = Some(4);
                return;
            };
            self.pc = (a * 10 + b) as usize;
            if self.pc > self.program.len() {
                self.error = Some(4);
                self.pc = 0
            }
            return;
        }
        if self.programming {
            if self.program.len() >= 99 {
                self.error = Some(4);
                return;
            }
            self.program.insert(self.pc, p);
            self.pc += 1;
            return;
        }
        if let Err(e) = self.execute(&p) {
            self.error = Some(e);
            self.running = false
        }
    }
    pub fn step_program(&mut self) {
        if !self.running {
            return;
        }
        if self.pause_ticks > 0 {
            self.pause_ticks -= 1;
            return;
        }
        if self.pc >= self.program.len() {
            self.pc = 0;
            self.running = false;
            return;
        }
        let p = self.program[self.pc].clone();
        self.pc += 1;
        if let Err(e) = self.execute(&p) {
            self.error = Some(e);
            self.running = false
        }
    }
    fn execute(&mut self, p: &[Key]) -> Result<()> {
        use Key::*;
        let k = *p.last().ok_or(0)?;
        if p[0] == Sto || p[0] == Rcl {
            let store = p[0] == Sto;
            if store && k == Eex {
                self.compound = !self.compound;
                return Ok(());
            }
            if k as usize <= Fv as usize && !p.contains(&G) {
                let i = k as usize;
                if store {
                    self.financial[i] = self.x();
                    self.done();
                } else {
                    self.input_value(self.financial[i]);
                }
                self.store_financial = false;
                return Ok(());
            }
            if !store && p.contains(&G) {
                let j = self.cash_index()?;
                let v = match k {
                    Pv => self.registers[0],
                    Pmt => {
                        let v = self.cash(j);
                        self.financial[0] = (j as f64 - 1.).max(0.);
                        v
                    }
                    Fv => self.counts[j] as f64,
                    _ => return Err(4),
                };
                self.input_value(v);
                return Ok(());
            }
            let index = k.digit().ok_or(4)? as usize + if p.contains(&Dot) { 10 } else { 0 };
            if index >= self.available_registers() {
                return Err(6);
            }
            if store {
                let x = self.x();
                let r = self.registers[index];
                let v = match p.get(1) {
                    Some(Add) => r + x,
                    Some(Sub) => r - x,
                    Some(Mul) => r * x,
                    Some(Div) => r / x,
                    _ => x,
                };
                if !v.is_finite() {
                    return Err(0);
                }
                self.registers[index] = v;
                self.done()
            } else {
                self.input_value(self.registers[index])
            }
            return Ok(());
        }
        if p.starts_with(&[G, Roll]) {
            let pc = (p[2].digit().ok_or(4)? * 10 + p[3].digit().ok_or(4)?) as usize;
            if pc > self.program.len() {
                return Err(4);
            }
            self.pc = pc.saturating_sub(1);
            if pc == 0 {
                self.running = false
            }
            return Ok(());
        }
        if p[0] == F {
            if let Some(d) = k.digit() {
                self.decimals = d;
                self.scientific = false;
                self.entry = None;
                return Ok(());
            }
            match k {
                Dot => {
                    self.scientific = true;
                    self.decimals = 6;
                    self.entry = None
                }
                N => return self.amortize(),
                I => {
                    let [n, i, pv, _, _] = self.financial;
                    self.stack[3] = self.stack[2];
                    self.stack[2] = -pv;
                    return self.pair(-pv * i * n / 36000., -pv * i * n / 36500.);
                }
                Pv => {
                    let v = self.npv(self.financial[1] / 100.)?;
                    self.financial[2] = v;
                    return self.output(v);
                }
                Pmt => return self.output(round(self.x(), self.decimals)),
                Fv => {
                    let n = self.cash_index()?;
                    if !(0..=n).any(|j| self.cash(j) > 0.) || !(0..=n).any(|j| self.cash(j) < 0.) {
                        return Err(5);
                    }
                    let rate = find_root(
                        |r| self.npv(r).unwrap_or(f64::NAN),
                        self.financial[1] / 100.,
                        -0.999999,
                        1e6,
                    )?;
                    self.financial[1] = rate * 100.;
                    return self.output(rate * 100.);
                }
                Pow => return self.bond(false),
                Recip => return self.bond(true),
                Total | Change | Percent => return self.depreciate(k),
                Step => {
                    self.registers[1..7].fill(0.);
                    self.stack = [0.; 4];
                    self.last_x = 0.;
                    self.entry = None;
                    self.lift = false
                }
                Swap => {
                    self.financial = [0.; 5];
                    self.entry = None;
                    self.store_financial = false
                }
                Clx => {
                    self.financial = [0.; 5];
                    self.registers = [0.; 20];
                    self.counts = [1; 21];
                    self.stack = [0.; 4];
                    self.last_x = 0.;
                    self.entry = None;
                    self.lift = false;
                    self.store_financial = false
                }
                _ => {}
            }
            return Ok(());
        }
        if p[0] == G {
            match k {
                N | I => {
                    let i = k as usize;
                    let v = if k == N {
                        self.x() * 12.
                    } else {
                        self.x() / 12.
                    };
                    self.output(v)?;
                    self.financial[i] = v;
                    self.store_financial = false
                }
                Pv => {
                    self.registers[0] = self.x();
                    self.financial[0] = 0.;
                    self.counts[0] = 1;
                    self.done()
                }
                Pmt => {
                    let j = self.cash_index()? + 1;
                    if j > self.available_registers() {
                        return Err(6);
                    }
                    let v = self.x();
                    self.set_cash(j, v);
                    self.counts[j] = 1;
                    self.financial[0] = j as f64;
                    self.done()
                }
                Fv => {
                    let j = self.cash_index()?;
                    if self.x() < 1. || self.x() > 99. || self.x().fract() != 0. {
                        return Err(6);
                    }
                    self.counts[j] = self.x() as u16;
                    self.done()
                }
                Chs => return self.date_add(),
                Eex => return self.date_difference(),
                D7 => {
                    self.begin = true;
                    self.entry = None
                }
                D8 => {
                    self.begin = false;
                    self.entry = None
                }
                D4 => {
                    self.dmy = true;
                    self.entry = None
                }
                D5 => {
                    self.dmy = false;
                    self.entry = None
                }
                D9 => {
                    self.notice = Some(format!(
                        "P-{:02}  r-{:02}",
                        self.program_capacity(),
                        self.available_registers()
                    ));
                }
                Pow => return self.output(self.x().sqrt()),
                Recip => return self.output(self.x().exp()),
                Total => return self.output(self.x().ln()),
                Change => return self.output(self.x().fract()),
                Percent => return self.output(self.x().trunc()),
                D3 => {
                    let n = self.x();
                    if n < 0. || n > 69. || n.fract() != 0. {
                        return Err(0);
                    }
                    return self.output((1..=n as u32).fold(1., |a, b| a * b as f64));
                }
                D6 | D0 | Dot | D1 | D2 => return self.statistics(k),
                Sigma => return self.sigma(-1.),
                Enter => self.input_value(self.last_x),
                Swap => {
                    if self.x() > self.stack[1] {
                        self.pc += 1
                    }
                }
                Clx => {
                    if self.x() != 0. {
                        self.pc += 1
                    }
                }
                Run => {
                    if self.running {
                        self.pause_ticks = 20
                    }
                }
                _ => {}
            }
            return Ok(());
        }
        if k.digit().is_some() || k == Dot || k == Eex {
            self.number(k);
            return Ok(());
        }
        if k as usize <= Fv as usize {
            let index = k as usize;
            if self.store_financial {
                self.financial[index] = self.x();
                self.entry = None;
                self.lift = true;
            } else {
                let v = self.solve_tvm(index)?;
                self.financial[index] = v;
                self.output(v)?;
            }
            self.store_financial = false;
            return Ok(());
        }
        match k {
            Enter => {
                self.push(self.x());
                self.entry = None;
                self.lift = false;
                self.store_financial = false
            }
            Chs => {
                if let Some(s) = self.entry.as_mut() {
                    let pos = s.find('e').map(|p| p + 1).unwrap_or(0);
                    if s[pos..].starts_with('-') {
                        s.remove(pos);
                    } else {
                        s.insert(pos, '-');
                    }
                    self.stack[0] = parse_entry(s);
                } else {
                    self.stack[0] = -self.x();
                    self.store_financial = true
                }
            }
            Add => return self.binary(|y, x| y + x),
            Sub => return self.binary(|y, x| y - x),
            Mul => return self.binary(|y, x| y * x),
            Div => return self.binary(|y, x| y / x),
            Pow => return self.binary(|y, x| y.powf(x)),
            Recip => return self.output(1. / self.x()),
            Percent => return self.output(self.stack[1] * self.x() / 100.),
            Change => return self.output((self.x() - self.stack[1]) / self.stack[1] * 100.),
            Total => return self.output(self.x() / self.stack[1] * 100.),
            Roll => {
                self.stack.rotate_left(1);
                self.done()
            }
            Swap => {
                self.stack.swap(0, 1);
                self.done()
            }
            Clx => {
                self.stack[0] = 0.;
                self.entry = None;
                self.lift = false;
                self.store_financial = false
            }
            Sigma => return self.sigma(1.),
            Run => {
                self.running = !self.running;
                self.entry = None;
                self.store_financial = false
            }
            _ => {}
        }
        Ok(())
    }
    fn program_capacity(&self) -> usize {
        if self.program.len() <= 8 {
            8
        } else {
            (8 + 7 * ((self.program.len() - 8 + 6) / 7)).min(99)
        }
    }
    fn available_registers(&self) -> usize {
        20 - (self.program_capacity() - 8) / 7
    }
    fn cash_index(&self) -> Result<usize> {
        let n = self.financial[0];
        if n < 0. || n > self.available_registers() as f64 || n.fract() != 0. {
            Err(6)
        } else {
            Ok(n as usize)
        }
    }
    fn cash(&self, i: usize) -> f64 {
        if i == self.available_registers() {
            self.financial[4]
        } else {
            self.registers[i]
        }
    }
    fn set_cash(&mut self, i: usize, v: f64) {
        if i == self.available_registers() {
            self.financial[4] = v
        } else {
            self.registers[i] = v
        }
    }
    fn npv(&self, r: f64) -> Result<f64> {
        if r <= -1. {
            return Err(5);
        }
        let n = self.cash_index()?;
        let mut result = self.registers[0];
        let mut t = 0.;
        for j in 1..=n {
            for _ in 0..self.counts[j] {
                t += 1.;
                result += self.cash(j) * (-t * r.ln_1p()).exp();
            }
        }
        Ok(result)
    }
    fn tvm_residual(&self, v: [f64; 5]) -> f64 {
        let [n, i, pv, pmt, fv] = v;
        let r = i / 100.;
        if r <= -1. || n < 0. {
            return f64::NAN;
        }
        let whole = n.floor();
        let odd = n - whole;
        let growth = (whole * r.ln_1p()).exp();
        let odd_growth = if self.compound {
            (odd * r.ln_1p()).exp()
        } else {
            1. + odd * r
        };
        let a = if r == 0. {
            whole
        } else {
            (whole * r.ln_1p()).exp_m1() / r
        };
        pv * odd_growth * growth + pmt * (if self.begin { 1. + r } else { 1. }) * a + fv
    }
    fn solve_tvm(&self, index: usize) -> Result<f64> {
        let mut v = self.financial;
        if index != 0 && v[0] <= 0. {
            return Err(5);
        }
        if index >= 2 {
            let scale = v.iter().copied().map(f64::abs).fold(1., f64::max);
            v[index] = 0.;
            let b = self.tvm_residual(v) / scale;
            v[index] = scale;
            let a = self.tvm_residual(v) / scale - b;
            let x = -b / a * scale;
            return if x.is_finite() { Ok(x) } else { Err(5) };
        }
        if index == 1 {
            if !v[2..].iter().any(|x| *x > 0.) || !v[2..].iter().any(|x| *x < 0.) {
                return Err(5);
            }
            let r = find_root(
                |r| {
                    let mut v = v;
                    v[1] = r * 100.;
                    self.tvm_residual(v)
                },
                v[1] / 100.,
                -0.9999,
                1e4,
            )?;
            return Ok(r * 100.);
        }
        // HP returns an integral count, rounded upward when a final payment remains.
        let mut prev = self.tvm_residual({
            v[0] = 0.;
            v
        });
        let mut lo = 0.;
        let mut hi = 1.;
        while hi <= 1e7 {
            v[0] = hi;
            let f = self.tvm_residual(v);
            if f == 0. {
                return Ok(hi);
            }
            if f.signum() != prev.signum() {
                for _ in 0..80 {
                    let mid = (lo + hi) / 2.;
                    v[0] = mid;
                    let f = self.tvm_residual(v);
                    if f.signum() == prev.signum() {
                        lo = mid;
                        prev = f
                    } else {
                        hi = mid
                    }
                }
                return Ok((hi - 1e-8).ceil());
            }
            lo = hi;
            prev = f;
            hi *= 2.;
        }
        Err(5)
    }
    fn amortize(&mut self) -> Result<()> {
        let count = self.x();
        if count < 1. || count > 1e6 || count.fract() != 0. || self.financial[1] < 0. {
            return Err(5);
        }
        let mut interest = 0.;
        let mut principal = 0.;
        for step in 0..count as usize {
            let i = if self.begin && self.financial[0] == 0. && step == 0 {
                0.
            } else {
                round(-self.financial[2] * self.financial[1] / 100., self.decimals)
            };
            let p = round(self.financial[3] - i, self.decimals);
            interest += i;
            principal += p;
            self.financial[2] = round(self.financial[2] + p, self.decimals);
        }
        self.financial[0] += count;
        self.stack[2] = count;
        self.pair(
            round(interest, self.decimals),
            round(principal, self.decimals),
        )
    }
    fn depreciate(&mut self, k: Key) -> Result<()> {
        let n = self.financial[0];
        let cost = self.financial[2];
        let salvage = self.financial[4];
        let year = self.x();
        if n <= 0. || year < 1. || year > n || year.fract() != 0. || salvage < 0. || cost < salvage
        {
            return Err(5);
        }
        let mut book = cost;
        let mut dep = 0.;
        for j in 1..=year as u32 {
            dep = match k {
                Key::Total => (cost - salvage) / n,
                Key::Change => (cost - salvage) * (n - j as f64 + 1.) / (n * (n + 1.) / 2.),
                _ => book * self.financial[1] / (100. * n),
            };
            dep = dep.max(0.).min(book - salvage);
            book -= dep;
        }
        self.pair(dep, book - salvage)
    }
    fn sigma(&mut self, sign: f64) -> Result<()> {
        let x = self.x();
        let y = self.stack[1];
        for (i, v) in [1., x, x * x, y, y * y, x * y].into_iter().enumerate() {
            self.registers[i + 1] += sign * v
        }
        self.last_x = x;
        self.stack[0] = self.registers[1];
        self.entry = None;
        self.lift = false;
        self.store_financial = true;
        Ok(())
    }
    fn statistics(&mut self, k: Key) -> Result<()> {
        let [n, sx, sxx, sy, syy, sxy]: [f64; 6] = self.registers[1..7].try_into().unwrap();
        if n <= 0. {
            return Err(2);
        }
        let mx = sx / n;
        let my = sy / n;
        let vx = sxx - sx * sx / n;
        let vy = syy - sy * sy / n;
        let cov = sxy - sx * sy / n;
        match k {
            Key::D0 => self.pair(mx, my),
            Key::D6 => {
                if sx == 0. {
                    Err(2)
                } else {
                    self.output(sxy / sx)
                }
            }
            Key::Dot => {
                if n <= 1. || vx < 0. || vy < 0. {
                    Err(2)
                } else {
                    self.pair((vx / (n - 1.)).sqrt(), (vy / (n - 1.)).sqrt())
                }
            }
            _ => {
                if vx <= 0. || vy <= 0. {
                    return Err(2);
                }
                let b = cov / vx;
                let a = my - b * mx;
                let r = cov / (vx * vy).sqrt();
                let estimate = if k == Key::D1 {
                    (self.x() - a) / b
                } else {
                    a + b * self.x()
                };
                if !estimate.is_finite() {
                    return Err(2);
                }
                self.pair(estimate, r)
            }
        }
    }
    fn date_add(&mut self) -> Result<()> {
        let d = Date::decode(self.stack[1], self.dmy)?;
        let result = Date::from_days(d.days() + self.x().trunc() as i64)?;
        let weekday = result.days() % 7 + 1;
        let encoded = result.encode(self.dmy);
        self.binary(|_, _| encoded)?;
        self.notice = Some(format!(
            "{} {:02} {:04}  {weekday}",
            if self.dmy { result.day } else { result.month },
            if self.dmy { result.month } else { result.day },
            result.year
        ));
        Ok(())
    }
    fn date_difference(&mut self) -> Result<()> {
        let a = Date::decode(self.stack[1], self.dmy)?;
        let b = Date::decode(self.x(), self.dmy)?;
        let days = b.days() - a.days();
        let d1 = a.day.min(30);
        let d2 = if d1 == 30 { b.day.min(30) } else { b.day };
        let bank = (b.year - a.year) * 360 + (b.month - a.month) * 30 + d2 - d1;
        self.pair(days as f64, bank as f64)
    }
    fn bond_price(&self, yield_rate: f64, a: Date, b: Date) -> Result<(f64, f64)> {
        if a.days() >= b.days() || yield_rate <= -200. {
            return Err(8);
        }
        let coupon = self.financial[3] / 2.;
        if coupon < 0. {
            return Err(5);
        }
        let mut next = b;
        let mut prev = b.months_before(6);
        let mut count = 1;
        while prev.days() > a.days() {
            next = prev;
            count += 1;
            prev = b.months_before(count * 6);
        }
        let period = (next.days() - prev.days()) as f64;
        let remaining = (next.days() - a.days()) as f64 / period;
        let accrued = coupon * (a.days() - prev.days()) as f64 / period;
        let r = yield_rate / 200.;
        let dirty = if count == 1 {
            (100. + coupon) / (1. + r * remaining)
        } else {
            let mut sum = 0.;
            for j in 0..count {
                sum += coupon / (1. + r).powf(remaining + j as f64)
            }
            sum + 100. / (1. + r).powf(remaining + (count - 1) as f64)
        };
        Ok((dirty - accrued, accrued))
    }
    fn bond(&mut self, yield_mode: bool) -> Result<()> {
        let a = Date::decode(self.stack[1], self.dmy)?;
        let b = Date::decode(self.x(), self.dmy)?;
        if yield_mode {
            let target = self.financial[2];
            let r = find_root(
                |r| {
                    self.bond_price(r * 100., a, b)
                        .map(|p| p.0 - target)
                        .unwrap_or(f64::NAN)
                },
                self.financial[1] / 100.,
                -1.999,
                1e3,
            )?;
            self.financial[1] = r * 100.;
            self.output(r * 100.)
        } else {
            let (p, accrued) = self.bond_price(self.financial[1], a, b)?;
            self.financial[2] = p;
            self.pair(p, accrued)
        }
    }
}
fn complete(p: &[Key]) -> bool {
    use Key::*;
    if matches!(p[0], Sto | Rcl) {
        if p.len() == 1 {
            return false;
        }
        let k = *p.last().unwrap();
        return k.digit().is_some() || matches!(k, N | I | Pv | Pmt | Fv | Eex);
    }
    if p.starts_with(&[G, Roll]) {
        return p.len() >= if p.get(2) == Some(&Dot) { 5 } else { 4 };
    }
    !matches!(p.last(), Some(F | G))
}
fn parse_entry(s: &str) -> f64 {
    let s = s.trim_end_matches('-').trim_end_matches('e');
    s.parse().unwrap_or(0.)
}
fn round(v: f64, places: u8) -> f64 {
    let m = 10f64.powi(places as i32);
    (v * m).round() / m
}
fn find_root(f: impl Fn(f64) -> f64, guess: f64, min: f64, max: f64) -> Result<f64> {
    let residual = f(guess);
    if residual.is_finite() && residual.abs() < 1e-10 {
        return Ok(guess);
    }
    let offset = if min < -1. { 2. } else { 1. };
    let low = (min + offset).ln();
    let high = (max + offset).ln();
    let mut roots = Vec::new();
    let mut a = min;
    let mut fa = f(a);
    for i in 1..=2048 {
        let b = (low + (high - low) * i as f64 / 2048.).exp() - offset;
        let fb = f(b);
        if fa.is_finite() && fb.is_finite() && fa.signum() != fb.signum() {
            let (mut lo, mut hi, mut flo) = (a, b, fa);
            for _ in 0..100 {
                let mid = (lo + hi) / 2.;
                let fm = f(mid);
                if fm == 0. {
                    lo = mid;
                    hi = mid;
                    break;
                }
                if fm.signum() == flo.signum() {
                    lo = mid;
                    flo = fm
                } else {
                    hi = mid
                }
            }
            roots.push((lo + hi) / 2.);
        }
        a = b;
        fa = fb;
    }
    roots
        .into_iter()
        .min_by(|a, b| (a - guess).abs().total_cmp(&(b - guess).abs()))
        .ok_or(7)
}
#[derive(Clone, Copy, Debug)]
struct Date {
    year: i32,
    month: i32,
    day: i32,
}
impl Date {
    fn decode(v: f64, dmy: bool) -> Result<Self> {
        if !v.is_finite() || v <= 0. {
            return Err(8);
        }
        let a = v.floor() as i32;
        let digits = ((v - v.floor()) * 1e6).round() as i32;
        let b = digits / 10000;
        let year = digits % 10000;
        let d = Self {
            year,
            month: if dmy { b } else { a },
            day: if dmy { a } else { b },
        };
        if year < 1582
            || year > 4046
            || d.month < 1
            || d.month > 12
            || d.day < 1
            || d.day > month_days(year, d.month)
        {
            Err(8)
        } else {
            Ok(d)
        }
    }
    fn encode(self, dmy: bool) -> f64 {
        if dmy {
            self.day as f64 + self.month as f64 / 100. + self.year as f64 / 1e6
        } else {
            self.month as f64 + self.day as f64 / 100. + self.year as f64 / 1e6
        }
    }
    fn days(self) -> i64 {
        let y = (self.year - 1) as i64;
        365 * y + y / 4 - y / 100
            + y / 400
            + (1..self.month)
                .map(|m| month_days(self.year, m) as i64)
                .sum::<i64>()
            + self.day as i64
            - 1
    }
    fn from_days(n: i64) -> Result<Self> {
        if n < (Self {
            year: 1582,
            month: 1,
            day: 1,
        })
        .days()
            || n > (Self {
                year: 4046,
                month: 12,
                day: 31,
            })
            .days()
        {
            return Err(8);
        }
        let mut y = (n / 366) as i32 + 1;
        while (Self {
            year: y + 1,
            month: 1,
            day: 1,
        })
        .days()
            <= n
        {
            y += 1
        }
        let mut m = 1;
        while m < 12
            && (Self {
                year: y,
                month: m + 1,
                day: 1,
            })
            .days()
                <= n
        {
            m += 1
        }
        Ok(Self {
            year: y,
            month: m,
            day: (n - Self {
                year: y,
                month: m,
                day: 1,
            }
            .days()
                + 1) as i32,
        })
    }
    fn months_before(self, n: i32) -> Self {
        let total = self.year * 12 + self.month - 1 - n;
        let year = total.div_euclid(12);
        let month = total.rem_euclid(12) + 1;
        Self {
            year,
            month,
            day: if self.day == month_days(self.year, self.month) {
                month_days(year, month)
            } else {
                self.day.min(month_days(year, month))
            },
        }
    }
}
fn month_days(y: i32, m: i32) -> i32 {
    match m {
        2 => {
            if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

pub fn action_key(action: Action) -> Option<Key> {
    use Key::*;
    Some(match action {
        Action::Digit(c) => Key::from_digit(c.to_digit(10)? as u8),
        Action::Dot => Dot,
        Action::Eq => Enter,
        Action::CE | Action::C => Clx,
        Action::Sign => Chs,
        Action::Percent => Percent,
        Action::Exp => Eex,
        Action::KeyboardStar => Mul,
        Action::Bin(op) => match op {
            BinaryOp::Add => Add,
            BinaryOp::Sub => Sub,
            BinaryOp::Mul => Mul,
            BinaryOp::Div => Div,
            BinaryOp::Pow => Pow,
            _ => return None,
        },
        Action::Unary("recip") => Recip,
        Action::StatsDat => Sigma,
        _ => return None,
    })
}

#[cfg(test)]
#[path = "hp12c_tests.rs"]
mod tests;

pub fn letter_key(ch: char) -> Option<Key> {
    Some(match ch.to_ascii_lowercase() {
        'f' => Key::F,
        'g' => Key::G,
        'n' => Key::N,
        'i' => Key::I,
        'p' => Key::Pv,
        'm' => Key::Pmt,
        'v' => Key::Fv,
        's' => Key::Sto,
        'r' => Key::Rcl,
        'x' => Key::Eex,
        _ => return None,
    })
}

#[path = "hp12c_memory.rs"]
mod memory;

pub fn action_sequence(action: Action) -> Option<Vec<Key>> {
    if let Some(k) = action_key(action) {
        return Some(vec![k]);
    }
    use Key::*;
    Some(match action {
        Action::Unary("sqrt") => vec![G, Pow],
        Action::Unary("ln") => vec![G, Total],
        Action::Unary("exp") => vec![G, Recip],
        Action::Unary("factorial") => vec![G, D3],
        Action::MemS => vec![Sto, D0],
        Action::MemR => vec![Rcl, D0],
        Action::MemAdd => vec![Sto, Add, D0],
        Action::MemC => vec![Clx, Sto, D0],
        Action::StatsAvg => vec![G, D0],
        Action::StatsDev => vec![G, Dot],
        _ => return None,
    })
}
