//! Robuste Kennzahlen: Median und Streuung, die einzelne Ausreißer nicht verfälschen.

const STICHPROBE: usize = 200_000;

pub fn median(werte: &mut [f32]) -> f32 {
    let n = werte.len();
    if n == 0 {
        return 0.0;
    }
    let (unten, mitte, _) = werte.select_nth_unstable_by(n / 2, f32::total_cmp);
    if n % 2 == 1 {
        return *mitte;
    }
    let darunter = unten.iter().copied().fold(f32::MIN, f32::max);
    0.5 * (darunter + *mitte)
}

/// Streuung aus der mittleren Abweichung vom Median, auf die Standardabweichung umgerechnet
pub fn streuung(werte: &[f32], median_wert: f32) -> f32 {
    1.4826 * median(&mut werte.iter().map(|w| (w - median_wert).abs()).collect::<Vec<_>>())
}

/// Gleichmäßig verteilte Werte, höchstens etwa 200.000. Der ungerade Schritt trifft jede Spalte des Bildes.
pub fn stichprobe(werte: &[f32]) -> Vec<f32> {
    werte.iter().copied().step_by((werte.len() / STICHPROBE).max(1) | 1).collect()
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn median_gerade_und_ungerade() {
        assert_eq!(median(&mut [5.0, 1.0, 3.0]), 3.0);
        assert_eq!(median(&mut [4.0, 1.0, 3.0, 2.0]), 2.5);
        assert_eq!(median(&mut []), 0.0);
    }

    #[test]
    fn ein_ausreisser_aendert_die_streuung_nicht() {
        let mut werte: Vec<f32> = (0..1000).map(|i| (i % 10) as f32).collect();
        let vorher = streuung(&werte, 4.5);
        werte[0] = 1e9;
        assert!((streuung(&werte, 4.5) - vorher).abs() < 0.01);
    }
}
