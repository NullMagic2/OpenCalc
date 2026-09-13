use super::*;
fn number(c: &mut Hp12c, s: &str) {
    for ch in s.chars() {
        c.press(match ch {
            '.' => Key::Dot,
            '-' => Key::Chs,
            _ => Key::from_digit(ch.to_digit(10).unwrap() as u8),
        });
    }
}
fn store(c: &mut Hp12c, s: &str, k: Key) {
    number(c, s);
    c.press(k);
    assert_eq!(c.error, None);
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.005, "{a} != {b}")
}
#[test]
fn rpn_stack_and_last_x() {
    let mut c = Hp12c::default();
    number(&mut c, "2");
    c.press(Key::Enter);
    number(&mut c, "3");
    c.press(Key::Add);
    close(c.x(), 5.);
    c.press(Key::G);
    c.press(Key::Enter);
    close(c.x(), 3.);
    c.press(Key::Mul);
    close(c.x(), 15.);
    c.press(Key::Enter);
    number(&mut c, "4");
    c.press(Key::Div);
    close(c.x(), 3.75);
}
#[test]
fn percentages_preserve_base() {
    let mut c = Hp12c::default();
    number(&mut c, "200");
    c.press(Key::Enter);
    number(&mut c, "25");
    c.press(Key::Percent);
    close(c.x(), 50.);
    c.press(Key::Sub);
    close(c.x(), 150.);
}
#[test]
fn mortgage_and_amortization_manual_examples() {
    let mut c = Hp12c::default();
    store(&mut c, "360", Key::N);
    number(&mut c, "6");
    c.press(Key::G);
    c.press(Key::I);
    store(&mut c, "200000", Key::Pv);
    c.press(Key::Pmt);
    close(c.x(), -1199.1010503);
    let mut c = Hp12c::default();
    number(&mut c, "13.25");
    c.press(Key::G);
    c.press(Key::I);
    store(&mut c, "50000", Key::Pv);
    store(&mut c, "573.35-", Key::Pmt);
    number(&mut c, "12");
    c.press(Key::F);
    c.press(Key::N);
    close(c.x(), -6608.89);
    close(c.stack[1], -271.31);
    close(c.financial[2], 49728.69);
}
#[test]
fn npv_irr_grouped_and_cash_recall() {
    let mut c = Hp12c::default();
    number(&mut c, "1000-");
    c.press(Key::G);
    c.press(Key::Pv);
    number(&mut c, "600");
    c.press(Key::G);
    c.press(Key::Pmt);
    number(&mut c, "2");
    c.press(Key::G);
    c.press(Key::Fv);
    store(&mut c, "10", Key::I);
    c.press(Key::F);
    c.press(Key::Pv);
    close(c.x(), 41.322314);
    c.press(Key::F);
    c.press(Key::Fv);
    close(c.x(), 13.0662386);
    c.press(Key::Rcl);
    c.press(Key::G);
    c.press(Key::Pmt);
    close(c.x(), 600.);
    close(c.financial[0], 0.);
}
#[test]
fn bonds_manual_example_and_inverse() {
    let mut c = Hp12c::default();
    store(&mut c, "8.25", Key::I);
    store(&mut c, "6.75", Key::Pmt);
    number(&mut c, "4.282004");
    c.press(Key::Enter);
    number(&mut c, "6.042018");
    c.press(Key::F);
    c.press(Key::Pow);
    close(c.x(), 87.62);
    close(c.x() + c.stack[1], 90.31);
    store(&mut c, "88.375", Key::Pv);
    number(&mut c, "4.282004");
    c.press(Key::Enter);
    number(&mut c, "6.042018");
    c.press(Key::F);
    c.press(Key::Recip);
    close(c.x(), 8.15);
}
#[test]
fn depreciation_and_statistics() {
    for (k, expected) in [
        (Key::Total, 1800.),
        (Key::Change, 3000.),
        (Key::Percent, 4000.),
    ] {
        let mut c = Hp12c::default();
        c.financial = [5., 200., 10000., 0., 1000.];
        number(&mut c, "1");
        c.press(Key::F);
        c.press(k);
        close(c.x(), expected);
        close(c.stack[1], 9000. - expected);
    }
    let mut c = Hp12c::default();
    for (y, x) in [(2., 1.), (4., 2.), (6., 3.)] {
        c.stack[1] = y;
        c.stack[0] = x;
        c.press(Key::Sigma)
    }
    c.press(Key::G);
    c.press(Key::D0);
    close(c.x(), 2.);
    close(c.stack[1], 4.);
    number(&mut c, "4");
    c.press(Key::G);
    c.press(Key::D2);
    close(c.x(), 8.);
    close(c.stack[1], 1.);
}
#[test]
fn dates_leap_year_and_bank_days() {
    let mut c = Hp12c::default();
    number(&mut c, "2.282024");
    c.press(Key::Enter);
    number(&mut c, "3.012024");
    c.press(Key::G);
    c.press(Key::Eex);
    close(c.x(), 2.);
    number(&mut c, "2.282024");
    c.press(Key::Enter);
    number(&mut c, "1");
    c.press(Key::G);
    c.press(Key::Chs);
    assert!((c.x() - 2.292024).abs() < 1e-8);
    assert!(Date::decode(2.292023, false).is_err());
}
#[test]
fn program_record_run_step_branch_and_stop() {
    let mut c = Hp12c::default();
    c.press(Key::F);
    c.press(Key::Run);
    for k in [
        Key::Enter,
        Key::D2,
        Key::D5,
        Key::Percent,
        Key::Sub,
        Key::D5,
        Key::Add,
    ] {
        c.press(k)
    }
    assert_eq!(c.program.len(), 7);
    c.press(Key::F);
    c.press(Key::Run);
    number(&mut c, "200");
    c.press(Key::Run);
    for _ in 0..10 {
        c.step_program()
    }
    close(c.x(), 155.);
    assert!(!c.running);
    number(&mut c, "625");
    c.press(Key::Step);
    number(&mut c, "25");
    c.press(Key::Percent);
    close(c.x(), 156.25);
    c.program = vec![vec![Key::G, Key::Roll, Key::D0, Key::D1]];
    c.pc = 0;
    c.press(Key::Run);
    c.step_program();
    c.press(Key::Run);
    assert!(!c.running);
}
#[test]
fn storage_precision_and_domain_errors() {
    let mut c = Hp12c::default();
    number(&mut c, "17");
    for k in [Key::Sto, Key::Dot, Key::D3] {
        c.press(k)
    }
    c.press(Key::Clx);
    for k in [Key::Rcl, Key::Dot, Key::D3] {
        c.press(k)
    }
    close(c.x(), 17.);
    for k in [Key::F, Key::D4] {
        c.press(k)
    }
    assert_eq!(c.display(','), "17,0000");
    c.press(Key::Clx);
    c.press(Key::Recip);
    assert_eq!(c.error, Some(0));
    c.press(Key::D1);
    assert_eq!(c.error, None);
    close(c.x(), 0.);
}
#[test]
fn layout_has_40_keys_and_tall_enter_without_overlaps() {
    for (i, k) in KEYS.iter().enumerate() {
        let [x, y, w, h] = k.rect();
        assert!(x >= 0 && y >= 0 && x + w <= WIDTH && y + h <= HEIGHT);
        for other in &KEYS[i + 1..] {
            let [a, b, c, d] = other.rect();
            assert!(
                x + w <= a || a + c <= x || y + h <= b || b + d <= y,
                "{k:?} overlaps {other:?}"
            )
        }
    }
    assert_eq!(Key::Enter.rect()[3], 72);
}

#[test]
fn begin_mode_zero_rate_and_odd_first_period() {
    let mut c = Hp12c::default();
    c.financial = [12., 0., 1200., 0., 0.];
    c.press(Key::Pmt);
    close(c.x(), -100.);
    c.financial = [12., 1., 1200., 0., 0.];
    c.store_financial = false;
    c.press(Key::Pmt);
    let end = c.x();
    c.begin = true;
    c.store_financial = false;
    c.press(Key::Pmt);
    close(c.x(), end / 1.01);
    c = Hp12c::default();
    c.financial = [36. + 16. / 30., 1.25, 4500., 0., 0.];
    c.press(Key::Pmt);
    close(c.x(), -157.03);
}
#[test]
fn program_goto_conditions_pause_and_storage_arithmetic() {
    let mut c = Hp12c::default();
    c.program = vec![vec![Key::D7], vec![Key::Run], vec![Key::D9]];
    c.press(Key::G);
    c.press(Key::Roll);
    c.press(Key::D0);
    c.press(Key::D1);
    c.press(Key::Run);
    c.step_program();
    close(c.x(), 7.);
    c.step_program();
    assert!(!c.running);
    c.program = vec![
        vec![Key::G, Key::Clx],
        vec![Key::D2],
        vec![Key::G, Key::Run],
        vec![Key::Run],
    ];
    c.pc = 0;
    c.running = true;
    c.stack[0] = 1.;
    c.step_program();
    assert_eq!(c.pc, 2);
    c.step_program();
    assert_eq!(c.pause_ticks, 20);
    for _ in 0..20 {
        c.step_program()
    }
    assert_eq!(c.pc, 3);
    c.press(Key::D1);
    assert!(!c.running);
    c = Hp12c::default();
    number(&mut c, "10");
    for k in [Key::Sto, Key::D0] {
        c.press(k)
    }
    number(&mut c, "5");
    for k in [Key::Sto, Key::Add, Key::D0, Key::Rcl, Key::D0] {
        c.press(k)
    }
    close(c.x(), 15.);
}
#[test]
fn errors_and_key_sequences_do_not_panic() {
    let mut c = Hp12c::default();
    c.financial[0] = 12.;
    c.press(Key::I);
    assert_eq!(c.error, Some(5));
    let mut seed = 1729u32;
    for _ in 0..80 {
        let mut c = Hp12c::default();
        for _ in 0..20 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            c.press(KEYS[seed as usize % KEYS.len()]);
            assert!(c.stack.iter().all(|x| x.is_finite()));
        }
    }
}
#[test]
fn native_scaled_key_rectangles_have_no_overlap() {
    for dpi in [96, 120, 144, 168, 192, 240, 288] {
        let scale = |v: i32| {
            let dp = (v * 120 + 48) / 96;
            (dp * dpi + 48) / 96
        };
        let rects = KEYS.map(|k| {
            let [x, y, w, h] = k.rect();
            [scale(x), scale(y), scale(w), scale(h)]
        });
        for (i, b) in rects.iter().enumerate() {
            assert!(b[0] + b[2] <= scale(WIDTH) && b[1] + b[3] <= scale(HEIGHT));
            for a in &rects[i + 1..] {
                assert!(
                    b[0] + b[2] <= a[0]
                        || a[0] + a[2] <= b[0]
                        || b[1] + b[3] <= a[1]
                        || a[1] + a[3] <= b[1]
                );
            }
        }
    }
}

#[test]
fn key_codes_are_independent_of_visual_spacing() {
    assert_eq!(KEYS.map(|k|k.code()), [11,12,13,14,15,16,7,8,9,10,21,22,23,24,25,26,4,5,6,20,31,32,33,34,35,36,1,2,3,30,42,43,44,45,0,48,49,40,0]);
}

#[test]
fn backspace_edits_entry_and_ce_preserves_financial_memory() {
    let mut c=Hp12c::default();
    c.financial[0]=360.;
    for key in [Key::D1,Key::D2,Key::D3,Key::Back] { c.press(key); }
    close(c.x(),12.);
    c.press(Key::Clx);close(c.x(),0.);close(c.financial[0],360.);
    c.press(Key::D7);c.press(Key::On);c.press(Key::Back);close(c.x(),7.);
    c.press(Key::On);c.press(Key::Back);close(c.x(),0.);
    assert_eq!(Key::Clx.labels().0,"CE");
}

#[test]
fn date_format_indicator_only_appears_with_date_controls() {
    let mut c=Hp12c::default();assert_eq!(c.status(),"");
    c.press(Key::G);assert!(c.status().contains("M.DY"));
    c.press(Key::D4);assert_eq!(c.status(),"");
    c.press(Key::G);assert!(c.status().contains("D.MY"));
}

#[test]
fn financial_shortcuts_resolve_supported_functions_and_custom_bindings() {
    use crate::shortcuts::{Shortcuts,KeyChord,Command,Action,DEFINITIONS};
    let shortcuts=Shortcuts::default();
    for key in ["0","Numpad7","NumpadAdd","NumpadEnter","Enter","Backspace","Delete","F9","Y","!","Insert","Ctrl+D"] {
        assert!(shortcuts.resolve_financial(&KeyChord::parse(key).unwrap()).is_some(),"{key}");
    }
    for key in ["(","H","F5"] {assert!(shortcuts.resolve_financial(&KeyChord::parse(key).unwrap()).is_none());}
    let mut texts=shortcuts.texts();
    texts[DEFINITIONS.iter().position(|d|d.id=="power").unwrap()]="Ctrl+K".into();
    let custom=Shortcuts::from_texts(&texts).unwrap();
    assert_eq!(custom.resolve_financial(&KeyChord::parse("Ctrl+K").unwrap()),Some(Command::Button(Action::Bin(crate::calc::BinaryOp::Pow))));
    assert!(custom.resolve_financial(&KeyChord::parse("Y").unwrap()).is_none());
}
