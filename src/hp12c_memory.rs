//! Text persistence for the programmable Financial calculator's continuous memory.
use super::*;
use std::{fs, io, path::Path};
impl Hp12c {
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut lines = vec!["OpenCalc RPN memory 1".to_string()];
        for values in [&self.stack[..], &self.financial[..], &self.registers[..]] {
            lines.push(
                values
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        lines.push(
            self.counts
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" "),
        );
        lines.push(format!(
            "{} {} {} {} {} {} {}",
            self.last_x,
            self.begin as u8,
            self.dmy as u8,
            self.compound as u8,
            self.decimals,
            self.scientific as u8,
            self.powered as u8
        ));
        for line in &self.program {
            lines.push(
                line.iter()
                    .map(|k| (*k as u8).to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }
        fs::write(path, lines.join("\n"))
    }
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        Self::parse_memory(&text)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid RPN memory"))
    }
    fn parse_memory(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "OpenCalc RPN memory 1" {
            return None;
        }
        let mut c = Self::default();
        for values in [&mut c.stack[..], &mut c.financial[..], &mut c.registers[..]] {
            let numbers = lines
                .next()?
                .split_whitespace()
                .map(str::parse::<f64>)
                .collect::<std::result::Result<Vec<_>, _>>()
                .ok()?;
            if numbers.len() != values.len()
                || numbers.iter().any(|v| !v.is_finite() || v.abs() >= 1e100)
            {
                return None;
            }
            values.copy_from_slice(&numbers);
        }
        let counts = lines
            .next()?
            .split_whitespace()
            .map(str::parse::<u16>)
            .collect::<std::result::Result<Vec<_>, _>>()
            .ok()?;
        if counts.len() != 21 || counts.iter().any(|&n| n < 1 || n > 99) {
            return None;
        }
        c.counts.copy_from_slice(&counts);
        let flags = lines.next()?.split_whitespace().collect::<Vec<_>>();
        if flags.len() != 7 {
            return None;
        }
        c.last_x = flags[0].parse().ok()?;
        if !c.last_x.is_finite() {
            return None;
        }
        c.begin = flags[1] == "1";
        c.dmy = flags[2] == "1";
        c.compound = flags[3] == "1";
        c.decimals = flags[4].parse().ok()?;
        if c.decimals > 9 {
            return None;
        }
        c.scientific = flags[5] == "1";
        // Older sessions may have been saved with the removed ON button off.
        c.powered = true;
        for line in lines {
            if c.program.len() >= 99 {
                return None;
            }
            let keys = line
                .split_whitespace()
                .map(|v| v.parse::<usize>().ok().and_then(|i| KEYS.iter().copied().find(|k| *k as usize == i)))
                .collect::<Option<Vec<_>>>()?;
            if keys.is_empty() || keys.len() > 5 || !complete(&keys) {
                return None;
            }
            c.program.push(keys);
        }
        Some(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_round_trip_and_corruption() {
        let mut c = Hp12c::default();
        c.stack = [1., 2., 3., 4.];
        c.financial = [360., 0.5, 200000., -1199., 0.];
        c.registers[12] = 17.;
        c.counts[1] = 5;
        c.dmy = true;
        c.program = vec![vec![Key::Enter], vec![Key::D2], vec![Key::Mul],
            vec![Key::F, Key::D2], vec![Key::G, Key::D8],
            vec![Key::Sto, Key::D0], vec![Key::Rcl, Key::D0],
            vec![Key::D0], vec![Key::Dot], vec![Key::Sigma], vec![Key::Add]];
        let path =
            std::env::temp_dir().join(format!("opencalc-rpn-memory-{}.txt", std::process::id()));
        c.powered = false;
        c.save(&path).unwrap();
        c.powered = true;
        let restored = Hp12c::load(&path).unwrap();
        assert_eq!(c, restored);
        fs::remove_file(path).unwrap();
        assert!(Hp12c::parse_memory("corrupt").is_none());
    }
}
